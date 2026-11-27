import { loadSaves } from "./saves";
import { closeEditor } from "./editor";

export function setupLeftMenu(): void {
  const sidebar = document.querySelector<HTMLElement>(".sidebar");

  if (!sidebar) {
    return;
  }

  sidebar.querySelectorAll<HTMLButtonElement>(".sidebar__item").forEach(setupItemEffects);
  setupNavigation(sidebar);
}

function setupItemEffects(item: HTMLButtonElement): void {
  const clearSheen = (): void => {
    item.style.removeProperty("--pointer-x");
    item.style.removeProperty("--pointer-y");
  };

  const updateSheen = (event: PointerEvent): void => {
    const rect = item.getBoundingClientRect();
    item.style.setProperty("--pointer-x", `${event.clientX - rect.left}px`);
    item.style.setProperty("--pointer-y", `${event.clientY - rect.top}px`);
  };

  item.addEventListener("pointerenter", updateSheen);
  item.addEventListener("pointermove", updateSheen);
  item.addEventListener("pointerleave", clearSheen);

  setupProximity3D(item);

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
}

function getLayoutRect(element: HTMLElement): {
  left: number;
  top: number;
  width: number;
  height: number;
} {
  let left = 0;
  let top = 0;
  let node: HTMLElement | null = element;

  while (node) {
    left += node.offsetLeft;
    top += node.offsetTop;
    node = node.offsetParent as HTMLElement | null;
  }

  return { left, top, width: element.offsetWidth, height: element.offsetHeight };
}

function setupProximity3D(item: HTMLElement): void {
  const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  const radius = 220;
  let isActive = false;

  const clear = (): void => {
    if (!isActive) {
      return;
    }

    isActive = false;
    item.style.removeProperty("--tilt-x");
    item.style.removeProperty("--tilt-y");
    item.style.removeProperty("--tilt-z");
  };

  window.addEventListener("pointermove", (event) => {
    if (reducedMotion.matches || item.getClientRects().length === 0) {
      clear();
      return;
    }

    const rect = getLayoutRect(item);
    const centerX = rect.left + rect.width / 2;
    const centerY = rect.top + rect.height / 2;
    const dx = event.clientX - centerX;
    const dy = event.clientY - centerY;
    const proximity = Math.max(0, 1 - Math.hypot(dx, dy) / radius);

    if (proximity <= 0) {
      clear();
      return;
    }

    isActive = true;

    const rotateY = (dx / radius) * 8 * proximity;
    const rotateX = (-dy / radius) * 8 * proximity;

    item.style.setProperty("--tilt-x", `${rotateX.toFixed(2)}deg`);
    item.style.setProperty("--tilt-y", `${rotateY.toFixed(2)}deg`);
    item.style.setProperty("--tilt-z", `${(4 * proximity).toFixed(1)}px`);
  });

  document.addEventListener("pointerleave", clear);
  window.addEventListener("blur", clear);
}

function setupNavigation(sidebar: HTMLElement): void {
  const rootEntry = sidebar.querySelector<HTMLElement>('[data-view="root"]');
  const folderEntry = sidebar.querySelector<HTMLElement>('[data-view="folder"]');
  const backEntry = sidebar.querySelector<HTMLElement>('[data-view="back"]');
  const backButton = sidebar.querySelector<HTMLButtonElement>('[data-action="back"]');
  const content = document.querySelector<HTMLElement>("#content");
  const folderButton = sidebar.querySelector<HTMLButtonElement>('[data-action="open-folder"]');
  const fileButton = sidebar.querySelector<HTMLButtonElement>('[data-action="open-file"]');
  let switching = false;

  const animateIn = (element: HTMLElement | null): void => {
    if (!element) {
      return;
    }

    element.hidden = false;
    element.classList.add("is-entering");
    window.setTimeout(() => element.classList.remove("is-entering"), 280);
  };

  const animateOut = (element: HTMLElement | null): void => {
    if (!element) {
      return;
    }

    element.classList.add("is-leaving");
    window.setTimeout(() => {
      element.hidden = true;
      element.classList.remove("is-leaving");
    }, 180);
  };

  const switchView = (
    hide: HTMLElement | null,
    show: HTMLElement | null,
    onComplete: () => void,
    onReveal?: () => void,
    onLeave?: () => void,
  ): void => {
    if (switching) {
      return;
    }

    switching = true;
    onLeave?.();

    const reveal = (): void => {
      onReveal?.();

      if (show) {
        animateIn(show);
        window.setTimeout(() => {
          switching = false;
          onComplete();
        }, 280);
        return;
      }

      switching = false;
      onComplete();
    };

    if (hide) {
      hide.classList.add("is-leaving");
      window.setTimeout(() => {
        hide.hidden = true;
        hide.classList.remove("is-leaving");
        reveal();
      }, 180);
      return;
    }

    reveal();
  };

  folderButton?.addEventListener("click", () => {
    switchView(
      rootEntry,
      folderEntry,
      () => {
        folderButton.classList.remove("is-active");
        // 进入存档目录时两项竖线同步出现，文字仍保持黑色
        fileButton?.classList.add("has-indicator");
        backButton?.classList.add("has-indicator");
      },
      () => {
        animateIn(backEntry);
      },
    );
  });

  fileButton?.addEventListener("click", () => {
    if (!content) {
      return;
    }

    if (content.hidden) {
      content.hidden = false;
      content.classList.add("is-entering");
      window.setTimeout(() => content.classList.remove("is-entering"), 320);
      fileButton?.classList.add("is-active");
    }

    void loadSaves();
  });

  backButton?.addEventListener("click", () => {
    switchView(
      folderEntry,
      rootEntry,
      () => {
        fileButton?.classList.remove("is-active");
        fileButton?.classList.remove("has-indicator");
        folderButton?.classList.add("is-active");
        backButton?.classList.remove("has-indicator");
        closeEditor();
      },
      undefined,
      () => {
        animateOut(backEntry);
      },
    );
  });
}
