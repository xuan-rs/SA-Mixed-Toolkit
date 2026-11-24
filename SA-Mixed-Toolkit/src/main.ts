import leftMenuHtml from "./leftmenu.html?raw";
import { setupLeftMenu } from "./leftmenu";

const leftMenuRoot = document.querySelector<HTMLElement>("#left-menu-root");

if (leftMenuRoot) {
  leftMenuRoot.innerHTML = leftMenuHtml;
  setupLeftMenu();
}
