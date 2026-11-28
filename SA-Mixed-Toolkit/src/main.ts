import leftMenuHtml from "./leftmenu.html?raw";
import { applyTranslations, initI18n } from "./i18n";
import { setupLeftMenu } from "./leftmenu";
import { setupEditor } from "./editor";
import { setupSaves } from "./saves";
import { applySavedTheme, setupSettings } from "./settings";

const leftMenuRoot = document.querySelector<HTMLElement>("#left-menu-root");

initI18n();

if (leftMenuRoot) {
  leftMenuRoot.innerHTML = leftMenuHtml;
  applyTranslations();
  setupLeftMenu();
  setupEditor();
  setupSaves();
  setupSettings();
}

applySavedTheme();
