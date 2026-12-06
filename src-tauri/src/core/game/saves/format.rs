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
const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const MISSION_PACK_OFFSET_AFTER_MARKER: usize = 0x0068;
const GAME_SPEED_OFFSET_AFTER_MARKER: usize = 0x0098;
const GAME_SPEED_LENGTH: usize = 4;
const TICK_TIME_OFFSET_AFTER_MARKER: usize = 0x00a0;
const TICK_TIME_LENGTH: usize = 4;
const FRAME_COUNTER_OFFSET_AFTER_MARKER: usize = 0x00a4;
const FRAME_COUNTER_LENGTH: usize = 4;
const VEHICLE_CAMERA_VIEW_OFFSET_AFTER_MARKER: usize = 0x00bc;
const VEHICLE_CAMERA_VIEW_LENGTH: usize = 4;
const ON_FOOT_CAMERA_VIEW_OFFSET_AFTER_MARKER: usize = 0x00c0;
const ON_FOOT_CAMERA_VIEW_LENGTH: usize = 4;
const GERMAN_VERSION_FLAG_OFFSET_AFTER_MARKER: usize = 0x00ed;
const ORIGINAL_INTERIOR_COLOR_OFFSET_AFTER_MARKER: usize = 0x00cc;
const INTERIOR_COLOR_FLAG_OFFSET_AFTER_MARKER: usize = 0x00d0;
const CHANGED_INTERIOR_COLOR_OFFSET_AFTER_MARKER: usize = 0x00d8;
const CENSORSHIP_FLAG_OFFSET_AFTER_MARKER: usize = 0x00ee;
const MOVIE_CAMERA_HELP_OFFSET_AFTER_MARKER: usize = 0x011c;

pub(super) const VERSION_PC_1_00_UM: &str = "v1.0-um-exe";
pub(super) const VERSION_PC_1_00_M: &str = "v1.0-m-exe";
pub(super) const VERSION_PC_1_01_UM: &str = "v1.1-um-exe";
pub(super) const VERSION_PC_1_01_M: &str = "v1.1-m-exe";
pub(super) const VERSION_PC_2_00_UM: &str = "v2.0-um-exe";
pub(super) const VERSION_PC_2_00_GERMAN: &str = "v2.0-g-exe";
pub(super) const VERSION_PS2_1: &str = "ps2-v1";
pub(super) const VERSION_PS2_2: &str = "ps2-v2";
pub(super) const VERSION_MOBILE_1_06: &str = "mobile-v1.06";
pub(super) const VERSION_PC_2_00_AUSTRIAN: &str = "v2.0-austrian";
pub(super) const VERSION_UNKNOWN: &str = "unknown";
pub(super) const VERSION_UNKNOWN_ZERO: &str = "unknown-zero";

// Decodes save titles as UTF-8, ignoring any malformed trailing bytes.
// 使用 UTF-8 解码存档标题，并忽略无效的尾部字节。
fn decode_title(raw: &[u8]) -> String {
    match std::str::from_utf8(raw) {
        Ok(text) => text.to_owned(),
        Err(error) => String::from_utf8_lossy(&raw[..error.valid_up_to()]).into_owned(),
    }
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
pub(super) fn version_id(raw: &[u8]) -> String {
    let Ok(bytes) = <[u8; VERSION_LENGTH]>::try_from(raw) else {
        return String::from(VERSION_UNKNOWN);
    };
    let id = u32::from_le_bytes(bytes);
    match id {
        0x35DA8175 => String::from(VERSION_PC_1_00_UM),
        0x65F3E583 => String::from(VERSION_PC_1_00_M),
        0x9A6EBE58 => String::from(VERSION_PC_1_01_UM),
        0x9345765E => String::from(VERSION_PC_1_01_M),
        0xFD148DF6 => String::from(VERSION_PC_2_00_UM),
        0x5D31CC22 => String::from(VERSION_PC_2_00_GERMAN),
        0x641DDC4C => String::from(VERSION_PS2_1),
        0x147728C3 => String::from(VERSION_MOBILE_1_06),
        0x8C2B1C54 => String::from(VERSION_PC_2_00_AUSTRIAN),
        0 => String::from(VERSION_UNKNOWN_ZERO),
        _ => format!("unknown-id:0x{id:08X}"),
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
        VERSION_MOBILE_1_06 => Some([0xC3, 0x28, 0x77, 0x14]),
        VERSION_PC_2_00_AUSTRIAN => Some([0x54, 0x1C, 0x2B, 0x8C]),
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

    version_id(&header[VERSION_OFFSET..VERSION_OFFSET + VERSION_LENGTH])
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

fn german_version_flag_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(GERMAN_VERSION_FLAG_OFFSET_AFTER_MARKER)?;
    (offset < data.len()).then_some(offset)
}

fn block_field_offset(data: &[u8], relative_offset: usize, length: usize) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(relative_offset)?;
    offset
        .checked_add(length)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn block_u32(data: &[u8], relative_offset: usize) -> Option<u32> {
    let offset = block_field_offset(data, relative_offset, 4)?;
    Some(u32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?))
}

fn set_block_u32(
    data: &mut [u8],
    relative_offset: usize,
    value: u32,
    missing_error: &str,
) -> Result<(), String> {
    let offset = block_field_offset(data, relative_offset, 4)
        .ok_or_else(|| String::from(missing_error))?;
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn block_u8(data: &[u8], relative_offset: usize) -> Option<u8> {
    let offset = block_field_offset(data, relative_offset, 1)?;
    data.get(offset).copied()
}

fn set_block_u8(
    data: &mut [u8],
    relative_offset: usize,
    value: u8,
    missing_error: &str,
) -> Result<(), String> {
    let offset = block_field_offset(data, relative_offset, 1)
        .ok_or_else(|| String::from(missing_error))?;
    data[offset] = value;
    Ok(())
}

pub fn original_interior_color(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    block_u32(&data, ORIGINAL_INTERIOR_COLOR_OFFSET_AFTER_MARKER)
}

pub(super) fn set_original_interior_color(data: &mut [u8], value: u32) -> Result<(), String> {
    set_block_u32(
        data,
        ORIGINAL_INTERIOR_COLOR_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_ORIGINAL_INTERIOR_COLOR,
    )
}

pub fn interior_color_flag(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    block_u8(&data, INTERIOR_COLOR_FLAG_OFFSET_AFTER_MARKER)
}

pub(super) fn set_interior_color_flag(data: &mut [u8], value: u8) -> Result<(), String> {
    set_block_u8(
        data,
        INTERIOR_COLOR_FLAG_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_INTERIOR_COLOR_FLAG,
    )
}

pub fn changed_interior_color(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    block_u32(&data, CHANGED_INTERIOR_COLOR_OFFSET_AFTER_MARKER)
}

pub(super) fn set_changed_interior_color(data: &mut [u8], value: u32) -> Result<(), String> {
    set_block_u32(
        data,
        CHANGED_INTERIOR_COLOR_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_CHANGED_INTERIOR_COLOR,
    )
}

pub fn censorship_flag(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    block_u8(&data, CENSORSHIP_FLAG_OFFSET_AFTER_MARKER)
}

pub(super) fn set_censorship_flag(data: &mut [u8], value: u8) -> Result<(), String> {
    set_block_u8(
        data,
        CENSORSHIP_FLAG_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_CENSORSHIP_FLAG,
    )
}

pub fn movie_camera_help(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    block_u8(&data, MOVIE_CAMERA_HELP_OFFSET_AFTER_MARKER)
}

pub(super) fn set_movie_camera_help(data: &mut [u8], value: u8) -> Result<(), String> {
    set_block_u8(
        data,
        MOVIE_CAMERA_HELP_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_MOVIE_CAMERA_HELP,
    )
}

fn mission_pack_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(MISSION_PACK_OFFSET_AFTER_MARKER)?;
    (offset < data.len()).then_some(offset)
}

fn game_speed_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(GAME_SPEED_OFFSET_AFTER_MARKER)?;
    offset
        .checked_add(GAME_SPEED_LENGTH)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn frame_counter_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(FRAME_COUNTER_OFFSET_AFTER_MARKER)?;
    offset
        .checked_add(FRAME_COUNTER_LENGTH)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn vehicle_camera_view_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(VEHICLE_CAMERA_VIEW_OFFSET_AFTER_MARKER)?;
    offset
        .checked_add(VEHICLE_CAMERA_VIEW_LENGTH)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn on_foot_camera_view_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(ON_FOOT_CAMERA_VIEW_OFFSET_AFTER_MARKER)?;
    offset
        .checked_add(ON_FOOT_CAMERA_VIEW_LENGTH)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn on_foot_camera_view_from_data(data: &[u8]) -> Option<u32> {
    let offset = on_foot_camera_view_offset(data)?;
    let bytes = data.get(offset..offset + ON_FOOT_CAMERA_VIEW_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn on_foot_camera_view(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    on_foot_camera_view_from_data(&data)
}

pub(super) fn set_on_foot_camera_view(data: &mut [u8], value: u32) -> Result<(), String> {
    if !(1..=4).contains(&value) {
        return Err(String::from(error::INVALID_ON_FOOT_CAMERA_VIEW));
    }

    let offset = on_foot_camera_view_offset(data)
        .ok_or_else(|| String::from(error::MISSING_ON_FOOT_CAMERA_VIEW))?;
    data[offset..offset + ON_FOOT_CAMERA_VIEW_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn vehicle_camera_view_from_data(data: &[u8]) -> Option<u32> {
    let offset = vehicle_camera_view_offset(data)?;
    let bytes = data.get(offset..offset + VEHICLE_CAMERA_VIEW_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn vehicle_camera_view(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    vehicle_camera_view_from_data(&data)
}

pub(super) fn set_vehicle_camera_view(data: &mut [u8], value: u32) -> Result<(), String> {
    if value > 4 {
        return Err(String::from(error::INVALID_VEHICLE_CAMERA_VIEW));
    }

    let offset = vehicle_camera_view_offset(data)
        .ok_or_else(|| String::from(error::MISSING_VEHICLE_CAMERA_VIEW))?;
    data[offset..offset + VEHICLE_CAMERA_VIEW_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn frame_counter_from_data(data: &[u8]) -> Option<u32> {
    let offset = frame_counter_offset(data)?;
    let bytes = data.get(offset..offset + FRAME_COUNTER_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn frame_counter(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    frame_counter_from_data(&data)
}

pub(super) fn set_frame_counter(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset =
        frame_counter_offset(data).ok_or_else(|| String::from(error::MISSING_FRAME_COUNTER))?;
    data[offset..offset + FRAME_COUNTER_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn game_speed_from_data(data: &[u8]) -> Option<f32> {
    let offset = game_speed_offset(data)?;
    let bytes = data.get(offset..offset + GAME_SPEED_LENGTH)?;
    let value = f32::from_le_bytes(bytes.try_into().ok()?);
    value.is_finite().then_some(value)
}

pub fn game_speed(path: &Path) -> Option<f32> {
    let data = std::fs::read(path).ok()?;
    game_speed_from_data(&data)
}

pub(super) fn set_game_speed(data: &mut [u8], value: f32) -> Result<(), String> {
    if !value.is_finite() || value > 4.0 {
        return Err(String::from(error::INVALID_GAME_SPEED));
    }

    let offset =
        game_speed_offset(data).ok_or_else(|| String::from(error::MISSING_GAME_SPEED))?;
    data[offset..offset + GAME_SPEED_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn mission_pack_from_data(data: &[u8]) -> Option<u8> {
    Some(*data.get(mission_pack_offset(data)?)?)
}

pub fn mission_pack(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    mission_pack_from_data(&data)
}

pub(super) fn set_mission_pack(data: &mut [u8], mission_pack: u8) -> Result<(), String> {
    let offset =
        mission_pack_offset(data).ok_or_else(|| String::from(error::MISSING_MISSION_PACK))?;
    data[offset] = mission_pack;
    Ok(())
}

fn german_version_flag_from_data(data: &[u8]) -> Option<u8> {
    let flag = *data.get(german_version_flag_offset(data)?)?;
    (flag <= 1).then_some(flag)
}

pub fn german_version_flag(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    german_version_flag_from_data(&data)
}

pub(super) fn set_german_version_flag(data: &mut [u8], flag: u8) -> Result<(), String> {
    if flag > 1 {
        return Err(String::from(error::INVALID_GERMAN_VERSION_FLAG));
    }

    let offset = german_version_flag_offset(data)
        .ok_or_else(|| String::from(error::MISSING_GERMAN_VERSION_FLAG))?;
    data[offset] = flag;
    Ok(())
}

fn tick_time_offset(data: &[u8]) -> Option<usize> {
    let block_offset = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    let offset = block_offset
        .checked_add(BLOCK_LENGTH)?
        .checked_add(TICK_TIME_OFFSET_AFTER_MARKER)?;
    offset
        .checked_add(TICK_TIME_LENGTH)
        .filter(|&end| end <= data.len())
        .map(|_| offset)
}

fn tick_time_from_data(data: &[u8]) -> Option<f32> {
    let offset = tick_time_offset(data)?;
    let bytes = data.get(offset..offset + TICK_TIME_LENGTH)?;
    let value = f32::from_le_bytes(bytes.try_into().ok()?);
    value.is_finite().then_some(value)
}

pub fn tick_time(path: &Path) -> Option<f32> {
    let data = std::fs::read(path).ok()?;
    tick_time_from_data(&data)
}

pub(super) fn set_tick_time(data: &mut [u8], value: f32) -> Result<(), String> {
    if !value.is_finite() {
        return Err(String::from(error::INVALID_TICK_TIME));
    }

    let offset = tick_time_offset(data).ok_or_else(|| String::from(error::MISSING_TICK_TIME))?;
    data[offset..offset + TICK_TIME_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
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
    pub interior_id: Option<u32>,
    pub position: Option<[f32; 3]>,
    pub max_wanted_level: Option<u32>,
    pub max_chaos: Option<u32>,
    pub car_theft_help_shown: Option<bool>,
    pub taxi_nitro: Option<bool>,
    pub prostitute_pays_player: Option<bool>,
    pub riot_mode: Option<bool>,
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
    pub weather_timer: Option<u32>,
    pub german_version_flag: Option<u8>,
    pub original_interior_color: Option<u32>,
    pub interior_color_flag: Option<u8>,
    pub changed_interior_color: Option<u32>,
    pub censorship_flag: Option<u8>,
    pub movie_camera_help: Option<u8>,
    pub mission_pack: Option<u8>,
    pub game_speed: Option<f32>,
    pub frame_counter: Option<u32>,
    pub vehicle_camera_view: Option<u32>,
    pub on_foot_camera_view: Option<u32>,
    pub tick_time: Option<f32>,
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
        if let Some(value) = self.interior_id {
            stats::set_current_interior_id(data, value)?;
        }
        if let Some(value) = self.position {
            stats::set_current_position(data, value)?;
        }
        if let Some(value) = self.max_wanted_level {
            stats::set_max_wanted_level(data, value)?;
        }
        if let Some(value) = self.max_chaos {
            stats::set_max_chaos(data, value)?;
        }
        if let Some(value) = self.car_theft_help_shown {
            stats::set_car_theft_help_shown(data, value)?;
        }
        if let Some(value) = self.taxi_nitro {
            stats::set_taxi_nitro(data, value)?;
        }
        if let Some(value) = self.prostitute_pays_player {
            stats::set_prostitute_pays_player(data, value)?;
        }
        if let Some(value) = self.riot_mode {
            stats::set_riot_mode(data, value)?;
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
        if let Some(value) = self.weather_timer {
            weather::set_weather_timer(data, value)?;
        }
        if let Some(value) = self.german_version_flag {
            set_german_version_flag(data, value)?;
        }
        if let Some(value) = self.original_interior_color {
            set_original_interior_color(data, value)?;
        }
        if let Some(value) = self.interior_color_flag {
            set_interior_color_flag(data, value)?;
        }
        if let Some(value) = self.changed_interior_color {
            set_changed_interior_color(data, value)?;
        }
        if let Some(value) = self.censorship_flag {
            set_censorship_flag(data, value)?;
        }
        if let Some(value) = self.movie_camera_help {
            set_movie_camera_help(data, value)?;
        }
        if let Some(value) = self.mission_pack {
            set_mission_pack(data, value)?;
        }
        if let Some(value) = self.game_speed {
            set_game_speed(data, value)?;
        }
        if let Some(value) = self.frame_counter {
            set_frame_counter(data, value)?;
        }
        if let Some(value) = self.vehicle_camera_view {
            set_vehicle_camera_view(data, value)?;
        }
        if let Some(value) = self.on_foot_camera_view {
            set_on_foot_camera_view(data, value)?;
        }
        if let Some(value) = self.tick_time {
            set_tick_time(data, value)?;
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
    fn reads_and_writes_the_german_version_flag_byte() {
        let mut data = vec![0u8; BLOCK_LENGTH + GERMAN_VERSION_FLAG_OFFSET_AFTER_MARKER + 1];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(german_version_flag_from_data(&data), Some(0));
        set_german_version_flag(&mut data, 1).unwrap();
        assert_eq!(german_version_flag_from_data(&data), Some(1));
        set_german_version_flag(&mut data, 0).unwrap();
        assert_eq!(german_version_flag_from_data(&data), Some(0));
        assert_eq!(
            set_german_version_flag(&mut data, 2),
            Err(String::from(error::INVALID_GERMAN_VERSION_FLAG))
        );
    }

    #[test]
    fn reads_and_writes_the_mission_pack_byte() {
        let mut data =
            vec![0u8; BLOCK_LENGTH + MISSION_PACK_OFFSET_AFTER_MARKER + 1];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(mission_pack_from_data(&data), Some(0));
        set_mission_pack(&mut data, u8::MAX).unwrap();
        assert_eq!(mission_pack_from_data(&data), Some(u8::MAX));
        set_mission_pack(&mut data, 0).unwrap();
        assert_eq!(mission_pack_from_data(&data), Some(0));
        let short_length = data.len() - 1;
        assert_eq!(
            set_mission_pack(&mut data[..short_length], 1),
            Err(String::from(error::MISSING_MISSION_PACK))
        );
    }

    #[test]
    fn reads_and_writes_game_speed_as_a_float() {
        let mut data = vec![0u8; BLOCK_LENGTH + GAME_SPEED_OFFSET_AFTER_MARKER + GAME_SPEED_LENGTH];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(game_speed_from_data(&data), Some(0.0));
        set_game_speed(&mut data, 1.5).unwrap();
        assert_eq!(game_speed_from_data(&data), Some(1.5));
        assert_eq!(
            set_game_speed(&mut data, f32::INFINITY),
            Err(String::from(error::INVALID_GAME_SPEED))
        );
        set_game_speed(&mut data, f32::MIN).unwrap();
        assert_eq!(game_speed_from_data(&data), Some(f32::MIN));
        set_game_speed(&mut data, 4.0).unwrap();
        assert_eq!(game_speed_from_data(&data), Some(4.0));
        assert_eq!(
            set_game_speed(&mut data, 4.0001),
            Err(String::from(error::INVALID_GAME_SPEED))
        );
        assert_eq!(
            set_game_speed(&mut data, f32::NAN),
            Err(String::from(error::INVALID_GAME_SPEED))
        );
        let short_length = data.len() - 1;
        assert_eq!(
            set_game_speed(&mut data[..short_length], 1.0),
            Err(String::from(error::MISSING_GAME_SPEED))
        );
    }

    #[test]
    fn reads_and_writes_the_full_frame_counter_range() {
        let mut data =
            vec![0u8; BLOCK_LENGTH + FRAME_COUNTER_OFFSET_AFTER_MARKER + FRAME_COUNTER_LENGTH];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(frame_counter_from_data(&data), Some(0));
        set_frame_counter(&mut data, u32::MAX).unwrap();
        assert_eq!(frame_counter_from_data(&data), Some(u32::MAX));
        set_frame_counter(&mut data, 0).unwrap();
        assert_eq!(frame_counter_from_data(&data), Some(0));
        let short_length = data.len() - 1;
        assert_eq!(
            set_frame_counter(&mut data[..short_length], 1),
            Err(String::from(error::MISSING_FRAME_COUNTER))
        );
    }

    #[test]
    fn reads_and_writes_vehicle_camera_view_modes() {
        let mut data = vec![
            0u8;
            BLOCK_LENGTH + VEHICLE_CAMERA_VIEW_OFFSET_AFTER_MARKER + VEHICLE_CAMERA_VIEW_LENGTH
        ];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(vehicle_camera_view_from_data(&data), Some(0));
        set_vehicle_camera_view(&mut data, 4).unwrap();
        assert_eq!(vehicle_camera_view_from_data(&data), Some(4));
        assert_eq!(
            set_vehicle_camera_view(&mut data, 5),
            Err(String::from(error::INVALID_VEHICLE_CAMERA_VIEW))
        );
        let short_length = data.len() - 1;
        assert_eq!(
            set_vehicle_camera_view(&mut data[..short_length], 2),
            Err(String::from(error::MISSING_VEHICLE_CAMERA_VIEW))
        );
    }

    #[test]
    fn reads_and_writes_on_foot_camera_view_modes() {
        let mut data = vec![
            0u8;
            BLOCK_LENGTH + ON_FOOT_CAMERA_VIEW_OFFSET_AFTER_MARKER + ON_FOOT_CAMERA_VIEW_LENGTH
        ];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(on_foot_camera_view_from_data(&data), Some(0));
        set_on_foot_camera_view(&mut data, 1).unwrap();
        assert_eq!(on_foot_camera_view_from_data(&data), Some(1));
        set_on_foot_camera_view(&mut data, 4).unwrap();
        assert_eq!(on_foot_camera_view_from_data(&data), Some(4));
        assert_eq!(
            set_on_foot_camera_view(&mut data, 0),
            Err(String::from(error::INVALID_ON_FOOT_CAMERA_VIEW))
        );
        assert_eq!(
            set_on_foot_camera_view(&mut data, 5),
            Err(String::from(error::INVALID_ON_FOOT_CAMERA_VIEW))
        );
        let short_length = data.len() - 1;
        assert_eq!(
            set_on_foot_camera_view(&mut data[..short_length], 2),
            Err(String::from(error::MISSING_ON_FOOT_CAMERA_VIEW))
        );
    }

    #[test]
    fn reads_and_writes_tick_time_as_a_float() {
        let mut data = vec![0u8; BLOCK_LENGTH + TICK_TIME_OFFSET_AFTER_MARKER + TICK_TIME_LENGTH];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);

        assert_eq!(tick_time_from_data(&data), Some(0.0));
        set_tick_time(&mut data, -1.25).unwrap();
        assert_eq!(tick_time_from_data(&data), Some(-1.25));
        assert_eq!(
            set_tick_time(&mut data, f32::NAN),
            Err(String::from(error::INVALID_TICK_TIME))
        );
        let short_length = data.len() - 1;
        assert_eq!(
            set_tick_time(&mut data[..short_length], 1.0),
            Err(String::from(error::MISSING_TICK_TIME))
        );
    }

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
        assert_eq!(version_id(&[0xC3, 0x28, 0x77, 0x14]), VERSION_MOBILE_1_06);
        assert_eq!(
            version_id(&[0x54, 0x1C, 0x2B, 0x8C]),
            VERSION_PC_2_00_AUSTRIAN
        );
    }

    #[test]
    fn version_id_reports_unknown_signatures() {
        assert_eq!(version_id(&[0, 0, 0, 0]), VERSION_UNKNOWN_ZERO);
        assert_eq!(version_id(&[1, 0, 0, 0]), "unknown-id:0x00000001");
        assert_eq!(version_id(&[]), VERSION_UNKNOWN);
    }

    #[test]
    fn version_bytes_rejects_unknown_ids() {
        assert_eq!(
            version_bytes(VERSION_PC_1_00_UM),
            Some([0x75, 0x81, 0xDA, 0x35])
        );
        assert_eq!(version_bytes(VERSION_PS2_2), Some([0xF6, 0x8D, 0x14, 0xFD]));
        assert_eq!(
            version_bytes(VERSION_MOBILE_1_06),
            Some([0xC3, 0x28, 0x77, 0x14])
        );
        assert_eq!(
            version_bytes(VERSION_PC_2_00_AUSTRIAN),
            Some([0x54, 0x1C, 0x2B, 0x8C])
        );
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
    fn decodes_titles_as_utf8_and_ignores_invalid_suffixes() {
        assert_eq!(decode_title("塞萨尔 维阿潘多".as_bytes()), "塞萨尔 维阿潘多");

        let mut malformed = "塞萨尔·维阿".as_bytes().to_vec();
        malformed.extend_from_slice(&[0xE6, b'.', b'.', b'.']);
        assert_eq!(decode_title(&malformed), "塞萨尔·维阿");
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
            let offset = 128 + block_index * 256;
            data[offset..offset + 5].copy_from_slice(b"BLOCK");
        }
        std::fs::write(&path, data).unwrap();

        let stats = SaveStats {
            island_id: Some(2),
            interior_id: Some(u32::MAX),
            position: Some([-120.25, 30.5, 6.75]),
            max_wanted_level: Some(u32::MAX),
            max_chaos: Some(u32::MAX),
            car_theft_help_shown: Some(true),
            taxi_nitro: Some(true),
            prostitute_pays_player: Some(false),
            riot_mode: Some(true),
            previous_weather: Some(1),
            current_weather: Some(8),
            forced_weather: Some(weather::FORCED_WEATHER_NONE),
            weather_timer: Some(u32::MAX),
            german_version_flag: Some(1),
            original_interior_color: Some(u32::MAX),
            interior_color_flag: Some(2),
            changed_interior_color: Some(24),
            censorship_flag: Some(1),
            movie_camera_help: Some(5),
            mission_pack: Some(17),
            game_speed: Some(1.5),
            frame_counter: Some(u32::MAX),
            vehicle_camera_view: Some(3),
            on_foot_camera_view: Some(2),
            tick_time: Some(1.25),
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
                weather_timer: u32::MAX,
            })
        );
        assert_eq!(cheat::cheated_from_data(&data), Some(true));
        assert_eq!(cheat::times_cheated_from_data(&data), Some(123_456));
        assert_eq!(german_version_flag(&path), Some(1));
        assert_eq!(original_interior_color(&path), Some(u32::MAX));
        assert_eq!(interior_color_flag(&path), Some(2));
        assert_eq!(changed_interior_color(&path), Some(24));
        assert_eq!(censorship_flag(&path), Some(1));
        assert_eq!(movie_camera_help(&path), Some(5));
        assert_eq!(mission_pack(&path), Some(17));
        assert_eq!(game_speed(&path), Some(1.5));
        assert_eq!(frame_counter(&path), Some(u32::MAX));
        assert_eq!(vehicle_camera_view(&path), Some(3));
        assert_eq!(on_foot_camera_view(&path), Some(2));
        assert_eq!(tick_time(&path), Some(1.25));
        assert_eq!(stats::current_island(&path), Some(2));
        assert_eq!(stats::current_interior_id(&path), Some(u32::MAX));
        assert_eq!(stats::current_position(&path), Some([-120.25, 30.5, 6.75]));
        assert_eq!(stats::max_wanted_level(&path), Some(u32::MAX));
        assert_eq!(stats::max_chaos(&path), Some(u32::MAX));
        assert_eq!(stats::car_theft_help_shown(&path), Some(true));
        assert_eq!(stats::taxi_nitro(&path), Some(true));
        assert_eq!(stats::prostitute_pays_player(&path), Some(false));
        assert_eq!(stats::riot_mode(&path), Some(true));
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
            global_timer: 987_654,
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
