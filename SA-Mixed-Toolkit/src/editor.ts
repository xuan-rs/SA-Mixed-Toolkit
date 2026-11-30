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

export const EDITOR_CLOSED_EVENT = "save-editor-closed";

const FIELDS = [
  { selector: "#save-name-input", command: "save_modify_now_name" },
  { selector: "#save-version-input", command: "save_modify_now_version" },
] as const;

const MAX_WEALTH = 999_999_999;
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
const DEFAULT_MINUTE_LENGTH = 1000;
const MAX_MINUTE_LENGTH = 4_294_967_295;
const SLOT_WINDOW_LABEL = "save-slot-picker";

type StatCommand =
  | "get_wealth"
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
type TimeState = "loading" | "ready" | "failed";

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
let currentHour = 0;
let currentMinute = 0;
let currentWeekday = 1;
let currentMinuteLength = DEFAULT_MINUTE_LENGTH;
let currentTimeState: TimeState = "loading";
let weekdayState: TimeState = "loading";
let minuteLengthState: TimeState = "loading";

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

    updateTimeDisplay();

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
    if (!number || !meter || !fill) {
      return;
    }

    const min = 0;
    const max = Number(row.dataset.max ?? "100");
    number.max = String(max);

    const sync = (value: number): void => {
      const clamped = Math.min(max, Math.max(min, value));
      number.value = String(clamped);
      fill.style.width = `${(clamped / max) * 100}%`;
    };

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

function parseCurrentTimeValue(value: string): { hour: number; minute: number } | null {
  const match = /^(\d{1,2}):(\d{1,2})$/.exec(value.trim());
  if (!match) {
    return null;
  }

  const hour = Number(match[1]);
  const minute = Number(match[2]);
  if (hour < 0 || hour > 23 || minute < 0 || minute > 59) {
    return null;
  }

  return { hour, minute };
}

function clampTimeInput(input: HTMLInputElement | null, fallback: number): number {
  const min = Number(input?.dataset.min ?? "0");
  const max = Number(input?.dataset.max ?? "59");
  const digits = (input?.value ?? "").replace(/\D/g, "").slice(0, 2);
  const value = digits === "" ? fallback : Number(digits);
  const clamped = Math.min(max, Math.max(min, value));

  if (input) {
    input.value = padTimePart(clamped);
    input.placeholder = "";
  }

  return clamped;
}

function clampMinuteLengthInput(
  input: HTMLInputElement | null,
  fallback: number,
): number {
  const min = Number(input?.dataset.min ?? "1");
  const max = Number(input?.dataset.max ?? String(MAX_MINUTE_LENGTH));
  const digits = (input?.value ?? "").replace(/\D/g, "").slice(0, 10);
  const value = digits === "" ? fallback : Number(digits);
  const clamped = Math.min(max, Math.max(min, value));

  if (input) {
    input.value = String(clamped);
    input.placeholder = "";
  }

  return clamped;
}

function setupTimeControls(): void {
  const hourInput = document.querySelector<HTMLInputElement>("#time-hour-input");
  const minuteInput = document.querySelector<HTMLInputElement>("#time-minute-input");

  for (const input of [hourInput, minuteInput]) {
    if (!input) {
      continue;
    }

    input.addEventListener("input", () => {
      const max = Number(input.dataset.max ?? "59");
      const digits = input.value.replace(/\D/g, "").slice(0, 2);
      const normalized =
        digits.length === 2 && Number(digits) > max ? padTimePart(max) : digits;
      if (input.value !== normalized) {
        input.value = normalized;
      }
    });

    input.addEventListener("blur", () => {
      const value = clampTimeInput(input, 0);
      if (input === hourInput) {
        currentHour = value;
      } else if (input === minuteInput) {
        currentMinute = value;
      }
    });
  }

  const minuteLengthInput = document.querySelector<HTMLInputElement>(
    "#time-minute-length-input",
  );
  if (minuteLengthInput) {
    minuteLengthInput.addEventListener("input", () => {
      const digits = minuteLengthInput.value.replace(/\D/g, "").slice(0, 10);
      const normalized =
        digits === "" ? "" : String(Math.min(MAX_MINUTE_LENGTH, Number(digits)));
      if (minuteLengthInput.value !== normalized) {
        minuteLengthInput.value = normalized;
      }
    });

    minuteLengthInput.addEventListener("blur", () => {
      currentMinuteLength = clampMinuteLengthInput(
        minuteLengthInput,
        currentMinuteLength,
      );
    });
  }

  document
    .querySelector<HTMLButtonElement>("#time-weekday-prev")
    ?.addEventListener("click", () => {
      if (weekdayState !== "ready") {
        return;
      }
      currentWeekday = currentWeekday === 1 ? 7 : currentWeekday - 1;
      updateTimeDisplay();
    });

  document
    .querySelector<HTMLButtonElement>("#time-weekday-next")
    ?.addEventListener("click", () => {
      if (weekdayState !== "ready") {
        return;
      }
      currentWeekday = currentWeekday === 7 ? 1 : currentWeekday + 1;
      updateTimeDisplay();
    });
}

function syncTimeValuesFromInputs(): void {
  currentHour = clampTimeInput(
    document.querySelector<HTMLInputElement>("#time-hour-input"),
    currentHour,
  );
  currentMinute = clampTimeInput(
    document.querySelector<HTMLInputElement>("#time-minute-input"),
    currentMinute,
  );
  currentMinuteLength = clampMinuteLengthInput(
    document.querySelector<HTMLInputElement>("#time-minute-length-input"),
    currentMinuteLength,
  );
  updateTimeDisplay();
}

function updateTimeDisplay(): void {
  const hourInput = document.querySelector<HTMLInputElement>("#time-hour-input");
  const minuteInput = document.querySelector<HTMLInputElement>("#time-minute-input");
  const minuteLengthInput = document.querySelector<HTMLInputElement>(
    "#time-minute-length-input",
  );
  const weekdayValue = document.querySelector<HTMLElement>("#time-weekday-value");
  const weekdayPrev = document.querySelector<HTMLButtonElement>("#time-weekday-prev");
  const weekdayNext = document.querySelector<HTMLButtonElement>("#time-weekday-next");

  const timePlaceholder =
    currentTimeState === "failed"
      ? t("load_failed")
      : currentTimeState === "loading"
        ? t("loading")
        : "";

  if (hourInput) {
    hourInput.value = currentTimeState === "ready" ? padTimePart(currentHour) : "";
    hourInput.placeholder = timePlaceholder;
  }
  if (minuteInput) {
    minuteInput.value = currentTimeState === "ready" ? padTimePart(currentMinute) : "";
    minuteInput.placeholder = timePlaceholder;
  }
  if (minuteLengthInput) {
    minuteLengthInput.value =
      minuteLengthState === "ready" ? String(currentMinuteLength) : "";
    minuteLengthInput.placeholder =
      minuteLengthState === "failed" ? t("load_failed") : timePlaceholder;
  }
  if (weekdayValue) {
    weekdayValue.textContent =
      weekdayState === "ready"
        ? weekdayShortLabel(currentWeekday)
        : weekdayState === "failed"
          ? t("load_failed")
          : t("loading");
  }
  if (weekdayPrev) {
    weekdayPrev.disabled = weekdayState !== "ready";
  }
  if (weekdayNext) {
    weekdayNext.disabled = weekdayState !== "ready";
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
  currentTimeState = "loading";
  weekdayState = "loading";
  minuteLengthState = "loading";
  updateTimeDisplay();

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
        const value = await invoke<string | null>("get_current_time");
        if (currentRequest !== requestId) {
          return;
        }
        const parsed = value ? parseCurrentTimeValue(value) : null;
        if (!parsed) {
          throw new Error("Invalid get_current_time value");
        }

        currentHour = parsed.hour;
        currentMinute = parsed.minute;
        currentTimeState = "ready";
        updateTimeDisplay();
      } catch (error) {
        console.error("Failed to call get_current_time:", error);
        if (currentRequest === requestId) {
          currentTimeState = "failed";
          updateTimeDisplay();
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_weekday");
        if (currentRequest !== requestId) {
          return;
        }
        if (value === null || !Number.isInteger(value) || value < 1 || value > 7) {
          throw new Error("Invalid get_weekday value");
        }

        currentWeekday = value;
        weekdayState = "ready";
        updateTimeDisplay();
      } catch (error) {
        console.error("Failed to call get_weekday:", error);
        if (currentRequest === requestId) {
          weekdayState = "failed";
          updateTimeDisplay();
        }
      }
    })(),
  );

  requests.push(
    (async () => {
      try {
        const value = await invoke<number | null>("get_minute_length");
        if (currentRequest !== requestId) {
          return;
        }
        if (
          value === null ||
          !Number.isInteger(value) ||
          value < 1 ||
          value > MAX_MINUTE_LENGTH
        ) {
          throw new Error("Invalid get_minute_length value");
        }

        currentMinuteLength = value;
        minuteLengthState = "ready";
        updateTimeDisplay();
      } catch (error) {
        console.error("Failed to call get_minute_length:", error);
        if (currentRequest === requestId) {
          minuteLengthState = "failed";
          updateTimeDisplay();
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

    syncTimeValuesFromInputs();
    query.set("saveHour", String(currentHour));
    query.set("saveMinute", String(currentMinute));
    query.set("saveWeekday", String(currentWeekday));
    query.set("saveMinuteLength", String(currentMinuteLength));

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
  if (currentTimeState !== "ready") {
    showEditorStatus(
      t("save.modify.modify_save.time.now_load_failed"),
      "error",
    );
    return;
  }
  if (weekdayState !== "ready") {
    showEditorStatus(
      t("save.modify.modify_save.time.weekday_load_failed"),
      "error",
    );
    return;
  }
  if (minuteLengthState !== "ready") {
    showEditorStatus(
      t("save.modify.modify_save.time.minute_length_load_failed"),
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
