// Save metadata, stat, and clock fields are applied through this module.
// 用于统一写入存档元数据、属性与时间字段。

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::core::error;
use crate::core::game::cheat;
use crate::core::game::checksum::apply_checksum;
use crate::core::game::stats;
use crate::core::game::world::time;
use crate::core::game::world::weather;

pub(super) const VERSION_OFFSET: usize = 0x05;
pub(super) const VERSION_LENGTH: usize = 4;
pub(super) const TITLE_OFFSET: usize = 0x09;
pub(super) const TITLE_LENGTH: usize = 100;
pub(super) const TITLE_WRITE_LENGTH: usize = 96;

pub(super) const VERSION_PC_1_00_UM: &str = "v1.0-um-exe";
pub(super) const VERSION_PC_1_00_M: &str = "v1.0-m-exe";
pub(super) const VERSION_PC_1_01_UM: &str = "v1.1-um-exe";
pub(super) const VERSION_PC_1_01_M: &str = "v1.1-m-exe";
pub(super) const VERSION_PC_2_00_UM: &str = "v2.0-um-exe";
pub(super) const VERSION_PC_2_00_GERMAN: &str = "v2.0-g-exe";
pub(super) const VERSION_PS2_1: &str = "ps2-v1";
pub(super) const VERSION_PS2_2: &str = "ps2-v2";
pub(super) const VERSION_UNKNOWN: &str = "unknown";

// Decodes the title with a few common save encodings before falling back to bytes.
// 依次尝试常见编码解码存档标题，失败时回退为逐字节文本。
fn decode_title(raw: &[u8]) -> String {
    for encoding in [encoding_rs::UTF_8, encoding_rs::GBK, encoding_rs::BIG5] {
        let (text, had_errors) = encoding.decode_without_bom_handling(raw);
        if !had_errors && !text.trim().is_empty() {
            return text.into_owned();
        }
    }
    raw.iter().map(|&b| b as char).collect()
}

// Trims the title at the first NUL byte.
// 在第一个 NUL 字节处截断存档标题。
pub(super) fn title_bytes(raw: &[u8]) -> &[u8] {
    match raw.iter().position(|&b| b == 0) {
        Some(end) => &raw[..end],
        None => raw,
    }
}

// The version is stored as a 4-byte signature at offset 0x05.
// 存档版本以 4 字节签名形式存储在偏移 0x05 处。
pub(super) fn version_id(raw: &[u8]) -> &'static str {
    match raw {
        [0x75, 0x81, 0xDA, 0x35] => VERSION_PC_1_00_UM,
        [0x83, 0xE5, 0xF3, 0x65] => VERSION_PC_1_00_M,
        [0x58, 0xBE, 0x6E, 0x9A] => VERSION_PC_1_01_UM,
        [0x5E, 0x76, 0x45, 0x93] => VERSION_PC_1_01_M,
        [0xF6, 0x8D, 0x14, 0xFD] => VERSION_PC_2_00_UM,
        [0x22, 0xCC, 0x31, 0x5D] => VERSION_PC_2_00_GERMAN,
        [0x4C, 0xDC, 0x1D, 0x64] => VERSION_PS2_1,
        _ => VERSION_UNKNOWN,
    }
}

// Maps a known version ID back to its 4-byte signature.
// 将已知版本 ID 转换回对应的 4 字节签名。
pub(super) fn version_bytes(version: &str) -> Option<[u8; VERSION_LENGTH]> {
    match version {
        VERSION_PC_1_00_UM => Some([0x75, 0x81, 0xDA, 0x35]),
        VERSION_PC_1_00_M => Some([0x83, 0xE5, 0xF3, 0x65]),
        VERSION_PC_1_01_UM => Some([0x58, 0xBE, 0x6E, 0x9A]),
        VERSION_PC_1_01_M => Some([0x5E, 0x76, 0x45, 0x93]),
        VERSION_PC_2_00_UM | VERSION_PS2_2 => Some([0xF6, 0x8D, 0x14, 0xFD]),
        VERSION_PC_2_00_GERMAN => Some([0x22, 0xCC, 0x31, 0x5D]),
        VERSION_PS2_1 => Some([0x4C, 0xDC, 0x1D, 0x64]),
        _ => None,
    }
}

// Reads the active save version signature from the file header.
// 从存档文件头读取当前存档版本签名。
pub fn save_version(path: &Path) -> String {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return String::from(VERSION_UNKNOWN),
    };

    let mut header = [0u8; VERSION_OFFSET + VERSION_LENGTH];
    if file.read_exact(&mut header).is_err() {
        return String::from(VERSION_UNKNOWN);
    }

    version_id(&header[VERSION_OFFSET..VERSION_OFFSET + VERSION_LENGTH]).to_string()
}

// Reads the user-visible save title from the file header.
// 从存档文件头读取用户可见的存档标题。
pub fn save_title(path: &Path) -> String {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return String::new(),
    };

    let mut header = [0u8; TITLE_OFFSET + TITLE_LENGTH];
    if file.read_exact(&mut header).is_err() {
        return String::new();
    }

    let raw = title_bytes(&header[TITLE_OFFSET..]);
    if raw.is_empty() {
        return String::new();
    }
    decode_title(raw)
}

// Keep the original encoding when the displayed title has not changed.
// 标题未变化时保留原有编码；需要写入时按 UTF-8 截断到字段长度。
fn encode_title(title: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(title.len());
    for character in title.chars() {
        let mut buffer = [0u8; 4];
        let encoded = character.encode_utf8(&mut buffer).as_bytes();
        if bytes.len() + encoded.len() > TITLE_WRITE_LENGTH {
            break;
        }
        bytes.extend_from_slice(encoded);
    }
    bytes
}

// Optional stat and clock values collected by the editor before saving.
// 编辑器中收集的待写入属性与时间数值。
#[derive(Default)]
pub struct SaveStats {
    pub wealth: Option<u32>,
    pub displayed_wealth: Option<u32>,
    pub island_id: Option<u32>,
    pub prestige: Option<u32>,
    pub muscle: Option<u32>,
    pub max_health: Option<u32>,
    pub health: Option<u32>,
    pub armor: Option<u32>,
    pub stamina: Option<u32>,
    pub fat: Option<u32>,
    pub lung_capacity: Option<u32>,
    pub sex_appeal: Option<u32>,
    pub gambling: Option<u32>,
    pub driving: Option<u32>,
    pub flying: Option<u32>,
    pub motorcycle: Option<u32>,
    pub bicycle: Option<u32>,
    pub minute_length: Option<u32>,
    pub hour: Option<u8>,
    pub minute: Option<u8>,
    pub weekday: Option<u8>,
    pub time_state: Option<time::TimeState>,
    pub previous_weather: Option<u16>,
    pub current_weather: Option<u16>,
    pub forced_weather: Option<u16>,
    pub cheated: Option<bool>,
    pub times_cheated: Option<u32>,
}

impl SaveStats {
    // Applies every requested stat and clock field, stopping on the first failure.
    // 写入所有请求的属性与时间字段，任一失败即停止。
    fn apply(&self, data: &mut [u8]) -> Result<(), String> {
        if let Some(value) = self.wealth {
            stats::set_wealth(data, value)?;
        }
        if let Some(value) = self.displayed_wealth {
            stats::set_displayed_wealth(data, value)?;
        }
        if let Some(value) = self.island_id {
            stats::set_current_island(data, value)?;
        }
        if let Some(value) = self.prestige {
            stats::set_prestige(data, value)?;
        }
        if let Some(value) = self.muscle {
            stats::set_muscle(data, value)?;
        }
        if let Some(value) = self.max_health {
            stats::set_max_health(data, value)?;
        }
        if let Some(value) = self.health {
            stats::set_health(data, value)?;
        }
        if let Some(value) = self.armor {
            stats::set_armor(data, value)?;
        }
        if let Some(value) = self.stamina {
            stats::set_stamina(data, value)?;
        }
        if let Some(value) = self.fat {
            stats::set_fat(data, value)?;
        }
        if let Some(value) = self.lung_capacity {
            stats::set_lung_capacity(data, value)?;
        }
        if let Some(value) = self.sex_appeal {
            stats::set_sex_appeal(data, value)?;
        }
        if let Some(value) = self.gambling {
            stats::set_gambling(data, value)?;
        }
        if let Some(value) = self.driving {
            stats::set_driving(data, value)?;
        }
        if let Some(value) = self.flying {
            stats::set_flying(data, value)?;
        }
        if let Some(value) = self.motorcycle {
            stats::set_motorcycle(data, value)?;
        }
        if let Some(value) = self.bicycle {
            stats::set_bicycle(data, value)?;
        }
        if let Some(value) = self.minute_length {
            time::set_minute_length(data, value)?;
        }
        if let Some(value) = self.hour {
            time::set_hour(data, value)?;
        }
        if let Some(value) = self.minute {
            time::set_minute(data, value)?;
        }
        if let Some(value) = self.weekday {
            time::set_weekday(data, value)?;
        }
        if let Some(value) = self.time_state {
            time::set_time(data, &value)?;
        }
        if let Some(value) = self.previous_weather {
            weather::set_previous_weather(data, value)?;
        }
        if let Some(value) = self.current_weather {
            weather::set_current_weather(data, value)?;
        }
        if let Some(value) = self.forced_weather {
            weather::set_forced_weather(data, value)?;
        }
        if let Some(value) = self.cheated {
            cheat::set_cheated(data, value)?;
        }
        if let Some(value) = self.times_cheated {
            cheat::set_times_cheated(data, value)?;
        }
        Ok(())
    }
}

// Applies metadata and stat changes, then refreshes the save checksum.
// 写入元数据与属性修改后重新计算存档校验和。
pub fn save_metadata(
    path: &Path,
    title: &str,
    version: &str,
    stats: &SaveStats,
) -> Result<(), String> {
    let mut data = std::fs::read(path).map_err(|_| String::from(error::READ_SAVE))?;

    if data.len() < TITLE_OFFSET + TITLE_WRITE_LENGTH
        || data.len() < VERSION_OFFSET + VERSION_LENGTH
    {
        return Err(String::from(error::INCOMPLETE_SAVE));
    }

    stats.apply(&mut data)?;

    let signature =
        version_bytes(version).ok_or_else(|| String::from(error::UNKNOWN_SAVE_VERSION))?;
    data[VERSION_OFFSET..VERSION_OFFSET + VERSION_LENGTH].copy_from_slice(&signature);

    let current_title = title_bytes(&data[TITLE_OFFSET..TITLE_OFFSET + TITLE_WRITE_LENGTH]);
    if decode_title(current_title) != title {
        let encoded = encode_title(title);
        let field = &mut data[TITLE_OFFSET..TITLE_OFFSET + TITLE_WRITE_LENGTH];
        field.fill(0);
        field[..encoded.len()].copy_from_slice(&encoded);
    }

    apply_checksum(&mut data);

    std::fs::write(path, data).map_err(|_| String::from(error::WRITE_SAVE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::game::checksum::{CHECKSUM_LENGTH, calculate_checksum};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn version_id_matches_known_signatures() {
        assert_eq!(version_id(&[0x75, 0x81, 0xDA, 0x35]), VERSION_PC_1_00_UM);
        assert_eq!(version_id(&[0x83, 0xE5, 0xF3, 0x65]), VERSION_PC_1_00_M);
        assert_eq!(version_id(&[0x58, 0xBE, 0x6E, 0x9A]), VERSION_PC_1_01_UM);
        assert_eq!(version_id(&[0x5E, 0x76, 0x45, 0x93]), VERSION_PC_1_01_M);
        assert_eq!(version_id(&[0xF6, 0x8D, 0x14, 0xFD]), VERSION_PC_2_00_UM);
        assert_eq!(
            version_id(&[0x22, 0xCC, 0x31, 0x5D]),
            VERSION_PC_2_00_GERMAN
        );
        assert_eq!(version_id(&[0x4C, 0xDC, 0x1D, 0x64]), VERSION_PS2_1);
    }

    #[test]
    fn version_id_falls_back_for_unknown_signatures() {
        assert_eq!(version_id(&[0, 0, 0, 0]), VERSION_UNKNOWN);
        assert_eq!(version_id(&[]), VERSION_UNKNOWN);
    }

    #[test]
    fn version_bytes_rejects_unknown_ids() {
        assert_eq!(
            version_bytes(VERSION_PC_1_00_UM),
            Some([0x75, 0x81, 0xDA, 0x35])
        );
        assert_eq!(version_bytes(VERSION_PS2_2), Some([0xF6, 0x8D, 0x14, 0xFD]));
        assert_eq!(version_bytes("nope"), None);
    }

    #[test]
    fn calculate_checksum_wraps_like_the_game() {
        assert_eq!(calculate_checksum(&[1, 2, 3]), 6);
        assert_eq!(calculate_checksum(&[0xFF, 0xFF, 0xFF, 0xFF]), 0x3FC);
    }

    #[test]
    fn save_metadata_updates_title_version_and_checksum() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-{}-{}.b",
            std::process::id(),
            unique
        ));
        std::fs::write(&path, vec![0u8; 128]).unwrap();

        save_metadata(&path, "测试存档", VERSION_PC_1_00_UM, &SaveStats::default()).unwrap();

        let data = std::fs::read(&path).unwrap();
        assert_eq!(
            &data[VERSION_OFFSET..VERSION_OFFSET + VERSION_LENGTH],
            &[0x75, 0x81, 0xDA, 0x35]
        );
        assert_eq!(
            title_bytes(&data[TITLE_OFFSET..TITLE_OFFSET + TITLE_WRITE_LENGTH]),
            "测试存档".as_bytes()
        );
        let checksum_end = data.len() - CHECKSUM_LENGTH;
        assert_eq!(
            &data[checksum_end..],
            &calculate_checksum(&data[..checksum_end]).to_le_bytes()
        );

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_metadata_applies_island_weather_and_cheat_fields() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-world-{}-{}.b",
            std::process::id(),
            unique
        ));

        let mut data = vec![0u8; 202_752];
        for block_index in 0..=16 {
            let offset = 128 + block_index * 32;
            data[offset..offset + 5].copy_from_slice(b"BLOCK");
        }
        std::fs::write(&path, data).unwrap();

        let stats = SaveStats {
            island_id: Some(2),
            previous_weather: Some(1),
            current_weather: Some(8),
            forced_weather: Some(weather::FORCED_WEATHER_NONE),
            cheated: Some(true),
            times_cheated: Some(123_456),
            displayed_wealth: Some(987_654),
            ..SaveStats::default()
        };
        save_metadata(&path, "测试天气", VERSION_PC_1_00_UM, &stats).unwrap();

        let data = std::fs::read(&path).unwrap();
        assert_eq!(
            weather::weather_from_data(&data),
            Some(weather::WeatherState {
                previous: 1,
                current: 8,
                forced: weather::FORCED_WEATHER_NONE,
            })
        );
        assert_eq!(cheat::cheated_from_data(&data), Some(true));
        assert_eq!(cheat::times_cheated_from_data(&data), Some(123_456));
        assert_eq!(stats::current_island(&path), Some(2));
        assert_eq!(stats::displayed_wealth(&path), Some(987_654));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_metadata_applies_the_complete_time_snapshot() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-time-{}-{}.b",
            std::process::id(),
            unique
        ));

        let mut data = vec![0u8; 202_752];
        data[..5].copy_from_slice(b"BLOCK");
        std::fs::write(&path, data).unwrap();

        let expected = time::TimeState {
            month: 8,
            day: 14,
            hour: 21,
            minute: 37,
            weekday: 6,
            minute_length: 2500,
            copy_flag: true,
            copied_month: 7,
            copied_day: 13,
            copied_hour: 20,
            copied_minute: 36,
            system_year: 2026,
            system_month: 12,
            system_weekday: 2,
            system_day: 1,
            system_hour: 9,
            system_minute: 45,
            system_second: 32,
            system_millisecond: 123,
        };
        let stats = SaveStats {
            time_state: Some(expected),
            ..SaveStats::default()
        };
        save_metadata(&path, "时间测试", VERSION_PC_1_00_UM, &stats).unwrap();

        let data = std::fs::read(&path).unwrap();
        assert_eq!(time::time_from_data(&data), Some(expected));

        std::fs::remove_file(path).unwrap();
    }
}
