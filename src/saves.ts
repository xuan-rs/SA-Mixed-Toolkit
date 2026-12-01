import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { EDITOR_CLOSED_EVENT, showEditor } from "./editor";
import { SAVES_CHANGED_EVENT } from "./events";
import { locale, onLocaleChange, t, tBackend } from "./i18n";

type SavesStatus = "loading" | "ready" | "error";

interface SaveEntry {
  saveId: number;
  slot: number;
  name: string;
}

interface SavesState {
  entries: SaveEntry[];
  selected: number | null;
  status: SavesStatus;
  error: string;
}

const state: SavesState = {
  entries: [],
  selected: null,
  status: "loading",
  error: "",
};

let requestId = 0;
let savesLoaded = false;
let savesNeedRefresh = false;
let savesLoadPromise: Promise<void> | null = null;
let moveWindowOpening = false;
const SLOT_WINDOW_LABEL = "save-slot-picker";
let errorHideTimer: number | undefined;
let errorFadeTimer: number | undefined;
let errorExitCleanup: (() => void) | undefined;

const ERROR_VISIBLE_MS = 4000;
const ERROR_EXIT_MS = 420;

const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
let hoverSpin: Animation | undefined;
let hoverExit: Animation | undefined;

export function setupSaves(): void {
  const refreshButton = document.querySelector<HTMLButtonElement>("#saves-refresh");

  refreshButton?.addEventListener("pointerenter", () => startHoverSpin(refreshButton));
  refreshButton?.addEventListener("pointerleave", () => endHoverSpin(refreshButton));
  refreshButton?.addEventListener("click", () => void loadSaves());

  document.addEventListener(EDITOR_CLOSED_EVENT, () => {
    clearSelection();
    void loadSaves();
  });

  onLocaleChange(() => {
    void loadSaves();
  });

  if ("__TAURI_INTERNALS__" in window) {
    void listen(SAVES_CHANGED_EVENT, () => {
      if (document.querySelector<HTMLElement>("#content")?.hidden) {
        savesNeedRefresh = true;
      } else {
        void loadSaves();
      }
    }).catch((error) => console.error("Failed to listen for saves changes:", error));
  }
}

export function ensureSavesLoaded(): Promise<void> {
  if (savesLoaded && !savesNeedRefresh) {
    return Promise.resolve();
  }
  if (!savesLoadPromise) {
    savesLoadPromise = loadSaves().finally(() => {
      savesLoadPromise = null;
    });
  }
  return savesLoadPromise;
}

function refreshIcon(button: HTMLButtonElement): HTMLElement | null {
  return button.querySelector<HTMLElement>(".content__refresh-icon");
}

function currentRotation(element: HTMLElement): number {
  const transform = window.getComputedStyle(element).transform;
  const values = transform.match(/matrix\(([^)]+)\)/)?.[1].split(",").map(Number);
  if (!values || values.length < 2) {
    return 0;
  }

  const angle = (Math.atan2(values[1], values[0]) * 180) / Math.PI;
  return angle < 0 ? angle + 360 : angle;
}

function cancelHoverSpin(): void {
  hoverExit?.cancel();
  hoverSpin?.cancel();
  hoverExit = undefined;
  hoverSpin = undefined;
}

function startHoverSpin(button: HTMLButtonElement): void {
  const icon = refreshIcon(button);
  if (!icon || reducedMotion.matches || button.disabled || button.classList.contains("is-refreshing")) {
    return;
  }

  const angle = currentRotation(icon);
  hoverExit?.cancel();
  hoverExit = undefined;
  if (hoverSpin) {
    return;
  }

  hoverSpin = icon.animate(
    [
      { transform: `rotate(${angle}deg) scale(1)` },
      { transform: `rotate(${angle + 180}deg) scale(1.12)`, offset: 0.5 },
      { transform: `rotate(${angle + 360}deg) scale(1)` },
    ],
    { duration: 600, iterations: 1, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)", fill: "forwards" },
  );
}

function endHoverSpin(button: HTMLButtonElement): void {
  const icon = refreshIcon(button);
  if (!icon || !hoverSpin) {
    return;
  }

  const angle = currentRotation(icon);
  const target = Math.floor(angle / 360) * 360 + 360;
  hoverSpin.cancel();
  hoverSpin = undefined;

  hoverExit = icon.animate(
    [
      { transform: `rotate(${angle}deg) scale(1)` },
      { transform: `rotate(${angle + 180}deg) scale(1.12)`, offset: 0.5 },
      { transform: `rotate(${target}deg) scale(1)` },
    ],
    { duration: 400, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)", fill: "forwards" },
  );
  hoverExit.onfinish = () => {
    hoverExit?.cancel();
    hoverExit = undefined;
  };
}

function setRefreshing(button: HTMLButtonElement | null, refreshing: boolean): void {
  if (refreshing) {
    cancelHoverSpin();
  }

  button?.classList.toggle("is-refreshing", refreshing);
  if (button) {
    button.disabled = refreshing;
    if (!refreshing && button.matches(":hover")) {
      startHoverSpin(button);
    }
  }
}

export async function loadSaves(): Promise<void> {
  const root = document.querySelector<HTMLElement>("#saves-root");
  if (!root) {
    return;
  }

  const refreshButton = document.querySelector<HTMLButtonElement>("#saves-refresh");
  const currentRequest = ++requestId;
  state.status = "loading";
  state.error = "";
  setBackendError(null);
  render(root);
  setRefreshing(refreshButton, true);

  try {
    const entries = await invoke<SaveEntry[]>("get_saves_name");
    if (currentRequest !== requestId) {
      return;
    }

    state.entries = Array.isArray(entries) ? entries : [];
    state.status = "ready";
    savesLoaded = true;
    savesNeedRefresh = false;
    if (
      state.selected !== null &&
      !state.entries.some((entry) => entry.saveId === state.selected)
    ) {
      state.selected = null;
    }
  } catch (error) {
    if (currentRequest !== requestId) {
      return;
    }

    state.entries = [];
    state.status = "error";
    savesLoaded = false;
    const detail = error instanceof Error ? error.message : String(error);
    const hint =
      "__TAURI_INTERNALS__" in window
        ? ""
        : t("save.modify.saves.plain_delete_hint");
    state.error = `${detail}${hint}`;
  } finally {
    if (currentRequest === requestId) {
      setRefreshing(refreshButton, false);
    }
  }

  render(root);
}

function render(root: HTMLElement): void {
  root.replaceChildren();

  if (state.status === "loading") {
    root.append(createStatus(t("save.modify.saves.reading")));
    return;
  }

  if (state.status === "error") {
    const status = createStatus(
      t("save.modify.saves.read_failed", { error: state.error }),
    );
    status.classList.add("saves__status--error");
    root.append(status);
    return;
  }

  if (state.entries.length === 0) {
    root.append(createStatus(t("save.modify.saves.empty")));
    return;
  }

  const list = document.createElement("ul");
  list.className = "saves__list";

  state.entries.forEach((entry, index) => {
    const item = createSaveItem(entry, list);
    item.style.setProperty("--row-index", String(index));
    list.append(item);
  });

  root.append(list);
}

function createStatus(text: string): HTMLParagraphElement {
  const status = document.createElement("p");
  status.className = "saves__status";
  status.textContent = text;
  return status;
}

function createSaveItem(entry: SaveEntry, list: HTMLUListElement): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "saves__item";

  const card = document.createElement("div");
  card.className = "saves__button";
  card.dataset.saveId = String(entry.saveId);
  card.classList.toggle("is-selected", state.selected === entry.saveId);

  const open = document.createElement("button");
  open.type = "button";
  open.className = "saves__open";
  open.dataset.saveId = String(entry.saveId);
  open.setAttribute(
    "aria-label",
    t("save.modify.open_slot", { slot: entry.slot }),
  );
  open.setAttribute("aria-pressed", String(state.selected === entry.saveId));

  const slotNumber = document.createElement("span");
  slotNumber.className = "saves__slot-number";
  slotNumber.textContent = String(entry.slot);

  const label = document.createElement("span");
  label.className = "saves__label";
  label.textContent = entry.name;

  open.append(slotNumber, label);
  open.addEventListener("click", () => {
    select(entry.saveId, list);
    void openSave(entry.saveId);
  });

  // Keep the actions inside the save card while avoiding nested buttons.
  const actions = document.createElement("div");
  actions.className = "saves__actions";
  actions.append(
    createActionButton(t("save.modify.move"), "saves__action--move", () =>
      void openTransferWindow("move", entry.saveId),
    ),
    createActionButton(t("save.modify.copy"), "saves__action--copy", () =>
      void openTransferWindow("copy", entry.saveId),
    ),
    createActionButton(t("save.modify.delete"), "saves__action--delete", () =>
      void deleteSave(entry),
    ),
  );

  card.append(open, actions);
  item.append(card);
  return item;
}

function createActionButton(
  text: string,
  variant: string,
  onClick: (button: HTMLButtonElement) => void,
): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = `saves__action ${variant}`;
  button.textContent = text;
  button.addEventListener("click", () => onClick(button));
  return button;
}

async function deleteSave(entry: SaveEntry): Promise<void> {
  try {
    if (!(await confirmDeleteSave(entry))) {
      return;
    }

    setBackendError(null);
    const result = await invoke<string>("delete_save", { saveId: entry.saveId });
    if (result !== "Ok") {
      setBackendError(tBackend(result));
      return;
    }

    if (state.selected === entry.saveId) {
      state.selected = null;
    }
    await loadSaves();
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    setBackendError(detail);
  }
}

function confirmDeleteSave(entry: SaveEntry): Promise<boolean> {
  const dialog = document.querySelector<HTMLDialogElement>(
    "#delete-confirm-dialog",
  );
  const title = dialog?.querySelector<HTMLElement>("#delete-confirm-title");
  const message = dialog?.querySelector<HTMLElement>("#delete-confirm-message");

  if (!dialog || !title || !message) {
    throw new Error("Delete confirmation dialog is unavailable");
  }

  title.textContent = t("save.modify.delete_confirm_title");
  message.textContent = t("save.modify.delete_confirm", { slot: entry.slot });
  dialog.returnValue = "";

  return new Promise((resolve) => {
    dialog.addEventListener(
      "close",
      () => resolve(dialog.returnValue === "delete"),
      { once: true },
    );
    dialog.showModal();
  });
}

async function openTransferWindow(
  mode: "move" | "copy",
  saveId: number,
): Promise<void> {
  if (moveWindowOpening) {
    return;
  }

  moveWindowOpening = true;
  setBackendError(null);

  try {
    const existing = await WebviewWindow.getByLabel(SLOT_WINDOW_LABEL);
    if (existing) {
      await existing.close();
    }

    const query = new URLSearchParams({
      mode,
      sourceSaveId: String(saveId),
      lang: locale(),
    });
    new WebviewWindow(SLOT_WINDOW_LABEL, {
      url: `slot-picker.html?${query.toString()}`,
      title:
        mode === "move"
          ? t("save.modify.move_window_title")
          : t("save.modify.copy_window_title"),
      width: 560,
      height: 430,
      resizable: false,
      center: true,
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    setBackendError(detail);
  } finally {
    moveWindowOpening = false;
  }
}

function select(saveId: number, list: HTMLUListElement): void {
  state.selected = saveId;

  for (const open of list.querySelectorAll<HTMLButtonElement>(".saves__open")) {
    const isSelected = Number(open.dataset.saveId) === saveId;
    open.closest(".saves__button")?.classList.toggle("is-selected", isSelected);
    open.setAttribute("aria-pressed", String(isSelected));
  }
}

function clearSelection(): void {
  state.selected = null;

  for (const open of document.querySelectorAll<HTMLButtonElement>(
    "#saves-root .saves__open",
  )) {
    open.closest(".saves__button")?.classList.remove("is-selected");
    open.setAttribute("aria-pressed", "false");
  }
}

function cancelErrorTimers(): void {
  window.clearTimeout(errorHideTimer);
  window.clearTimeout(errorFadeTimer);
  errorExitCleanup?.();
  errorExitCleanup = undefined;
}

function hideBackendError(element: HTMLElement): void {
  cancelErrorTimers();

  if (element.hidden) {
    element.textContent = "";
    return;
  }

  element.classList.remove("is-visible");
  element.classList.add("is-leaving");

  const finish = (): void => {
    window.clearTimeout(errorFadeTimer);
    errorExitCleanup?.();
    errorExitCleanup = undefined;
    element.hidden = true;
    element.classList.remove("is-leaving");
    element.textContent = "";
  };

  const onAnimationEnd = (event: AnimationEvent): void => {
    if (event.animationName === "error-toast-out") {
      finish();
    }
  };

  element.addEventListener("animationend", onAnimationEnd);
  errorExitCleanup = () => element.removeEventListener("animationend", onAnimationEnd);
  errorFadeTimer = window.setTimeout(finish, ERROR_EXIT_MS + 120);
}

function setBackendError(message: string | null): void {
  const element = document.querySelector<HTMLElement>("#save-backend-error");
  if (!element) {
    return;
  }

  if (!message) {
    hideBackendError(element);
    return;
  }

  cancelErrorTimers();
  element.classList.remove("is-leaving");
  element.textContent = message;
  element.hidden = false;
  void element.offsetWidth;
  element.classList.add("is-visible");
  errorHideTimer = window.setTimeout(
    () => hideBackendError(element),
    ERROR_VISIBLE_MS,
  );
}

async function openSave(saveId: number): Promise<void> {
  try {
    const result = await invoke<string>("save_modify", { saveId });
    if (result !== "Ok") {
      clearSelection();
      setBackendError(tBackend(result));
      return;
    }

    setBackendError(null);
    await showEditor();
  } catch (error) {
    clearSelection();
    const detail = error instanceof Error ? error.message : String(error);
    setBackendError(detail);
  }
}
