// Map marker window bootstrap: localized labels and live theme updates.
// 地图标记窗口入口：初始化多语言与主题同步。
import { initI18n } from "./i18n";
import { watchThemeChanges } from "./settings";

initI18n();
watchThemeChanges();
