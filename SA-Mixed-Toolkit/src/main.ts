import leftMenuHtml from "./leftmenu.html?raw";
import { setupLeftMenu } from "./leftmenu";
import { setupEditor } from "./editor";
import { setupSaves } from "./saves";

const leftMenuRoot = document.querySelector<HTMLElement>("#left-menu-root");

if (leftMenuRoot) {
  leftMenuRoot.innerHTML = leftMenuHtml;
  setupLeftMenu();
  setupEditor();
  setupSaves();
}
