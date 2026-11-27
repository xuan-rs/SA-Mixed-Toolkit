import { invoke } from "@tauri-apps/api/core";
import { EDITOR_CLOSED_EVENT, showEditor } from "./editor";

type SavesStatus = "loading" | "ready" | "error";

interface SavesState {
  names: string[];
  selected: string | null;
  status: SavesStatus;
  error: string;
}

const state: SavesState = {
  names: [],
  selected: null,
  status: "loading",
  error: "",
};

let requestId = 0;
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

  document.addEventListener(EDITOR_CLOSED_EVENT, () => void loadSaves());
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
    const names = await invoke<string[]>("get_saves_name");
    if (currentRequest !== requestId) {
      return;
    }

    state.names = Array.isArray(names) ? names : [];
    state.status = "ready";
    if (state.selected !== null && !state.names.includes(state.selected)) {
      state.selected = null;
    }
  } catch (error) {
    if (currentRequest !== requestId) {
      return;
    }

    state.names = [];
    state.status = "error";
    const detail = error instanceof Error ? error.message : String(error);
    const hint = "__TAURI_INTERNALS__" in window ? "" : "（当前不在 Tauri 环境中）";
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
    root.append(createStatus("正在读取存档…"));
    return;
  }

  if (state.status === "error") {
    const status = createStatus(`读取存档失败：${state.error}`);
    status.classList.add("saves__status--error");
    root.append(status);
    return;
  }

  if (state.names.length === 0) {
    root.append(createStatus("没有可用的存档。"));
    return;
  }

  const list = document.createElement("ul");
  list.className = "saves__list";

  state.names.forEach((name, index) => {
    list.append(createSaveItem(name, index, list));
  });

  root.append(list);
}

function createStatus(text: string): HTMLParagraphElement {
  const status = document.createElement("p");
  status.className = "saves__status";
  status.textContent = text;
  return status;
}

function createSaveItem(
  name: string,
  saveId: number,
  list: HTMLUListElement,
): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "saves__item";

  const button = document.createElement("button");
  button.type = "button";
  button.className = "saves__button";
  button.dataset.save = name;
  button.classList.toggle("is-selected", state.selected === name);
  button.setAttribute("aria-pressed", String(state.selected === name));

  const label = document.createElement("span");
  label.className = "saves__label";
  label.textContent = name;

  button.append(label);
  button.addEventListener("click", () => {
    select(name, list);
    void openSave(saveId);
  });

  item.append(button);
  return item;
}

function select(name: string, list: HTMLUListElement): void {
  state.selected = name;

  for (const button of list.querySelectorAll<HTMLButtonElement>(".saves__button")) {
    const isSelected = button.dataset.save === name;
    button.classList.toggle("is-selected", isSelected);
    button.setAttribute("aria-pressed", String(isSelected));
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
      setBackendError(result);
      return;
    }

    setBackendError(null);
    await showEditor();
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    setBackendError(detail);
  }
}
