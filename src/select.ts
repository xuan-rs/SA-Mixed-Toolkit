import { t } from "./i18n";

const OPTION_CLASS = "editor__select-option";

interface EnhancedSelect {
  select: HTMLSelectElement;
  field: HTMLElement;
  trigger: HTMLButtonElement;
  menu: HTMLElement;
  valueLabel: HTMLElement;
  options: HTMLButtonElement[];
  activeIndex: number;
  closeTimer?: number;
}

const enhancedSelects = new WeakMap<HTMLSelectElement, EnhancedSelect>();
const enhancedSelectList: EnhancedSelect[] = [];
const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";
const CLOSE_TRANSITION_MS = 280;

function isMenuOpen(enhanced: EnhancedSelect): boolean {
  return enhanced.menu.classList.contains("is-open");
}

function prefersReducedMotion(): boolean {
  return window.matchMedia?.(REDUCED_MOTION_QUERY).matches ?? false;
}

function selectableOptions(
  select: HTMLSelectElement,
): Array<{ option: HTMLOptionElement; index: number }> {
  return Array.from(select.options)
    .map((option, index) => ({ option, index }))
    .filter(({ option }) => !option.disabled && !option.hidden);
}

function optionTooltip(option: HTMLOptionElement): string {
  const key = option.dataset.i18nTitle;
  return key ? t(key) : option.title;
}

export function refreshEnhancedSelect(select: HTMLSelectElement): void {
  const enhanced = enhancedSelects.get(select);
  if (!enhanced) {
    return;
  }

  enhanced.trigger.disabled = select.disabled;
  enhanced.trigger.setAttribute("aria-disabled", String(select.disabled));
  if (select.disabled && isMenuOpen(enhanced)) {
    closeEnhancedSelect(select);
  }

  const selected = select.selectedOptions[0];
  enhanced.valueLabel.textContent = selected?.textContent?.trim() || t("select");
  enhanced.valueLabel.classList.toggle("is-placeholder", !select.value);

  for (const button of enhanced.options) {
    const option = select.options[Number(button.dataset.index)];
    const text = option?.textContent?.trim() || "";
    const textElement = button.firstElementChild;
    if (textElement && textElement.textContent !== text) {
      textElement.textContent = text;
    }
    const help = button.querySelector<HTMLElement>(
      ".editor__select-option-help",
    );
    if (help && option) {
      const tooltip = optionTooltip(option);
      help.title = tooltip;
      help.setAttribute("aria-label", tooltip);
    }

    const isSelected = !!option && option.value === select.value;
    button.classList.toggle("is-selected", isSelected);
    button.setAttribute("aria-selected", String(isSelected));
  }
}

function updateActiveOption(enhanced: EnhancedSelect): void {
  enhanced.options.forEach((button, index) => {
    button.classList.toggle("is-active", index === enhanced.activeIndex);
  });

  const active = enhanced.options[enhanced.activeIndex];
  if (active) {
    enhanced.trigger.setAttribute("aria-activedescendant", active.id);
  } else {
    enhanced.trigger.removeAttribute("aria-activedescendant");
  }
}

function openMenu(select: HTMLSelectElement, enhanced: EnhancedSelect): void {
  if (select.disabled) {
    return;
  }

  for (const other of enhancedSelectList) {
    if (other !== enhanced && isMenuOpen(other)) {
      closeEnhancedSelect(other.select);
    }
  }

  if (enhanced.closeTimer !== undefined) {
    window.clearTimeout(enhanced.closeTimer);
    enhanced.closeTimer = undefined;
  }

  enhanced.menu.hidden = false;
  void enhanced.menu.offsetHeight;
  enhanced.menu.classList.add("is-open");
  enhanced.trigger.setAttribute("aria-expanded", "true");
  refreshEnhancedSelect(select);

  const selectedIndex = enhanced.options.findIndex((button) =>
    button.classList.contains("is-selected"),
  );
  enhanced.activeIndex = selectedIndex >= 0 ? selectedIndex : 0;
  updateActiveOption(enhanced);
}

export function closeEnhancedSelect(select: HTMLSelectElement): void {
  const enhanced = enhancedSelects.get(select);
  if (!enhanced) {
    return;
  }

  if (enhanced.closeTimer !== undefined) {
    window.clearTimeout(enhanced.closeTimer);
    enhanced.closeTimer = undefined;
  }

  enhanced.menu.classList.remove("is-open");
  enhanced.trigger.setAttribute("aria-expanded", "false");
  enhanced.trigger.removeAttribute("aria-activedescendant");
  enhanced.activeIndex = -1;
  enhanced.options.forEach((button) => button.classList.remove("is-active"));

  if (prefersReducedMotion()) {
    enhanced.menu.hidden = true;
    return;
  }

  enhanced.closeTimer = window.setTimeout(() => {
    if (!isMenuOpen(enhanced)) {
      enhanced.menu.hidden = true;
    }
    enhanced.closeTimer = undefined;
  }, CLOSE_TRANSITION_MS);
}

function moveActive(enhanced: EnhancedSelect, step: number): void {
  if (enhanced.options.length === 0) {
    return;
  }

  enhanced.activeIndex =
    (enhanced.activeIndex + step + enhanced.options.length) %
    enhanced.options.length;
  updateActiveOption(enhanced);
}

function chooseOption(
  select: HTMLSelectElement,
  enhanced: EnhancedSelect,
  index: number,
): void {
  if (select.disabled) {
    return;
  }

  const option = select.options[index];
  if (!option) {
    return;
  }

  select.value = option.value;
  select.dispatchEvent(new Event("change", { bubbles: true }));
  refreshEnhancedSelect(select);
  closeEnhancedSelect(select);
  enhanced.trigger.focus();
}

function handleTriggerKeydown(
  event: KeyboardEvent,
  select: HTMLSelectElement,
  enhanced: EnhancedSelect,
): void {
  if (event.key === "ArrowDown") {
    event.preventDefault();
    if (!isMenuOpen(enhanced)) {
      openMenu(select, enhanced);
    } else {
      moveActive(enhanced, 1);
    }
    return;
  }

  if (event.key === "ArrowUp") {
    event.preventDefault();
    if (!isMenuOpen(enhanced)) {
      openMenu(select, enhanced);
      moveActive(enhanced, -1);
    } else {
      moveActive(enhanced, -1);
    }
    return;
  }

  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    if (!isMenuOpen(enhanced)) {
      openMenu(select, enhanced);
    } else if (enhanced.activeIndex >= 0) {
      const button = enhanced.options[enhanced.activeIndex];
      chooseOption(select, enhanced, Number(button?.dataset.index));
    }
    return;
  }

  if (event.key === "Escape" || event.key === "Tab") {
    closeEnhancedSelect(select);
  }
}

export function enhanceSelect(select: HTMLSelectElement | null): void {
  if (!select || enhancedSelects.has(select)) {
    return;
  }

  const field = select.closest<HTMLElement>(".editor__field");
  if (!field) {
    return;
  }

  field.classList.add("editor__field--select");

  const label = document.querySelector<HTMLLabelElement>(
    `label[for="${select.id}"]`,
  );
  if (label && !label.id) {
    label.id = `${select.id}-label`;
  }

  select.classList.add("editor__native-select");
  select.hidden = true;
  select.tabIndex = -1;
  select.setAttribute("aria-hidden", "true");

  const trigger = document.createElement("button");
  trigger.type = "button";
  trigger.className = "editor__select";
  trigger.id = `${select.id}-trigger`;
  trigger.setAttribute("aria-haspopup", "listbox");
  trigger.setAttribute("aria-expanded", "false");
  if (label) {
    trigger.setAttribute("aria-labelledby", `${label.id} ${trigger.id}`);
  } else {
    trigger.setAttribute(
      "aria-label",
      select.getAttribute("aria-label") ?? t("select_dropdown"),
    );
  }

  const valueLabel = document.createElement("span");
  valueLabel.className = "editor__select-value";

  const arrow = document.createElement("span");
  arrow.className = "editor__select-arrow";
  arrow.setAttribute("aria-hidden", "true");

  trigger.append(valueLabel, arrow);

  const menu = document.createElement("div");
  menu.className = "editor__select-menu";
  menu.id = `${select.id}-menu`;
  menu.hidden = true;
  menu.setAttribute("role", "listbox");
  menu.setAttribute("aria-labelledby", label?.id ?? trigger.id);

  select.after(trigger, menu);

  const enhanced: EnhancedSelect = {
    select,
    field,
    trigger,
    menu,
    valueLabel,
    options: [],
    activeIndex: -1,
  };
  enhancedSelects.set(select, enhanced);
  enhancedSelectList.push(enhanced);

  for (const { option, index } of selectableOptions(select)) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = OPTION_CLASS;
    button.id = `${select.id}-option-${index}`;
    button.dataset.index = String(index);
    button.setAttribute("role", "option");
    button.setAttribute("aria-selected", "false");

    const text = document.createElement("span");
    text.className = "editor__select-option-label";
    text.textContent = option.textContent?.trim() || "";
    button.append(text);
    const tooltip = optionTooltip(option);
    if (tooltip) {
      button.classList.add("editor__select-option--with-tooltip");
      const help = document.createElement("span");
      help.className = "editor__select-option-help";
      help.textContent = "?";
      help.title = tooltip;
      help.setAttribute("aria-label", tooltip);
      button.append(help);
    }
    button.addEventListener("click", () =>
      chooseOption(select, enhanced, index),
    );

    menu.append(button);
    enhanced.options.push(button);
  }

  trigger.addEventListener("click", () => {
    if (isMenuOpen(enhanced)) {
      closeEnhancedSelect(select);
    } else {
      openMenu(select, enhanced);
    }
  });
  trigger.addEventListener("keydown", (event) =>
    handleTriggerKeydown(event, select, enhanced),
  );

  label?.addEventListener("click", (event) => {
    event.preventDefault();
    trigger.focus();
  });

  select.addEventListener("change", () => refreshEnhancedSelect(select));
  document.addEventListener("click", (event) => {
    if (!isMenuOpen(enhanced)) {
      return;
    }

    const target = event.target;
    if (target instanceof Node && field.contains(target)) {
      return;
    }

    // Form controls and labels should keep the current menu open. Opening a
    // different enhanced select closes this one in openMenu().
    const element =
      target instanceof Element
        ? target
        : target instanceof Node
          ? target.parentElement
          : null;
    if (
      element?.closest(
        "input, textarea, select, button, label, [contenteditable='true']",
      )
    ) {
      return;
    }

    closeEnhancedSelect(select);
  });

  refreshEnhancedSelect(select);
}
