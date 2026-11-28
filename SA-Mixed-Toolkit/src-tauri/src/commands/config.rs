use crate::core::config;

#[tauri::command]
pub fn color_scheme(rgb: [i16; 3]) -> Result<(), String> {
    config::color_scheme(rgb)
}

#[tauri::command]
pub fn get_color_scheme() -> Result<Option<[i16; 3]>, String> {
    config::get_color_scheme()
}
