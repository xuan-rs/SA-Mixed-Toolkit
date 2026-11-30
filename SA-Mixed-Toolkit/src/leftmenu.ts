import { ensureSavesLoaded } from "./saves";
import { closeEditor } from "./editor";

const TILT_RADIUS = 220;

export function setupLeftMenu(): void {
  const sidebar = document.querySelector<HTMLElement>(".sidebar");

  if (!sidebar) {
    return;
  }

  setupPointerEffects(sidebar);
  setupNavigation(sidebar);
}

function setupPointerEffects(sidebar: HTMLElement): void {
  const items = Array.from(
    sidebar.querySelectorAll<HTMLButtonElement>(".sidebar__item"),
  );
  const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  let pointerX = 0;
  let pointerY = 0;
  let frame = 0;

  const clearItem = (item: HTMLButtonElement): void => {
    item.style.removeProperty("--pointer-x");
    item.style.removeProperty("--pointer-y");
    item.style.removeProperty("--tilt-x");
    item.style.removeProperty("--tilt-y");
    item.style.removeProperty("--tilt-z");
  };

  const clearAll = (): void => {
    if (frame) {
      window.cancelAnimationFrame(frame);
      frame = 0;
    }

    items.forEach(clearItem);
  };

  const update = (): void => {
    frame = 0;

    if (reducedMotion.matches) {
      items.forEach(clearItem);
      return;
    }

    // Read all rects before writing any styles so pointer movement never
    // triggers a forced reflow between items.
    const rects = items.map((item) => item.getBoundingClientRect());

    items.forEach((item, index) => {
      const rect = rects[index];
      if (rect.width === 0 || rect.height === 0) {
        clearItem(item);
        return;
      }

      const localX = pointerX - rect.left;
      const localY = pointerY - rect.top;
      const isHovered =
        localX >= 0 && localX <= rect.width && localY >= 0 && localY <= rect.height;

      if (isHovered) {
        item.style.setProperty("--pointer-x", `${localX}px`);
        item.style.setProperty("--pointer-y", `${localY}px`);
      } else {
        item.style.removeProperty("--pointer-x");
        item.style.removeProperty("--pointer-y");
      }

      const dx = pointerX - (rect.left + rect.width / 2);
      const dy = pointerY - (rect.top + rect.height / 2);
      const proximity = Math.max(0, 1 - Math.hypot(dx, dy) / TILT_RADIUS);

      if (proximity <= 0) {
        item.style.removeProperty("--tilt-x");
        item.style.removeProperty("--tilt-y");
        item.style.removeProperty("--tilt-z");
        return;
      }

      const rotateY = (dx / TILT_RADIUS) * 8 * proximity;
      const rotateX = (-dy / TILT_RADIUS) * 8 * proximity;

      item.style.setProperty("--tilt-x", `${rotateX.toFixed(2)}deg`);
      item.style.setProperty("--tilt-y", `${rotateY.toFixed(2)}deg`);
      item.style.setProperty("--tilt-z", `${(4 * proximity).toFixed(1)}px`);
    });
  };

  const schedule = (event: PointerEvent): void => {
    pointerX = event.clientX;
    pointerY = event.clientY;

    if (frame) {
      return;
    }

    frame = window.requestAnimationFrame(update);
  };

  window.addEventListener("pointermove", schedule, { passive: true });
  document.addEventListener("pointerleave", clearAll);
  window.addEventListener("blur", clearAll);

  items.forEach((item) => {
    item.addEventListener("click", (event) => {
      const rect = item.getBoundingClientRect();
      const size = Math.max(rect.width, rect.height) * 1.4;
      const x = event.detail === 0 ? rect.width / 2 : event.clientX - rect.left;
      const y = event.detail === 0 ? rect.height / 2 : event.clientY - rect.top;

      const ripple = document.createElement("span");
      ripple.className = "sidebar__ripple";
      ripple.style.width = `${size}px`;
      ripple.style.height = `${size}px`;
      ripple.style.left = `${x - size / 2}px`;
      ripple.style.top = `${y - size / 2}px`;

      item.appendChild(ripple);
      ripple.addEventListener("animationend", () => ripple.remove(), { once: true });
    });
  });
}

function setupNavigation(sidebar: HTMLElement): void {
  const rootEntry = sidebar.querySelector<HTMLElement>('[data-view="root"]');
  const folderEntry = sidebar.querySelector<HTMLElement>('[data-view="folder"]');
  const backEntry = sidebar.querySelector<HTMLElement>('[data-view="back"]');
  const backButton = sidebar.querySelector<HTMLButtonElement>('[data-action="back"]');
  const content = document.querySelector<HTMLElement>("#content");
  const editor = document.querySelector<HTMLElement>("#editor");
  const settingsView = document.querySelector<HTMLElement>("#settings");
  const settingsEntry = sidebar.querySelector<HTMLElement>('[data-view="settings"]');
  const folderButton = sidebar.querySelector<HTMLButtonElement>('[data-action="open-folder"]');
  const fileButton = sidebar.querySelector<HTMLButtonElement>('[data-action="open-file"]');
  const settingsButton = sidebar.querySelector<HTMLButtonElement>('[data-action="open-settings"]');
  type View = "root" | "folder" | "settings";

  const entries: Record<string, HTMLElement | null> = {
    back: backEntry,
    root: rootEntry,
    folder: folderEntry,
    settings: settingsEntry,
  };

  let view: View = "root";
  let activePage: "saves" | "settings" | null = null;

  const setHidden = (element: HTMLElement | null, hidden: boolean): void => {
    if (element) {
      element.hidden = hidden;
    }
  };

  const showWithEnter = (element: HTMLElement | null, duration = 280): void => {
    if (!element) {
      return;
    }

    element.hidden = false;
    element.classList.remove("is-leaving", "is-entering");
    element.classList.add("is-entering");
    window.setTimeout(() => element.classList.remove("is-entering"), duration);
  };

  const setItemState = (
    item: HTMLButtonElement | null,
    active: boolean,
    line: boolean,
  ): void => {
    item?.classList.toggle("is-active", active);
    item?.classList.toggle("has-indicator", line);
  };

  // Change every row's visibility in the same task. The browser then lays the
  // menu out once: Settings disappears at the same moment the two folder rows
  // appear, instead of being pushed down and removed in a later frame.
  const showEntries = (visible: readonly string[]): void => {
    for (const [name, element] of Object.entries(entries)) {
      if (!element) {
        continue;
      }

      const shouldShow = visible.includes(name);
      const wasHidden = element.hidden;

      element.hidden = !shouldShow;
      element.classList.remove("is-leaving");

      if (shouldShow && wasHidden) {
        element.classList.add("is-entering");
        window.setTimeout(() => element.classList.remove("is-entering"), 280);
      } else if (!shouldShow) {
        element.classList.remove("is-entering");
      }
    }
  };

  const showView = (next: View): void => {
    view = next;

    if (next === "folder") {
      showEntries(["back", "folder"]);
      setItemState(folderButton, false, false);
      setItemState(fileButton, activePage === "saves", activePage === "saves");
      setItemState(backButton, false, false);
      setItemState(settingsButton, activePage === "settings", activePage === "settings");
      return;
    }

    if (next === "settings") {
      showEntries(["root", "settings"]);
      setItemState(folderButton, false, false);
      setItemState(fileButton, false, false);
      setItemState(backButton, false, false);
      setItemState(settingsButton, activePage === "settings", activePage === "settings");
      return;
    }

    showEntries(["root", "settings"]);
    setItemState(folderButton, false, false);
    setItemState(fileButton, false, false);
    setItemState(backButton, false, false);
    setItemState(settingsButton, activePage === "settings", activePage === "settings");
  };

  folderButton?.addEventListener("click", () => {
    if (view === "folder") {
      return;
    }

    showView("folder");
  });

  fileButton?.addEventListener("click", () => {
    if (!content) {
      return;
    }

    if (editor && !editor.hidden) {
      closeEditor(false, false);
    }

    activePage = "saves";
    setHidden(editor, true);
    setHidden(settingsView, true);
    if (content.hidden) {
      showWithEnter(content, 320);
    }

    setItemState(fileButton, true, true);
    setItemState(settingsButton, false, false);
    void ensureSavesLoaded();
  });

  backButton?.addEventListener("click", () => {
    if (view === "root") {
      return;
    }

    showView("root");
  });

  settingsButton?.addEventListener("click", () => {
    if (activePage === "settings") {
      showView("settings");
      return;
    }

    if (editor && !editor.hidden) {
      closeEditor(false, false);
    }

    activePage = "settings";
    setHidden(content, true);
    setHidden(editor, true);
    showView("settings");
    setItemState(settingsButton, true, true);
    showWithEnter(settingsView);
  });
}
