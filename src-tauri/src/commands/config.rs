// Tauri commands for appearance and pointer-shadow settings.
// 用于外观与鼠标阴影设置的 Tauri 命令。

use crate::core::config::{self, AppearanceSettings, PointerShadowSettings};

// Persists a custom RGB accent color.
// 保存自定义 RGB 主题色。
#[tauri::command]
pub fn color_scheme(rgb: [i16; 3]) -> Result<(), String> {
    config::color_scheme(rgb)
}

// Returns the saved custom accent color, if any.
// 返回已保存的自定义主题色（如有）。
#[tauri::command]
pub fn get_color_scheme() -> Result<Option<[i16; 3]>, String> {
    config::get_color_scheme()
}

// Returns the saved pointer-shadow settings, if any.
// 返回已保存的鼠标阴影设置（如有）。
#[tauri::command]
pub fn get_pointer_shadow_settings() -> Result<Option<PointerShadowSettings>, String> {
    config::get_pointer_shadow_settings()
}

// Validates and persists pointer-shadow size and strength.
// 校验并保存鼠标阴影大小与力度。
#[tauri::command]
pub fn set_pointer_shadow_settings(
    size: u16,
    strength: u8,
) -> Result<PointerShadowSettings, String> {
    config::set_pointer_shadow_settings(size, strength)
}

// Returns the saved appearance scheme and display mode, if any.
// 返回已保存的配色方案与显示模式（如有）。
#[tauri::command]
pub fn get_appearance_settings() -> Result<Option<AppearanceSettings>, String> {
    config::get_appearance_settings()
}

// Validates and persists the appearance scheme and display mode.
// 校验并保存配色方案与显示模式。
#[tauri::command]
pub fn set_appearance_settings(scheme: String, mode: String) -> Result<AppearanceSettings, String> {
    config::set_appearance_settings(scheme, mode)
}

#[tauri::command]
pub fn get_theme_color_transition_speed() -> Result<Option<u16>, String> {
    config::get_theme_color_transition_speed()
}

#[tauri::command]
pub fn set_theme_color_transition_speed(speed_ms: u16) -> Result<u16, String> {
    config::set_theme_color_transition_speed(speed_ms)
}

#[tauri::command]
pub fn get_light_dark_transition_speed() -> Result<Option<u16>, String> {
    config::get_light_dark_transition_speed()
}

#[tauri::command]
pub fn set_light_dark_transition_speed(speed_ms: u16) -> Result<u16, String> {
    config::set_light_dark_transition_speed(speed_ms)
}
