// Reads and writes weather state from the first save data block.
// 用于读写存档首个数据块中的天气状态。

use std::path::Path;

use serde::Serialize;

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const WEATHER_TIMER_OFFSET_AFTER_MARKER: usize = 0x80;
const WEATHER_TIMER_VALUE_LENGTH: usize = 4;
const PREVIOUS_OFFSET_AFTER_MARKER: usize = 0xa8;
const CURRENT_OFFSET_AFTER_MARKER: usize = 0xaa;
const FORCED_OFFSET_AFTER_MARKER: usize = 0xac;
const WEATHER_VALUE_LENGTH: usize = 2;
const MIN_WEATHER_ID: u16 = 0;
const MAX_WEATHER_ID: u16 = 22;
pub const FORCED_WEATHER_NONE: u16 = 0xffff;

// Weather IDs stored together in the first save block.
// 存档首个数据块中同时保存的三项天气编号。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct WeatherState {
    pub previous: u16,
    pub current: u16,
    pub forced: u16,
    pub weather_timer: u32,
}

// Locates the first block payload that follows the `BLOCK` marker.
// 定位第一个 `BLOCK` 标记之后的数据区。
fn block_base(data: &[u8]) -> Option<usize> {
    let marker = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    Some(marker + BLOCK_LENGTH)
}

// Resolves a writable two-byte weather field inside the first block.
// 获取首个数据块内可写入的两字节天气字段偏移。
fn weather_offset(data: &[u8], offset_after_marker: usize) -> Option<usize> {
    let offset = block_base(data)? + offset_after_marker;
    (offset + WEATHER_VALUE_LENGTH <= data.len()).then_some(offset)
}

// Reads a little-endian weather ID at the requested block offset.
// 从指定的数据块偏移读取小端天气编号。
fn weather_at(data: &[u8], offset_after_marker: usize) -> Option<u16> {
    let offset = weather_offset(data, offset_after_marker)?;
    let bytes = data
        .get(offset..offset + WEATHER_VALUE_LENGTH)?
        .try_into()
        .ok()?;
    Some(u16::from_le_bytes(bytes))
}

// Reads the raw little-endian weather timer; its unit is unknown.
// 读取小端天气计时器原始值；其单位无法确认。
fn weather_timer(data: &[u8]) -> Option<u32> {
    let offset = block_base(data)? + WEATHER_TIMER_OFFSET_AFTER_MARKER;
    let bytes = data
        .get(offset..offset + WEATHER_TIMER_VALUE_LENGTH)?
        .try_into()
        .ok()?;
    Some(u32::from_le_bytes(bytes))
}

// Resolves the writable raw timer field in the first block.
fn weather_timer_offset(data: &[u8]) -> Option<usize> {
    let offset = block_base(data)? + WEATHER_TIMER_OFFSET_AFTER_MARKER;
    (offset + WEATHER_TIMER_VALUE_LENGTH <= data.len()).then_some(offset)
}

// Weather IDs outside the known range cannot be shown by the editor.
// 超出已知范围的值无法由编辑器展示。
pub fn is_weather_id(value: u16) -> bool {
    (MIN_WEATHER_ID..=MAX_WEATHER_ID).contains(&value)
}

// Forces are valid when unset or when they point at a known weather type.
// 强制天气只有“未强制”或已知天气编号两种有效状态。
pub fn is_forced_weather(value: u16) -> bool {
    value == FORCED_WEATHER_NONE || is_weather_id(value)
}

// Reads and validates the three weather fields from raw save data.
// 从原始存档数据中读取并校验三项天气字段。
pub fn weather_from_data(data: &[u8]) -> Option<WeatherState> {
    let previous = weather_at(data, PREVIOUS_OFFSET_AFTER_MARKER)?;
    let current = weather_at(data, CURRENT_OFFSET_AFTER_MARKER)?;
    let forced = weather_at(data, FORCED_OFFSET_AFTER_MARKER)?;
    let weather_timer = weather_timer(data)?;
    if !is_weather_id(previous) || !is_weather_id(current) || !is_forced_weather(forced) {
        return None;
    }

    Some(WeatherState {
        previous,
        current,
        forced,
        weather_timer,
    })
}

// Reads weather state directly from a save file.
// 直接从存档文件读取天气状态。
pub fn weather(path: &Path) -> Option<WeatherState> {
    let data = std::fs::read(path).ok()?;
    weather_from_data(&data)
}

// Writes one weather field, rejecting values the game cannot represent.
// 写入单项天气字段，并拒绝游戏无法表示的数值。
fn set_weather_at(
    data: &mut [u8],
    offset_after_marker: usize,
    value: u16,
    allow_none: bool,
) -> Result<(), String> {
    if !is_weather_id(value) && !(allow_none && value == FORCED_WEATHER_NONE) {
        return Err(String::from(error::INVALID_WEATHER));
    }

    let offset = weather_offset(data, offset_after_marker)
        .ok_or_else(|| String::from(error::MISSING_WEATHER))?;
    data[offset..offset + WEATHER_VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

// Writes the previous weather ID.
// 写入先前天气编号。
pub fn set_previous_weather(data: &mut [u8], value: u16) -> Result<(), String> {
    set_weather_at(data, PREVIOUS_OFFSET_AFTER_MARKER, value, false)
}

// Writes the current weather ID.
// 写入当前天气编号。
pub fn set_current_weather(data: &mut [u8], value: u16) -> Result<(), String> {
    set_weather_at(data, CURRENT_OFFSET_AFTER_MARKER, value, false)
}

// Writes the forced weather ID or clears the forced state.
// 写入强制天气编号，或清除强制状态。
pub fn set_forced_weather(data: &mut [u8], value: u16) -> Result<(), String> {
    set_weather_at(data, FORCED_OFFSET_AFTER_MARKER, value, true)
}

// Writes the raw weather timer without interpreting its unit.
pub fn set_weather_timer(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = weather_timer_offset(data).ok_or_else(|| String::from(error::MISSING_WEATHER))?;
    data[offset..offset + WEATHER_TIMER_VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_save_data() -> Vec<u8> {
        let mut data = vec![0u8; BLOCK_LENGTH + FORCED_OFFSET_AFTER_MARKER + WEATHER_VALUE_LENGTH];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        let base = block_base(&data).unwrap();
        data[base + FORCED_OFFSET_AFTER_MARKER..base + FORCED_OFFSET_AFTER_MARKER + 2]
            .copy_from_slice(&FORCED_WEATHER_NONE.to_le_bytes());
        data[base + WEATHER_TIMER_OFFSET_AFTER_MARKER
            ..base + WEATHER_TIMER_OFFSET_AFTER_MARKER + WEATHER_TIMER_VALUE_LENGTH]
            .copy_from_slice(&123_456u32.to_le_bytes());
        data
    }

    #[test]
    fn reads_weather_from_the_first_block() {
        let mut data = build_save_data();
        let base = block_base(&data).unwrap();
        data[base + PREVIOUS_OFFSET_AFTER_MARKER..base + PREVIOUS_OFFSET_AFTER_MARKER + 2]
            .copy_from_slice(&1u16.to_le_bytes());
        data[base + CURRENT_OFFSET_AFTER_MARKER..base + CURRENT_OFFSET_AFTER_MARKER + 2]
            .copy_from_slice(&12u16.to_le_bytes());
        data[base + FORCED_OFFSET_AFTER_MARKER..base + FORCED_OFFSET_AFTER_MARKER + 2]
            .copy_from_slice(&19u16.to_le_bytes());

        assert_eq!(
            weather_from_data(&data),
            Some(WeatherState {
                previous: 1,
                current: 12,
                forced: 19,
                weather_timer: 123_456,
            })
        );
    }

    #[test]
    fn rejects_unknown_weather_ids() {
        let mut data = build_save_data();
        let base = block_base(&data).unwrap();
        data[base + CURRENT_OFFSET_AFTER_MARKER..base + CURRENT_OFFSET_AFTER_MARKER + 2]
            .copy_from_slice(&99u16.to_le_bytes());

        assert_eq!(weather_from_data(&data), None);
        assert!(!is_weather_id(23));
        assert!(is_forced_weather(FORCED_WEATHER_NONE));
    }

    #[test]
    fn setters_write_weather_values_and_keep_forced_none() {
        let mut data = build_save_data();
        set_previous_weather(&mut data, 2).unwrap();
        set_current_weather(&mut data, 20).unwrap();
        set_forced_weather(&mut data, 3).unwrap();

        assert_eq!(
            weather_from_data(&data),
            Some(WeatherState {
                previous: 2,
                current: 20,
                forced: 3,
                weather_timer: 123_456,
            })
        );

        set_forced_weather(&mut data, FORCED_WEATHER_NONE).unwrap();
        assert_eq!(
            weather_from_data(&data).map(|weather| weather.forced),
            Some(FORCED_WEATHER_NONE)
        );
    }

    #[test]
    fn weather_timer_setter_writes_full_u32_range() {
        let mut data = build_save_data();
        set_weather_timer(&mut data, u32::MAX).unwrap();
        assert_eq!(weather_timer(&data), Some(u32::MAX));

        set_weather_timer(&mut data, 0).unwrap();
        assert_eq!(weather_timer(&data), Some(0));
    }

    #[test]
    fn setters_reject_invalid_values_and_missing_blocks() {
        let mut data = build_save_data();
        assert_eq!(
            set_current_weather(&mut data, 23),
            Err(String::from(error::INVALID_WEATHER))
        );

        let mut empty = Vec::new();
        assert_eq!(
            set_previous_weather(&mut empty, 1),
            Err(String::from(error::MISSING_WEATHER))
        );
    }
}
