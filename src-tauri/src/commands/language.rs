use serde::Serialize;

use crate::core::language_manager;

#[derive(Serialize)]
pub struct LanguageSettingsResponse {
    pub use_system: bool,
    pub locale: String,
    pub system_locale: String,
}

fn response(settings: language_manager::LanguageSettings) -> LanguageSettingsResponse {
    LanguageSettingsResponse {
        use_system: settings.use_system,
        locale: settings.locale,
        system_locale: language_manager::system_locale(),
    }
}

#[tauri::command]
pub fn get_language_settings() -> Result<LanguageSettingsResponse, String> {
    language_manager::settings().map(response)
}

#[tauri::command]
pub fn set_language_settings(
    use_system: bool,
    locale: String,
) -> Result<LanguageSettingsResponse, String> {
    language_manager::set_settings(use_system, &locale).map(response)
}

#[tauri::command]
pub fn get_system_language() -> String {
    language_manager::system_locale()
}
