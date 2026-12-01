// Reads and persists UI settings in the per-user AppData config file.
// 用于读取并保存用户 AppData 配置文件中的界面设置。

use std::fs;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::env;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct PointerShadowSettings {
    pub size: u16,
    pub strength: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppearanceSettings {
    pub scheme: String,
    pub mode: String,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            scheme: String::from("violet"),
            mode: String::from("light"),
        }
    }
}

impl Default for PointerShadowSettings {
    fn default() -> Self {
        Self {
            size: 120,
            strength: 10,
        }
    }
}

// Rejects RGB channels outside the 0-255 range.
// 拒绝超出 0-255 范围的 RGB 通道值。
fn validate_rgb(rgb: [i16; 3]) -> Result<(), String> {
    if rgb.iter().all(|channel| (0..=255).contains(channel)) {
        Ok(())
    } else {
        Err(String::from("Color channels must be between 0 and 255"))
    }
}

// Ensures pointer-shadow values stay inside their UI slider ranges.
// 确保鼠标阴影数值位于界面滑块的允许范围内。
fn validate_pointer_shadow(settings: PointerShadowSettings) -> Result<(), String> {
    if !(40..=400).contains(&settings.size) {
        return Err(String::from(
            "Pointer shadow size must be between 40 and 400",
        ));
    }
    if settings.strength > 100 {
        return Err(String::from(
            "Pointer shadow strength must be between 0 and 100",
        ));
    }

    Ok(())
}

// Accepts only the preset scheme IDs and the supported display modes.
// 仅接受预设配色方案 ID 与支持的显示模式。
fn validate_appearance(settings: &AppearanceSettings) -> Result<(), String> {
    if !matches!(
        settings.scheme.as_str(),
        "aurora" | "mint" | "sunset" | "rose" | "violet" | "ocean"
    ) {
        return Err(String::from("Invalid appearance color scheme"));
    }
    if !matches!(settings.mode.as_str(), "light" | "dark") {
        return Err(String::from("Invalid appearance display mode"));
    }

    Ok(())
}

fn validate_transition_speed(speed_ms: u16) -> Result<(), String> {
    if speed_ms > 2000 {
        return Err(String::from(
            "Transition speed must be between 0 and 2000 milliseconds",
        ));
    }

    Ok(())
}

fn get_transition_speed(key: &str) -> Result<Option<u16>, String> {
    let config = read_config()?;
    let object = config
        .as_object()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    let Some(value) = object.get(key) else {
        return Ok(None);
    };

    let speed_ms = value
        .as_u64()
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| format!("{key} must be an unsigned integer"))?;
    validate_transition_speed(speed_ms)?;
    Ok(Some(speed_ms))
}

fn set_transition_speed(key: &str, speed_ms: u16) -> Result<u16, String> {
    validate_transition_speed(speed_ms)?;

    let mut config = read_config()?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    object.insert(String::from(key), json!(speed_ms));
    write_config(&config)?;
    Ok(speed_ms)
}

// Loads the config JSON object, returning an empty object when no file exists.
// 读取配置 JSON 对象；文件不存在时返回空对象。
pub(crate) fn read_config() -> Result<Value, String> {
    let path =
        env::config_file().ok_or_else(|| String::from("Unable to locate the AppData directory"))?;

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Value::Object(Map::new()));
        }
        Err(error) => return Err(format!("Failed to read {}: {error}", path.display())),
    };

    if text.trim().is_empty() {
        return Ok(Value::Object(Map::new()));
    }

    serde_json::from_str(&text)
        .map_err(|error| format!("Failed to parse {}: {error}", path.display()))
}

// Writes the config object as pretty JSON and creates its parent directory.
// 以带缩进的 JSON 写入配置对象，并按需创建父目录。
pub(crate) fn write_config(config: &Value) -> Result<(), String> {
    let path =
        env::config_file().ok_or_else(|| String::from("Unable to locate the AppData directory"))?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create {}: {error}", parent.display()))?;
    }

    let text = serde_json::to_string_pretty(config)
        .map_err(|error| format!("Failed to serialize config: {error}"))?;

    fs::write(&path, text).map_err(|error| format!("Failed to write {}: {error}", path.display()))
}

pub fn color_scheme(rgb: [i16; 3]) -> Result<(), String> {
    validate_rgb(rgb)?;

    let mut config = read_config()?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    object.insert(String::from("color_scheme"), json!(rgb));

    write_config(&config)
}

pub fn get_color_scheme() -> Result<Option<[i16; 3]>, String> {
    let config = read_config()?;
    let values = match config.get("color_scheme") {
        Some(Value::Array(values)) => values,
        Some(_) => return Err(String::from("color_scheme must be an array")),
        None => return Ok(None),
    };

    if values.len() != 3 {
        return Err(String::from("color_scheme must contain exactly 3 channels"));
    }

    let mut rgb = [0i16; 3];
    for (index, value) in values.iter().enumerate() {
        let channel = value
            .as_i64()
            .and_then(|value| i16::try_from(value).ok())
            .ok_or_else(|| String::from("color_scheme channels must be integers"))?;
        rgb[index] = channel;
    }

    validate_rgb(rgb)?;
    Ok(Some(rgb))
}

pub fn get_pointer_shadow_settings() -> Result<Option<PointerShadowSettings>, String> {
    let config = read_config()?;
    let object = config
        .as_object()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    let Some(value) = object.get("pointer_shadow") else {
        return Ok(None);
    };

    let settings = serde_json::from_value::<PointerShadowSettings>(value.clone())
        .map_err(|error| format!("Failed to parse pointer_shadow settings: {error}"))?;
    validate_pointer_shadow(settings)?;
    Ok(Some(settings))
}

pub fn set_pointer_shadow_settings(
    size: u16,
    strength: u8,
) -> Result<PointerShadowSettings, String> {
    let settings = PointerShadowSettings { size, strength };
    validate_pointer_shadow(settings)?;

    let mut config = read_config()?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    object.insert(
        String::from("pointer_shadow"),
        json!({
            "size": settings.size,
            "strength": settings.strength,
        }),
    );
    write_config(&config)?;
    Ok(settings)
}

pub fn get_appearance_settings() -> Result<Option<AppearanceSettings>, String> {
    let config = read_config()?;
    let object = config
        .as_object()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    let Some(value) = object.get("appearance") else {
        return Ok(None);
    };

    let settings = serde_json::from_value::<AppearanceSettings>(value.clone())
        .map_err(|error| format!("Failed to parse appearance settings: {error}"))?;
    validate_appearance(&settings)?;
    Ok(Some(settings))
}

pub fn set_appearance_settings(scheme: String, mode: String) -> Result<AppearanceSettings, String> {
    let settings = AppearanceSettings { scheme, mode };
    validate_appearance(&settings)?;

    let mut config = read_config()?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| String::from("Config root must be a JSON object"))?;
    object.insert(
        String::from("appearance"),
        json!({
            "scheme": settings.scheme,
            "mode": settings.mode,
        }),
    );
    write_config(&config)?;
    Ok(settings)
}

pub fn get_theme_color_transition_speed() -> Result<Option<u16>, String> {
    get_transition_speed("theme_color_transition_speed")
}

pub fn set_theme_color_transition_speed(speed_ms: u16) -> Result<u16, String> {
    set_transition_speed("theme_color_transition_speed", speed_ms)
}

pub fn get_light_dark_transition_speed() -> Result<Option<u16>, String> {
    get_transition_speed("light_dark_transition_speed")
}

pub fn set_light_dark_transition_speed(speed_ms: u16) -> Result<u16, String> {
    set_transition_speed("light_dark_transition_speed", speed_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pointer_shadow_settings() {
        assert!(validate_pointer_shadow(PointerShadowSettings::default()).is_ok());
        assert!(
            validate_pointer_shadow(PointerShadowSettings {
                size: 39,
                strength: 10,
            })
            .is_err()
        );
        assert!(
            validate_pointer_shadow(PointerShadowSettings {
                size: 120,
                strength: 101,
            })
            .is_err()
        );
    }

    #[test]
    fn validates_appearance_settings() {
        assert!(
            validate_appearance(&AppearanceSettings {
                scheme: String::from("ocean"),
                mode: String::from("dark"),
            })
            .is_ok()
        );
        assert!(
            validate_appearance(&AppearanceSettings {
                scheme: String::from("custom"),
                mode: String::from("dark"),
            })
            .is_err()
        );
        assert!(
            validate_appearance(&AppearanceSettings {
                scheme: String::from("violet"),
                mode: String::from("system"),
            })
            .is_err()
        );
    }

    #[test]
    fn validates_transition_speeds() {
        assert!(validate_transition_speed(0).is_ok());
        assert!(validate_transition_speed(2000).is_ok());
        assert!(validate_transition_speed(2001).is_err());
    }
}
