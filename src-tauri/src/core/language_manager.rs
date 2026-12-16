// Resolves the system UI language and persists the user's locale choice.
// 用于解析系统界面语言并持久化用户的语言选择。

use serde_json::{Value, json};

use super::config;

pub const LANGUAGES: [&str; 4] = ["zh_CN", "en_US", "es_ES", "hi_IN"];
pub const DEFAULT_LOCALE: &str = "en_US";
const SYSTEM_FALLBACK_LOCALE: &str = DEFAULT_LOCALE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageSettings {
    pub use_system: bool,
    pub locale: String,
}

// Falls back to the default locale when a value is unsupported.
// 当语言值不受支持时回退到默认语言。
pub fn normalize_locale(value: &str) -> String {
    if LANGUAGES.contains(&value) {
        value.to_string()
    } else {
        DEFAULT_LOCALE.to_string()
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

#[cfg(target_os = "macos")]
mod macos_locale {
    use std::ffi::{CStr, c_char, c_void};

    type CFLocaleRef = *const c_void;
    type CFStringRef = *const c_void;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyCurrent() -> CFLocaleRef;
        fn CFLocaleGetIdentifier(locale: CFLocaleRef) -> CFStringRef;
        fn CFStringGetCString(
            string: CFStringRef,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> bool;
        fn CFRelease(value: *const c_void);
    }

    const UTF8_ENCODING: u32 = 0x0800_0100;

    // Returns the locale identifier reported by the current macOS user locale.
    // 返回 macOS 当前用户区域设置提供的语言标识符。
    pub fn current_identifier() -> Option<String> {
        unsafe {
            let locale = CFLocaleCopyCurrent();
            if locale.is_null() {
                return None;
            }

            let identifier = CFLocaleGetIdentifier(locale);
            let mut buffer = [0 as c_char; 128];
            let result = if !identifier.is_null()
                && CFStringGetCString(
                    identifier,
                    buffer.as_mut_ptr(),
                    buffer.len() as isize,
                    UTF8_ENCODING,
                ) {
                CStr::from_ptr(buffer.as_ptr())
                    .to_str()
                    .ok()
                    .map(str::to_owned)
            } else {
                None
            };
            CFRelease(locale);
            result
        }
    }
}

fn locale_from_lang_id(lang_id: u16) -> String {
    // Downgrade regional variants to the closest supported dictionary.
    let primary = lang_id & 0x00ff;
    let locale = match primary {
        0x04 => "zh_CN", // Chinese
        0x09 => "en_US", // English
        0x0a => "es_ES", // Spanish
        0x39 => "hi_IN", // Hindi
        _ => SYSTEM_FALLBACK_LOCALE,
    };
    locale.to_string()
}

#[cfg(any(target_os = "macos", test))]
fn locale_from_identifier(identifier: &str) -> String {
    let language = identifier
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match language.as_str() {
        "zh" => "zh_CN",
        "en" => "en_US",
        "es" => "es_ES",
        "hi" => "hi_IN",
        _ => SYSTEM_FALLBACK_LOCALE,
    }
    .to_string()
}

// Detects the closest supported dictionary for the current system UI language.
// 根据当前系统界面语言匹配最接近的受支持词典。
pub fn system_locale() -> String {
    #[cfg(windows)]
    {
        unsafe { locale_from_lang_id(GetUserDefaultUILanguage()) }
    }
    #[cfg(target_os = "macos")]
    {
        macos_locale::current_identifier()
            .map(|identifier| locale_from_identifier(&identifier))
            .unwrap_or_else(|| SYSTEM_FALLBACK_LOCALE.to_string())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        SYSTEM_FALLBACK_LOCALE.to_string()
    }
}

fn default_settings() -> LanguageSettings {
    LanguageSettings {
        use_system: true,
        locale: system_locale(),
    }
}

// Loads the persisted language settings, defaulting to the system language.
// 读取已保存的语言设置，默认跟随系统语言。
pub fn settings() -> Result<LanguageSettings, String> {
    let config = config::read_config()?;
    let language = match config.get("language") {
        None => return Ok(default_settings()),
        Some(value) => value,
    };

    let object = language
        .as_object()
        .ok_or_else(|| String::from("language must be a JSON object"))?;
    let use_system = object
        .get("use_system")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let locale = object
        .get("locale")
        .and_then(Value::as_str)
        .map(normalize_locale)
        .unwrap_or_else(system_locale);

    Ok(LanguageSettings { use_system, locale })
}

// Persists the language settings and returns the normalized values.
// 保存语言设置并返回规范化后的值。
pub fn set_settings(use_system: bool, locale: &str) -> Result<LanguageSettings, String> {
    let settings = LanguageSettings {
        use_system,
        locale: normalize_locale(locale),
    };

    let mut config = config::read_config()?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    object.insert(
        String::from("language"),
        json!({
            "use_system": settings.use_system,
            "locale": settings.locale,
        }),
    );
    config::write_config(&config)?;

    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_windows_language_ids() {
        assert_eq!(locale_from_lang_id(0x0804), "zh_CN");
        assert_eq!(locale_from_lang_id(0x0409), "en_US");
        assert_eq!(locale_from_lang_id(0x0c0a), "es_ES");
        assert_eq!(locale_from_lang_id(0x0439), "hi_IN");
        assert_eq!(locale_from_lang_id(0x0407), SYSTEM_FALLBACK_LOCALE);
    }

    #[test]
    fn maps_macos_locale_identifiers() {
        assert_eq!(locale_from_identifier("zh-Hans_CN"), "zh_CN");
        assert_eq!(locale_from_identifier("en_US"), "en_US");
        assert_eq!(locale_from_identifier("es-ES"), "es_ES");
        assert_eq!(locale_from_identifier("hi_IN"), "hi_IN");
        assert_eq!(locale_from_identifier("fr_FR"), SYSTEM_FALLBACK_LOCALE);
    }

    #[test]
    fn normalizes_supported_locales() {
        assert_eq!(normalize_locale("en_US"), "en_US");
        assert_eq!(normalize_locale("fr_FR"), DEFAULT_LOCALE);
    }

    #[test]
    fn english_is_the_manual_and_system_fallback() {
        assert_eq!(DEFAULT_LOCALE, "en_US");
        assert_eq!(SYSTEM_FALLBACK_LOCALE, "en_US");
        assert_eq!(locale_from_lang_id(0x0407), "en_US");
    }

    #[test]
    fn default_dropdown_locale_uses_the_system_language() {
        let settings = default_settings();
        assert_eq!(settings.locale, system_locale());
        assert!(settings.use_system);
    }
}
