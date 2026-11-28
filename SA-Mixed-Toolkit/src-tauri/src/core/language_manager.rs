use serde_json::{Value, json};

use super::config;

pub const LANGUAGES: [&str; 4] = ["zh_CN", "en_US", "es_ES", "hi_IN"];
pub const DEFAULT_LOCALE: &str = "zh_CN";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageSettings {
    pub use_system: bool,
    pub locale: String,
}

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

fn locale_from_lang_id(lang_id: u16) -> String {
    // Downgrade regional variants to the closest supported dictionary.
    let primary = lang_id & 0x00ff;
    let locale = match primary {
        0x04 => "zh_CN", // Chinese
        0x09 => "en_US", // English
        0x0a => "es_ES", // Spanish
        0x39 => "hi_IN", // Hindi
        _ => DEFAULT_LOCALE,
    };
    locale.to_string()
}

pub fn system_locale() -> String {
    #[cfg(windows)]
    {
        unsafe { locale_from_lang_id(GetUserDefaultUILanguage()) }
    }
    #[cfg(not(windows))]
    {
        DEFAULT_LOCALE.to_string()
    }
}

pub fn settings() -> Result<LanguageSettings, String> {
    let config = config::read_config()?;
    let language = match config.get("language") {
        None => {
            return Ok(LanguageSettings {
                use_system: true,
                locale: DEFAULT_LOCALE.to_string(),
            });
        }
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
        .unwrap_or_else(|| DEFAULT_LOCALE.to_string());

    Ok(LanguageSettings { use_system, locale })
}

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
        assert_eq!(locale_from_lang_id(0x0407), DEFAULT_LOCALE);
    }

    #[test]
    fn normalizes_supported_locales() {
        assert_eq!(normalize_locale("en_US"), "en_US");
        assert_eq!(normalize_locale("fr_FR"), DEFAULT_LOCALE);
    }
}
