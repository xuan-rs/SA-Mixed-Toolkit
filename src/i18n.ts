import enUS from "../language/en_US.json";
import esES from "../language/es_ES.json";
import hiIN from "../language/hi_IN.json";
import zhCN from "../language/zh_CN.json";

type Dictionary = Record<string, unknown>;

const dictionaries: Record<string, Dictionary> = {
  zh_CN: zhCN as Dictionary,
  en_US: enUS as Dictionary,
  es_ES: esES as Dictionary,
  hi_IN: hiIN as Dictionary,
};

export type LocaleId = keyof typeof dictionaries;

export const AVAILABLE_LOCALES: readonly LocaleId[] = [
  "zh_CN",
  "en_US",
  "es_ES",
  "hi_IN",
] as const;

const STORAGE_KEY = "sa-mixed-toolkit-language";
const DEFAULT_LOCALE: LocaleId = "en_US";
export const I18N_CHANGE_EVENT = "sa-mixed-toolkit:i18n-change";

let activeLocale: LocaleId = DEFAULT_LOCALE;

export function isLocaleId(value: string | null | undefined): value is LocaleId {
  return !!value && Object.prototype.hasOwnProperty.call(dictionaries, value);
}

function readStoredLocale(): LocaleId | null {
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    return isLocaleId(stored) ? stored : null;
  } catch {
    return null;
  }
}

function detectLocale(): LocaleId {
  const fromUrl = new URLSearchParams(window.location.search).get("lang");
  if (isLocaleId(fromUrl)) {
    return fromUrl;
  }

  const stored = readStoredLocale();
  if (stored) {
    return stored;
  }

  // Follow the browser's system locale when a supported dictionary exists.
  const navigatorLocale = (window.navigator.language ?? "")
    .replace("-", "_")
    .toLowerCase();
  if (navigatorLocale.startsWith("zh") || navigatorLocale.startsWith("yue")) {
    return "zh_CN";
  }
  if (navigatorLocale.startsWith("es")) {
    return "es_ES";
  }
  if (navigatorLocale.startsWith("hi")) {
    return "hi_IN";
  }
  if (navigatorLocale.startsWith("en")) {
    return "en_US";
  }

  return DEFAULT_LOCALE;
}

function lookup(dictionary: Dictionary, key: string): unknown {
  return key.split(".").reduce<unknown>((current, part) => {
    if (!current || typeof current !== "object") {
      return undefined;
    }
    return (current as Dictionary)[part];
  }, dictionary);
}

export function locale(): LocaleId {
  return activeLocale;
}

export function onLocaleChange(listener: () => void): void {
  window.addEventListener(I18N_CHANGE_EVENT, listener);
}

function applyLocale(next: LocaleId): void {
  activeLocale = next;
  document.documentElement.lang = next.replace("_", "-");
  applyTranslations();
  window.dispatchEvent(new CustomEvent(I18N_CHANGE_EVENT));
}

export function setLocale(next: LocaleId): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, next);
  } catch {
    // The active locale still applies for this session when storage is unavailable.
  }
  applyLocale(next);
}

export function localeLabel(id: LocaleId): string {
  return t(`setting.language.locales.${id}`);
}

export function t(key: string, values?: Record<string, string | number>): string {
  const resolved = lookup(dictionaries[activeLocale], key) ?? lookup(dictionaries[DEFAULT_LOCALE], key);
  if (typeof resolved !== "string") {
    return key;
  }

  if (!values) {
    return resolved;
  }

  return resolved.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = values[name];
    return value === undefined ? match : String(value);
  });
}

/**
 * Translates a stable backend message key, leaving unknown text untouched.
 * 翻译后端返回的稳定错误码；无法识别时保留原始文本。
 */
export function tBackend(message: string): string {
  const resolved =
    lookup(dictionaries[activeLocale], message) ??
    lookup(dictionaries[DEFAULT_LOCALE], message);
  return typeof resolved === "string" ? resolved : message;
}

function translateAttribute(root: ParentNode, attribute: string): void {
  root.querySelectorAll<HTMLElement>(`[${attribute}]`).forEach((element) => {
    const key = element.getAttribute(attribute);
    if (key) {
      element.setAttribute(attribute, t(key));
    }
  });
}

export function applyTranslations(root: ParentNode = document): void {
  root.querySelectorAll<HTMLElement>("[data-i18n]").forEach((element) => {
    const key = element.dataset.i18n;
    if (key) {
      element.textContent = t(key);
    }
  });

  root.querySelectorAll<HTMLElement>("[data-i18n-placeholder]").forEach((element) => {
    const key = element.dataset.i18nPlaceholder;
    if (key) {
      element.setAttribute("placeholder", t(key));
    }
  });

  translateAttribute(root, "data-i18n-aria");
  translateAttribute(root, "data-i18n-title");

  const title = document.querySelector<HTMLElement>("[data-i18n-document-title]");
  if (title?.dataset.i18nDocumentTitle) {
    document.title = t(title.dataset.i18nDocumentTitle);
  }
}

export function initI18n(): void {
  activeLocale = detectLocale();
  document.documentElement.lang = activeLocale.replace("_", "-");
  applyTranslations();

  // Keep secondary windows in sync when the language changes in the main window.
  window.addEventListener("storage", (event) => {
    if (
      event.key === STORAGE_KEY &&
      isLocaleId(event.newValue) &&
      event.newValue !== activeLocale
    ) {
      applyLocale(event.newValue);
    }
  });
}
