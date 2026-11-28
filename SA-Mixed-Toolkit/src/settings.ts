import { invoke } from "@tauri-apps/api/core";

const SCHEME_STORAGE_KEY = "sa-mixed-toolkit-theme";
const MODE_STORAGE_KEY = "sa-mixed-toolkit-mode";
const CUSTOM_COLOR_KEY = "sa-mixed-toolkit-custom-color";
const DEFAULT_SCHEME = "aurora";
const DEFAULT_MODE = "light";
const CUSTOM_SCHEME_ID = "custom";
const DARK_MODE = "dark";
const LIGHT_MODE = "light";
const DEFAULT_CUSTOM_COLOR = "#6c8cff";
const MODE_SURFACE: Record<string, string> = {
  [DARK_MODE]: "#171b26",
  [LIGHT_MODE]: "#ffffff",
};
const MODE_BORDER_STRONG: Record<string, string> = {
  [DARK_MODE]: "#3a4356",
  [LIGHT_MODE]: "#dfe4ee",
};

type RGB = [number, number, number];

const isTauri = (): boolean => "__TAURI_INTERNALS__" in window;

interface ThemeOption {
  id: string;
  label: string;
  swatch: readonly [string, string, string];
}

export const THEMES: readonly ThemeOption[] = [
  { id: "aurora", label: "星云蓝", swatch: ["#6c8cff", "#8fa6ff", "#f4f7ff"] },
  { id: "mint", label: "薄荷绿", swatch: ["#34b38a", "#86d6b3", "#effbf5"] },
  { id: "sunset", label: "暖阳橙", swatch: ["#f59e0b", "#fbbf24", "#fff7ed"] },
  { id: "rose", label: "玫瑰粉", swatch: ["#ec4899", "#f9a8d4", "#fff1f6"] },
  { id: "violet", label: "紫罗兰", swatch: ["#8b5cf6", "#c4b5fd", "#f5f0ff"] },
  { id: "ocean", label: "深海青", swatch: ["#0891b2", "#67e8f9", "#effbff"] },
  {
    id: CUSTOM_SCHEME_ID,
    label: "自定义配色",
    swatch: ["#ff6b6b", "#ffd166", "#8b5cf6"],
  },
] as const;

export const MODES: readonly ThemeOption[] = [
  { id: LIGHT_MODE, label: "浅色", swatch: ["#ffffff", "#f8f9fc", "#6c8cff"] },
  { id: DARK_MODE, label: "深色", swatch: ["#1d2230", "#0f1219", "#7aa2ff"] },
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

export function applyTheme(themeId: string): string {
  // Older saved values used dark/light as a scheme; treat them as a mode now.
  if (themeId === DARK_MODE || themeId === LIGHT_MODE) {
    return applyAppearance(readSavedScheme(), themeId);
  }

  return applyAppearance(themeId, currentAppearance().mode);
}

export function applySavedTheme(): string {
  return applyAppearance(readSavedScheme(), readSavedMode());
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
}

export function setupSettings(): void {
  const schemeGrid = document.querySelector<HTMLElement>("#settings-themes");
  const modeGrid = document.querySelector<HTMLElement>("#settings-modes");
  if (!schemeGrid || !modeGrid) {
    return;
  }

  const schemeButtons: HTMLElement[] = [];
  const modeButtons: HTMLElement[] = [];
  const colorInput = document.createElement("input");

  colorInput.type = "color";
  colorInput.className = "settings__color-input";
  colorInput.value = readCustomColor();
  colorInput.setAttribute("aria-label", "自定义配色颜色");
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

  const saveScheme = (schemeId: string): void => {
    writeStored(SCHEME_STORAGE_KEY, schemeId);
  };

  const saveMode = (modeId: string): void => {
    writeStored(MODE_STORAGE_KEY, modeId);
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
    saveScheme(CUSTOM_SCHEME_ID);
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
  ): HTMLElement => {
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
    const button = buildButton(mode, `显示模式：${mode.label}`, "modeId");
    button.classList.add("settings__theme--mode");
    button.addEventListener("click", () => {
      applyAppearance(currentAppearance().scheme, mode.id);
      saveMode(mode.id);
      updateSelection();
    });

    modeButtons.push(button);
    modeGrid.append(button);
  }

  for (const scheme of THEMES) {
    const button = buildButton(scheme, `配色方案：${scheme.label}`, "schemeId");
    button.addEventListener("click", () => {
      applyAppearance(scheme.id, currentAppearance().mode);
      saveScheme(scheme.id);
      updateSelection();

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

  applySavedTheme();
  updateSelection();
  loadColorScheme();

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
