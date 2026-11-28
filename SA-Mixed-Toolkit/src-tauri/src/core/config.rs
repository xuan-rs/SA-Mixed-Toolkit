use std::fs;

use serde_json::{Map, Value, json};

use super::env;

fn validate_rgb(rgb: [i16; 3]) -> Result<(), String> {
    if rgb.iter().all(|channel| (0..=255).contains(channel)) {
        Ok(())
    } else {
        Err(String::from("Color channels must be between 0 and 255"))
    }
}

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
