// Reads and writes the in-game clock, calendar, copied timestamp, and system time.
// 用于读取和写入存档中的游戏内时间、日期、复制时间与系统时间。

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const MINUTE_LENGTH_OFFSET_AFTER_MARKER: usize = 0x7c;
const MINUTE_LENGTH_VALUE_LENGTH: usize = 4;
const GLOBAL_TIMER_OFFSET_AFTER_MARKER: usize = 0x94;
const MONTH_OFFSET_AFTER_MARKER: usize = 0x84;
const DAY_OFFSET_AFTER_MARKER: usize = 0x85;
const HOUR_OFFSET_AFTER_MARKER: usize = 0x86;
const MINUTE_OFFSET_AFTER_MARKER: usize = 0x87;
const WEEKDAY_OFFSET_AFTER_MARKER: usize = 0x88;
const COPIED_MONTH_OFFSET_AFTER_MARKER: usize = 0x89;
const COPIED_DAY_OFFSET_AFTER_MARKER: usize = 0x8a;
const COPIED_HOUR_OFFSET_AFTER_MARKER: usize = 0x8b;
const COPIED_MINUTE_OFFSET_AFTER_MARKER: usize = 0x8c;
const COPY_FLAG_OFFSET_AFTER_MARKER: usize = 0x8d;
const SYSTEM_TIME_OFFSET_AFTER_MARKER: usize = 0x11e;
const SYSTEM_TIME_FIELD_COUNT: usize = 8;
const SYSTEM_TIME_FIELD_LENGTH: usize = 2;

// Complete clock, calendar, copy, and system-time snapshot stored in the first block.
// 存档首个数据块中保存的完整时间、日期、复制时间与系统时间快照。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeState {
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub weekday: u8,
    pub minute_length: u32,
    pub global_timer: u32,
    pub copy_flag: bool,
    pub copied_month: u8,
    pub copied_day: u8,
    pub copied_hour: u8,
    pub copied_minute: u8,
    pub system_year: u16,
    pub system_month: u16,
    pub system_weekday: u16,
    pub system_day: u16,
    pub system_hour: u16,
    pub system_minute: u16,
    pub system_second: u16,
    pub system_millisecond: u16,
}

// Locates the first block payload that follows the `BLOCK` marker.
// 定位第一个 `BLOCK` 标记之后的数据区。
fn block_base(data: &[u8]) -> Option<usize> {
    let marker = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    Some(marker + BLOCK_LENGTH)
}

// Reads one byte from the first block payload.
// 从第一个数据块中读取一个字节。
fn byte_at(data: &[u8], offset_after_marker: usize) -> Option<u8> {
    let base = block_base(data)?;
    data.get(base + offset_after_marker).copied()
}

// Resolves a writable byte offset inside the first block payload.
// 获取首个数据块内可写入的字节偏移。
fn byte_offset(data: &[u8], offset_after_marker: usize) -> Option<usize> {
    let base = block_base(data)?;
    let offset = base + offset_after_marker;
    (offset < data.len()).then_some(offset)
}

// Resolves a writable offset for a four-byte little-endian value.
// 获取可写入四字节小端数值的偏移。
fn u32_offset(data: &[u8], offset_after_marker: usize) -> Option<usize> {
    let offset = byte_offset(data, offset_after_marker)?;
    (offset + MINUTE_LENGTH_VALUE_LENGTH <= data.len()).then_some(offset)
}

// Reads one little-endian two-byte field from the system timestamp.
// 从系统时间戳中读取一个小端两字节字段。
fn system_field_at(data: &[u8], index: usize) -> Option<u16> {
    if index >= SYSTEM_TIME_FIELD_COUNT {
        return None;
    }

    let base = block_base(data)? + SYSTEM_TIME_OFFSET_AFTER_MARKER + index * SYSTEM_TIME_FIELD_LENGTH;
    let bytes: [u8; SYSTEM_TIME_FIELD_LENGTH] = data
        .get(base..base + SYSTEM_TIME_FIELD_LENGTH)?
        .try_into()
        .ok()?;
    Some(u16::from_le_bytes(bytes))
}

// Resolves a writable two-byte offset inside the system timestamp.
// 获取系统时间戳中可写入的两字节偏移。
fn system_field_offset(data: &[u8], index: usize) -> Option<usize> {
    if index >= SYSTEM_TIME_FIELD_COUNT {
        return None;
    }

    let offset =
        block_base(data)? + SYSTEM_TIME_OFFSET_AFTER_MARKER + index * SYSTEM_TIME_FIELD_LENGTH;
    (offset + SYSTEM_TIME_FIELD_LENGTH <= data.len()).then_some(offset)
}

// Reads the configured minute length from raw save data.
// 从原始存档数据中读取时间长度。
pub fn minute_length_from_data(data: &[u8]) -> Option<u32> {
    let offset = u32_offset(data, MINUTE_LENGTH_OFFSET_AFTER_MARKER)?;
    let bytes: [u8; MINUTE_LENGTH_VALUE_LENGTH] = data
        .get(offset..offset + MINUTE_LENGTH_VALUE_LENGTH)?
        .try_into()
        .ok()?;
    Some(u32::from_le_bytes(bytes))
}

// Reads the raw global game timer in seconds.
pub fn global_timer_from_data(data: &[u8]) -> Option<u32> {
    let offset = u32_offset(data, GLOBAL_TIMER_OFFSET_AFTER_MARKER)?;
    let bytes: [u8; MINUTE_LENGTH_VALUE_LENGTH] = data
        .get(offset..offset + MINUTE_LENGTH_VALUE_LENGTH)?
        .try_into()
        .ok()?;
    Some(u32::from_le_bytes(bytes))
}

// Writes the configured in-game minute length.
// 写入游戏内分钟长度。
pub fn set_minute_length(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = u32_offset(data, MINUTE_LENGTH_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_MINUTE_LENGTH))?;
    data[offset..offset + MINUTE_LENGTH_VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

// Reads the full time snapshot from raw save data.
// 从原始存档数据中读取完整时间快照。
pub fn time_from_data(data: &[u8]) -> Option<TimeState> {
    Some(TimeState {
        month: byte_at(data, MONTH_OFFSET_AFTER_MARKER)?,
        day: byte_at(data, DAY_OFFSET_AFTER_MARKER)?,
        hour: byte_at(data, HOUR_OFFSET_AFTER_MARKER)?,
        minute: byte_at(data, MINUTE_OFFSET_AFTER_MARKER)?,
        weekday: byte_at(data, WEEKDAY_OFFSET_AFTER_MARKER)?,
        minute_length: minute_length_from_data(data)?,
        global_timer: global_timer_from_data(data)?,
        copy_flag: byte_at(data, COPY_FLAG_OFFSET_AFTER_MARKER)? != 0,
        copied_month: byte_at(data, COPIED_MONTH_OFFSET_AFTER_MARKER)?,
        copied_day: byte_at(data, COPIED_DAY_OFFSET_AFTER_MARKER)?,
        copied_hour: byte_at(data, COPIED_HOUR_OFFSET_AFTER_MARKER)?,
        copied_minute: byte_at(data, COPIED_MINUTE_OFFSET_AFTER_MARKER)?,
        system_year: system_field_at(data, 0)?,
        system_month: system_field_at(data, 1)?,
        system_weekday: system_field_at(data, 2)?,
        system_day: system_field_at(data, 3)?,
        system_hour: system_field_at(data, 4)?,
        system_minute: system_field_at(data, 5)?,
        system_second: system_field_at(data, 6)?,
        system_millisecond: system_field_at(data, 7)?,
    })
}

// Reads the full time snapshot directly from a save file.
// 直接从存档文件读取完整时间快照。
pub fn time(path: &Path) -> Option<TimeState> {
    let data = std::fs::read(path).ok()?;
    time_from_data(&data)
}

// Writes one byte field, returning the supplied error key when the block is absent.
// 写入单字节字段；数据块缺失时返回指定的错误码。
fn write_byte(
    data: &mut [u8],
    offset_after_marker: usize,
    value: u8,
    error_key: &str,
) -> Result<(), String> {
    let offset = byte_offset(data, offset_after_marker).ok_or_else(|| String::from(error_key))?;
    data[offset] = value;
    Ok(())
}

// Writes the in-game hour, clamped to the game's 24-hour clock.
// 写入游戏内小时，并限制在 24 小时制范围内。
pub fn set_hour(data: &mut [u8], value: u8) -> Result<(), String> {
    write_byte(
        data,
        HOUR_OFFSET_AFTER_MARKER,
        value.min(23),
        error::MISSING_TIME,
    )
}

// Writes the in-game minute, clamped to the game's minute range.
// 写入游戏内分钟，并限制在有效范围内。
pub fn set_minute(data: &mut [u8], value: u8) -> Result<(), String> {
    write_byte(
        data,
        MINUTE_OFFSET_AFTER_MARKER,
        value.min(59),
        error::MISSING_TIME,
    )
}

// Writes the in-game weekday, clamped to Monday through Sunday.
// 写入游戏内星期，并限制在星期一至星期日范围内。
pub fn set_weekday(data: &mut [u8], value: u8) -> Result<(), String> {
    write_byte(
        data,
        WEEKDAY_OFFSET_AFTER_MARKER,
        value.clamp(1, 7),
        error::MISSING_WEEKDAY,
    )
}

// Writes a full time snapshot while clamping values to what the game can represent.
// 写入完整时间快照，并将数值限制在游戏可表示的范围内。
pub fn set_time(data: &mut [u8], value: &TimeState) -> Result<(), String> {
    let offset = u32_offset(data, MINUTE_LENGTH_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_MINUTE_LENGTH))?;
    data[offset..offset + MINUTE_LENGTH_VALUE_LENGTH]
        .copy_from_slice(&value.minute_length.to_le_bytes());

    let global_timer_offset = u32_offset(data, GLOBAL_TIMER_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_TIME))?;
    data[global_timer_offset..global_timer_offset + MINUTE_LENGTH_VALUE_LENGTH]
        .copy_from_slice(&value.global_timer.to_le_bytes());

    write_byte(
        data,
        MONTH_OFFSET_AFTER_MARKER,
        value.month.clamp(1, 12),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        DAY_OFFSET_AFTER_MARKER,
        value.day.clamp(1, 31),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        HOUR_OFFSET_AFTER_MARKER,
        value.hour.min(23),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        MINUTE_OFFSET_AFTER_MARKER,
        value.minute.min(59),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        WEEKDAY_OFFSET_AFTER_MARKER,
        value.weekday.clamp(1, 7),
        error::MISSING_WEEKDAY,
    )?;
    write_byte(
        data,
        COPY_FLAG_OFFSET_AFTER_MARKER,
        u8::from(value.copy_flag),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        COPIED_MONTH_OFFSET_AFTER_MARKER,
        value.copied_month.clamp(1, 12),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        COPIED_DAY_OFFSET_AFTER_MARKER,
        value.copied_day.clamp(1, 31),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        COPIED_HOUR_OFFSET_AFTER_MARKER,
        value.copied_hour.min(23),
        error::MISSING_TIME,
    )?;
    write_byte(
        data,
        COPIED_MINUTE_OFFSET_AFTER_MARKER,
        value.copied_minute.min(59),
        error::MISSING_TIME,
    )?;

    let system_values = [
        value.system_year,
        value.system_month.clamp(1, 12),
        value.system_weekday.min(6),
        value.system_day.clamp(1, 31),
        value.system_hour.min(23),
        value.system_minute.min(59),
        value.system_second.min(59),
        value.system_millisecond.min(999),
    ];
    for (index, field) in system_values.iter().enumerate() {
        let offset = system_field_offset(data, index)
            .ok_or_else(|| String::from(error::MISSING_TIME))?;
        data[offset..offset + SYSTEM_TIME_FIELD_LENGTH].copy_from_slice(&field.to_le_bytes());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_save_data() -> Vec<u8> {
        let size =
            BLOCK_LENGTH + SYSTEM_TIME_OFFSET_AFTER_MARKER + SYSTEM_TIME_FIELD_COUNT * SYSTEM_TIME_FIELD_LENGTH;
        let mut data = vec![0u8; size];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        let base = block_base(&data).unwrap();
        data[base + MINUTE_LENGTH_OFFSET_AFTER_MARKER
            ..base + MINUTE_LENGTH_OFFSET_AFTER_MARKER + MINUTE_LENGTH_VALUE_LENGTH]
            .copy_from_slice(&1000u32.to_le_bytes());
        data
    }

    fn sample_state() -> TimeState {
        TimeState {
            month: 12,
            day: 25,
            hour: 18,
            minute: 30,
            weekday: 4,
            minute_length: 2500,
            global_timer: 123_456,
            copy_flag: true,
            copied_month: 11,
            copied_day: 24,
            copied_hour: 17,
            copied_minute: 45,
            system_year: 2026,
            system_month: 12,
            system_weekday: 5,
            system_day: 25,
            system_hour: 9,
            system_minute: 15,
            system_second: 42,
            system_millisecond: 123,
        }
    }

    #[test]
    fn reads_time_state_from_the_first_block() {
        let mut data = build_save_data();
        set_time(&mut data, &sample_state()).unwrap();

        assert_eq!(time_from_data(&data), Some(sample_state()));
        assert_eq!(minute_length_from_data(&data), Some(2500));
        assert_eq!(global_timer_from_data(&data), Some(123_456));
    }

    #[test]
    fn global_timer_preserves_the_full_unsigned_32_bit_range() {
        let mut data = build_save_data();
        let mut state = sample_state();
        state.global_timer = u32::MAX;
        set_time(&mut data, &state).unwrap();
        assert_eq!(global_timer_from_data(&data), Some(u32::MAX));

        state.global_timer = 0;
        set_time(&mut data, &state).unwrap();
        assert_eq!(global_timer_from_data(&data), Some(0));
    }

    #[test]
    fn writes_individual_clock_fields_without_replacing_the_snapshot() {
        let mut data = build_save_data();

        set_minute_length(&mut data, 2500).unwrap();
        set_hour(&mut data, 24).unwrap();
        set_minute(&mut data, 60).unwrap();
        set_weekday(&mut data, 0).unwrap();

        assert_eq!(minute_length_from_data(&data), Some(2500));
        let state = time_from_data(&data).unwrap();
        assert_eq!(state.hour, 23);
        assert_eq!(state.minute, 59);
        assert_eq!(state.weekday, 1);
        assert_eq!(state.month, 0);
    }

    #[test]
    fn returns_none_when_the_block_or_timestamp_is_missing() {
        assert_eq!(time_from_data(&[]), None);

        let mut data = vec![0u8; BLOCK_LENGTH + SYSTEM_TIME_OFFSET_AFTER_MARKER];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        assert_eq!(time_from_data(&data), None);
    }

    #[test]
    fn set_time_clamps_values_to_the_game_ranges() {
        let mut data = build_save_data();
        let mut state = sample_state();
        state.month = 20;
        state.day = 40;
        state.hour = 30;
        state.minute = 90;
        state.weekday = 9;
        state.copied_month = 0;
        state.copied_day = 40;
        state.copied_hour = 30;
        state.copied_minute = 90;
        state.system_month = 0;
        state.system_weekday = 9;
        state.system_hour = 30;
        state.system_millisecond = 1500;

        set_time(&mut data, &state).unwrap();

        let stored = time_from_data(&data).unwrap();
        assert_eq!(stored.month, 12);
        assert_eq!(stored.day, 31);
        assert_eq!(stored.hour, 23);
        assert_eq!(stored.minute, 59);
        assert_eq!(stored.weekday, 7);
        assert_eq!(stored.copied_month, 1);
        assert_eq!(stored.copied_day, 31);
        assert_eq!(stored.copied_hour, 23);
        assert_eq!(stored.copied_minute, 59);
        assert_eq!(stored.system_month, 1);
        assert_eq!(stored.system_weekday, 6);
        assert_eq!(stored.system_hour, 23);
        assert_eq!(stored.system_millisecond, 999);
    }

    #[test]
    fn set_time_reports_missing_data_with_error_keys() {
        let mut empty = Vec::new();

        assert_eq!(
            set_time(&mut empty, &sample_state()),
            Err(String::from(error::MISSING_MINUTE_LENGTH))
        );
    }
}
