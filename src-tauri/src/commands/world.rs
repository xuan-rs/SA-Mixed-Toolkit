// Tauri commands exposing world state and cheat-history fields.
// 向前端暴露世界状态与作弊历史字段的读取命令。

use std::path::Path;

use crate::commands::saves::current_save_path;
use crate::core::game::cheat;
use crate::core::game::world::weather;

// Returns the selected save's previous, current, and forced weather IDs.
// 返回当前存档的先前天气、当前天气与强制天气编号。
#[tauri::command]
pub fn get_weather() -> Option<weather::WeatherState> {
    let save_path = current_save_path()?;
    weather::weather(Path::new(&save_path))
}

// Returns whether the selected save has ever used a cheat.
// 返回当前存档是否曾经使用过作弊码。
#[tauri::command]
pub fn get_cheated() -> Option<bool> {
    let save_path = current_save_path()?;
    cheat::cheated(Path::new(&save_path))
}

#[tauri::command]
pub fn get_times_cheated() -> Option<u32> {
    let save_path = current_save_path()?;
    cheat::times_cheated(Path::new(&save_path))
}
