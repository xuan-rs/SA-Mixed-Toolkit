import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  SAVE_SLOT_APPLIED_EVENT,
  type SaveSlotAppliedPayload,
} from "./events";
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
  label: string;
  command: StatCommand;
  max: number;
  input: HTMLInputElement | null;
  loaded: boolean;
}

const STAT_FIELDS: StatField[] = ([
  { key: "Wealth", stat: "wealth", label: "金钱", command: "get_wealth", max: MAX_WEALTH },
  { key: "Health", stat: "health", label: "血条", command: "get_health", max: MAX_HEALTH_BAR },
  { key: "MaxHealth", stat: "max-health", label: "最大健康值", command: "get_max_health", max: MAX_HEALTH },
  { key: "Armor", stat: "armor", label: "盔甲值", command: "get_armor", max: MAX_ARMOR },
  { key: "Muscle", stat: "muscle", label: "肌肉值", command: "get_muscle", max: MAX_MUSCLE },
  { key: "Stamina", stat: "stamina", label: "耐力值", command: "get_stamina", max: MAX_STAMINA },
  { key: "Fat", stat: "fat", label: "肥胖值", command: "get_fat", max: MAX_FAT },
  { key: "LungCapacity", stat: "lung", label: "肺活量", command: "get_lung_capacity", max: MAX_LUNG_CAPACITY },
  { key: "Prestige", stat: "prestige", label: "威望", command: "get_prestige", max: MAX_PRESTIGE },
  { key: "SexAppeal", stat: "sex-appeal", label: "魅力", command: "get_sex_appeal", max: MAX_SEX_APPEAL },
  { key: "Gambling", stat: "gambling", label: "赌技", command: "get_gambling", max: MAX_GAMBLING },
  { key: "Driving", stat: "driving", label: "驾驶技能", command: "get_driving", max: MAX_DRIVING },
  { key: "Flying", stat: "flying", label: "飞行技能", command: "get_flying", max: MAX_FLYING },
  { key: "Motorcycle", stat: "motorcycle", label: "摩托技能", command: "get_motorcycle", max: MAX_MOTORCYCLE },
  { key: "Bicycle", stat: "bicycle", label: "自行车技能", command: "get_bicycle", max: MAX_BICYCLE },
] as const).map((field) => ({
  ...field,
  selector: `.editor__option-row[data-stat="${field.stat}"] .editor__option-number`,
  input: null,
  loaded: false,
}));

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
  }

  enhanceSelect(document.querySelector<HTMLSelectElement>("#save-version-input"));

  document
    .querySelector<HTMLButtonElement>("#editor-back")
    ?.addEventListener("click", closeEditor);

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

  void listen<SaveSlotAppliedPayload>(SAVE_SLOT_APPLIED_EVENT, ({ payload }) => {
    if (editor?.hidden) {
      return;
    }
    showEditorStatus(`已保存到槽位 ${payload.slot + 1}`, "success");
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
    control.placeholder = "读取中…";
    return;
  }

  const placeholder = control.options[0];
  if (placeholder) {
    placeholder.textContent = "读取中…";
    placeholder.hidden = false;
  }
  control.selectedIndex = 0;
  refreshEnhancedSelect(control);
}

function setControlLoadFailed(control: EditorControl): void {
  if (control instanceof HTMLInputElement) {
    control.value = "";
    control.placeholder = "读取失败";
    return;
  }

  const placeholder = control.options[0];
  if (placeholder) {
    placeholder.textContent = "读取失败";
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
    placeholder.textContent = value || "未知版本";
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
  field.input.placeholder = "读取中…";
}

function setStatLoadFailed(field: StatField): void {
  field.loaded = false;
  if (!field.input) {
    return;
  }

  field.input.value = "";
  field.input.placeholder = "读取失败";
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

  await Promise.all(requests);
}

function setSaveButtonBusy(busy: boolean, label?: string): void {
  if (!saveButton) {
    return;
  }

  saveButton.disabled = busy;
  saveButton.classList.toggle("is-saving", busy);
  saveButton.textContent = label ?? (busy ? "保存中…" : "保存");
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
  setSaveButtonBusy(true, "打开中…");
  hideEditorStatus();

  try {
    const existing = await WebviewWindow.getByLabel(SLOT_WINDOW_LABEL);
    if (existing) {
      await existing.close();
    }

    const query = new URLSearchParams({ saveName, saveVersion });
    for (const field of STAT_FIELDS) {
      query.set(`save${field.key}`, String(readStatValue(field)));
    }
    new WebviewWindow(SLOT_WINDOW_LABEL, {
      url: `slot-picker.html?${query.toString()}`,
      title: "选择保存槽位",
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
    showEditorStatus("存档标题不能为空", "error");
    return;
  }
  if (!saveVersion) {
    showEditorStatus("请选择存档版本", "error");
    return;
  }

  for (const field of STAT_FIELDS) {
    if (field.input && !field.loaded) {
      showEditorStatus(`${field.label}读取失败，无法保存`, "error");
      return;
    }
  }

  await openSlotWindow(saveName, saveVersion);
}

export function closeEditor(): void {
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
  selection.classList.add("is-entering");
  window.setTimeout(() => selection?.classList.remove("is-entering"), 280);
  document.dispatchEvent(new CustomEvent(EDITOR_CLOSED_EVENT));
}
