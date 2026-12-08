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
import {
  isFiniteFloat32,
  isGameSpeed,
  MAX_GAME_SPEED,
  MIN_FLOAT32,
} from "./float32";

export const EDITOR_CLOSED_EVENT = "save-editor-closed";

const FIELDS = [
  { selector: "#save-name-input", command: "save_modify_now_name" },
  { selector: "#save-version-input", command: "save_modify_now_version" },
] as const;

const MAX_WEALTH = 999_999_999;
const MAX_DISPLAYED_WEALTH = 999_999_999;
const MAX_TIMES_CHEATED = 4_294_967_295;
const MAX_WANTED_LEVEL = 4_294_967_295;
const MAX_CHAOS = 4_294_967_295;
const MAX_FRAME_COUNTER = 4_294_967_295;
const MAX_INTERIOR_ID = 4_294_967_295;
const SAVE_DATA_FIELDS = [
  {
    key: "OriginalInteriorColor",
    selector: "#original-interior-color-input",
    command: "get_original_interior_color",
    labelKey: "save.modify.modify_save.save_data.original_interior_color",
    max: 4_294_967_295,
  },
  {
    key: "InteriorColorFlag",
    selector: "#interior-color-flag-input",
    command: "get_interior_color_flag",
    labelKey: "save.modify.modify_save.save_data.interior_color_flag",
    max: 255,
  },
  {
    key: "ChangedInteriorColor",
    selector: "#changed-interior-color-input",
    command: "get_changed_interior_color",
    labelKey: "save.modify.modify_save.save_data.changed_interior_color",
    max: 4_294_967_295,
  },
  {
    key: "CensorshipFlag",
    selector: "#censorship-flag-input",
    command: "get_censorship_flag",
    labelKey: "save.modify.modify_save.save_data.censorship_flag",
    max: 255,
  },
  {
    key: "MovieCameraHelp",
    selector: "#movie-camera-help-input",
    command: "get_movie_camera_help",
    labelKey: "save.modify.modify_save.save_data.movie_camera_help",
    max: 255,
  },
] as const;
type SaveDataFieldKey = (typeof SAVE_DATA_FIELDS)[number]["key"];
interface SaveDataFieldState {
  input: HTMLInputElement | null;
  state: LoadState;
}
const saveDataFieldStates: Record<SaveDataFieldKey, SaveDataFieldState> = {
  OriginalInteriorColor: { input: null, state: "loading" },
  InteriorColorFlag: { input: null, state: "loading" },
  ChangedInteriorColor: { input: null, state: "loading" },
  CensorshipFlag: { input: null, state: "loading" },
  MovieCameraHelp: { input: null, state: "loading" },
};
const VEHICLE_CAMERA_VIEW_KEYS = [
  "bumper",
  "close",
  "default",
  "far",
  "cinematic",
] as const;
const ON_FOOT_CAMERA_VIEW_KEYS = ["close", "middle", "far", "follow"] as const;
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
const MAP_VIEWER_WINDOW_LABEL = "save-map-viewer";

type StatCommand =
  | "get_wealth"
  | "get_displayed_wealth"
  | "get_max_wanted_level"
  | "get_max_chaos"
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
  { key: "MaxChaos", stat: "max-chaos", labelKey: "save.modify.modify_save.player.max_chaos", command: "get_max_chaos", max: MAX_CHAOS },
  { key: "MaxWantedLevel", stat: "max-wanted-level", labelKey: "save.modify.modify_save.player.max_wanted_level", command: "get_max_wanted_level", max: MAX_WANTED_LEVEL },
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
  weather_timer: number;
}

type PositionCoordinates = [number, number, number];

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
let weatherTimerInput: HTMLInputElement | null = null;
let cheated = false;
let cheatState: LoadState = "loading";
let carTheftHelpShownInput: HTMLInputElement | null = null;
let carTheftHelpShownState: LoadState = "loading";
let taxiNitroInput: HTMLInputElement | null = null;
let taxiNitroState: LoadState = "loading";
let prostitutePaysPlayerInput: HTMLInputElement | null = null;
let prostitutePaysPlayerState: LoadState = "loading";
let weatherSelectPrevious: HTMLSelectElement | null = null;
let weatherSelectCurrent: HTMLSelectElement | null = null;
let weatherSelectForced: HTMLSelectElement | null = null;
let currentIslandSelect: HTMLSelectElement | null = null;
let currentIslandState: LoadState = "loading";
let currentInteriorIdSelect: HTMLSelectElement | null = null;
let currentInteriorCustomField: HTMLElement | null = null;
let currentInteriorCustomInput: HTMLInputElement | null = null;
let currentInteriorIdState: LoadState = "loading";
let currentPositionInputs: (HTMLInputElement | null)[] = [];
let currentPosition: PositionCoordinates | null = null;
let currentPositionState: LoadState = "loading";
let germanVersionFlagInput: HTMLInputElement | null = null;
let germanVersionFlagState: LoadState = "loading";
let riotModeInput: HTMLInputElement | null = null;
let riotModeState: LoadState = "loading";
let tickTimeInput: HTMLInputElement | null = null;
let tickTimeState: LoadState = "loading";
let missionPackInput: HTMLInputElement | null = null;
let missionPackState: LoadState = "loading";
let gameSpeedInput: HTMLInputElement | null = null;
let gameSpeedState: LoadState = "loading";
let frameCounterInput: HTMLInputElement | null = null;
let frameCounterState: LoadState = "loading";
let vehicleCameraViewSelect: HTMLSelectElement | null = null;
let vehicleCameraViewState: LoadState = "loading";
let vehicleCameraView = 0;
let onFootCameraViewSelect: HTMLSelectElement | null = null;
let onFootCameraViewState: LoadState = "loading";
let onFootCameraView = 2;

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
  setupSaveDataControls();
  setupRiotModeControl();
  setupWorldControls();
  setupPromptBoxControl();
  setupPlayerFlagControls();
  setupLocationControls();

  onLocaleChange(() => {
    for (const field of STAT_FIELDS) {
      field.input?.setAttribute(
        "aria-label",
        t("save.modify.modify_save.field_aria", { field: t(field.labelKey) }),
      );
    }

    refreshDetectedVersionLabel();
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
    if (currentInteriorIdSelect) {
      if (currentInteriorIdState !== "ready") {
        const placeholder = currentInteriorIdSelect.options[0];
        if (placeholder) {
          placeholder.textContent = t(
            currentInteriorIdState === "failed" ? "load_failed" : "loading",
          );
        }
      }
      refreshEnhancedSelect(currentInteriorIdSelect);
    }
    refreshCurrentPositionPlaceholders();
    refreshInteriorIdDescription();
    refreshTickTimePlaceholder();
    refreshMissionPackPlaceholder();
    refreshGameSpeedPlaceholder();
    refreshFrameCounterPlaceholder();
    refreshVehicleCameraViewOptions();
    refreshOnFootCameraViewOptions();
    refreshSaveDataFieldPlaceholders();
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

  resetUnknownVersionOption(control);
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

  resetUnknownVersionOption(control);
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

  if (control.id === "save-version-input") {
    const unknownId = value === "unknown-zero"
      ? "0x00000000"
      : /^unknown-id:(0x[0-9A-F]{8})$/.exec(value)?.[1];
    if (unknownId) {
      control.dataset.detectedVersionId = unknownId;
      const unknownOption = control.querySelector<HTMLOptionElement>('option[value="unknown"]');
      if (unknownOption) {
        unknownOption.hidden = false;
        refreshDetectedVersionLabel();
      }
      control.value = "unknown";
      refreshEnhancedSelect(control);
      return;
    }

    resetUnknownVersionOption(control);
    const unknownOption = control.querySelector<HTMLOptionElement>('option[value="unknown"]');
    if (unknownOption && value === "unknown") {
      unknownOption.hidden = false;
    }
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

function resetUnknownVersionOption(control: HTMLSelectElement): void {
  if (control.id !== "save-version-input") {
    return;
  }

  delete control.dataset.detectedVersionId;
  const unknownOption = control.querySelector<HTMLOptionElement>('option[value="unknown"]');
  if (unknownOption) {
    unknownOption.textContent = t("unknown_version");
    unknownOption.hidden = true;
  }
}

function refreshDetectedVersionLabel(): void {
  const control = document.querySelector<HTMLSelectElement>("#save-version-input");
  const unknownId = control?.dataset.detectedVersionId;
  const unknownOption = control?.querySelector<HTMLOptionElement>('option[value="unknown"]');
  if (!unknownId || !unknownOption) {
    return;
  }

  unknownOption.textContent = unknownId === "0x00000000"
    ? t("unknown_version_zero")
    : t("unknown_version_id", { id: unknownId });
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

function setupSaveDataControls(): void {
  for (const field of SAVE_DATA_FIELDS) {
    const state = saveDataFieldStates[field.key];
    state.input = document.querySelector<HTMLInputElement>(field.selector);
    if (state.input) {
      state.input.min = "0";
      state.input.max = String(field.max);
      state.input.step = "1";
    }
  }
  germanVersionFlagInput = document.querySelector<HTMLInputElement>(
    "#german-version-flag-input",
  );
  tickTimeInput = document.querySelector<HTMLInputElement>("#tick-time-input");
  missionPackInput =
    document.querySelector<HTMLInputElement>("#mission-pack-input");
  gameSpeedInput = document.querySelector<HTMLInputElement>("#game-speed-input");
  const input = gameSpeedInput;
  if (input) {
    input.min = String(MIN_FLOAT32);
    input.max = String(MAX_GAME_SPEED);
    input.step = "any";
    input.addEventListener("input", () => {
      const value = input.valueAsNumber;
      if (value < MIN_FLOAT32) {
        input.value = String(MIN_FLOAT32);
      } else if (value > MAX_GAME_SPEED) {
        input.value = String(MAX_GAME_SPEED);
      }
    });
  }
  frameCounterInput =
    document.querySelector<HTMLInputElement>("#frame-counter-input");
  const frameInput = frameCounterInput;
  if (frameInput) {
    frameInput.min = "0";
    frameInput.max = String(MAX_FRAME_COUNTER);
    frameInput.step = "1";
    frameInput.addEventListener("input", () => {
      const value = frameInput.valueAsNumber;
      if (value > MAX_FRAME_COUNTER) {
        frameInput.value = String(MAX_FRAME_COUNTER);
      } else if (value < 0) {
        frameInput.value = "0";
      }
    });
  }

  const cameraViewSelect = document.querySelector<HTMLSelectElement>(
    "#vehicle-camera-view-input",
  );
  vehicleCameraViewSelect = cameraViewSelect;
  populateVehicleCameraViewSelect();
  enhanceSelect(cameraViewSelect);
  cameraViewSelect?.addEventListener("change", () => {
    if (vehicleCameraViewState === "ready") {
      const value = Number(cameraViewSelect.value);
      if (isVehicleCameraView(value)) {
        vehicleCameraView = value;
      }
    }
  });

  const onFootCameraViewSelectElement =
    document.querySelector<HTMLSelectElement>("#on-foot-camera-view-input");
  onFootCameraViewSelect = onFootCameraViewSelectElement;
  populateOnFootCameraViewSelect();
  enhanceSelect(onFootCameraViewSelectElement);
  onFootCameraViewSelectElement?.addEventListener("change", () => {
    if (onFootCameraViewState === "ready") {
      const value = Number(onFootCameraViewSelectElement.value);
      if (isOnFootCameraView(value)) {
        onFootCameraView = value;
      }
    }
  });
}

function isGermanVersionFlag(value: unknown): value is number {
  return value === 0 || value === 1;
}

function setGermanVersionFlagState(
  value: number | null,
  state: LoadState,
): void {
  germanVersionFlagState = state;
  if (!germanVersionFlagInput) {
    return;
  }

  germanVersionFlagInput.disabled = state !== "ready";
  germanVersionFlagInput.checked =
    state === "ready" && isGermanVersionFlag(value) && value === 1;
}

function readGermanVersionFlagInput(): number | null {
  if (germanVersionFlagState !== "ready" || !germanVersionFlagInput) {
    return null;
  }
  return germanVersionFlagInput.checked ? 1 : 0;
}

function setSaveDataFieldState(
  key: SaveDataFieldKey,
  value: number | null,
  state: LoadState,
): void {
  const fieldState = saveDataFieldStates[key];
  fieldState.state = state;
  if (!fieldState.input) {
    return;
  }

  fieldState.input.disabled = state !== "ready";
  if (state === "ready" && value !== null) {
    fieldState.input.value = String(value);
    fieldState.input.placeholder = "";
  } else {
    fieldState.input.value = "";
    fieldState.input.placeholder = t(state === "failed" ? "load_failed" : "loading");
  }
}

function isSaveDataFieldValue(value: unknown, max: number): value is number {
  return typeof value === "number" &&
    Number.isInteger(value) &&
    value >= 0 &&
    value <= max;
}

function readSaveDataFieldValue(key: SaveDataFieldKey): number | null {
  const fieldState = saveDataFieldStates[key];
  const definition = SAVE_DATA_FIELDS.find((field) => field.key === key);
  const value = fieldState.input?.valueAsNumber;
  return fieldState.state === "ready" &&
      definition &&
      isSaveDataFieldValue(value, definition.max)
    ? value
    : null;
}

function setTickTimeState(value: number | null, state: LoadState): void {
  tickTimeState = state;
  if (!tickTimeInput) {
    return;
  }

  tickTimeInput.disabled = state !== "ready";
  if (state === "ready" && isFiniteFloat32(value)) {
    tickTimeInput.value = String(value);
    tickTimeInput.placeholder = "";
  } else {
    tickTimeInput.value = "";
    tickTimeInput.placeholder = t(state === "failed" ? "load_failed" : "loading");
  }
}

function refreshTickTimePlaceholder(): void {
  if (tickTimeState === "ready" || !tickTimeInput) {
    return;
  }

  tickTimeInput.placeholder = t(
    tickTimeState === "failed" ? "load_failed" : "loading",
  );
}

function readTickTimeInput(): number | null {
  if (tickTimeState !== "ready" || !tickTimeInput) {
    return null;
  }

  const rawValue = tickTimeInput.value.trim();
  if (!rawValue) {
    return null;
  }
  const value = Number(rawValue);
  return isFiniteFloat32(value) ? value : null;
}

function isMissionPack(value: unknown): value is number {
  return Number.isInteger(value) && Number(value) >= 0 && Number(value) <= 255;
}

function setMissionPackState(value: number | null, state: LoadState): void {
  missionPackState = state;
  if (!missionPackInput) {
    return;
  }

  missionPackInput.disabled = state !== "ready";
  if (state === "ready" && isMissionPack(value)) {
    missionPackInput.value = String(value);
    missionPackInput.placeholder = "";
  } else {
    missionPackInput.value = "";
    missionPackInput.placeholder = t(
      state === "failed" ? "load_failed" : "loading",
    );
  }
}

function refreshMissionPackPlaceholder(): void {
  if (missionPackState === "ready" || !missionPackInput) {
    return;
  }

  missionPackInput.placeholder = t(
    missionPackState === "failed" ? "load_failed" : "loading",
  );
}

function readMissionPackInput(): number | null {
  if (missionPackState !== "ready" || !missionPackInput) {
    return null;
  }

  const rawValue = missionPackInput.value.trim();
  if (!rawValue) {
    return null;
  }
  const value = Number(rawValue);
  return isMissionPack(value) ? value : null;
}

function isVehicleCameraView(value: unknown): value is number {
  return (
    Number.isInteger(value) &&
    Number(value) >= 0 &&
    Number(value) < VEHICLE_CAMERA_VIEW_KEYS.length
  );
}

function populateVehicleCameraViewSelect(): void {
  if (!vehicleCameraViewSelect) {
    return;
  }

  vehicleCameraViewSelect.replaceChildren();
  const placeholder = document.createElement("option");
  placeholder.value = "";
  placeholder.disabled = true;
  placeholder.hidden = true;
  placeholder.selected = true;
  vehicleCameraViewSelect.append(placeholder);

  for (let index = 0; index < VEHICLE_CAMERA_VIEW_KEYS.length; index += 1) {
    const option = document.createElement("option");
    option.value = String(index);
    vehicleCameraViewSelect?.append(option);
  }
  refreshVehicleCameraViewOptions();
}

function refreshVehicleCameraViewOptions(): void {
  if (!vehicleCameraViewSelect) {
    return;
  }

  const placeholder = vehicleCameraViewSelect.options[0];
  if (placeholder) {
    placeholder.textContent = t(
      vehicleCameraViewState === "failed" ? "load_failed" : "loading",
    );
  }
  VEHICLE_CAMERA_VIEW_KEYS.forEach((key, index) => {
    const option = vehicleCameraViewSelect?.options[index + 1];
    if (option) {
      option.textContent = t(
        `save.modify.modify_save.player.vehicle_camera_view_modes.${key}`,
      );
    }
  });
  refreshEnhancedSelect(vehicleCameraViewSelect);
}

function setVehicleCameraViewState(
  value: number | null,
  state: LoadState,
): void {
  vehicleCameraViewState = state;
  if (!vehicleCameraViewSelect) {
    return;
  }

  vehicleCameraViewSelect.disabled = state !== "ready";
  if (state === "ready" && isVehicleCameraView(value)) {
    vehicleCameraView = value;
    vehicleCameraViewSelect.value = String(value);
  } else {
    vehicleCameraViewSelect.value = "";
  }
  refreshVehicleCameraViewOptions();
}

function isOnFootCameraView(value: unknown): value is number {
  return (
    Number.isInteger(value) &&
    Number(value) >= 1 &&
    Number(value) <= ON_FOOT_CAMERA_VIEW_KEYS.length
  );
}

function populateOnFootCameraViewSelect(): void {
  if (!onFootCameraViewSelect) {
    return;
  }

  onFootCameraViewSelect.replaceChildren();
  const placeholder = document.createElement("option");
  placeholder.value = "";
  placeholder.disabled = true;
  placeholder.hidden = true;
  placeholder.selected = true;
  onFootCameraViewSelect.append(placeholder);

  for (let index = 0; index < ON_FOOT_CAMERA_VIEW_KEYS.length; index += 1) {
    const option = document.createElement("option");
    option.value = String(index + 1);
    onFootCameraViewSelect.append(option);
  }
  refreshOnFootCameraViewOptions();
}

function refreshOnFootCameraViewOptions(): void {
  if (!onFootCameraViewSelect) {
    return;
  }

  const placeholder = onFootCameraViewSelect.options[0];
  if (placeholder) {
    placeholder.textContent = t(
      onFootCameraViewState === "failed" ? "load_failed" : "loading",
    );
  }
  ON_FOOT_CAMERA_VIEW_KEYS.forEach((key, index) => {
    const option = onFootCameraViewSelect?.options[index + 1];
    if (option) {
      option.textContent = t(
        `save.modify.modify_save.player.on_foot_camera_view_modes.${key}`,
      );
    }
  });
  refreshEnhancedSelect(onFootCameraViewSelect);
}

function setOnFootCameraViewState(
  value: number | null,
  state: LoadState,
): void {
  onFootCameraViewState = state;
  if (!onFootCameraViewSelect) {
    return;
  }

  onFootCameraViewSelect.disabled = state !== "ready";
  if (state === "ready" && isOnFootCameraView(value)) {
    onFootCameraView = value;
    onFootCameraViewSelect.value = String(value);
  } else {
    onFootCameraViewSelect.value = "";
  }
  refreshOnFootCameraViewOptions();
}

function setGameSpeedState(value: number | null, state: LoadState): void {
  gameSpeedState = state;
  if (!gameSpeedInput) {
    return;
  }

  gameSpeedInput.disabled = state !== "ready";
  if (state === "ready" && isGameSpeed(value)) {
    gameSpeedInput.value = String(value);
    gameSpeedInput.placeholder = "";
  } else {
    gameSpeedInput.value = "";
    gameSpeedInput.placeholder = t(state === "failed" ? "load_failed" : "loading");
  }
}

function refreshGameSpeedPlaceholder(): void {
  if (gameSpeedState === "ready" || !gameSpeedInput) {
    return;
  }

  gameSpeedInput.placeholder = t(
    gameSpeedState === "failed" ? "load_failed" : "loading",
  );
}

function readGameSpeedInput(): number | null {
  if (gameSpeedState !== "ready" || !gameSpeedInput) {
    return null;
  }

  const rawValue = gameSpeedInput.value.trim();
  if (!rawValue) {
    return null;
  }
  const value = Number(rawValue);
  return isGameSpeed(value) ? value : null;
}

function isFrameCounter(value: unknown): value is number {
  return (
    Number.isInteger(value) &&
    Number(value) >= 0 &&
    Number(value) <= MAX_FRAME_COUNTER
  );
}

function setFrameCounterState(value: number | null, state: LoadState): void {
  frameCounterState = state;
  if (!frameCounterInput) {
    return;
  }

  frameCounterInput.disabled = state !== "ready";
  if (state === "ready" && isFrameCounter(value)) {
    frameCounterInput.value = String(value);
    frameCounterInput.placeholder = "";
  } else {
    frameCounterInput.value = "";
    frameCounterInput.placeholder = t(
      state === "failed" ? "load_failed" : "loading",
    );
  }
}

function refreshFrameCounterPlaceholder(): void {
  if (frameCounterState === "ready" || !frameCounterInput) {
    return;
  }

  frameCounterInput.placeholder = t(
    frameCounterState === "failed" ? "load_failed" : "loading",
  );
}

function refreshSaveDataFieldPlaceholders(): void {
  for (const field of SAVE_DATA_FIELDS) {
    const fieldState = saveDataFieldStates[field.key];
    if (fieldState.state === "ready" || !fieldState.input) {
      continue;
    }
    fieldState.input.placeholder = t(
      fieldState.state === "failed" ? "load_failed" : "loading",
    );
  }
}

function readFrameCounterInput(): number | null {
  if (frameCounterState !== "ready" || !frameCounterInput) {
    return null;
  }

  const value = frameCounterInput.valueAsNumber;
  return isFrameCounter(value) ? value : null;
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
  if (weatherTimerInput) {
    weatherTimerInput.disabled = weatherState !== "ready";
    if (weatherState !== "ready") {
      weatherTimerInput.value = "";
      weatherTimerInput.placeholder = t(
        weatherState === "failed" ? "load_failed" : "loading",
      );
    } else {
      weatherTimerInput.placeholder = "";
    }
  }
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

function setBooleanOptionInput(
  input: HTMLInputElement | null,
  value: boolean | null,
  state: LoadState,
): void {
  if (!input) {
    return;
  }

  input.disabled = state !== "ready";
  input.checked = state === "ready" && value === true;
}

function setCarTheftHelpShownState(
  value: boolean | null,
  state: LoadState,
): void {
  carTheftHelpShownState = state;
  setBooleanOptionInput(carTheftHelpShownInput, value, state);
}

function setupPromptBoxControl(): void {
  carTheftHelpShownInput = document.querySelector<HTMLInputElement>(
    "#car-theft-help-shown-input",
  );
}

function setRiotModeState(value: boolean | null, state: LoadState): void {
  riotModeState = state;
  setBooleanOptionInput(riotModeInput, value, state);
}

function setupRiotModeControl(): void {
  riotModeInput = document.querySelector<HTMLInputElement>("#riot-mode-input");
}

function setTaxiNitroState(value: boolean | null, state: LoadState): void {
  taxiNitroState = state;
  setBooleanOptionInput(taxiNitroInput, value, state);
}

function setProstitutePaysPlayerState(
  value: boolean | null,
  state: LoadState,
): void {
  prostitutePaysPlayerState = state;
  setBooleanOptionInput(prostitutePaysPlayerInput, value, state);
}

function setupPlayerFlagControls(): void {
  taxiNitroInput = document.querySelector<HTMLInputElement>("#taxi-nitro-input");
  prostitutePaysPlayerInput = document.querySelector<HTMLInputElement>(
    "#prostitute-pays-player-input",
  );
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
  weatherTimerInput = document.querySelector<HTMLInputElement>(
    "#weather-timer-input",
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
  currentInteriorIdSelect = document.querySelector<HTMLSelectElement>(
    "#current-interior-select",
  );
  currentInteriorCustomField = document.querySelector<HTMLElement>(
    "#current-interior-custom-field",
  );
  currentInteriorCustomInput = document.querySelector<HTMLInputElement>(
    "#current-interior-custom-id",
  );
  currentInteriorIdSelect?.addEventListener("change", () => {
    const isCustom = currentInteriorIdSelect?.value === "custom";
    if (isCustom && currentInteriorCustomInput) {
      const currentValue = currentInteriorCustomInput.valueAsNumber;
      if (!Number.isInteger(currentValue) || currentValue < 19) {
        currentInteriorCustomInput.value = "19";
      }
    }
    updateInteriorCustomInputState();
    refreshInteriorIdDescription();
  });
  currentInteriorCustomInput?.addEventListener(
    "input",
    refreshInteriorIdDescription,
  );
  currentInteriorCustomInput?.addEventListener("change", () => {
    if (!currentInteriorCustomInput || currentInteriorCustomInput.value === "") {
      refreshInteriorIdDescription();
      return;
    }

    const value = currentInteriorCustomInput.valueAsNumber;
    if (Number.isFinite(value) && Number.isInteger(value)) {
      currentInteriorCustomInput.value = String(
        Math.min(MAX_INTERIOR_ID, Math.max(19, value)),
      );
    }
    refreshInteriorIdDescription();
  });
  currentPositionInputs = [
    "#current-position-x",
    "#current-position-y",
    "#current-position-z",
  ].map((selector) => document.querySelector<HTMLInputElement>(selector));
  document
    .querySelector<HTMLButtonElement>("#open-map-marker")
    ?.addEventListener("click", () => void openMapViewerWindow());
  enhanceSelect(currentIslandSelect);
  enhanceSelect(currentInteriorIdSelect);
  setCurrentInteriorIdState(null, "loading");
  setCurrentPositionState(null, "loading");
}

function isInteriorId(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= 0 &&
    value <= MAX_INTERIOR_ID
  );
}

function setCurrentInteriorIdState(
  value: number | null,
  state: LoadState,
): void {
  currentInteriorIdState = state;
  const readyValue = state === "ready" && isInteriorId(value) ? value : null;
  const isReady = readyValue !== null;
  const isCustom = readyValue !== null && readyValue >= 19;
  if (currentInteriorIdSelect) {
    currentInteriorIdSelect.disabled = state !== "ready";
    currentInteriorIdSelect.value = isReady
      ? isCustom
        ? "custom"
        : String(readyValue)
      : "";
    if (!isReady) {
      const placeholder = currentInteriorIdSelect.options[0];
      if (placeholder) {
        placeholder.textContent = t(
          state === "failed" ? "load_failed" : "loading",
        );
      }
    }
    refreshEnhancedSelect(currentInteriorIdSelect);
  }
  if (currentInteriorCustomInput) {
    currentInteriorCustomInput.value = isCustom ? String(readyValue) : "";
  }
  if (currentInteriorCustomField) {
    currentInteriorCustomField.hidden = !isReady || !isCustom;
  }
  updateInteriorCustomInputState();
  refreshInteriorIdDescription();
}

function updateInteriorCustomInputState(): void {
  const isCustom = currentInteriorIdSelect?.value === "custom";
  if (currentInteriorCustomField) {
    currentInteriorCustomField.hidden =
      currentInteriorIdState !== "ready" || !isCustom;
  }
  if (currentInteriorCustomInput) {
    currentInteriorCustomInput.disabled =
      currentInteriorIdState !== "ready" || !isCustom;
  }
}

function refreshInteriorIdDescription(): void {
  const description = document.querySelector<HTMLElement>(
    "#current-interior-description",
  );
  if (!description) {
    return;
  }

  if (currentInteriorIdState !== "ready") {
    description.textContent = t(
      currentInteriorIdState === "failed" ? "load_failed" : "loading",
    );
    return;
  }

  const value = readCurrentInteriorIdInput();
  if (value === null) {
    const key = currentInteriorIdSelect?.value === "custom"
      ? "interior_id_states.custom_invalid"
      : "interior_id_states.invalid";
    description.textContent = t(`save.modify.modify_save.location.${key}`);
    return;
  }

  const key = value === 0
    ? "interior_id_states.outside"
    : value <= 18
      ? "interior_id_states.regular"
      : value <= 100
        ? "interior_id_states.extended"
        : "interior_id_states.out_of_range";
  description.textContent = t(
    `save.modify.modify_save.location.${key}`,
    { id: value },
  );
}

function readCurrentInteriorIdInput(): number | null {
  if (currentInteriorIdState !== "ready" || !currentInteriorIdSelect) {
    return null;
  }

  if (currentInteriorIdSelect.value === "custom") {
    const value = currentInteriorCustomInput?.valueAsNumber;
    return isInteriorId(value) && value >= 19 ? value : null;
  }

  if (!currentInteriorIdSelect.value) {
    return null;
  }
  const value = Number(currentInteriorIdSelect.value);
  return isInteriorId(value) && value <= 18 ? value : null;
}

function isPositionCoordinates(value: unknown): value is PositionCoordinates {
  return (
    Array.isArray(value) &&
    value.length === 3 &&
    value.every((coordinate) =>
      typeof coordinate === "number" &&
      Number.isFinite(coordinate) &&
      Number.isFinite(Math.fround(coordinate)),
    )
  );
}

function setCurrentPositionState(
  value: PositionCoordinates | null,
  state: LoadState,
): void {
  currentPosition = state === "ready" ? value : null;
  currentPositionState = state;
  currentPositionInputs.forEach((input, index) => {
    if (!input) {
      return;
    }

    input.disabled = currentPosition === null;
    if (currentPosition) {
      input.value = currentPosition[index].toString();
      input.placeholder = "";
    } else {
      input.value = "";
      input.placeholder = t(state === "failed" ? "load_failed" : "loading");
    }
  });
}

function refreshCurrentPositionPlaceholders(): void {
  if (currentPositionState === "ready") {
    return;
  }

  const placeholder = t(
    currentPositionState === "failed" ? "load_failed" : "loading",
  );
  currentPositionInputs.forEach((input) => {
    if (input) {
      input.placeholder = placeholder;
    }
  });
}

function readCurrentPositionInputs(): PositionCoordinates | null {
  const values = currentPositionInputs.map((input) => input?.valueAsNumber);
  return isPositionCoordinates(values) ? values : null;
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
    (isWeatherId(value.forced) || value.forced === FORCED_WEATHER_NONE) &&
    isWeatherTimer(value.weather_timer)
  );
}

function isWeatherTimer(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isInteger(value) &&
    value >= 0 &&
    value <= 4_294_967_295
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
  if (currentInteriorIdSelect) {
    closeEnhancedSelect(currentInteriorIdSelect);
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
  setCarTheftHelpShownState(null, "loading");
  setTaxiNitroState(null, "loading");
  setProstitutePaysPlayerState(null, "loading");
  setRiotModeState(null, "loading");
  setGermanVersionFlagState(null, "loading");
  for (const field of SAVE_DATA_FIELDS) {
    setSaveDataFieldState(field.key, null, "loading");
  }
  setTickTimeState(null, "loading");
  setMissionPackState(null, "loading");
  setGameSpeedState(null, "loading");
  setFrameCounterState(null, "loading");
  setVehicleCameraViewState(null, "loading");
  setOnFootCameraViewState(null, "loading");
  setCurrentIslandState(null, "loading");
  setCurrentInteriorIdState(null, "loading");
  setCurrentPositionState(null, "loading");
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
        const value = await invoke<number | null>("get_game_speed");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isGameSpeed(value)) {
          throw new Error("Invalid get_game_speed value");
        }

        setGameSpeedState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_game_speed:", error);
        if (currentRequest === requestId) {
          setGameSpeedState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_frame_counter");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isFrameCounter(value)) {
          throw new Error("Invalid get_frame_counter value");
        }

        setFrameCounterState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_frame_counter:", error);
        if (currentRequest === requestId) {
          setFrameCounterState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_vehicle_camera_view");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isVehicleCameraView(value)) {
          throw new Error("Invalid get_vehicle_camera_view value");
        }

        setVehicleCameraViewState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_vehicle_camera_view:", error);
        if (currentRequest === requestId) {
          setVehicleCameraViewState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_on_foot_camera_view");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isOnFootCameraView(value)) {
          throw new Error("Invalid get_on_foot_camera_view value");
        }

        setOnFootCameraViewState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_on_foot_camera_view:", error);
        if (currentRequest === requestId) {
          setOnFootCameraViewState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_german_version_flag");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isGermanVersionFlag(value)) {
          throw new Error("Invalid get_german_version_flag value");
        }

        setGermanVersionFlagState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_german_version_flag:", error);
        if (currentRequest === requestId) {
          setGermanVersionFlagState(null, "failed");
        }
      }
    })(),
  );

  for (const field of SAVE_DATA_FIELDS) {
    requests.push(
      (async () => {
        try {
          const value = await invoke<number | null>(field.command);
          if (currentRequest !== requestId) {
            return;
          }
          if (!isSaveDataFieldValue(value, field.max)) {
            throw new Error(`Invalid ${field.command} value`);
          }

          setSaveDataFieldState(field.key, value, "ready");
        } catch (error) {
          console.error(`Failed to call ${field.command}:`, error);
          if (currentRequest === requestId) {
            setSaveDataFieldState(field.key, null, "failed");
          }
        }
      })(),
    );
  }

  requests.push(
    (async () => {
      try {
        const value = await invoke<boolean | null>("get_riot_mode");
        if (currentRequest !== requestId) {
          return;
        }
        if (typeof value !== "boolean") {
          throw new Error("Invalid get_riot_mode value");
        }

        setRiotModeState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_riot_mode:", error);
        if (currentRequest === requestId) {
          setRiotModeState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_tick_time");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isFiniteFloat32(value)) {
          throw new Error("Invalid get_tick_time value");
        }

        setTickTimeState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_tick_time:", error);
        if (currentRequest === requestId) {
          setTickTimeState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_mission_pack");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isMissionPack(value)) {
          throw new Error("Invalid get_mission_pack value");
        }

        setMissionPackState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_mission_pack:", error);
        if (currentRequest === requestId) {
          setMissionPackState(null, "failed");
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
        if (weatherTimerInput) {
          weatherTimerInput.value = String(value.weather_timer);
        }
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
        const value = await invoke<boolean | null>("get_car_theft_help_shown");
        if (currentRequest !== requestId) {
          return;
        }
        if (typeof value !== "boolean") {
          throw new Error("Invalid get_car_theft_help_shown value");
        }

        setCarTheftHelpShownState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_car_theft_help_shown:", error);
        if (currentRequest === requestId) {
          setCarTheftHelpShownState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<boolean | null>("get_taxi_nitro");
        if (currentRequest !== requestId) {
          return;
        }
        if (typeof value !== "boolean") {
          throw new Error("Invalid get_taxi_nitro value");
        }

        setTaxiNitroState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_taxi_nitro:", error);
        if (currentRequest === requestId) {
          setTaxiNitroState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<boolean | null>("get_prostitute_pays_player");
        if (currentRequest !== requestId) {
          return;
        }
        if (typeof value !== "boolean") {
          throw new Error("Invalid get_prostitute_pays_player value");
        }

        setProstitutePaysPlayerState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_prostitute_pays_player:", error);
        if (currentRequest === requestId) {
          setProstitutePaysPlayerState(null, "failed");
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

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_current_interior_id");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isInteriorId(value)) {
          throw new Error("Invalid get_current_interior_id value");
        }

        setCurrentInteriorIdState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_current_interior_id:", error);
        if (currentRequest === requestId) {
          setCurrentInteriorIdState(null, "failed");
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<unknown>("get_current_position");
        if (currentRequest !== requestId) {
          return;
        }
        if (!isPositionCoordinates(value)) {
          throw new Error("Invalid get_current_position value");
        }

        setCurrentPositionState(value, "ready");
      } catch (error) {
        console.error("Failed to call get_current_position:", error);
        if (currentRequest === requestId) {
          setCurrentPositionState(null, "failed");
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

async function openMapViewerWindow(): Promise<void> {
  try {
    const existing = await WebviewWindow.getByLabel(MAP_VIEWER_WINDOW_LABEL);
    if (existing) {
      await existing.setFocus();
      return;
    }

    new WebviewWindow(MAP_VIEWER_WINDOW_LABEL, {
      url: `map-viewer.html?lang=${locale()}`,
      title: t("save.modify.modify_save.location.map_marker"),
      width: 860,
      height: 900,
      resizable: true,
      center: true,
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showEditorStatus(detail, "error");
  }
}

async function openSlotWindow(
  saveName: string,
  saveVersion: string,
  weatherTimerValue: number,
  germanVersionFlag: number,
  saveDataValues: readonly number[],
  tickTime: number,
  missionPack: number,
  gameSpeed: number,
  frameCounter: number,
  vehicleCameraView: number,
  onFootCameraView: number,
): Promise<void> {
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

    if (currentInteriorIdState !== "ready") {
      showEditorStatus(
        t("save.modify.modify_save.field_load_failed", {
          field: t("save.modify.modify_save.location.interior_id"),
        }),
        "error",
      );
      return;
    }
    const interiorId = readCurrentInteriorIdInput();
    if (interiorId === null) {
      const errorKey = currentInteriorIdSelect?.value === "custom"
        ? "interior_id_states.custom_invalid"
        : "interior_id_states.invalid";
      showEditorStatus(
        t(`save.modify.modify_save.location.${errorKey}`),
        "error",
      );
      return;
    }
    query.set("saveInteriorId", String(interiorId));

    if (currentPositionState !== "ready") {
      showEditorStatus(
        t("save.modify.modify_save.field_load_failed", {
          field: t("save.modify.modify_save.location.camera_coordinates"),
        }),
        "error",
      );
      return;
    }
    const position = readCurrentPositionInputs();
    if (!position) {
      showEditorStatus(
        t("save.modify.modify_save.location.invalid_coordinates"),
        "error",
      );
      return;
    }
    query.set("savePositionX", String(position[0]));
    query.set("savePositionY", String(position[1]));
    query.set("savePositionZ", String(position[2]));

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
    query.set("saveWeatherTimer", String(weatherTimerValue));
    query.set("saveGermanVersionFlag", String(germanVersionFlag));
    SAVE_DATA_FIELDS.forEach((field, index) => {
      query.set(`save${field.key}`, String(saveDataValues[index]));
    });
    query.set("saveRiotMode", riotModeInput?.checked ? "1" : "0");
    query.set("saveTickTime", String(tickTime));
    query.set("saveMissionPack", String(missionPack));
    query.set("saveGameSpeed", String(gameSpeed));
    query.set("saveFrameCounter", String(frameCounter));
    query.set("saveVehicleCameraView", String(vehicleCameraView));
    query.set("saveOnFootCameraView", String(onFootCameraView));
    query.set("saveCheated", cheated ? "1" : "0");
    query.set(
      "saveCarTheftHelpShown",
      carTheftHelpShownInput?.checked ? "1" : "0",
    );
    query.set("saveTaxiNitro", taxiNitroInput?.checked ? "1" : "0");
    query.set(
      "saveProstitutePaysPlayer",
      prostitutePaysPlayerInput?.checked ? "1" : "0",
    );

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
  const weatherTimerValue = weatherTimerInput?.valueAsNumber;
  if (!isWeatherTimer(weatherTimerValue)) {
    showEditorStatus(
      t("save.modify.modify_save.weather.timer_invalid"),
      "error",
    );
    return;
  }
  const germanVersionFlag = readGermanVersionFlagInput();
  if (germanVersionFlagState !== "ready" || germanVersionFlag === null) {
    showEditorStatus(
      t("save.modify.modify_save.save_data.german_version_flag_invalid"),
      "error",
    );
    return;
  }
  const saveDataValues: number[] = [];
  for (const field of SAVE_DATA_FIELDS) {
    if (saveDataFieldStates[field.key].state !== "ready") {
      showEditorStatus(
        t("save.modify.modify_save.field_load_failed", {
          field: t(field.labelKey),
        }),
        "error",
      );
      return;
    }

    const value = readSaveDataFieldValue(field.key);
    if (value === null) {
      showEditorStatus(
        t("save.modify.modify_save.save_data.raw_value_invalid", {
          field: t(field.labelKey),
        }),
        "error",
      );
      return;
    }
    saveDataValues.push(value);
  }
  const tickTime = readTickTimeInput();
  if (tickTimeState !== "ready" || tickTime === null) {
    showEditorStatus(
      t("save.modify.modify_save.save_data.tick_time_invalid"),
      "error",
    );
    return;
  }
  const missionPack = readMissionPackInput();
  if (missionPackState !== "ready" || missionPack === null) {
    showEditorStatus(
      t("save.modify.modify_save.save_data.mission_pack_invalid"),
      "error",
    );
    return;
  }
  const gameSpeed = readGameSpeedInput();
  if (gameSpeedState !== "ready" || gameSpeed === null) {
    showEditorStatus(
      t("save.modify.modify_save.save_data.game_speed_invalid"),
      "error",
    );
    return;
  }
  const frameCounter = readFrameCounterInput();
  if (frameCounterState !== "ready" || frameCounter === null) {
    showEditorStatus(
      t("save.modify.modify_save.save_data.frame_counter_invalid"),
      "error",
    );
    return;
  }
  if (
    vehicleCameraViewState !== "ready" ||
    !isVehicleCameraView(vehicleCameraView)
  ) {
    showEditorStatus(
      t("save.modify.modify_save.player.vehicle_camera_view_invalid"),
      "error",
    );
    return;
  }
  if (
    onFootCameraViewState !== "ready" ||
    !isOnFootCameraView(onFootCameraView)
  ) {
    showEditorStatus(
      t("save.modify.modify_save.player.on_foot_camera_view_invalid"),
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
  if (carTheftHelpShownState !== "ready" || !carTheftHelpShownInput) {
    showEditorStatus(
      t("save.modify.modify_save.field_load_failed", {
        field: t(
          "save.modify.modify_save.prompt_box.car_theft_help_shown",
        ),
      }),
      "error",
    );
    return;
  }
  if (taxiNitroState !== "ready" || !taxiNitroInput) {
    showEditorStatus(
      t("save.modify.modify_save.field_load_failed", {
        field: t("save.modify.modify_save.player.taxi_nitro"),
      }),
      "error",
    );
    return;
  }
  if (prostitutePaysPlayerState !== "ready" || !prostitutePaysPlayerInput) {
    showEditorStatus(
      t("save.modify.modify_save.field_load_failed", {
        field: t("save.modify.modify_save.player.prostitute_pays_player"),
      }),
      "error",
    );
    return;
  }
  if (riotModeState !== "ready" || !riotModeInput) {
    showEditorStatus(
      t("save.modify.modify_save.field_load_failed", {
        field: t("save.modify.modify_save.save_data.riot_mode"),
      }),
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

  await openSlotWindow(
    saveName,
    saveVersion,
    weatherTimerValue,
    germanVersionFlag,
    saveDataValues,
    tickTime,
    missionPack,
    gameSpeed,
    frameCounter,
    vehicleCameraView,
    onFootCameraView,
  );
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
