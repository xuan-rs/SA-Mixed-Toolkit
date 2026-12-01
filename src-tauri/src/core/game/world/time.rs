// Reads and writes in-game time, weekday, and minute-length save fields.
// 用于读取和写入存档中的游戏内时间、星期与时间长度。

use std::path::Path;

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const MINUTE_LENGTH_OFFSET_AFTER_MARKER: usize = 0x7c;
const MINUTE_LENGTH_VALUE_LENGTH: usize = 4;
const HOUR_OFFSET_AFTER_MARKER: usize = 0x86;
const MINUTE_OFFSET_AFTER_MARKER: usize = 0x87;
const WEEKDAY_OFFSET_AFTER_MARKER: usize = 0x88;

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
// 获取第一个数据块内可写入的字节偏移。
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

// Reads the configured minute length from raw save data.
// 从原始存档数据中读取时间长度。
pub fn minute_length_from_data(data: &[u8]) -> Option<u32> {
    let offset = u32_offset(data, MINUTE_LENGTH_OFFSET_AFTER_MARKER)?;
    let bytes = data
        .get(offset..offset + MINUTE_LENGTH_VALUE_LENGTH)?
        .try_into()
        .ok()?;
    Some(u32::from_le_bytes(bytes))
}

// Reads and validates the clock time from raw save data.
// 从原始存档数据中读取并校验当前时间。
pub fn current_time_from_data(data: &[u8]) -> Option<String> {
    let hour = byte_at(data, HOUR_OFFSET_AFTER_MARKER)?;
    let minute = byte_at(data, MINUTE_OFFSET_AFTER_MARKER)?;
    if hour > 23 || minute > 59 {
        return None;
    }

    Some(format!("{hour:02}:{minute:02}"))
}

// Reads and validates the weekday value from raw save data.
// 从原始存档数据中读取并校验星期数值。
pub fn weekday_from_data(data: &[u8]) -> Option<u8> {
    let weekday = byte_at(data, WEEKDAY_OFFSET_AFTER_MARKER)?;
    (1..=7).contains(&weekday).then_some(weekday)
}

// Reads the minute length directly from a save file.
// 直接从存档文件读取时间长度。
pub fn minute_length(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    minute_length_from_data(&data)
}

// Reads the clock time directly from a save file.
// 直接从存档文件读取当前时间。
pub fn current_time(path: &Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    current_time_from_data(&data)
}

// Reads the weekday directly from a save file.
// 直接从存档文件读取星期数值。
pub fn weekday(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    weekday_from_data(&data)
}

// Writes the minute length, returning a translatable error when the block is absent.
// 写入时间长度；数据块缺失时返回可翻译的错误码。
pub fn set_minute_length(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = u32_offset(data, MINUTE_LENGTH_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_MINUTE_LENGTH))?;
    data[offset..offset + MINUTE_LENGTH_VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

// Writes the hour field and clamps it to 0-23.
// 写入小时字段并限制在 0-23。
pub fn set_hour(data: &mut [u8], hour: u8) -> Result<(), String> {
    let offset = byte_offset(data, HOUR_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_TIME))?;
    data[offset] = hour.min(23);
    Ok(())
}

// Writes the minute field and clamps it to 0-59.
// 写入分钟字段并限制在 0-59。
pub fn set_minute(data: &mut [u8], minute: u8) -> Result<(), String> {
    let offset = byte_offset(data, MINUTE_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_TIME))?;
    data[offset] = minute.min(59);
    Ok(())
}

// Writes the weekday field and clamps it to 1-7.
// 写入星期字段并限制在 1-7。
pub fn set_weekday(data: &mut [u8], weekday: u8) -> Result<(), String> {
    let offset = byte_offset(data, WEEKDAY_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_WEEKDAY))?;
    data[offset] = weekday.clamp(1, 7);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_save_data() -> Vec<u8> {
        let mut data = vec![0u8; BLOCK_LENGTH + WEEKDAY_OFFSET_AFTER_MARKER + 1];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        let base = block_base(&data).unwrap();
        data[base + MINUTE_LENGTH_OFFSET_AFTER_MARKER
            ..base + MINUTE_LENGTH_OFFSET_AFTER_MARKER + MINUTE_LENGTH_VALUE_LENGTH]
            .copy_from_slice(&1000u32.to_le_bytes());
        data
    }

    #[test]
    fn reads_time_and_weekday_from_first_block() {
        let mut data = build_save_data();
        let base = block_base(&data).unwrap();
        data[base + HOUR_OFFSET_AFTER_MARKER] = 12;
        data[base + MINUTE_OFFSET_AFTER_MARKER] = 34;
        data[base + WEEKDAY_OFFSET_AFTER_MARKER] = 5;

        assert_eq!(current_time_from_data(&data), Some(String::from("12:34")));
        assert_eq!(weekday_from_data(&data), Some(5));
        assert_eq!(minute_length_from_data(&data), Some(1000));
    }

    #[test]
    fn rejects_out_of_range_time_values() {
        let mut data = build_save_data();
        let base = block_base(&data).unwrap();
        data[base + HOUR_OFFSET_AFTER_MARKER] = 24;
        data[base + MINUTE_OFFSET_AFTER_MARKER] = 60;
        data[base + WEEKDAY_OFFSET_AFTER_MARKER] = 8;

        assert_eq!(current_time_from_data(&data), None);
        assert_eq!(weekday_from_data(&data), None);
    }

    #[test]
    fn setters_write_clamped_time_values() {
        let mut data = build_save_data();
        set_hour(&mut data, 30).unwrap();
        set_minute(&mut data, 90).unwrap();
        set_weekday(&mut data, 9).unwrap();
        set_minute_length(&mut data, 6000).unwrap();

        let base = block_base(&data).unwrap();
        assert_eq!(data[base + HOUR_OFFSET_AFTER_MARKER], 23);
        assert_eq!(data[base + MINUTE_OFFSET_AFTER_MARKER], 59);
        assert_eq!(data[base + WEEKDAY_OFFSET_AFTER_MARKER], 7);
        assert_eq!(minute_length_from_data(&data), Some(6000));
    }
}
