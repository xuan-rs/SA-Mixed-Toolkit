import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { SAVE_SLOT_APPLIED_EVENT, type SaveSlotAppliedPayload } from "./events";
import { locale, onLocaleChange, t } from "./i18n";
import {
  closeEnhancedSelect,
  enhanceSelect,
  refreshEnhancedSelect,
} from "./select";
import {
  isSaveTimeState,
  normalizeSaveTimeState,
  TIME_INPUT_FIELDS,
  type SaveTimeState,
} from "./time-state";

export const EDITOR_CLOSED_EVENT = "save-editor-closed";

const FIELDS = [
  { selector: "#save-name-input", command: "save_modify_now_name" },
  { selector: "#save-version-input", command: "save_modify_now_version" },
] as const;

const MAX_WEALTH = 999_999_999;
const MAX_DISPLAYED_WEALTH = 999_999_999;
const MAX_TIMES_CHEATED = 4_294_967_295;
const MAX_PRESTIGE = 1000;
const MAX_MUSCLE = 1000;
const MAX_HEALTH = 1000;
const MAX_HEALTH_BAR = 176;
const MAX_ARMOR = 150;
const MAX_STAMINA = 1000;
const MAX_FAT = 1000;
const MAX_LUNG_CAPACITY = 1000;
const MAX_SEX_APPEAL = 1000;
const MAX_GAMBLING = 1000;
const MAX_DRIVING = 1000;
const MAX_FLYING = 1000;
const MAX_MOTORCYCLE = 1000;
const MAX_BICYCLE = 1000;
const MAX_ISLAND_ID = 3;
const MIN_WEATHER_ID = 0;
const MAX_WEATHER_ID = 22;
const FORCED_WEATHER_NONE = 65535;
const WEATHER_KEYS = [
  "extrasunny_la",
  "sunny_la",
  "extrasunny_smog_la",
  "sunny_smog_la",
  "cloudy_la",
  "sunny_sf",
  "extrasunny_sf",
  "cloudy_sf",
  "rainy_sf",
  "foggy_sf",
  "sunny_vegas",
  "extrasunny_vegas",
  "cloudy_vegas",
  "extrasunny_countryside",
  "sunny_countryside",
  "cloudy_countryside",
  "rainy_countryside",
  "extrasunny_desert",
  "sunny_desert",
  "sandstorm_desert",
  "underwater",
  "extracolours_1",
  "extracolours_2",
] as const;
const SLOT_WINDOW_LABEL = "save-slot-picker";

type StatCommand =
  | "get_wealth"
  | "get_displayed_wealth"
  | "get_times_cheated"
  | "get_health"
  | "get_max_health"
  | "get_armor"
  | "get_muscle"
  | "get_stamina"
  | "get_fat"
  | "get_lung_capacity"
  | "get_prestige"
  | "get_sex_appeal"
  | "get_gambling"
  | "get_driving"
  | "get_flying"
  | "get_motorcycle"
  | "get_bicycle";

interface StatField {
  key: string;
  selector: string;
  labelKey: string;
  command: StatCommand;
  max: number;
  input: HTMLInputElement | null;
  loaded: boolean;
}

const STAT_FIELDS: StatField[] = ([
  { key: "Wealth", stat: "wealth", labelKey: "save.modify.modify_save.player.money", command: "get_wealth", max: MAX_WEALTH },
  { key: "DisplayedWealth", stat: "displayed-wealth", labelKey: "save.modify.modify_save.player.displayed_money", command: "get_displayed_wealth", max: MAX_DISPLAYED_WEALTH },
  { key: "TimesCheated", stat: "times-cheated", labelKey: "save.modify.modify_save.cheat.times", command: "get_times_cheated", max: MAX_TIMES_CHEATED },
  { key: "Health", stat: "health", labelKey: "save.modify.modify_save.player.health", command: "get_health", max: MAX_HEALTH_BAR },
  { key: "MaxHealth", stat: "max-health", labelKey: "save.modify.modify_save.player.max_health", command: "get_max_health", max: MAX_HEALTH },
  { key: "Armor", stat: "armor", labelKey: "save.modify.modify_save.player.armor", command: "get_armor", max: MAX_ARMOR },
  { key: "Muscle", stat: "muscle", labelKey: "save.modify.modify_save.player.muscle", command: "get_muscle", max: MAX_MUSCLE },
  { key: "Stamina", stat: "stamina", labelKey: "save.modify.modify_save.player.stamina", command: "get_stamina", max: MAX_STAMINA },
  { key: "Fat", stat: "fat", labelKey: "save.modify.modify_save.player.fat", command: "get_fat", max: MAX_FAT },
  { key: "LungCapacity", stat: "lung", labelKey: "save.modify.modify_save.player.lung_capacity", command: "get_lung_capacity", max: MAX_LUNG_CAPACITY },
  { key: "Prestige", stat: "prestige", labelKey: "save.modify.modify_save.player.prestige", command: "get_prestige", max: MAX_PRESTIGE },
  { key: "SexAppeal", stat: "sex-appeal", labelKey: "save.modify.modify_save.player.sex_appeal", command: "get_sex_appeal", max: MAX_SEX_APPEAL },
  { key: "Gambling", stat: "gambling", labelKey: "save.modify.modify_save.player.gambling", command: "get_gambling", max: MAX_GAMBLING },
  { key: "Driving", stat: "driving", labelKey: "save.modify.modify_save.vehicle_skill.driving", command: "get_driving", max: MAX_DRIVING },
  { key: "Flying", stat: "flying", labelKey: "save.modify.modify_save.vehicle_skill.flying", command: "get_flying", max: MAX_FLYING },
  { key: "Motorcycle", stat: "motorcycle", labelKey: "save.modify.modify_save.vehicle_skill.bike", command: "get_motorcycle", max: MAX_MOTORCYCLE },
  { key: "Bicycle", stat: "bicycle", labelKey: "save.modify.modify_save.vehicle_skill.cycling", command: "get_bicycle", max: MAX_BICYCLE },
] as const).map((field) => ({
  ...field,
  selector: `.editor__option-row[data-stat="${field.stat}"] .editor__option-number`,
  input: null,
  loaded: false,
}));

const WEEKDAY_KEYS = ["", "mon", "tue", "wed", "thur", "fri", "sat", "sun"] as const;

function weekdayShortLabel(value: number): string {
  const key = WEEKDAY_KEYS[value];
  return key
    ? t(`save.modify.modify_save.time.weekday.${key}`)
    : String(value);
}
type LoadState = "loading" | "ready" | "failed";

interface WeatherInfo {
  previous: number;
  current: number;
  forced: number;
}

type EditorControl = HTMLInputElement | HTMLSelectElement;
type EditorStatus = "success" | "error";

let editor: HTMLElement | null = null;
let selection: HTMLElement | null = null;
let saveButton: HTMLButtonElement | null = null;
let status: HTMLElement | null = null;
let slotWindowOpening = false;
const controls: EditorControl[] = [];
let requestId = 0;
let statusTimer: number | undefined;
let currentTimeSnapshot: SaveTimeState | null = null;
let timeSnapshotState: LoadState = "loading";
let weatherPrevious = MIN_WEATHER_ID;
let weatherCurrent = MIN_WEATHER_ID;
let weatherForced = FORCED_WEATHER_NONE;
let weatherState: LoadState = "loading";
let cheated = false;
let cheatState: LoadState = "loading";
let weatherSelectPrevious: HTMLSelectElement | null = null;
let weatherSelectCurrent: HTMLSelectElement | null = null;
let weatherSelectForced: HTMLSelectElement | null = null;
let currentIslandSelect: HTMLSelectElement | null = null;
let currentIslandState: LoadState = "loading";

export function setupEditor(): void {
  editor = document.querySelector<HTMLElement>("#editor");
  selection = document.querySelector<HTMLElement>("#content");
  saveButton = document.querySelector<HTMLButtonElement>("#editor-save");
  status = document.querySelector<HTMLElement>("#editor-status");

  for (const field of FIELDS) {
    const control = document.querySelector<EditorControl>(field.selector);
    if (control) {
      controls.push(control);
    }
  }

  for (const field of STAT_FIELDS) {
    field.input = document.querySelector<HTMLInputElement>(field.selector);
    field.input?.setAttribute(
      "aria-label",
      t("save.modify.modify_save.field_aria", { field: t(field.labelKey) }),
    );
  }

  enhanceSelect(document.querySelector<HTMLSelectElement>("#save-version-input"));

  document
    .querySelector<HTMLButtonElement>("#editor-back")
    ?.addEventListener("click", () => closeEditor());

  saveButton?.addEventListener("click", () => void saveEditor());

  document
    .querySelectorAll<HTMLButtonElement>(".editor__group-toggle")
    .forEach((toggle) => {
      const group = toggle.closest<HTMLElement>(".editor__group");
      const panel = document.getElementById(toggle.getAttribute("aria-controls") ?? "");
      if (!group || !panel) {
        return;
      }

      toggle.addEventListener("click", () => {
        const open = !group.classList.contains("is-open");
        group.classList.toggle("is-open", open);
        panel.classList.toggle("is-closed", !open);
        panel.setAttribute("aria-hidden", String(!open));
        panel.toggleAttribute("inert", !open);
        toggle.setAttribute("aria-expanded", String(open));
      });
    });

  setupOptionRows();
  setupTimeControls();
  setupWorldControls();
  setupLocationControls();

  onLocaleChange(() => {
    for (const field of STAT_FIELDS) {
      field.input?.setAttribute(
        "aria-label",
        t("save.modify.modify_save.field_aria", { field: t(field.labelKey) }),
      );
    }

    for (const control of controls) {
      if (control instanceof HTMLSelectElement) {
        refreshEnhancedSelect(control);
      }
    }
    if (currentIslandSelect) {
      if (currentIslandState !== "ready") {
        const placeholder = currentIslandSelect.options[0];
        if (placeholder) {
          placeholder.textContent = t(
            currentIslandState === "failed" ? "load_failed" : "loading",
          );
        }
      }
      refreshEnhancedSelect(currentIslandSelect);
    }

    updateTimeDisplay();
    updateWeatherOptionLabels();
    updateWeatherDisplay();
    updateCheatDisplay();

    const label = saveButton?.querySelector<HTMLElement>(".editor__save-label");
    if (label && !saveButton?.disabled) {
      label.textContent = t("save.modify.modify_save.save");
    }
  });

  void listen<SaveSlotAppliedPayload>(SAVE_SLOT_APPLIED_EVENT, ({ payload }) => {
    if (editor?.hidden) {
      return;
    }
    showEditorStatus(
      t("save.modify.slot_picker.saved", { slot: payload.slot + 1 }),
      "success",
    );
  }).catch((error) => console.error("Failed to listen for slot save:", error));
}

function setupOptionRows(): void {
  document.querySelectorAll<HTMLElement>(".editor__option-row").forEach((row) => {
    const number = row.querySelector<HTMLInputElement>(".editor__option-number");
    const meter = row.querySelector<HTMLElement>(".editor__option-meter");
    const fill = row.querySelector<HTMLElement>(".editor__option-meter-fill");
    if (!number) {
      return;
    }

    const min = 0;
    const max = Number(row.dataset.max ?? "100");
    number.max = String(max);

    const sync = (value: number): void => {
      const clamped = Math.min(max, Math.max(min, value));
      number.value = String(clamped);
      if (fill) {
        fill.style.width = `${(clamped / max) * 100}%`;
      }
    };

    if (meter && fill) {
      const syncFromPointer = (event: PointerEvent): void => {
        const rect = meter.getBoundingClientRect();
        if (rect.width <= 0) {
          return;
        }
        const ratio = (event.clientX - rect.left) / rect.width;
        sync(Math.round(ratio * max));
      };

      meter.addEventListener("pointerdown", (event) => {
        if (event.button !== 0) {
          return;
        }
        try {
          meter.setPointerCapture(event.pointerId);
        } catch {
          // Synthetic events may not have an active pointer to capture.
        }
        syncFromPointer(event);
      });
      meter.addEventListener("pointermove", (event) => {
        if (meter.hasPointerCapture(event.pointerId)) {
          syncFromPointer(event);
        }
      });

      const releasePointer = (event: PointerEvent): void => {
        if (meter.hasPointerCapture(event.pointerId)) {
          meter.releasePointerCapture(event.pointerId);
        }
      };
      meter.addEventListener("pointerup", releasePointer);
      meter.addEventListener("pointercancel", releasePointer);
    }

    number.addEventListener("input", () => {
      const digits = number.value.replace(/\D/g, "");
      if (number.value !== digits) {
        number.value = digits;
      }
      if (digits !== "") {
        sync(Number(digits));
      }
    });
    number.addEventListener("blur", () => {
      if (number.value === "") {
        sync(min);
      }
    });

    sync(Number(number.value || min));
  });
}

function setControlLoading(control: EditorControl): void {
  if (control instanceof HTMLInputElement) {
    control.value = "";
    control.placeholder = t("loading");
    return;
  }

  const placeholder = control.options[0];
  if (placeholder) {
    placeholder.textContent = t("loading");
    placeholder.hidden = false;
  }
  control.selectedIndex = 0;
  refreshEnhancedSelect(control);
}

function setControlLoadFailed(control: EditorControl): void {
  if (control instanceof HTMLInputElement) {
    control.value = "";
    control.placeholder = t("load_failed");
    return;
  }

  const placeholder = control.options[0];
  if (placeholder) {
    placeholder.textContent = t("load_failed");
    placeholder.hidden = false;
  }
  control.selectedIndex = 0;
  refreshEnhancedSelect(control);
}

function setControlValue(control: EditorControl, value: string): void {
  if (control instanceof HTMLInputElement) {
    control.value = value;
    control.placeholder = "";
    return;
  }

  const placeholder = control.options[0];
  control.value = value;
  if (!control.value && placeholder) {
    placeholder.textContent = value || t("unknown_version");
    placeholder.hidden = false;
    control.selectedIndex = 0;
  } else if (placeholder) {
    placeholder.hidden = true;
  }

  refreshEnhancedSelect(control);
}

function setStatLoading(field: StatField): void {
  field.loaded = false;
  if (!field.input) {
    return;
  }

  field.input.value = "";
  field.input.placeholder = t("loading");
}

function setStatLoadFailed(field: StatField): void {
  field.loaded = false;
  if (!field.input) {
    return;
  }

  field.input.value = "";
  field.input.placeholder = t("load_failed");
}

function setStatValue(field: StatField, value: number): void {
  if (!field.input) {
    return;
  }

  const clamped = Math.min(field.max, Math.max(0, Math.round(value)));
  field.input.value = String(clamped);
  field.input.placeholder = "";
  field.input.dispatchEvent(new Event("input", { bubbles: true }));
  field.loaded = true;
}

function padTimePart(value: number): string {
  return String(value).padStart(2, "0");
}

function setupTimeControls(): void {
  const copyFlagInput = document.querySelector<HTMLInputElement>(
    "#time-copy-enabled-input",
  );
  copyFlagInput?.addEventListener("change", () => {
    if (currentTimeSnapshot) {
      currentTimeSnapshot.copyFlag = copyFlagInput.checked;
    }
  });

  for (const field of TIME_INPUT_FIELDS) {
    const input = document.querySelector<HTMLInputElement>(`#${field.id}`);
    if (!input) {
      continue;
    }

    input.addEventListener("input", () => {
      const digits = input.value.replace(/\D/g, "").slice(0, field.digits);
      const numeric = digits === "" ? 0 : Number(digits);
      const normalized =
        numeric > field.max ? String(field.max) : digits;
      if (input.value !== normalized) {
        input.value = normalized;
      }
    });

    input.addEventListener("blur", () => {
      if (currentTimeSnapshot) {
        const digits = input.value.replace(/\D/g, "").slice(0, field.digits);
        const value = digits === "" ? currentTimeSnapshot[field.key] : Number(digits);
        currentTimeSnapshot[field.key] = Math.min(
          field.max,
          Math.max(field.min, value),
        );
        updateTimeDisplay();
      }
    });
  }

  document
    .querySelector<HTMLButtonElement>("#time-weekday-prev")
    ?.addEventListener("click", () => {
      if (timeSnapshotState !== "ready" || !currentTimeSnapshot) {
        return;
      }
      currentTimeSnapshot.weekday =
        currentTimeSnapshot.weekday === 1 ? 7 : currentTimeSnapshot.weekday - 1;
      updateTimeDisplay();
    });

  document
    .querySelector<HTMLButtonElement>("#time-weekday-next")
    ?.addEventListener("click", () => {
      if (timeSnapshotState !== "ready" || !currentTimeSnapshot) {
        return;
      }
      currentTimeSnapshot.weekday =
        currentTimeSnapshot.weekday === 7 ? 1 : currentTimeSnapshot.weekday + 1;
      updateTimeDisplay();
    });
}

function syncTimeValuesFromInputs(): SaveTimeState | null {
  if (!currentTimeSnapshot) {
    return null;
  }

  const updated = { ...currentTimeSnapshot };
  for (const field of TIME_INPUT_FIELDS) {
    const input = document.querySelector<HTMLInputElement>(`#${field.id}`);
    const digits = (input?.value ?? "").replace(/\D/g, "").slice(0, field.digits);
    const value = digits === "" ? updated[field.key] : Number(digits);
    updated[field.key] = Math.min(field.max, Math.max(field.min, value));
  }

  const copyFlagInput = document.querySelector<HTMLInputElement>(
    "#time-copy-enabled-input",
  );
  updated.copyFlag = copyFlagInput?.checked ?? updated.copyFlag;
  currentTimeSnapshot = normalizeSaveTimeState(updated);
  updateTimeDisplay();
  return currentTimeSnapshot;
}

function updateTimeDisplay(): void {
  const ready = timeSnapshotState === "ready" && currentTimeSnapshot !== null;
  const placeholder =
    timeSnapshotState === "failed"
      ? t("load_failed")
      : timeSnapshotState === "loading"
        ? t("loading")
        : "";

  for (const field of TIME_INPUT_FIELDS) {
    const input = document.querySelector<HTMLInputElement>(`#${field.id}`);
    if (!input) {
      continue;
    }

    input.disabled = !ready;
    input.value = ready && currentTimeSnapshot
      ? field.pad
        ? padTimePart(currentTimeSnapshot[field.key])
        : String(currentTimeSnapshot[field.key])
      : "";
    input.placeholder = placeholder;
  }

  const copyFlagInput = document.querySelector<HTMLInputElement>(
    "#time-copy-enabled-input",
  );
  if (copyFlagInput) {
    copyFlagInput.disabled = !ready;
    copyFlagInput.checked = ready && currentTimeSnapshot?.copyFlag === true;
  }

  const weekdayValue = document.querySelector<HTMLElement>("#time-weekday-value");
  const weekdayPrev = document.querySelector<HTMLButtonElement>("#time-weekday-prev");
  const weekdayNext = document.querySelector<HTMLButtonElement>("#time-weekday-next");

  if (weekdayValue) {
    weekdayValue.textContent =
      ready && currentTimeSnapshot
        ? weekdayShortLabel(currentTimeSnapshot.weekday)
        : timeSnapshotState === "failed"
          ? t("load_failed")
          : t("loading");
  }
  if (weekdayPrev) {
    weekdayPrev.disabled = !ready;
  }
  if (weekdayNext) {
    weekdayNext.disabled = !ready;
  }
}

function updateWeatherOptionLabels(): void {
  for (const select of [
    weatherSelectPrevious,
    weatherSelectCurrent,
    weatherSelectForced,
  ]) {
    if (!select) {
      continue;
    }

    for (const option of Array.from(select.options)) {
      if (option.value === "") {
        continue;
      }
      if (option.value === String(FORCED_WEATHER_NONE)) {
        option.textContent = t("save.modify.modify_save.weather.none");
        continue;
      }

      const key = WEATHER_KEYS[Number(option.value)];
      if (key) {
        option.textContent = t(
          `save.modify.modify_save.weather.types.${key}`,
        );
      }
    }

    refreshEnhancedSelect(select);
  }
}

function populateWeatherSelect(
  select: HTMLSelectElement | null,
  includeNone: boolean,
): void {
  if (!select) {
    return;
  }

  const placeholder = document.createElement("option");
  placeholder.value = "";
  placeholder.textContent = t("loading");
  placeholder.disabled = true;
  placeholder.hidden = true;
  placeholder.selected = true;
  select.append(placeholder);

  if (includeNone) {
    const none = document.createElement("option");
    none.value = String(FORCED_WEATHER_NONE);
    none.textContent = t("save.modify.modify_save.weather.none");
    select.append(none);
  }

  WEATHER_KEYS.forEach((key, index) => {
    const option = document.createElement("option");
    option.value = String(index);
    option.textContent = t(`save.modify.modify_save.weather.types.${key}`);
    select.append(option);
  });
}

function setWeatherSelectState(
  select: HTMLSelectElement | null,
  value: number,
  state: LoadState,
): void {
  if (!select) {
    return;
  }

  select.disabled = state !== "ready";
  if (state === "ready") {
    select.value = String(value);
  } else {
    const placeholder = select.options[0];
    if (placeholder) {
      placeholder.textContent = t(state === "failed" ? "load_failed" : "loading");
    }
    select.selectedIndex = 0;
  }

  refreshEnhancedSelect(select);
}

function updateWeatherDisplay(): void {
  setWeatherSelectState(weatherSelectPrevious, weatherPrevious, weatherState);
  setWeatherSelectState(weatherSelectCurrent, weatherCurrent, weatherState);
  setWeatherSelectState(weatherSelectForced, weatherForced, weatherState);
}

function updateCheatDisplay(): void {
  const input = document.querySelector<HTMLInputElement>("#cheat-flag-input");
  const value = document.querySelector<HTMLElement>("#cheat-flag-value");

  if (input) {
    input.disabled = cheatState !== "ready";
    input.checked = cheatState === "ready" && cheated;
  }

  if (value) {
    value.textContent =
      cheatState === "ready"
        ? t(
            cheated
              ? "save.modify.modify_save.cheat.yes"
              : "save.modify.modify_save.cheat.no",
          )
        : cheatState === "failed"
          ? t("load_failed")
          : t("loading");
  }
}

function setupWorldControls(): void {
  weatherSelectPrevious = document.querySelector<HTMLSelectElement>(
    "#weather-previous-input",
  );
  weatherSelectCurrent = document.querySelector<HTMLSelectElement>(
    "#weather-current-input",
  );
  weatherSelectForced = document.querySelector<HTMLSelectElement>(
    "#weather-forced-input",
  );

  populateWeatherSelect(weatherSelectPrevious, false);
  populateWeatherSelect(weatherSelectCurrent, false);
  populateWeatherSelect(weatherSelectForced, true);

  enhanceSelect(weatherSelectPrevious);
  enhanceSelect(weatherSelectCurrent);
  enhanceSelect(weatherSelectForced);

  weatherSelectPrevious?.addEventListener("change", () => {
    weatherPrevious = Number(weatherSelectPrevious?.value ?? "0");
  });
  weatherSelectCurrent?.addEventListener("change", () => {
    weatherCurrent = Number(weatherSelectCurrent?.value ?? "0");
  });
  weatherSelectForced?.addEventListener("change", () => {
    weatherForced = Number(
      weatherSelectForced?.value ?? String(FORCED_WEATHER_NONE),
    );
  });

  const cheatInput = document.querySelector<HTMLInputElement>(
    "#cheat-flag-input",
  );
  cheatInput?.addEventListener("change", () => {
    cheated = cheatInput.checked;
    updateCheatDisplay();
  });
}

function setupLocationControls(): void {
  currentIslandSelect = document.querySelector<HTMLSelectElement>(
    "#current-island-input",
  );
  enhanceSelect(currentIslandSelect);
}

function isIslandId(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= 0 &&
    value <= MAX_ISLAND_ID
  );
}

function setCurrentIslandState(value: number | null, state: LoadState): void {
  if (!currentIslandSelect) {
    return;
  }

  currentIslandState = state;
  currentIslandSelect.disabled = state !== "ready";
  if (state === "ready" && isIslandId(value)) {
    currentIslandSelect.value = String(value);
  } else {
    const placeholder = currentIslandSelect.options[0];
    if (placeholder) {
      placeholder.textContent = t(state === "failed" ? "load_failed" : "loading");
    }
    currentIslandSelect.value = "";
  }
  refreshEnhancedSelect(currentIslandSelect);
}

function isWeatherId(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= MIN_WEATHER_ID &&
    value <= MAX_WEATHER_ID
  );
}

function isWeatherInfo(value: WeatherInfo | null): value is WeatherInfo {
  return (
    !!value &&
    isWeatherId(value.previous) &&
    isWeatherId(value.current) &&
    (isWeatherId(value.forced) || value.forced === FORCED_WEATHER_NONE)
  );
}

function closeWorldSelects(): void {
  for (const select of [
    weatherSelectPrevious,
    weatherSelectCurrent,
    weatherSelectForced,
  ]) {
    if (select) {
      closeEnhancedSelect(select);
    }
  }
}

function closeLocationSelect(): void {
  if (currentIslandSelect) {
    closeEnhancedSelect(currentIslandSelect);
  }
}

export async function showEditor(): Promise<void> {
  if (!editor || !selection || controls.length !== FIELDS.length) {
    return;
  }

  for (const control of controls) {
    if (control instanceof HTMLSelectElement) {
      closeEnhancedSelect(control);
    }
  }
  closeWorldSelects();
  closeLocationSelect();

  hideEditorStatus();
  selection.hidden = true;
  editor.hidden = false;
  editor.classList.add("is-entering");
  window.setTimeout(() => editor?.classList.remove("is-entering"), 280);

  const currentRequest = ++requestId;
  for (const control of controls) {
    setControlLoading(control);
  }
  for (const field of STAT_FIELDS) {
    setStatLoading(field);
  }
  currentTimeSnapshot = null;
  timeSnapshotState = "loading";
  weatherState = "loading";
  cheatState = "loading";
  setCurrentIslandState(null, "loading");
  updateTimeDisplay();
  updateWeatherDisplay();
  updateCheatDisplay();

  const requests: Promise<void>[] = FIELDS.map(async (field, index) => {
    try {
      const value = await invoke<string>(field.command);
      if (currentRequest !== requestId) {
        return;
      }

      setControlValue(controls[index], value);
    } catch (error) {
      console.error(`Failed to call ${field.command}:`, error);
      if (currentRequest === requestId) {
        setControlLoadFailed(controls[index]);
      }
    }
  });

  for (const field of STAT_FIELDS) {
    if (!field.input) {
      continue;
    }

    requests.push(
      (async () => {
        try {
          const value = await invoke<number | null>(field.command);
          if (currentRequest !== requestId) {
            return;
          }
          if (value === null || !Number.isFinite(value)) {
            throw new Error(`Invalid ${field.command} value`);
          }

          setStatValue(field, value);
        } catch (error) {
          console.error(`Failed to call ${field.command}:`, error);
          if (currentRequest === requestId) {
            setStatLoadFailed(field);
          }
        }
      })(),
    );
  }

  requests.push(
    (async () => {
      try {
        const value = await invoke<unknown>("get_time_state");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isSaveTimeState(value)) {
          throw new Error("Invalid get_time_state value");
        }

        currentTimeSnapshot = value;
        timeSnapshotState = "ready";
        updateTimeDisplay();
      } catch (error) {
        console.error("Failed to call get_time_state:", error);
        if (currentRequest === requestId) {
          timeSnapshotState = "failed";
          updateTimeDisplay();
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<WeatherInfo | null>("get_weather");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isWeatherInfo(value)) {
          throw new Error("Invalid get_weather value");
        }

        weatherPrevious = value.previous;
        weatherCurrent = value.current;
        weatherForced = value.forced;
        weatherState = "ready";
        updateWeatherDisplay();
      } catch (error) {
        console.error("Failed to call get_weather:", error);
        if (currentRequest === requestId) {
          weatherState = "failed";
          updateWeatherDisplay();
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<boolean | null>("get_cheated");
        if (currentRequest !== requestId) {
          return;
        }
        if (typeof value !== "boolean") {
          throw new Error("Invalid get_cheated value");
        }

        cheated = value;
        cheatState = "ready";
        updateCheatDisplay();
      } catch (error) {
        console.error("Failed to call get_cheated:", error);
        if (currentRequest === requestId) {
          cheatState = "failed";
          updateCheatDisplay();
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_current_island");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isIslandId(value)) {
          throw new Error("Invalid get_current_island value");
        }

        setCurrentIslandState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_current_island:", error);
        if (currentRequest === requestId) {
          setCurrentIslandState(null, "failed");
        }
      }
    })(),
  );

  await Promise.all(requests);
}

function setSaveButtonBusy(busy: boolean, label?: string): void {
  if (!saveButton) {
    return;
  }

  saveButton.disabled = busy;
  saveButton.classList.toggle("is-saving", busy);

  const text =
    label ??
    t(
      busy
        ? "save.modify.modify_save.saving"
        : "save.modify.modify_save.save",
    );
  const labelElement = saveButton.querySelector<HTMLElement>(
    ".editor__save-label",
  );
  if (labelElement) {
    labelElement.textContent = text;
  } else {
    saveButton.textContent = text;
  }
}

function hideEditorStatus(): void {
  window.clearTimeout(statusTimer);
  statusTimer = undefined;

  if (!status) {
    return;
  }

  status.hidden = true;
  status.textContent = "";
  status.classList.remove(
    "is-visible",
    "editor__status--success",
    "editor__status--error",
  );
}

function showEditorStatus(message: string, kind: EditorStatus): void {
  if (!status) {
    return;
  }

  window.clearTimeout(statusTimer);
  status.hidden = false;
  status.textContent = message;
  status.classList.remove(
    "is-visible",
    "editor__status--success",
    "editor__status--error",
  );
  void status.offsetWidth;
  status.classList.add("is-visible", `editor__status--${kind}`);
  statusTimer = window.setTimeout(hideEditorStatus, 3000);
}

async function openSlotWindow(saveName: string, saveVersion: string): Promise<void> {
  if (slotWindowOpening) {
    return;
  }

  slotWindowOpening = true;
  setSaveButtonBusy(true, t("save.modify.modify_save.opening"));
  hideEditorStatus();

  try {
    const existing = await WebviewWindow.getByLabel(SLOT_WINDOW_LABEL);
    if (existing) {
      await existing.close();
    }

    const query = new URLSearchParams({
      saveName,
      saveVersion,
      lang: locale(),
    });
    for (const field of STAT_FIELDS) {
      query.set(`save${field.key}`, String(readStatValue(field)));
    }
    const islandId = Number(currentIslandSelect?.value);
    if (currentIslandState !== "ready" || !isIslandId(islandId)) {
      showEditorStatus(
        t("save.modify.modify_save.field_load_failed", {
          field: t("save.modify.modify_save.location.current_island"),
        }),
        "error",
      );
      return;
    }
    query.set("saveIslandId", String(islandId));

    const timeState = syncTimeValuesFromInputs();
    if (!timeState) {
      showEditorStatus(
        t("save.modify.modify_save.time.snapshot_load_failed"),
        "error",
      );
      return;
    }
    query.set("saveTimeState", JSON.stringify(timeState));
    query.set("saveHour", String(timeState.hour));
    query.set("saveMinute", String(timeState.minute));
    query.set("saveWeekday", String(timeState.weekday));
    query.set("saveMinuteLength", String(timeState.minuteLength));
    query.set("savePreviousWeather", String(weatherPrevious));
    query.set("saveCurrentWeather", String(weatherCurrent));
    query.set("saveForcedWeather", String(weatherForced));
    query.set("saveCheated", cheated ? "1" : "0");

    new WebviewWindow(SLOT_WINDOW_LABEL, {
      url: `slot-picker.html?${query.toString()}`,
      title: t("save.modify.slot_picker.title"),
      width: 560,
      height: 430,
      resizable: false,
      center: true,
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showEditorStatus(detail, "error");
  } finally {
    slotWindowOpening = false;
    setSaveButtonBusy(false);
  }
}

function readStatValue(field: StatField): number {
  const digits = field.input?.value.replace(/\D/g, "") ?? "";
  return Math.min(field.max, Math.max(0, Number(digits || 0)));
}

async function saveEditor(): Promise<void> {
  if (controls.length !== FIELDS.length) {
    return;
  }

  const saveName = controls[0].value;
  const saveVersion = controls[1].value;

  if (!saveName.trim()) {
    showEditorStatus(
      t("save.modify.modify_save.title_required"),
      "error",
    );
    return;
  }
  if (!saveVersion) {
    showEditorStatus(
      t("save.modify.modify_save.version_required"),
      "error",
    );
    return;
  }

  for (const field of STAT_FIELDS) {
    if (field.input && !field.loaded) {
      showEditorStatus(
        t("save.modify.modify_save.field_load_failed", {
          field: t(field.labelKey),
        }),
        "error",
      );
      return;
    }
  }
  if (timeSnapshotState !== "ready" || !currentTimeSnapshot) {
    showEditorStatus(
      t("save.modify.modify_save.time.snapshot_load_failed"),
      "error",
    );
    return;
  }
  if (weatherState !== "ready") {
    showEditorStatus(
      t("save.modify.modify_save.weather.load_failed"),
      "error",
    );
    return;
  }
  if (cheatState !== "ready") {
    showEditorStatus(
      t("save.modify.modify_save.cheat.load_failed"),
      "error",
    );
    return;
  }
  if (
    currentIslandState !== "ready" ||
    !isIslandId(Number(currentIslandSelect?.value))
  ) {
    showEditorStatus(
      t("save.modify.modify_save.field_load_failed", {
        field: t("save.modify.modify_save.location.current_island"),
      }),
      "error",
    );
    return;
  }

  await openSlotWindow(saveName, saveVersion);
}

export function closeEditor(notifySaves = true, animate = true): void {
  if (!editor || !selection || editor.hidden) {
    return;
  }

  requestId += 1;
  for (const control of controls) {
    if (control instanceof HTMLSelectElement) {
      closeEnhancedSelect(control);
    }
  }
  closeWorldSelects();
  closeLocationSelect();
  hideEditorStatus();
  editor.hidden = true;
  selection.hidden = false;
  if (animate) {
    selection.classList.add("is-entering");
    window.setTimeout(() => selection?.classList.remove("is-entering"), 280);
  } else {
    selection.classList.remove("is-entering");
  }
  if (notifySaves) {
    document.dispatchEvent(new CustomEvent(EDITOR_CLOSED_EVENT));
  }
}
