import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { APPEARANCE_SETTINGS_CHANGED_EVENT } from "./events";
import {
  AVAILABLE_LOCALES,
  isLocaleId,
  locale,
  localeLabel,
  onLocaleChange,
  setLocale,
  t,
  type LocaleId,
} from "./i18n";
import { enhanceSelect, refreshEnhancedSelect } from "./select";

const SCHEME_STORAGE_KEY = "sa-mixed-toolkit-theme";
const MODE_STORAGE_KEY = "sa-mixed-toolkit-mode";
const CUSTOM_COLOR_KEY = "sa-mixed-toolkit-custom-color";
const LEGACY_POINTER_SHADOW_STORAGE_KEY = "sa-mixed-toolkit-pointer-shadow";
const LEGACY_POINTER_SHADOW_STRENGTH_STORAGE_KEY =
  "sa-mixed-toolkit-pointer-shadow-strength";
const THEME_COLOR_TRANSITION_SPEED_STORAGE_KEY =
  "sa-mixed-toolkit-theme-color-transition-speed";
const LIGHT_DARK_TRANSITION_SPEED_STORAGE_KEY =
  "sa-mixed-toolkit-light-dark-transition-speed";
const DEFAULT_POINTER_SHADOW_SIZE = 120;
const MIN_POINTER_SHADOW_SIZE = 40;
const MAX_POINTER_SHADOW_SIZE = 400;
const DEFAULT_POINTER_SHADOW_STRENGTH = 10;
const MAX_POINTER_SHADOW_STRENGTH = 100;
const DEFAULT_THEME_COLOR_TRANSITION_SPEED = 550;
const DEFAULT_LIGHT_DARK_TRANSITION_SPEED = 550;
const MIN_TRANSITION_SPEED = 0;
const MAX_TRANSITION_SPEED = 2000;
const DEFAULT_SCHEME = "violet";
const DEFAULT_MODE = "light";
const CUSTOM_SCHEME_ID = "custom";
const DARK_MODE = "dark";
const LIGHT_MODE = "light";
const DEFAULT_CUSTOM_COLOR = "#8b5cf6";
const MODE_SURFACE: Record<string, string> = {
  [DARK_MODE]: "#171b26",
  [LIGHT_MODE]: "#ffffff",
};
const MODE_BORDER_STRONG: Record<string, string> = {
  [DARK_MODE]: "#3a4356",
  [LIGHT_MODE]: "#dfe4ee",
};

type RGB = [number, number, number];

interface PointerShadowSettings {
  size: number;
  strength: number;
}

interface AppearanceSettings {
  scheme: string;
  mode: string;
}

const DEFAULT_POINTER_SHADOW_SETTINGS: PointerShadowSettings = {
  size: DEFAULT_POINTER_SHADOW_SIZE,
  strength: DEFAULT_POINTER_SHADOW_STRENGTH,
};

let savedAppearanceSettings: AppearanceSettings = {
  scheme: DEFAULT_SCHEME,
  mode: DEFAULT_MODE,
};
let appearanceLoaded = false;
let appearanceSaveQueue = Promise.resolve();
let motionSettingsSaveQueue = Promise.resolve();
let themeColorTransitionSpeed = DEFAULT_THEME_COLOR_TRANSITION_SPEED;
let lightDarkTransitionSpeed = DEFAULT_LIGHT_DARK_TRANSITION_SPEED;

const isTauri = (): boolean => "__TAURI_INTERNALS__" in window;

interface BackendLanguageSettings {
  use_system: boolean;
  locale: string;
  system_locale: string;
}

function resolvedLocale(settings: BackendLanguageSettings): LocaleId {
  const value = settings.use_system ? settings.system_locale : settings.locale;
  return isLocaleId(value) ? value : "zh_CN";
}

interface ThemeOption {
  id: string;
  labelKey: string;
  swatch: readonly [string, string, string];
}

export const THEMES: readonly ThemeOption[] = [
  { id: "aurora", labelKey: "setting.schemes.aurora", swatch: ["#6c8cff", "#8fa6ff", "#f4f7ff"] },
  { id: "mint", labelKey: "setting.schemes.mint", swatch: ["#34b38a", "#86d6b3", "#effbf5"] },
  { id: "sunset", labelKey: "setting.schemes.sunset", swatch: ["#f59e0b", "#fbbf24", "#fff7ed"] },
  { id: "rose", labelKey: "setting.schemes.rose", swatch: ["#ec4899", "#f9a8d4", "#fff1f6"] },
  { id: "violet", labelKey: "setting.schemes.violet", swatch: ["#8b5cf6", "#c4b5fd", "#f5f0ff"] },
  { id: "ocean", labelKey: "setting.schemes.ocean", swatch: ["#0891b2", "#67e8f9", "#effbff"] },
  {
    id: CUSTOM_SCHEME_ID,
    labelKey: "setting.schemes.custom",
    swatch: ["#ff6b6b", "#ffd166", "#8b5cf6"],
  },
] as const;

export const MODES: readonly ThemeOption[] = [
  { id: LIGHT_MODE, labelKey: "setting.light", swatch: ["#ffffff", "#f8f9fc", "#8b5cf6"] },
  { id: DARK_MODE, labelKey: "setting.dark", swatch: ["#1d2230", "#0f1219", "#a78bfa"] },
] as const;

const CUSTOM_VARIABLES = [
  "--accent",
  "--accent-light",
  "--accent-strong",
  "--accent-soft",
  "--accent-hover",
  "--accent-border",
  "--accent-ring",
  "--accent-rgb",
  "--accent-strong-rgb",
  "--aurora-1",
  "--aurora-2",
  "--aurora-3",
  "--accent-glow-2",
  "--save-text",
] as const;

function clampChannel(value: number): number {
  return Math.max(0, Math.min(255, Math.round(value)));
}

function hexToRgb(value: string): RGB {
  const hex = value.replace("#", "");
  const full =
    hex.length === 3
      ? hex
          .split("")
          .map((char) => char + char)
          .join("")
      : hex;

  return [
    parseInt(full.slice(0, 2), 16),
    parseInt(full.slice(2, 4), 16),
    parseInt(full.slice(4, 6), 16),
  ];
}

function rgbToHex(rgb: RGB): string {
  return `#${rgb
    .map((channel) => clampChannel(channel).toString(16).padStart(2, "0"))
    .join("")}`;
}

function mix(from: RGB, to: RGB, amount: number): RGB {
  return from.map((channel, index) =>
    clampChannel(channel + (to[index] - channel) * amount),
  ) as RGB;
}

function rgba(rgb: RGB, alpha: number): string {
  return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${alpha})`;
}

function normalizeColor(value: string | null | undefined): string {
  if (!value || !/^#?[0-9a-f]{6}$/i.test(value)) {
    return DEFAULT_CUSTOM_COLOR;
  }

  return value.startsWith("#") ? value.toLowerCase() : `#${value.toLowerCase()}`;
}

function normalizeScheme(value: string | null | undefined): string {
  return THEMES.some((theme) => theme.id === value)
    ? (value as string)
    : DEFAULT_SCHEME;
}

function normalizeMode(value: string | null | undefined): string {
  return MODES.some((mode) => mode.id === value) ? (value as string) : DEFAULT_MODE;
}

function readStored(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeStored(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Appearance still applies for this session when storage is unavailable.
  }
}

function readSavedScheme(): string {
  const stored = readStored(SCHEME_STORAGE_KEY);
  if (stored === DARK_MODE || stored === LIGHT_MODE) {
    return DEFAULT_SCHEME;
  }

  return normalizeScheme(stored);
}

function readSavedMode(): string {
  const storedMode = readStored(MODE_STORAGE_KEY);
  if (storedMode === DARK_MODE || storedMode === LIGHT_MODE) {
    return storedMode;
  }

  const legacyTheme = readStored(SCHEME_STORAGE_KEY);
  if (legacyTheme === DARK_MODE || legacyTheme === LIGHT_MODE) {
    return legacyTheme;
  }

  return DEFAULT_MODE;
}

function readCustomColor(): string {
  return normalizeColor(readStored(CUSTOM_COLOR_KEY));
}

function readLegacyPointerShadowSize(): number {
  const stored = readStored(LEGACY_POINTER_SHADOW_STORAGE_KEY);
  if (stored === "large") {
    return 180;
  }
  if (stored === null) {
    return DEFAULT_POINTER_SHADOW_SIZE;
  }

  const value = Number(stored);
  return Number.isFinite(value) &&
    value >= MIN_POINTER_SHADOW_SIZE &&
    value <= MAX_POINTER_SHADOW_SIZE
    ? Math.round(value)
    : DEFAULT_POINTER_SHADOW_SIZE;
}

function readLegacyPointerShadowStrength(): number {
  const stored = readStored(LEGACY_POINTER_SHADOW_STRENGTH_STORAGE_KEY);
  if (stored === null) {
    return DEFAULT_POINTER_SHADOW_STRENGTH;
  }

  const value = Number(stored);
  return Number.isFinite(value) &&
    value >= 0 &&
    value <= MAX_POINTER_SHADOW_STRENGTH
    ? Math.round(value)
    : DEFAULT_POINTER_SHADOW_STRENGTH;
}

function removeStored(key: string): void {
  try {
    window.localStorage.removeItem(key);
  } catch (error) {
    console.error(`Failed to remove legacy setting ${key}:`, error);
  }
}

function readLegacyPointerShadowSettings(): PointerShadowSettings {
  return {
    size: readLegacyPointerShadowSize(),
    strength: readLegacyPointerShadowStrength(),
  };
}

function clearCustomAccent(): void {
  const root = document.documentElement;
  for (const name of CUSTOM_VARIABLES) {
    root.style.removeProperty(name);
  }
}

function applyCustomAccent(color: string, mode: string): void {
  const root = document.documentElement;
  const base = hexToRgb(normalizeColor(color));
  const white: RGB = [255, 255, 255];
  const black: RGB = [0, 0, 0];
  // Tint surfaces from the active display mode so dark mode stays dark.
  const surface = hexToRgb(MODE_SURFACE[mode] ?? MODE_SURFACE[LIGHT_MODE]);
  const borderStrong = hexToRgb(
    MODE_BORDER_STRONG[mode] ?? MODE_BORDER_STRONG[LIGHT_MODE],
  );
  const strong = mix(base, black, 0.24);
  const light = mix(base, white, 0.14);
  const soft = mix(surface, base, 0.08);
  const hover = mix(surface, base, 0.04);
  const border = mix(borderStrong, base, 0.42);
  const ring = mix(base, white, 0.28);
  const textOnDark = mode === DARK_MODE ? light : strong;

  root.dataset.scheme = CUSTOM_SCHEME_ID;
  root.style.setProperty("--accent", rgbToHex(base));
  root.style.setProperty("--accent-light", rgbToHex(light));
  root.style.setProperty("--accent-strong", rgbToHex(textOnDark));
  root.style.setProperty("--accent-soft", rgbToHex(soft));
  root.style.setProperty("--accent-hover", rgbToHex(hover));
  root.style.setProperty("--accent-border", rgbToHex(border));
  root.style.setProperty("--accent-ring", rgbToHex(ring));
  root.style.setProperty("--accent-rgb", base.join(", "));
  root.style.setProperty("--accent-strong-rgb", strong.join(", "));
  root.style.setProperty("--aurora-1", rgba(base, 0.16));
  root.style.setProperty("--aurora-2", rgba(light, 0.14));
  root.style.setProperty("--aurora-3", rgba(ring, 0.1));
  root.style.setProperty("--accent-glow-2", rgba(light, 0.18));
  root.style.setProperty("--save-text", rgbToHex(textOnDark));
}

function applyAppearance(schemeId: string, modeId: string): string {
  const scheme = normalizeScheme(schemeId);
  const mode = normalizeMode(modeId);
  const root = document.documentElement;

  clearCustomAccent();
  root.dataset.mode = mode;
  root.dataset.scheme = scheme;

  if (scheme === CUSTOM_SCHEME_ID) {
    applyCustomAccent(readCustomColor(), mode);
  }

  return scheme;
}

function currentAppearance(): { scheme: string; mode: string } {
  const root = document.documentElement;
  return {
    scheme: root.dataset.scheme ?? readSavedScheme(),
    mode: root.dataset.mode ?? readSavedMode(),
  };
}

type ViewTransitionDocument = Document & {
  startViewTransition?: (update: () => void) => unknown;
};

function revealAppearanceChange(update: () => void, duration: number): void {
  const root = document.documentElement;
  const width = window.innerWidth;
  const height = window.innerHeight;
  // Pick a random point inside the window and let the new theme grow from it.
  const x = width * (0.1 + Math.random() * 0.8);
  const y = height * (0.1 + Math.random() * 0.8);
  const radius =
    Math.hypot(Math.max(x, width - x), Math.max(y, height - y)) + 8;

  root.style.setProperty("--mode-reveal-x", `${x}px`);
  root.style.setProperty("--mode-reveal-y", `${y}px`);
  root.style.setProperty("--mode-reveal-radius", `${radius}px`);
  root.style.setProperty("--appearance-transition-duration", `${duration}ms`);

  const transitionDocument = document as ViewTransitionDocument;
  if (transitionDocument.startViewTransition) {
    transitionDocument.startViewTransition(update);
    return;
  }

  // Fallback for webviews that do not support the View Transition API.
  update();
}

export function applyTheme(themeId: string): string {
  // Older saved values used dark/light as a scheme; treat them as a mode now.
  if (themeId === DARK_MODE || themeId === LIGHT_MODE) {
    return applyAppearance(readSavedScheme(), themeId);
  }

  return applyAppearance(themeId, currentAppearance().mode);
}

export function applySavedTheme(): string {
  if (isTauri() && appearanceLoaded) {
    const scheme =
      readStored(SCHEME_STORAGE_KEY) === CUSTOM_SCHEME_ID
        ? CUSTOM_SCHEME_ID
        : savedAppearanceSettings.scheme;
    return applyAppearance(scheme, savedAppearanceSettings.mode);
  }

  return applyAppearance(readSavedScheme(), readSavedMode());
}

function persistAppearanceSettings(): void {
  if (!isTauri()) {
    if (readStored(SCHEME_STORAGE_KEY) !== CUSTOM_SCHEME_ID) {
      writeStored(SCHEME_STORAGE_KEY, savedAppearanceSettings.scheme);
    }
    writeStored(MODE_STORAGE_KEY, savedAppearanceSettings.mode);
    return;
  }

  const snapshot = { ...savedAppearanceSettings };
  appearanceSaveQueue = appearanceSaveQueue.then(async () => {
    try {
      savedAppearanceSettings = await invoke<AppearanceSettings>(
        "set_appearance_settings",
        { scheme: snapshot.scheme, mode: snapshot.mode },
      );
      appearanceLoaded = true;
      await emit(APPEARANCE_SETTINGS_CHANGED_EVENT);
    } catch (error) {
      console.error("Failed to save appearance settings:", error);
    }
  });
}

async function loadAppearanceSettings(): Promise<void> {
  if (!isTauri()) {
    return;
  }

  const legacyScheme = readStored(SCHEME_STORAGE_KEY);
  const customSelected = legacyScheme === CUSTOM_SCHEME_ID;
  try {
    const stored = await invoke<AppearanceSettings | null>(
      "get_appearance_settings",
    );
    if (stored) {
      savedAppearanceSettings = {
        scheme: normalizeScheme(stored.scheme),
        mode: normalizeMode(stored.mode),
      };
    } else {
      savedAppearanceSettings = {
        scheme: customSelected
          ? DEFAULT_SCHEME
          : normalizeScheme(legacyScheme),
        mode: normalizeMode(readSavedMode()),
      };
      savedAppearanceSettings = await invoke<AppearanceSettings>(
        "set_appearance_settings",
        {
          scheme: savedAppearanceSettings.scheme,
          mode: savedAppearanceSettings.mode,
        },
      );
      await emit(APPEARANCE_SETTINGS_CHANGED_EVENT);
    }

    appearanceLoaded = true;
    removeStored(MODE_STORAGE_KEY);
    if (!customSelected) {
      removeStored(SCHEME_STORAGE_KEY);
    }
    applySavedTheme();
  } catch (error) {
    console.error("Failed to load appearance settings:", error);
  }
}

// Secondary windows do not render the settings page, but still follow the saved appearance.
export function watchThemeChanges(): void {
  applySavedTheme();
  window.addEventListener("storage", (event) => {
    if (
      event.key === SCHEME_STORAGE_KEY ||
      event.key === MODE_STORAGE_KEY ||
      event.key === CUSTOM_COLOR_KEY
    ) {
      applySavedTheme();
    }
  });

  if (isTauri()) {
    void listen(APPEARANCE_SETTINGS_CHANGED_EVENT, () => {
      void loadAppearanceSettings();
    }).catch((error) =>
      console.error("Failed to listen for appearance changes:", error),
    );
    void loadAppearanceSettings();
  }
}

function setupLanguageSettings(): void {
  const select = document.querySelector<HTMLSelectElement>("#settings-language");
  const useSystemCheckbox = document.querySelector<HTMLInputElement>(
    "#settings-use-system-language",
  );
  if (!select || !useSystemCheckbox) {
    return;
  }

  for (const id of AVAILABLE_LOCALES) {
    const option = document.createElement("option");
    option.value = id;
    option.textContent = localeLabel(id);
    select.append(option);
  }
  enhanceSelect(select);

  let backendSettings: BackendLanguageSettings = {
    use_system: true,
    locale: locale(),
    system_locale: locale(),
  };

  const refresh = (): void => {
    const useSystemLanguage = useSystemCheckbox.checked;
    const selected = useSystemLanguage
      ? resolvedLocale(backendSettings)
      : isLocaleId(select.value)
        ? select.value
        : locale();

    select.disabled = useSystemLanguage;
    select.value = selected;
    refreshEnhancedSelect(select);
  };

  onLocaleChange(() => {
    for (const id of AVAILABLE_LOCALES) {
      const option = Array.from(select.options).find(
        (item) => item.value === id,
      );
      if (option) {
        option.textContent = localeLabel(id);
      }
    }
    refresh();
  });

  const persist = async (): Promise<void> => {
    const useSystemLanguage = useSystemCheckbox.checked;
    const selected: LocaleId = useSystemLanguage
      ? resolvedLocale({
          ...backendSettings,
          use_system: true,
        })
      : isLocaleId(select.value)
        ? select.value
        : locale();
    refresh();

    if (isTauri()) {
      try {
        backendSettings = await invoke<BackendLanguageSettings>(
          "set_language_settings",
          {
            useSystem: useSystemLanguage,
            locale: selected,
          },
        );
      } catch (error) {
        console.error("Failed to save language settings:", error);
        useSystemCheckbox.checked = backendSettings.use_system;
        refresh();
        setLocale(resolvedLocale(backendSettings));
        return;
      }
    } else {
      backendSettings = {
        use_system: useSystemLanguage,
        locale: selected,
        system_locale: backendSettings.system_locale,
      };
    }

    refresh();
    setLocale(resolvedLocale(backendSettings));
  };

  useSystemCheckbox.addEventListener("change", () => {
    void persist();
  });

  select.addEventListener("change", () => {
    if (!select.disabled) {
      void persist();
    }
  });

  void (async () => {
    if (isTauri()) {
      try {
        backendSettings = await invoke<BackendLanguageSettings>(
          "get_language_settings",
        );
        useSystemCheckbox.checked = backendSettings.use_system;
        select.value = resolvedLocale(backendSettings);
      } catch (error) {
        console.error("Failed to load language settings:", error);
      }
    } else {
      useSystemCheckbox.checked = true;
      select.value = locale();
    }

    const desired = resolvedLocale(backendSettings);
    if (desired !== locale()) {
      setLocale(desired);
    }
    refresh();
  })();
}

function setupPointerShadowSettings(
  sizeInput: HTMLInputElement,
  strengthInput: HTMLInputElement,
): void {
  let settings = isTauri()
    ? readLegacyPointerShadowSettings()
    : { ...DEFAULT_POINTER_SHADOW_SETTINGS };
  let saveQueue = Promise.resolve();

  const apply = (): void => {
    sizeInput.value = String(settings.size);
    strengthInput.value = String(settings.strength);
    document.documentElement.style.setProperty(
      "--pointer-shadow-size",
      `${settings.size}px`,
    );
    document.documentElement.style.setProperty(
      "--pointer-shadow-strength",
      String(settings.strength / 100),
    );
  };

  const persist = (): void => {
    if (!isTauri()) {
      return;
    }

    const snapshot = { ...settings };
    saveQueue = saveQueue.then(async () => {
      try {
        await invoke<PointerShadowSettings>(
          "set_pointer_shadow_settings",
          { size: snapshot.size, strength: snapshot.strength },
        );
      } catch (error) {
        console.error("Failed to save pointer shadow settings:", error);
      }
    });
  };

  sizeInput.addEventListener("input", () => {
    const value = sizeInput.valueAsNumber;
    if (
      Number.isFinite(value) &&
      value >= MIN_POINTER_SHADOW_SIZE &&
      value <= MAX_POINTER_SHADOW_SIZE
    ) {
      settings.size = value;
      document.documentElement.style.setProperty(
        "--pointer-shadow-size",
        `${value}px`,
      );
    }
  });
  sizeInput.addEventListener("change", () => {
    const value = sizeInput.valueAsNumber;
    if (!Number.isFinite(value)) {
      sizeInput.value = String(settings.size);
      return;
    }

    settings.size = Math.max(
      MIN_POINTER_SHADOW_SIZE,
      Math.min(MAX_POINTER_SHADOW_SIZE, Math.round(value)),
    );
    apply();
    persist();
  });

  strengthInput.addEventListener("input", () => {
    const value = strengthInput.valueAsNumber;
    if (
      Number.isFinite(value) &&
      value >= 0 &&
      value <= MAX_POINTER_SHADOW_STRENGTH
    ) {
      settings.strength = value;
      document.documentElement.style.setProperty(
        "--pointer-shadow-strength",
        String(value / 100),
      );
    }
  });
  strengthInput.addEventListener("change", () => {
    const value = strengthInput.valueAsNumber;
    if (!Number.isFinite(value)) {
      strengthInput.value = String(settings.strength);
      return;
    }

    settings.strength = Math.max(
      0,
      Math.min(MAX_POINTER_SHADOW_STRENGTH, Math.round(value)),
    );
    apply();
    persist();
  });

  if (isTauri()) {
    sizeInput.disabled = true;
    strengthInput.disabled = true;
    void (async () => {
      try {
        const stored = await invoke<PointerShadowSettings | null>(
          "get_pointer_shadow_settings",
        );
        if (stored) {
          settings = stored;
        } else {
          settings = await invoke<PointerShadowSettings>(
            "set_pointer_shadow_settings",
            { size: settings.size, strength: settings.strength },
          );
        }

        removeStored(LEGACY_POINTER_SHADOW_STORAGE_KEY);
        removeStored(LEGACY_POINTER_SHADOW_STRENGTH_STORAGE_KEY);
      } catch (error) {
        console.error("Failed to load pointer shadow settings:", error);
      } finally {
        apply();
        sizeInput.disabled = false;
        strengthInput.disabled = false;
      }
    })();
  } else {
    apply();
  }
}

interface TransitionSpeedSetting {
  defaultValue: number;
  getCommand: string;
  setCommand: string;
  storageKey: string;
  settingName: string;
}

function isValidTransitionSpeed(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= MIN_TRANSITION_SPEED &&
    value <= MAX_TRANSITION_SPEED
  );
}

function persistTransitionSpeed(
  setting: TransitionSpeedSetting,
  speed: number,
): Promise<number> {
  const request = motionSettingsSaveQueue.then(async () => {
    const saved = await invoke<number>(setting.setCommand, { speedMs: speed });
    if (!isValidTransitionSpeed(saved)) {
      throw new Error(`Invalid ${setting.settingName} returned by backend`);
    }
    return saved;
  });
  motionSettingsSaveQueue = request.then(
    () => undefined,
    () => undefined,
  );
  return request;
}

function setupTransitionSpeed(
  input: HTMLInputElement,
  valueInput: HTMLInputElement,
  setting: TransitionSpeedSetting,
  applySpeed: (value: number) => void,
): void {
  let speed = setting.defaultValue;

  const apply = (): void => {
    input.value = String(speed);
    valueInput.value = String(speed);
    applySpeed(speed);
  };

  const persist = (): void => {
    const snapshot = speed;
    if (!isTauri()) {
      writeStored(setting.storageKey, String(snapshot));
      return;
    }

    void persistTransitionSpeed(setting, snapshot).catch((error) =>
      console.error(`Failed to save ${setting.settingName}:`, error),
    );
  };

  input.addEventListener("input", () => {
    const value = input.valueAsNumber;
    if (isValidTransitionSpeed(value)) {
      speed = value;
      apply();
    }
  });
  input.addEventListener("change", persist);
  valueInput.addEventListener("input", () => {
    const value = valueInput.valueAsNumber;
    if (
      isValidTransitionSpeed(value) &&
      value % Number(valueInput.step) === 0
    ) {
      speed = value;
      input.value = String(speed);
      applySpeed(speed);
    }
  });
  valueInput.addEventListener("change", () => {
    const value = valueInput.valueAsNumber;
    if (!Number.isFinite(value)) {
      apply();
      return;
    }

    speed = Math.max(
      MIN_TRANSITION_SPEED,
      Math.min(MAX_TRANSITION_SPEED, Math.round(value / 10) * 10),
    );
    apply();
    persist();
  });

  if (!isTauri()) {
    input.disabled = false;
    valueInput.disabled = false;
    const stored = readStored(setting.storageKey);
    const storedValue = stored === null ? NaN : Number(stored);
    if (isValidTransitionSpeed(storedValue)) {
      speed = storedValue;
    }
    apply();
    return;
  }

  input.disabled = true;
  valueInput.disabled = true;
  void (async () => {
    try {
      const stored = await invoke<number | null>(setting.getCommand);
      if (stored === null) {
        speed = await persistTransitionSpeed(setting, speed);
      } else if (isValidTransitionSpeed(stored)) {
        speed = stored;
      } else {
        throw new Error(`Invalid ${setting.settingName} returned by backend`);
      }
    } catch (error) {
      console.error(`Failed to load ${setting.settingName}:`, error);
    } finally {
      apply();
      input.disabled = false;
      valueInput.disabled = false;
    }
  })();
}

function setupMotionSettings(): void {
  const themeColorInput = document.querySelector<HTMLInputElement>(
    "#settings-theme-color-transition-speed",
  );
  const themeColorValueInput = document.querySelector<HTMLInputElement>(
    "#settings-theme-color-transition-value",
  );
  const lightDarkInput = document.querySelector<HTMLInputElement>(
    "#settings-light-dark-transition-speed",
  );
  const lightDarkValueInput = document.querySelector<HTMLInputElement>(
    "#settings-light-dark-transition-value",
  );

  if (themeColorInput && themeColorValueInput) {
    setupTransitionSpeed(
      themeColorInput,
      themeColorValueInput,
      {
        defaultValue: DEFAULT_THEME_COLOR_TRANSITION_SPEED,
        getCommand: "get_theme_color_transition_speed",
        setCommand: "set_theme_color_transition_speed",
        storageKey: THEME_COLOR_TRANSITION_SPEED_STORAGE_KEY,
        settingName: "theme color transition speed",
      },
      (value) => {
        themeColorTransitionSpeed = value;
      },
    );
  }

  if (lightDarkInput && lightDarkValueInput) {
    setupTransitionSpeed(
      lightDarkInput,
      lightDarkValueInput,
      {
        defaultValue: DEFAULT_LIGHT_DARK_TRANSITION_SPEED,
        getCommand: "get_light_dark_transition_speed",
        setCommand: "set_light_dark_transition_speed",
        storageKey: LIGHT_DARK_TRANSITION_SPEED_STORAGE_KEY,
        settingName: "light/dark transition speed",
      },
      (value) => {
        lightDarkTransitionSpeed = value;
      },
    );
  }
}

export function setupSettings(): void {
  savedAppearanceSettings = {
    scheme: readSavedScheme(),
    mode: readSavedMode(),
  };

  const schemeGrid = document.querySelector<HTMLElement>("#settings-themes");
  const modeGrid = document.querySelector<HTMLElement>("#settings-modes");
  if (!schemeGrid || !modeGrid) {
    return;
  }

  const schemeButtons: HTMLButtonElement[] = [];
  const modeButtons: HTMLButtonElement[] = [];
  const pointerShadowInput = document.querySelector<HTMLInputElement>(
    "#settings-pointer-shadow-size",
  );
  const pointerShadowStrengthInput = document.querySelector<HTMLInputElement>(
    "#settings-pointer-shadow-strength",
  );
  const colorInput = document.createElement("input");

  if (pointerShadowInput && pointerShadowStrengthInput) {
    setupPointerShadowSettings(pointerShadowInput, pointerShadowStrengthInput);
  }
  setupMotionSettings();

  colorInput.type = "color";
  colorInput.className = "settings__color-input";
  colorInput.value = readCustomColor();
  colorInput.setAttribute("aria-label", t("setting.custom_color"));
  (schemeGrid.parentElement ?? document.body).append(colorInput);

  const syncCustomSwatch = (): void => {
    const swatch = schemeGrid.querySelector<HTMLElement>(
      ".settings__theme--custom .settings__swatch",
    );
    if (!swatch) {
      return;
    }

    const base = hexToRgb(readCustomColor());
    const white: RGB = [255, 255, 255];
    const light = mix(base, white, 0.34);
    swatch.style.setProperty("--swatch-a", rgbToHex(base));
    swatch.style.setProperty("--swatch-b", rgbToHex(light));
    swatch.style.setProperty("--swatch-c", rgbToHex(base));
  };

  const updateSelection = (): void => {
    const { scheme, mode } = currentAppearance();
    colorInput.value = readCustomColor();
    syncCustomSwatch();

    for (const button of schemeButtons) {
      const selected = button.dataset.schemeId === scheme;
      button.classList.toggle("is-selected", selected);
      button.setAttribute("aria-pressed", String(selected));
    }

    for (const button of modeButtons) {
      const selected = button.dataset.modeId === mode;
      button.classList.toggle("is-selected", selected);
      button.setAttribute("aria-pressed", String(selected));
    }
  };

  const persistColorScheme = (color: string): void => {
    if (!isTauri()) {
      return;
    }

    void invoke("color_scheme", { rgb: Array.from(hexToRgb(color)) }).catch(
      (error) => console.error("Failed to save color scheme:", error),
    );
  };

  const saveCustomColor = (): void => {
    const color = normalizeColor(colorInput.value);

    writeStored(CUSTOM_COLOR_KEY, color);
    writeStored(SCHEME_STORAGE_KEY, CUSTOM_SCHEME_ID);
    applyAppearance(CUSTOM_SCHEME_ID, currentAppearance().mode);
    updateSelection();
    persistColorScheme(color);
  };

  const loadColorScheme = (): void => {
    if (!isTauri()) {
      return;
    }

    void invoke<number[] | null>("get_color_scheme")
      .then((rgb) => {
        if (
          !rgb ||
          rgb.length !== 3 ||
          rgb.some(
            (channel) => !Number.isInteger(channel) || channel < 0 || channel > 255,
          )
        ) {
          return;
        }

        const color = rgbToHex(rgb as RGB);
        writeStored(CUSTOM_COLOR_KEY, color);
        colorInput.value = color;

        if (currentAppearance().scheme === CUSTOM_SCHEME_ID) {
          applyAppearance(CUSTOM_SCHEME_ID, currentAppearance().mode);
        }
        updateSelection();
      })
      .catch((error) => console.error("Failed to load color scheme:", error));
  };

  const buildButton = (
    option: ThemeOption,
    ariaLabel: string,
    datasetKey: "schemeId" | "modeId",
  ): HTMLButtonElement => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "settings__theme";
    button.dataset[datasetKey] = option.id;
    button.setAttribute("aria-label", ariaLabel);

    if (option.id === CUSTOM_SCHEME_ID) {
      button.classList.add("settings__theme--custom");
    }

    const swatch = document.createElement("span");
    swatch.className = "settings__swatch";
    swatch.setAttribute("aria-hidden", "true");
    swatch.style.setProperty("--swatch-a", option.swatch[0]);
    swatch.style.setProperty("--swatch-b", option.swatch[1]);
    swatch.style.setProperty("--swatch-c", option.swatch[2]);

    if (option.id === CUSTOM_SCHEME_ID) {
      swatch.classList.add("settings__swatch--custom");
    }

    button.append(swatch);
    return button;
  };

  colorInput.addEventListener("input", saveCustomColor);

  for (const mode of MODES) {
    const button = buildButton(
      mode,
      t("setting.display_mode_label", { value: t(mode.labelKey) }),
      "modeId",
    );
    button.classList.add("settings__theme--mode");
    button.addEventListener("click", () => {
      if (currentAppearance().mode === mode.id) {
        return;
      }

      revealAppearanceChange(() => {
        savedAppearanceSettings.mode = mode.id;
        applyAppearance(currentAppearance().scheme, mode.id);
        persistAppearanceSettings();
        updateSelection();
      }, lightDarkTransitionSpeed);
    });

    modeButtons.push(button);
    modeGrid.append(button);
  }

  for (const scheme of THEMES) {
    const button = buildButton(
      scheme,
      t("setting.color_scheme_label", { value: t(scheme.labelKey) }),
      "schemeId",
    );
    button.addEventListener("click", () => {
      if (
        currentAppearance().scheme === scheme.id &&
        scheme.id !== CUSTOM_SCHEME_ID
      ) {
        return;
      }

      revealAppearanceChange(() => {
        if (scheme.id === CUSTOM_SCHEME_ID) {
          writeStored(SCHEME_STORAGE_KEY, CUSTOM_SCHEME_ID);
        } else {
          savedAppearanceSettings.scheme = scheme.id;
          removeStored(SCHEME_STORAGE_KEY);
        }
        applyAppearance(scheme.id, currentAppearance().mode);
        if (scheme.id !== CUSTOM_SCHEME_ID) {
          persistAppearanceSettings();
        }
        updateSelection();
      }, themeColorTransitionSpeed);

      if (scheme.id === CUSTOM_SCHEME_ID) {
        colorInput.value = readCustomColor();
        persistColorScheme(readCustomColor());
        try {
          colorInput.showPicker();
        } catch {
          colorInput.click();
        }
      }
    });

    schemeButtons.push(button);
    schemeGrid.append(button);
  }

  onLocaleChange(() => {
    colorInput.setAttribute("aria-label", t("setting.custom_color"));

    for (const mode of MODES) {
      const button = modeButtons.find(
        (item) => item.dataset.modeId === mode.id,
      );
      button?.setAttribute(
        "aria-label",
        t("setting.display_mode_label", { value: t(mode.labelKey) }),
      );
    }

    for (const scheme of THEMES) {
      const button = schemeButtons.find(
        (item) => item.dataset.schemeId === scheme.id,
      );
      button?.setAttribute(
        "aria-label",
        t("setting.color_scheme_label", { value: t(scheme.labelKey) }),
      );
    }
  });

  applySavedTheme();
  updateSelection();
  loadColorScheme();
  setupLanguageSettings();

  if (isTauri()) {
    for (const button of [...schemeButtons, ...modeButtons]) {
      button.disabled = true;
    }

    void loadAppearanceSettings().finally(() => {
      applySavedTheme();
      updateSelection();
      for (const button of [...schemeButtons, ...modeButtons]) {
        button.disabled = false;
      }
    });
  }

  window.addEventListener("storage", (event) => {
    if (
      event.key === SCHEME_STORAGE_KEY ||
      event.key === MODE_STORAGE_KEY ||
      event.key === CUSTOM_COLOR_KEY
    ) {
      applySavedTheme();
      updateSelection();
    }
  });
}
