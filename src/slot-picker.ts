import { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  SAVES_CHANGED_EVENT,
  SAVE_SLOT_APPLIED_EVENT,
  type SaveSlotAppliedPayload,
} from "./events";
import { initI18n, onLocaleChange, t, tBackend } from "./i18n";
import { watchThemeChanges } from "./settings";
import { isFiniteFloat32, isGameSpeed } from "./float32";
import { parseSaveTimeState } from "./time-state";

initI18n();
watchThemeChanges();

const SLOT_COUNT = 8;
const MIN_MINUTE_LENGTH = 1;
const MAX_MINUTE_LENGTH = 4_294_967_295;
const MIN_WEATHER_ID = 0;
const MAX_WEATHER_ID = 22;
const FORCED_WEATHER_NONE = 65_535;
const MAX_INTERIOR_ID = 4_294_967_295;

function clampNumber(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

function isWeatherId(value: number): boolean {
  return (
    Number.isInteger(value) &&
    value >= MIN_WEATHER_ID &&
    value <= MAX_WEATHER_ID
  );
}

function isValidFloat32(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

function isWeatherTimer(value: number): boolean {
  return Number.isInteger(value) && value >= 0 && value <= 4_294_967_295;
}

function isUnsignedInteger(value: number, max: number): boolean {
  return Number.isInteger(value) && value >= 0 && value <= max;
}

const STAT_LIMITS = [
  { name: "saveWealth", max: 999_999_999 },
  { name: "saveDisplayedWealth", max: 999_999_999 },
  { name: "saveMaxChaos", max: 4_294_967_295 },
  { name: "saveMaxWantedLevel", max: 4_294_967_295 },
  { name: "saveIslandId", max: 3 },
  { name: "saveTimesCheated", max: 4_294_967_295 },
  { name: "saveHealth", max: 176 },
  { name: "saveMaxHealth", max: 1000 },
  { name: "saveArmor", max: 150 },
  { name: "saveMuscle", max: 1000 },
  { name: "saveStamina", max: 1000 },
  { name: "saveFat", max: 1000 },
  { name: "saveLungCapacity", max: 1000 },
  { name: "savePrestige", max: 1000 },
  { name: "saveSexAppeal", max: 1000 },
  { name: "saveGambling", max: 1000 },
  { name: "saveDriving", max: 1000 },
  { name: "saveFlying", max: 1000 },
  { name: "saveMotorcycle", max: 1000 },
  { name: "saveBicycle", max: 1000 },
] as const;

type SlotStatus = "success" | "error";

const params = new URLSearchParams(window.location.search);
const saveName = params.get("saveName") ?? "";
const saveVersion = params.get("saveVersion") ?? "";
const savePositionX = Number(params.get("savePositionX") ?? "NaN");
const savePositionY = Number(params.get("savePositionY") ?? "NaN");
const savePositionZ = Number(params.get("savePositionZ") ?? "NaN");
const saveInteriorId = Number(params.get("saveInteriorId") ?? "NaN");
const statValues: Record<string, number> = {};
for (const stat of STAT_LIMITS) {
  statValues[stat.name] = Number(params.get(stat.name) ?? "0");
}
const mode = params.get("mode") ?? "apply";
const sourceSaveId = Number(params.get("sourceSaveId") ?? "-1");
const isSourceMode = mode === "move" || mode === "copy";
const isCopyMode = mode === "copy";
const saveHour = clampNumber(Number(params.get("saveHour") ?? "0"), 0, 23);
const saveMinute = clampNumber(Number(params.get("saveMinute") ?? "0"), 0, 59);
const saveWeekday = clampNumber(Number(params.get("saveWeekday") ?? "1"), 1, 7);
const saveMinuteLength = clampNumber(
  Number(params.get("saveMinuteLength") ?? "1000"),
  MIN_MINUTE_LENGTH,
  MAX_MINUTE_LENGTH,
);
const saveTimeState = parseSaveTimeState(params.get("saveTimeState"));
const savePreviousWeather = Number(params.get("savePreviousWeather") ?? "0");
const saveCurrentWeather = Number(params.get("saveCurrentWeather") ?? "0");
const saveForcedWeather = Number(
  params.get("saveForcedWeather") ?? String(FORCED_WEATHER_NONE),
);
const saveWeatherTimer = Number(params.get("saveWeatherTimer") ?? "NaN");
const saveGermanVersionFlag = Number(
  params.get("saveGermanVersionFlag") ?? "NaN",
);
const saveOriginalInteriorColor = Number(
  params.get("saveOriginalInteriorColor") ?? "NaN",
);
const saveInteriorColorFlag = Number(
  params.get("saveInteriorColorFlag") ?? "NaN",
);
const saveChangedInteriorColor = Number(
  params.get("saveChangedInteriorColor") ?? "NaN",
);
const saveCensorshipFlag = Number(params.get("saveCensorshipFlag") ?? "NaN");
const saveMovieCameraHelp = Number(
  params.get("saveMovieCameraHelp") ?? "NaN",
);
const saveRiotMode = params.get("saveRiotMode") === "1";
const saveTickTime = Number(params.get("saveTickTime") ?? "NaN");
const saveMissionPack = Number(params.get("saveMissionPack") ?? "NaN");
const saveGameSpeed = Number(params.get("saveGameSpeed") ?? "NaN");
const saveFrameCounter = Number(params.get("saveFrameCounter") ?? "NaN");
const saveVehicleCameraView = Number(
  params.get("saveVehicleCameraView") ?? "NaN",
);
const saveOnFootCameraView = Number(
  params.get("saveOnFootCameraView") ?? "NaN",
);
const saveCheated = params.get("saveCheated") === "1";
const saveCarTheftHelpShown = params.get("saveCarTheftHelpShown") === "1";
const saveTaxiNitro = params.get("saveTaxiNitro") === "1";
const saveProstitutePaysPlayer =
  params.get("saveProstitutePaysPlayer") === "1";

const title = document.querySelector<HTMLElement>("#slot-window-title");
const subtitle = document.querySelector<HTMLElement>("#slot-window-subtitle");
const list = document.querySelector<HTMLElement>("#slot-window-list");
const status = document.querySelector<HTMLElement>("#slot-window-status");
const batchFooter = document.querySelector<HTMLElement>("#slot-window-batch");
const batchCount = document.querySelector<HTMLElement>(
  "#slot-window-batch-count",
);
const batchStart = document.querySelector<HTMLButtonElement>(
  "#slot-window-batch-start",
);
const batchSelectAll = document.querySelector<HTMLButtonElement>(
  "#slot-window-select-all",
);
const batchCopy = document.querySelector<HTMLButtonElement>("#slot-window-copy");
const copyConfirmDialog = document.querySelector<HTMLDialogElement>(
  "#slot-copy-confirm",
);
const copyConfirmTitle = document.querySelector<HTMLElement>(
  "#slot-copy-confirm-title",
);
const copyConfirmMessage = document.querySelector<HTMLElement>(
  "#slot-copy-confirm-message",
);
let statusTimer: number | undefined;
let saving = false;
let slotTitles: string[] = [];
let selectedTargets = new Set<number>();
let copyBatchMode = false;
let pendingCopyConfirm = { count: 0, slots: "" };

async function closeWindow(): Promise<void> {
  try {
    await getCurrentWindow().close();
  } catch (error) {
    console.error("Failed to close slot window:", error);
  }
}

function hideStatus(): void {
  window.clearTimeout(statusTimer);
  statusTimer = undefined;

  if (!status) {
    return;
  }

  status.hidden = true;
  status.textContent = "";
  status.classList.remove(
    "is-visible",
    "slot-window__status--success",
    "slot-window__status--error",
  );
}

function showStatus(message: string, kind: SlotStatus): void {
  if (!status) {
    return;
  }

  window.clearTimeout(statusTimer);
  status.hidden = false;
  status.textContent = message;
  status.classList.remove(
    "is-visible",
    "slot-window__status--success",
    "slot-window__status--error",
  );
  void status.offsetWidth;
  status.classList.add("is-visible", `slot-window__status--${kind}`);
  statusTimer = window.setTimeout(hideStatus, 4000);
}

function appendStatus(message: string): void {
  if (!list) {
    return;
  }

  const placeholder = document.createElement("p");
  placeholder.className = "slot-window__status-text";
  placeholder.textContent = message;
  list.replaceChildren(placeholder);
}

function createSlotButton(index: number, slotTitle: string): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "slot-window__slot";
  button.dataset.slot = String(index);

  const number = document.createElement("span");
  number.className = "slot-window__slot-number";
  number.textContent = t("save.modify.slot", { slot: index + 1 });

  const label = document.createElement("span");
  label.className = "slot-window__slot-title";
  label.textContent = slotTitle || t("save.modify.empty_slot");

  if (isSourceMode && index === sourceSaveId) {
    button.disabled = true;
    button.dataset.current = "true";
    label.textContent = `${label.textContent}${t("save.modify.current_slot_suffix")}`;
  }
  button.disabled = button.disabled || saving;

  button.append(number, label);

  if (isCopyMode && copyBatchMode) {
    button.classList.add("slot-window__slot--copy");
    const pressed = selectedTargets.has(index);
    button.classList.toggle("is-selected", pressed);
    button.setAttribute("aria-pressed", String(pressed));

    const check = document.createElement("span");
    check.className = "slot-window__slot-check";
    check.setAttribute("aria-hidden", "true");
    button.append(check);

    button.addEventListener("click", () => toggleTarget(index));
  } else {
    button.addEventListener("click", () => void applySlot(index));
  }

  return button;
}

function renderSlots(titles: string[]): void {
  if (!list) {
    return;
  }

  slotTitles = titles;
  list.replaceChildren();
  for (let index = 0; index < SLOT_COUNT; index += 1) {
    list.append(createSlotButton(index, titles[index] ?? ""));
  }

  renderBatchFooter();
}

function copyTargets(): number[] {
  const targets: number[] = [];
  for (let index = 0; index < SLOT_COUNT; index += 1) {
    if (isSourceMode && index === sourceSaveId) {
      continue;
    }
    targets.push(index);
  }
  return targets;
}

function toggleTarget(index: number): void {
  if (saving || !(isCopyMode && copyBatchMode)) {
    return;
  }
  if (isSourceMode && index === sourceSaveId) {
    return;
  }

  if (selectedTargets.has(index)) {
    selectedTargets.delete(index);
  } else {
    selectedTargets.add(index);
  }

  renderSlots(slotTitles);
}

function allTargetsSelected(): boolean {
  const targets = copyTargets();
  return targets.length > 0 && targets.every((id) => selectedTargets.has(id));
}

function renderBatchStart(): void {
  if (!batchStart) {
    return;
  }

  batchStart.hidden = !isCopyMode;
  batchStart.disabled = saving;
  batchStart.textContent = copyBatchMode
    ? t("save.modify.slot_picker.cancel_batch")
    : t("save.modify.slot_picker.batch_select");
}

function renderBatchFooter(): void {
  renderBatchStart();

  if (!batchFooter) {
    return;
  }

  const batchActive = isCopyMode && copyBatchMode;
  batchFooter.hidden = !batchActive;
  if (!batchActive) {
    return;
  }

  const targets = copyTargets();
  // Drop stale selections (e.g. source slot), keeping checked state consistent.
  for (const id of [...selectedTargets]) {
    if (!targets.includes(id)) {
      selectedTargets.delete(id);
    }
  }

  const count = selectedTargets.size;

  if (batchCount) {
    batchCount.textContent = t("save.modify.slot_picker.selected", { count });
  }
  if (batchCopy) {
    batchCopy.disabled = saving || count === 0;
  }
  if (batchSelectAll) {
    const allSelected = allTargetsSelected();
    batchSelectAll.disabled = saving || targets.length === 0;
    batchSelectAll.textContent = allSelected
      ? t("save.modify.slot_picker.clear_all")
      : t("save.modify.slot_picker.select_all");
  }
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function renderCopyConfirmText(): void {
  if (copyConfirmTitle) {
    copyConfirmTitle.textContent = t(
      "save.modify.slot_picker.copy_confirm_title",
      { count: pendingCopyConfirm.count },
    );
  }
  if (copyConfirmMessage) {
    copyConfirmMessage.textContent = t(
      "save.modify.slot_picker.copy_confirm_message",
      pendingCopyConfirm,
    );
  }
}

function requestCopyBatch(): void {
  if (saving || !(isCopyMode && copyBatchMode)) {
    return;
  }

  if (selectedTargets.size === 0) {
    showStatus(t("save.modify.slot_picker.copy_none"), "error");
    return;
  }

  const chosen = [...selectedTargets].sort((a, b) => a - b);
  const count = chosen.length;
  const slots = chosen.map((id) => id + 1).join(", ");

  if (!copyConfirmDialog || !copyConfirmTitle || !copyConfirmMessage) {
    void applyCopyBatch(chosen);
    return;
  }

  pendingCopyConfirm = { count, slots };
  renderCopyConfirmText();
  copyConfirmDialog.returnValue = "";

  copyConfirmDialog.addEventListener(
    "close",
    () => {
      if (copyConfirmDialog.returnValue === "confirm") {
        void applyCopyBatch(chosen);
      }
    },
    { once: true },
  );
  copyConfirmDialog.showModal();
}

async function applyCopyBatch(targets: number[]): Promise<void> {
  if (saving || targets.length === 0) {
    return;
  }

  saving = true;
  hideStatus();
  renderSlots(slotTitles);
  setSlotButtonsDisabled(true);

  let copiedCount = 0;
  const failedTargets: number[] = [];
  const failureMessages: string[] = [];

  // Copy sequentially; each call replaces any existing target-slot contents.
  for (const targetSlot of targets) {
    try {
      const result = await invoke<string>("copy_save", {
        sourceSaveId,
        targetSlot,
      });
      if (result !== "Ok") {
        failedTargets.push(targetSlot);
        failureMessages.push(tBackend(result));
      } else {
        copiedCount += 1;
      }
    } catch (error) {
      failedTargets.push(targetSlot);
      failureMessages.push(tBackend(errorMessage(error)));
    }
  }

  if (copiedCount > 0) {
    await emit(SAVES_CHANGED_EVENT);
  }

  if (failedTargets.length === 0) {
    await closeWindow();
    return;
  }

  saving = false;
  selectedTargets = new Set(failedTargets);
  renderSlots(slotTitles);
  setSlotButtonsDisabled(false);

  const firstError = failureMessages.find((message) => message) ?? "";
  const base = t("save.modify.slot_picker.copy_partial", {
    count: failedTargets.length,
  });
  showStatus(firstError ? `${base}：${firstError}` : base, "error");
}

batchStart?.addEventListener("click", () => {
  if (saving || !isCopyMode) {
    return;
  }

  copyBatchMode = !copyBatchMode;
  if (!copyBatchMode) {
    // Leaving batch mode keeps at most one selection.
    const first = [...selectedTargets].sort((a, b) => a - b)[0];
    selectedTargets = first === undefined ? new Set() : new Set([first]);
  }

  applyModeText();
  renderSlots(slotTitles);
});

batchSelectAll?.addEventListener("click", () => {
  if (allTargetsSelected()) {
    selectedTargets.clear();
  } else {
    selectedTargets = new Set(copyTargets());
  }
  renderSlots(slotTitles);
});

batchCopy?.addEventListener("click", () => requestCopyBatch());

function setSlotButtonsDisabled(disabled: boolean): void {
  for (const button of list?.querySelectorAll<HTMLButtonElement>(
    ".slot-window__slot",
  ) ?? []) {
    button.disabled = disabled || button.dataset.current === "true";
  }
}

async function applySlot(targetSlot: number): Promise<void> {
  if (saving) {
    return;
  }

  saving = true;
  hideStatus();
  setSlotButtonsDisabled(true);

  try {
    const result =
      mode === "move"
        ? await invoke<string>("move_save", { sourceSaveId, targetSlot })
        : mode === "copy"
          ? await invoke<string>("copy_save", { sourceSaveId, targetSlot })
          : await invoke<string>("save_modify_apply", {
              saveName,
              saveVersion,
              saveInteriorId,
              ...statValues,
              savePositionX,
              savePositionY,
              savePositionZ,
              saveTimeState,
              saveHour,
              saveMinute,
              saveWeekday,
              saveMinuteLength,
              savePreviousWeather,
              saveCurrentWeather,
              saveForcedWeather,
              saveWeatherTimer,
              saveGermanVersionFlag,
              saveOriginalInteriorColor,
              saveInteriorColorFlag,
              saveChangedInteriorColor,
              saveCensorshipFlag,
              saveMovieCameraHelp,
              saveRiotMode,
              saveTickTime,
              saveMissionPack,
              saveGameSpeed,
              saveFrameCounter,
              saveVehicleCameraView,
              saveOnFootCameraView,
              saveCheated,
              saveCarTheftHelpShown,
              saveTaxiNitro,
              saveProstitutePaysPlayer,
              targetSlot,
            });
    if (result !== "Ok") {
      showStatus(tBackend(result), "error");
      return;
    }

    if (isSourceMode) {
      await emit(SAVES_CHANGED_EVENT);
    } else {
      const payload: SaveSlotAppliedPayload = { slot: targetSlot };
      await emit(SAVE_SLOT_APPLIED_EVENT, payload);
    }
    await closeWindow();
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showStatus(detail, "error");
  } finally {
    saving = false;
    setSlotButtonsDisabled(false);
  }
}

async function loadSlots(): Promise<void> {
  if (isSourceMode) {
    if (!Number.isInteger(sourceSaveId) || sourceSaveId < 0 || sourceSaveId >= SLOT_COUNT) {
      showStatus(t("save.modify.slot_picker.missing_source"), "error");
      return;
    }
  } else if (
    !saveName.trim() ||
    !saveVersion ||
    !isValidFloat32(savePositionX) ||
    !isValidFloat32(savePositionY) ||
    !isValidFloat32(savePositionZ) ||
    !Number.isInteger(saveInteriorId) ||
    saveInteriorId < 0 ||
    saveInteriorId > MAX_INTERIOR_ID ||
    !isFiniteFloat32(saveTickTime) ||
    !isGameSpeed(saveGameSpeed) ||
    !Number.isInteger(saveFrameCounter) ||
    saveFrameCounter < 0 ||
    saveFrameCounter > 4_294_967_295 ||
    !Number.isInteger(saveVehicleCameraView) ||
    saveVehicleCameraView < 0 ||
    saveVehicleCameraView > 4 ||
    !Number.isInteger(saveOnFootCameraView) ||
    saveOnFootCameraView < 1 ||
    saveOnFootCameraView > 4 ||
    !saveTimeState ||
    STAT_LIMITS.some((stat) => {
      const value = statValues[stat.name];
      return !Number.isInteger(value) || value < 0 || value > stat.max;
    }) ||
    !Number.isInteger(saveHour) ||
    !Number.isInteger(saveMinute) ||
    !Number.isInteger(saveWeekday) ||
    !Number.isInteger(saveMinuteLength) ||
    saveHour < 0 ||
    saveHour > 23 ||
    saveMinute < 0 ||
    saveMinute > 59 ||
    saveWeekday < 1 ||
    saveWeekday > 7 ||
    saveMinuteLength < MIN_MINUTE_LENGTH ||
    saveMinuteLength > MAX_MINUTE_LENGTH ||
    !isWeatherId(savePreviousWeather) ||
    !isWeatherId(saveCurrentWeather) ||
    !isWeatherTimer(saveWeatherTimer) ||
    ![0, 1].includes(saveGermanVersionFlag) ||
    !isUnsignedInteger(saveOriginalInteriorColor, 4_294_967_295) ||
    !isUnsignedInteger(saveInteriorColorFlag, 255) ||
    !isUnsignedInteger(saveChangedInteriorColor, 4_294_967_295) ||
    !isUnsignedInteger(saveCensorshipFlag, 255) ||
    !isUnsignedInteger(saveMovieCameraHelp, 255) ||
    !Number.isInteger(saveMissionPack) ||
    saveMissionPack < 0 ||
    saveMissionPack > 255 ||
    !(
      isWeatherId(saveForcedWeather) ||
      saveForcedWeather === FORCED_WEATHER_NONE
    )
  ) {
    showStatus(t("save.modify.slot_picker.missing_save"), "error");
    return;
  }

  appendStatus(t("save.modify.slot_picker.reading"));
  try {
    const titles = await invoke<string[]>("get_save_slots");
    renderSlots(Array.isArray(titles) ? titles : []);
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showStatus(detail, "error");
  }
}

function applyModeText(): void {
  if (mode === "move") {
    if (title) {
      title.textContent = t("save.modify.move_window_title");
    }
    if (subtitle) {
      subtitle.textContent = t("save.modify.slot_picker.move_subtitle");
    }
  } else if (mode === "copy") {
    if (title) {
      title.textContent = t("save.modify.copy_window_title");
    }
    if (subtitle) {
      subtitle.textContent = copyBatchMode
        ? t("save.modify.slot_picker.copy_batch_subtitle")
        : t("save.modify.slot_picker.copy_subtitle");
    }
  }
}

onLocaleChange(() => {
  applyModeText();
  renderSlots(slotTitles);
  setSlotButtonsDisabled(saving);
  renderBatchFooter();
  if (copyConfirmDialog?.open) {
    renderCopyConfirmText();
  }

  const placeholder = list?.querySelector<HTMLElement>(
    ".slot-window__status-text",
  );
  if (placeholder) {
    placeholder.textContent = t("save.modify.slot_picker.reading");
  }
});

applyModeText();
void loadSlots();
