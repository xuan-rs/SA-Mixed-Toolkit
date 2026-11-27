import { invoke } from "@tauri-apps/api/core";

export const EDITOR_CLOSED_EVENT = "save-editor-closed";

const FIELDS = [
  { selector: "#save-name-input", command: "save_modify_now_name" },
  { selector: "#save-version-input", command: "save_modify_now_version" },
] as const;

let editor: HTMLElement | null = null;
let selection: HTMLElement | null = null;
const inputs: HTMLInputElement[] = [];
let requestId = 0;

export function setupEditor(): void {
  editor = document.querySelector<HTMLElement>("#editor");
  selection = document.querySelector<HTMLElement>("#content");

  for (const field of FIELDS) {
    const input = document.querySelector<HTMLInputElement>(field.selector);
    if (input) {
      inputs.push(input);
    }
  }

  document
    .querySelector<HTMLButtonElement>("#editor-back")
    ?.addEventListener("click", closeEditor);
}

export async function showEditor(): Promise<void> {
  if (!editor || !selection || inputs.length !== FIELDS.length) {
    return;
  }

  selection.hidden = true;
  editor.hidden = false;
  editor.classList.add("is-entering");
  window.setTimeout(() => editor?.classList.remove("is-entering"), 280);

  const currentRequest = ++requestId;
  for (const input of inputs) {
    input.value = "";
    input.placeholder = "读取中…";
  }

  await Promise.all(
    FIELDS.map(async (field, index) => {
      try {
        const value = await invoke<string>(field.command);
        if (currentRequest !== requestId) {
          return;
        }

        inputs[index].value = value;
        inputs[index].placeholder = "";
      } catch (error) {
        console.error(`调用 ${field.command} 失败：`, error);
        if (currentRequest === requestId) {
          inputs[index].placeholder = "读取失败";
        }
      }
    }),
  );
}

export function closeEditor(): void {
  if (!editor || !selection || editor.hidden) {
    return;
  }

  requestId += 1;
  editor.hidden = true;
  selection.hidden = false;
  selection.classList.add("is-entering");
  window.setTimeout(() => selection?.classList.remove("is-entering"), 280);
  document.dispatchEvent(new CustomEvent(EDITOR_CLOSED_EVENT));
}
