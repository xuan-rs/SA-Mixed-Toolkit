// In-game time and weekday readers backed by real save fields.

use std::path::Path;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const HOUR_OFFSET_AFTER_MARKER: usize = 0x86;
const MINUTE_OFFSET_AFTER_MARKER: usize = 0x87;
const WEEKDAY_OFFSET_AFTER_MARKER: usize = 0x88;

fn block_base(data: &[u8]) -> Option<usize> {
    let marker = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    Some(marker + BLOCK_LENGTH)
}

fn byte_at(data: &[u8], offset_after_marker: usize) -> Option<u8> {
    let base = block_base(data)?;
    data.get(base + offset_after_marker).copied()
}

fn byte_offset(data: &[u8], offset_after_marker: usize) -> Option<usize> {
    let base = block_base(data)?;
    let offset = base + offset_after_marker;
    (offset < data.len()).then_some(offset)
}

pub fn current_time_from_data(data: &[u8]) -> Option<String> {
    let hour = byte_at(data, HOUR_OFFSET_AFTER_MARKER)?;
    let minute = byte_at(data, MINUTE_OFFSET_AFTER_MARKER)?;
    if hour > 23 || minute > 59 {
        return None;
    }

    Some(format!("{hour:02}:{minute:02}"))
}

pub fn weekday_from_data(data: &[u8]) -> Option<u8> {
    let weekday = byte_at(data, WEEKDAY_OFFSET_AFTER_MARKER)?;
    (1..=7).contains(&weekday).then_some(weekday)
}

pub fn current_time(path: &Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    current_time_from_data(&data)
}

pub fn weekday(path: &Path) -> Option<u8> {
    let data = std::fs::read(path).ok()?;
    weekday_from_data(&data)
}

pub fn set_hour(data: &mut [u8], hour: u8) -> Result<(), String> {
    let offset = byte_offset(data, HOUR_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from("存档中未找到当前时间数据块"))?;
    data[offset] = hour.min(23);
    Ok(())
}

pub fn set_minute(data: &mut [u8], minute: u8) -> Result<(), String> {
    let offset = byte_offset(data, MINUTE_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from("存档中未找到当前时间数据块"))?;
    data[offset] = minute.min(59);
    Ok(())
}

pub fn set_weekday(data: &mut [u8], weekday: u8) -> Result<(), String> {
    let offset = byte_offset(data, WEEKDAY_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from("存档中未找到星期数据块"))?;
    data[offset] = weekday.clamp(1, 7);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_save_data() -> Vec<u8> {
        let mut data = vec![0u8; BLOCK_LENGTH + WEEKDAY_OFFSET_AFTER_MARKER + 1];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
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

        let base = block_base(&data).unwrap();
        assert_eq!(data[base + HOUR_OFFSET_AFTER_MARKER], 23);
        assert_eq!(data[base + MINUTE_OFFSET_AFTER_MARKER], 59);
        assert_eq!(data[base + WEEKDAY_OFFSET_AFTER_MARKER], 7);
    }
}
