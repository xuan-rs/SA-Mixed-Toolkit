import { invoke } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SAVES_CHANGED_EVENT } from "./events";
import {
  applyTranslations,
  initI18n,
  onLocaleChange,
  t,
  tBackend,
} from "./i18n";
import { watchThemeChanges } from "./settings";

initI18n();
watchThemeChanges();

// Batch delete window: pick one or more saves and move them to the Recycle Bin.
// 批量删除窗口：勾选一个或多个存档，并将它们移到回收站。

interface SaveEntry {
  saveId: number;
  slot: number;
  name: string;
}

type StatusKind = "success" | "error";

const params = new URLSearchParams(window.location.search);
const rawSaveId = params.get("saveId");
const parsedSaveId =
  rawSaveId === null || rawSaveId === "" ? Number.NaN : Number(rawSaveId);
const initialSaveId =
  Number.isInteger(parsedSaveId) && parsedSaveId >= 0 ? parsedSaveId : null;

const list = document.querySelector<HTMLElement>("#delete-window-list");
const statusEl = document.querySelector<HTMLElement>("#delete-window-status");
const batchStart = document.querySelector<HTMLButtonElement>(
  "#delete-batch-start",
);
const selectAll = document.querySelector<HTMLInputElement>("#delete-select-all");
const selectAllLabel = document.querySelector<HTMLElement>(
  ".delete-window__select-all",
);
const selectedCount = document.querySelector<HTMLElement>(
  "#delete-selected-count",
);
const deleteButton = document.querySelector<HTMLButtonElement>("#delete-confirm");
const cancelButton = document.querySelector<HTMLButtonElement>("#delete-cancel");
const confirmDialog = document.querySelector<HTMLDialogElement>(
  "#delete-batch-confirm",
);
const confirmTitle = document.querySelector<HTMLElement>(
  "#delete-batch-confirm-title",
);
const confirmMessage = document.querySelector<HTMLElement>(
  "#delete-batch-confirm-message",
);

let saves: SaveEntry[] = [];
let selectedSaveIds = new Set<number>();
let busy = false;
let batchMode = false;
let statusTimer: number | undefined;
let pendingConfirmCount = 0;

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

async function closeWindow(): Promise<void> {
  try {
    await getCurrentWindow().close();
  } catch (error) {
    console.error("Failed to close delete window:", error);
  }
}

function hideStatus(): void {
  window.clearTimeout(statusTimer);
  statusTimer = undefined;

  if (!statusEl) {
    return;
  }

  statusEl.hidden = true;
  statusEl.textContent = "";
  statusEl.classList.remove(
    "is-visible",
    "delete-window__status--success",
    "delete-window__status--error",
  );
}

function showStatus(message: string, kind: StatusKind): void {
  if (!statusEl) {
    return;
  }

  window.clearTimeout(statusTimer);
  statusEl.hidden = false;
  statusEl.textContent = message;
  statusEl.classList.remove(
    "is-visible",
    "delete-window__status--success",
    "delete-window__status--error",
  );
  void statusEl.offsetWidth;
  statusEl.classList.add("is-visible", `delete-window__status--${kind}`);
  statusTimer = window.setTimeout(hideStatus, 4000);
}

function createPlaceholder(message: string, extraClass = ""): HTMLParagraphElement {
  const placeholder = document.createElement("p");
  placeholder.className = `delete-window__empty ${extraClass}`.trim();
  placeholder.textContent = message;
  return placeholder;
}

function renderPlaceholder(message: string, extraClass = ""): void {
  if (!list) {
    return;
  }

  list.replaceChildren(createPlaceholder(message, extraClass));
}

function renderBatchStart(): void {
  if (!batchStart) {
    return;
  }

  batchStart.textContent = batchMode
    ? t("save.modify.delete_window.cancel_batch")
    : t("save.modify.delete_window.batch_select");
  batchStart.disabled = busy || saves.length === 0;
}

function updateSelectionUi(): void {
  const total = saves.length;
  const chosen = selectedSaveIds.size;

  renderBatchStart();

  if (selectedCount) {
    selectedCount.textContent = t("save.modify.delete_window.selected", {
      count: chosen,
    });
  }
  if (deleteButton) {
    deleteButton.disabled = busy || chosen === 0;
  }
  if (selectAll) {
    selectAll.disabled = busy || total === 0;
    selectAll.checked = total > 0 && chosen === total;
    selectAll.indeterminate = chosen > 0 && chosen < total;
  }
  if (selectAllLabel) {
    selectAllLabel.hidden = !batchMode;
  }
}

function render(): void {
  if (!list) {
    return;
  }

  list.replaceChildren();

  if (saves.length === 0) {
    list.append(createPlaceholder(t("save.modify.delete_window.empty")));
    updateSelectionUi();
    return;
  }

  for (const entry of saves) {
    list.append(createSaveRow(entry));
  }

  updateSelectionUi();
}

function createSaveRow(entry: SaveEntry): HTMLLabelElement {
  const row = document.createElement("label");
  row.className = "delete-window__save";
  row.classList.toggle("is-selected", selectedSaveIds.has(entry.saveId));

  const checkbox = document.createElement("input");
  checkbox.type = "checkbox";
  checkbox.className = "delete-window__checkbox";
  checkbox.checked = selectedSaveIds.has(entry.saveId);
  checkbox.disabled = busy;
  checkbox.hidden = !batchMode;
  checkbox.tabIndex = batchMode ? 0 : -1;
  checkbox.dataset.saveId = String(entry.saveId);
  checkbox.setAttribute(
    "aria-label",
    t("save.modify.delete_window.select_save", { slot: entry.slot }),
  );

  checkbox.addEventListener("change", () => {
    if (!batchMode) {
      // Single mode replaces selection with at most one checked save.
      selectedSaveIds = checkbox.checked
        ? new Set([entry.saveId])
        : new Set();
    } else if (checkbox.checked) {
      selectedSaveIds.add(entry.saveId);
    } else {
      selectedSaveIds.delete(entry.saveId);
    }
    row.classList.toggle("is-selected", checkbox.checked);
    if (!batchMode && checkbox.checked) {
      // Clear other checked rows without rebuilding while the change commits.
      for (const other of list?.querySelectorAll<HTMLInputElement>(
        ".delete-window__checkbox",
      ) ?? []) {
        if (other === checkbox) {
          continue;
        }
        other.checked = false;
        other.closest(".delete-window__save")?.classList.remove("is-selected");
      }
    }
    updateSelectionUi();
  });

  const slotNumber = document.createElement("span");
  slotNumber.className = "delete-window__slot-number";
  slotNumber.textContent = String(entry.slot);

  const saveTitle = document.createElement("span");
  saveTitle.className = "delete-window__save-title";
  saveTitle.textContent = entry.name;

  row.append(checkbox, slotNumber, saveTitle);
  return row;
}

function normalizeSaveEntries(value: unknown): SaveEntry[] {
  if (!Array.isArray(value)) {
    return [];
  }

  const entries: SaveEntry[] = [];
  for (const item of value) {
    if (!item || typeof item !== "object") {
      continue;
    }
    const raw = item as Record<string, unknown>;
    if (
      typeof raw.saveId !== "number" ||
      !Number.isInteger(raw.saveId) ||
      raw.saveId < 0
    ) {
      continue;
    }
    entries.push({
      saveId: raw.saveId,
      slot:
        typeof raw.slot === "number" && Number.isInteger(raw.slot)
          ? raw.slot
          : raw.saveId + 1,
      name: typeof raw.name === "string" ? raw.name : "",
    });
  }

  entries.sort((a, b) => a.slot - b.slot);
  return entries;
}

async function fetchSaves(): Promise<SaveEntry[]> {
  const entries = await invoke<SaveEntry[]>("get_saves_name");
  return normalizeSaveEntries(entries);
}

async function loadSaves(): Promise<void> {
  renderPlaceholder(t("save.modify.delete_window.reading"));

  let loaded: SaveEntry[];
  try {
    loaded = await fetchSaves();
  } catch (error) {
    saves = [];
    selectedSaveIds = new Set();
    renderPlaceholder(
      t("save.modify.delete_window.read_failed", {
        error: tBackend(errorMessage(error)),
      }),
      "delete-window__empty--error",
    );
    updateSelectionUi();
    return;
  }

  saves = loaded;
  if (
    initialSaveId !== null &&
    saves.some((entry) => entry.saveId === initialSaveId)
  ) {
    selectedSaveIds.add(initialSaveId);
  }
  render();
}

function renderConfirmText(): void {
  if (confirmTitle) {
    confirmTitle.textContent = t("save.modify.delete_window.confirm_title", {
      count: pendingConfirmCount,
    });
  }
  if (confirmMessage) {
    confirmMessage.textContent = t("save.modify.delete_window.confirm_message", {
      count: pendingConfirmCount,
    });
  }
}

function requestConfirm(): void {
  if (busy) {
    return;
  }

  if (selectedSaveIds.size === 0) {
    showStatus(t("save.modify.delete_window.select_none"), "error");
    return;
  }

  if (!confirmDialog || !confirmTitle || !confirmMessage) {
    void runBatchDelete();
    return;
  }

  pendingConfirmCount = selectedSaveIds.size;
  renderConfirmText();
  confirmDialog.returnValue = "";

  confirmDialog.addEventListener(
    "close",
    () => {
      if (confirmDialog.returnValue === "delete") {
        void runBatchDelete();
      }
    },
    { once: true },
  );
  confirmDialog.showModal();
}

async function runBatchDelete(): Promise<void> {
  if (busy) {
    return;
  }

  const targets = saves
    .filter((entry) => selectedSaveIds.has(entry.saveId))
    .map((entry) => entry.saveId)
    .sort((a, b) => a - b);
  if (targets.length === 0) {
    return;
  }

  busy = true;
  hideStatus();
  render();

  const failedTargets: number[] = [];
  const failureMessages: string[] = [];
  let deletedCount = 0;

  // Delete sequentially: Windows recycle-bin operations share shell state.
  for (const saveId of targets) {
    try {
      const result = await invoke<string>("delete_save", { saveId });
      if (result !== "Ok") {
        failedTargets.push(saveId);
        failureMessages.push(tBackend(result));
      } else {
        deletedCount += 1;
        selectedSaveIds.delete(saveId);
      }
    } catch (error) {
      failedTargets.push(saveId);
      failureMessages.push(tBackend(errorMessage(error)));
    }
  }

  if (deletedCount > 0) {
    await emit(SAVES_CHANGED_EVENT);
  }

  if (failedTargets.length === 0) {
    await closeWindow();
    return;
  }

  // Reload remaining saves, keeping only still-valid failed targets checked.
  busy = false;
  selectedSaveIds = new Set(failedTargets);
  try {
    saves = await fetchSaves();
    const existing = new Set(saves.map((entry) => entry.saveId));
    selectedSaveIds = new Set(
      [...selectedSaveIds].filter((saveId) => existing.has(saveId)),
    );
  } catch {
    saves = saves.filter(
      (entry) =>
        !targets.includes(entry.saveId) || failedTargets.includes(entry.saveId),
    );
  }

  render();

  const firstError = failureMessages.find((message) => message) ?? "";
  const base = t("save.modify.delete_window.partial", {
    count: failedTargets.length,
  });
  showStatus(firstError ? `${base}：${firstError}` : base, "error");
}

batchStart?.addEventListener("click", () => {
  if (busy) {
    return;
  }

  batchMode = !batchMode;
  if (!batchMode) {
    // Leaving batch mode keeps at most one selection.
    const first = [...selectedSaveIds].sort((a, b) => a - b)[0];
    selectedSaveIds = first === undefined ? new Set() : new Set([first]);
  }

  render();
});

selectAll?.addEventListener("change", () => {
  if (selectAll.checked) {
    selectedSaveIds = new Set(saves.map((entry) => entry.saveId));
  } else {
    selectedSaveIds.clear();
  }
  render();
});

deleteButton?.addEventListener("click", () => requestConfirm());
cancelButton?.addEventListener("click", () => void closeWindow());

onLocaleChange(() => {
  applyTranslations();
  render();
  if (confirmDialog?.open) {
    renderConfirmText();
  }
});

void loadSaves();
