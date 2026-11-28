import leftMenuHtml from "./leftmenu.html?raw";
import { setupLeftMenu } from "./leftmenu";
import { setupEditor } from "./editor";
import { setupSaves } from "./saves";
import { applySavedTheme, setupSettings } from "./settings";

const leftMenuRoot = document.querySelector<HTMLElement>("#left-menu-root");

applySavedTheme();

if (leftMenuRoot) {
  leftMenuRoot.innerHTML = leftMenuHtml;
  setupLeftMenu();
  setupEditor();
  setupSaves();
  setupSettings();
}
