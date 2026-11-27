use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::core::env;
use crate::core::fs;

const TITLE_OFFSET: usize = 0x09;
const TITLE_LENGTH: usize = 100;

fn save_slot(name: &str) -> Option<u32> {
    let bytes = name.as_bytes();
    if bytes.len() != 10
        || !bytes[..7].eq_ignore_ascii_case(b"GTASAsf")
        || !bytes[8..].eq_ignore_ascii_case(b".b")
    {
        return None;
    }
    let slot = (bytes[7] as char).to_digit(10)?;
    (1..=8).contains(&slot).then_some(slot)
}

fn decode_title(raw: &[u8]) -> String {
    for encoding in [encoding_rs::UTF_8, encoding_rs::GBK, encoding_rs::BIG5] {
        let (text, had_errors) = encoding.decode_without_bom_handling(raw);
        if !had_errors && !text.trim().is_empty() {
            return text.into_owned();
        }
    }
    raw.iter().map(|&b| b as char).collect()
}

fn save_title(path: &Path) -> String {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return String::new(),
    };

    let mut header = [0u8; TITLE_OFFSET + TITLE_LENGTH];
    if file.read_exact(&mut header).is_err() {
        return String::new();
    }

    let raw = &header[TITLE_OFFSET..];
    let raw = match raw.iter().position(|&b| b == 0) {
        Some(end) => &raw[..end],
        None => raw,
    };
    if raw.is_empty() {
        return String::new();
    }
    decode_title(raw)
}

pub fn get_saves_name() -> Vec<String> {
    let Some(dir) = env::gtasa_user_files() else {
        return Vec::new();
    };

    let mut saves: Vec<(u32, String)> = fs::list_files(&dir)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| {
            let slot = save_slot(&name)?;
            Some((slot, save_title(&dir.join(name))))
        })
        .collect();
    saves.sort_by_key(|(slot, _)| *slot);
    saves.into_iter().map(|(_, title)| title).collect()
}

pub fn get_save_path(id: &i8) -> String {
    let gtasa_dir = env::gtasa_user_files();
    format!("{}\\GTASAsf{}.b", gtasa_dir.unwrap_or_default().display(), id + 1)
}
