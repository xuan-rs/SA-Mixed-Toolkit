// Tauri commands exposing in-game time readers.

use std::path::Path;

use crate::commands::saves::current_save_path;
use crate::core::game::time;

#[tauri::command]
pub fn get_minute_length() -> Option<u32> {
    let save_path = current_save_path()?;
    time::minute_length(Path::new(&save_path))
}

#[tauri::command]
pub fn get_current_time() -> Option<String> {
    let save_path = current_save_path()?;
    time::current_time(Path::new(&save_path))
}

#[tauri::command]
pub fn get_weekday() -> Option<u8> {
    let save_path = current_save_path()?;
    time::weekday(Path::new(&save_path))
}
