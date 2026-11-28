import { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  SAVES_CHANGED_EVENT,
  SAVE_SLOT_APPLIED_EVENT,
  type SaveSlotAppliedPayload,
} from "./events";
import { watchThemeChanges } from "./settings";

watchThemeChanges();

const SLOT_COUNT = 8;

const STAT_LIMITS = [
  { name: "saveWealth", max: 999_999_999 },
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
const statValues: Record<string, number> = {};
for (const stat of STAT_LIMITS) {
  statValues[stat.name] = Number(params.get(stat.name) ?? "0");
}
const mode = params.get("mode") ?? "apply";
const sourceSaveId = Number(params.get("sourceSaveId") ?? "-1");
const isSourceMode = mode === "move" || mode === "copy";

const title = document.querySelector<HTMLElement>("#slot-window-title");
const subtitle = document.querySelector<HTMLElement>("#slot-window-subtitle");
const list = document.querySelector<HTMLElement>("#slot-window-list");
const status = document.querySelector<HTMLElement>("#slot-window-status");
let statusTimer: number | undefined;
let saving = false;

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
  number.textContent = `槽位 ${index + 1}`;

  const label = document.createElement("span");
  label.className = "slot-window__slot-title";
  label.textContent = slotTitle || "空槽位";

  if (isSourceMode && index === sourceSaveId) {
    button.disabled = true;
    button.dataset.current = "true";
    label.textContent = `${label.textContent}（当前槽位）`;
  }

  button.append(number, label);
  button.addEventListener("click", () => void applySlot(index));
  return button;
}

function renderSlots(titles: string[]): void {
  if (!list) {
    return;
  }

  list.replaceChildren();
  for (let index = 0; index < SLOT_COUNT; index += 1) {
    list.append(createSlotButton(index, titles[index] ?? ""));
  }
}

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
              ...statValues,
              targetSlot,
            });
    if (result !== "Ok") {
      showStatus(result, "error");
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
      showStatus("缺少源槽位信息，请从主窗口重新打开。", "error");
      return;
    }
  } else if (
    !saveName.trim() ||
    !saveVersion ||
    STAT_LIMITS.some((stat) => {
      const value = statValues[stat.name];
      return !Number.isInteger(value) || value < 0 || value > stat.max;
    })
  ) {
    showStatus("缺少存档信息，请从主窗口重新打开。", "error");
    return;
  }

  appendStatus("正在读取槽位…");
  try {
    const titles = await invoke<string[]>("get_save_slots");
    renderSlots(Array.isArray(titles) ? titles : []);
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showStatus(detail, "error");
  }
}

document
  .querySelector<HTMLButtonElement>("#slot-window-close")
  ?.addEventListener("click", () => void closeWindow());

if (mode === "move") {
  if (title) {
    title.textContent = "移动存档";
  }
  if (subtitle) {
    subtitle.textContent = "点击目标槽位移动存档（会覆盖目标槽位）";
  }
} else if (mode === "copy") {
  if (title) {
    title.textContent = "复制存档";
  }
  if (subtitle) {
    subtitle.textContent = "点击目标槽位复制存档（会覆盖目标槽位）";
  }
}

void loadSlots();
