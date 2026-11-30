use crate::core::config::{self, AppearanceSettings, PointerShadowSettings};

#[tauri::command]
pub fn color_scheme(rgb: [i16; 3]) -> Result<(), String> {
    config::color_scheme(rgb)
}

#[tauri::command]
pub fn get_color_scheme() -> Result<Option<[i16; 3]>, String> {
    config::get_color_scheme()
}

#[tauri::command]
pub fn get_pointer_shadow_settings() -> Result<Option<PointerShadowSettings>, String> {
    config::get_pointer_shadow_settings()
}

#[tauri::command]
pub fn set_pointer_shadow_settings(
    size: u16,
    strength: u8,
) -> Result<PointerShadowSettings, String> {
    config::set_pointer_shadow_settings(size, strength)
}

#[tauri::command]
pub fn get_appearance_settings() -> Result<Option<AppearanceSettings>, String> {
    config::get_appearance_settings()
}

#[tauri::command]
pub fn set_appearance_settings(scheme: String, mode: String) -> Result<AppearanceSettings, String> {
    config::set_appearance_settings(scheme, mode)
}
