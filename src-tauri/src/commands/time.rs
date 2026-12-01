// Tauri commands exposing in-game clock and calendar readers.
// 向前端暴露游戏内时间与日期读取命令。

use std::path::Path;

use crate::commands::saves::current_save_path;
use crate::core::game::world::time;

// Returns the selected save's configured minute length.
// 返回当前存档配置的时间长度。
#[tauri::command]
pub fn get_minute_length() -> Option<u32> {
    let save_path = current_save_path()?;
    time::minute_length(Path::new(&save_path))
}

// Returns the selected save's current time as `HH:MM`.
// 以 `HH:MM` 格式返回当前存档的游戏内时间。
#[tauri::command]
pub fn get_current_time() -> Option<String> {
    let save_path = current_save_path()?;
    time::current_time(Path::new(&save_path))
}

// Returns the selected save's weekday value (1-7).
// 返回当前存档的星期数值（1-7）。
#[tauri::command]
pub fn get_weekday() -> Option<u8> {
    let save_path = current_save_path()?;
    time::weekday(Path::new(&save_path))
}
