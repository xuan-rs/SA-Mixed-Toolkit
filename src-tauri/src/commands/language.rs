// Tauri commands for language selection and locale discovery.
// 用于语言选择与系统语言检测的 Tauri 命令。

use serde::Serialize;

use crate::core::language_manager;

#[derive(Serialize)]
pub struct LanguageSettingsResponse {
    pub use_system: bool,
    pub locale: String,
    pub system_locale: String,
}

// Builds the response shape shared by language settings commands.
// 构建语言设置命令共用的响应结构。
fn response(settings: language_manager::LanguageSettings) -> LanguageSettingsResponse {
    LanguageSettingsResponse {
        use_system: settings.use_system,
        locale: settings.locale,
        system_locale: language_manager::system_locale(),
    }
}

// Returns the persisted language choice and the detected system locale.
// 返回已保存的语言选择与检测到的系统语言。
#[tauri::command]
pub fn get_language_settings() -> Result<LanguageSettingsResponse, String> {
    language_manager::settings().map(response)
}

// Persists the language choice and returns the normalized settings.
// 保存语言选择并返回规范化后的设置。
#[tauri::command]
pub fn set_language_settings(
    use_system: bool,
    locale: String,
) -> Result<LanguageSettingsResponse, String> {
    language_manager::set_settings(use_system, &locale).map(response)
}

// Returns the closest supported locale for the system UI language.
// 返回系统界面语言对应的最接近受支持语言。
#[tauri::command]
pub fn get_system_language() -> String {
    language_manager::system_locale()
}
