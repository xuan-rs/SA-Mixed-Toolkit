import { invoke } from "@tauri-apps/api/core";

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

export async function loadSaves(): Promise<void> {
  const root = document.querySelector<HTMLElement>("#saves-root");
  if (!root) {
    return;
  }

  const currentRequest = ++requestId;
  state.status = "loading";
  state.error = "";
  render(root);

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

  for (const name of state.names) {
    list.append(createSaveItem(name, list));
  }

  root.append(list);
}

function createStatus(text: string): HTMLParagraphElement {
  const status = document.createElement("p");
  status.className = "saves__status";
  status.textContent = text;
  return status;
}

function createSaveItem(name: string, list: HTMLUListElement): HTMLLIElement {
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
  button.addEventListener("click", () => select(name, list));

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
