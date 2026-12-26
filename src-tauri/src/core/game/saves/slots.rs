// Enumerates save slots and maps internal IDs to `GTASAsfN.b` paths.
// 用于枚举存档槽位，并将内部编号映射到 `GTASAsfN.b` 路径。

use serde::Serialize;

use crate::core::env;
use crate::core::fs;

use super::format::save_title;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveEntry {
    pub save_id: i8,
    pub slot: u32,
    pub name: String,
}

// Parses a `GTASAsfN.b` filename into a 1-based slot number.
// 从 `GTASAsfN.b` 文件名解析出从 1 开始的槽位编号。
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

// Builds the save path for a zero-based internal save ID.
// 根据从 0 开始的内部存档编号生成存档路径。
pub fn get_save_path(id: &i8) -> String {
    let Some(gtasa_dir) = env::gtasa_user_files() else {
        return String::new();
    };
    gtasa_dir
        .join(format!("GTASAsf{}.b", id + 1))
        .to_string_lossy()
        .into_owned()
}

// Returns the titles of all eight save slots, using empty strings for missing files.
// 返回八个存档槽位的标题，缺失的槽位使用空字符串。
pub fn get_save_slots() -> Vec<String> {
    (0i8..8)
        .map(|slot| {
            let path = get_save_path(&slot);
            save_title(std::path::Path::new(&path))
        })
        .collect()
}

// Lists existing saves sorted by slot number.
// 按槽位编号列出当前存在的存档。
pub fn get_saves_name() -> Vec<SaveEntry> {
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
    saves
        .into_iter()
        .map(|(slot, name)| SaveEntry {
            save_id: (slot - 1) as i8,
            slot,
            name,
        })
        .collect()
}
