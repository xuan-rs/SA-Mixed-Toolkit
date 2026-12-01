// Reads and writes cheat-history fields stored in save data blocks.
// 用于读写存档数据块中的作弊历史字段。

use std::path::Path;

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const CHEAT_FLAG_OFFSET_AFTER_MARKER: usize = 0x90;
const CHEAT_COUNT_BLOCK_INDEX: usize = 16;
const CHEAT_COUNT_OFFSET_AFTER_MARKER: usize = 0x18C;
const VALUE_LENGTH: usize = 4;

// Locates the payload that follows the requested `BLOCK` marker.
// 定位指定 `BLOCK` 标记之后的数据区。
fn block_base(data: &[u8], index: usize) -> Option<usize> {
    let mut start = 0;
    let mut marker = 0;

    for _ in 0..=index {
        marker = start
            + data
                .get(start..)?
                .windows(BLOCK_MARKER.len())
                .position(|window| window == BLOCK_MARKER)?;
        start = marker + BLOCK_MARKER.len();
    }

    Some(marker + BLOCK_LENGTH)
}

// Resolves the writable cheat flag byte inside the first block.
// 获取首个数据块内可写入的作弊标记字节偏移。
fn cheat_offset(data: &[u8]) -> Option<usize> {
    let offset = block_base(data, 0)? + CHEAT_FLAG_OFFSET_AFTER_MARKER;
    (offset < data.len()).then_some(offset)
}

fn cheat_count_offset(data: &[u8]) -> Option<usize> {
    let offset = block_base(data, CHEAT_COUNT_BLOCK_INDEX)? + CHEAT_COUNT_OFFSET_AFTER_MARKER;
    offset
        .checked_add(VALUE_LENGTH)
        .filter(|end| *end <= data.len())
        .map(|_| offset)
}

// Reads the cheat flag from raw save data.
// 从原始存档数据中读取作弊标记。
pub fn cheated_from_data(data: &[u8]) -> Option<bool> {
    let offset = cheat_offset(data)?;
    Some(data[offset] != 0)
}

// Reads the cheat flag directly from a save file.
// 直接从存档文件读取作弊标记。
pub fn cheated(path: &Path) -> Option<bool> {
    let data = std::fs::read(path).ok()?;
    cheated_from_data(&data)
}

// Writes the cheat flag as the game's one-byte boolean.
// 以游戏使用的一字节布尔值写入作弊标记。
pub fn set_cheated(data: &mut [u8], cheated: bool) -> Result<(), String> {
    let offset = cheat_offset(data).ok_or_else(|| String::from(error::MISSING_CHEAT))?;
    data[offset] = u8::from(cheated);
    Ok(())
}

pub fn times_cheated_from_data(data: &[u8]) -> Option<u32> {
    let offset = cheat_count_offset(data)?;
    Some(u32::from_le_bytes(
        data[offset..offset + VALUE_LENGTH].try_into().ok()?,
    ))
}

pub fn times_cheated(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    times_cheated_from_data(&data)
}

pub fn set_times_cheated(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset =
        cheat_count_offset(data).ok_or_else(|| String::from(error::MISSING_CHEAT_COUNT))?;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_save_data() -> Vec<u8> {
        let mut data = vec![0u8; BLOCK_LENGTH + CHEAT_FLAG_OFFSET_AFTER_MARKER + 1];
        data[..BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        data
    }

    #[test]
    fn reads_and_writes_the_cheat_flag() {
        let mut data = build_save_data();
        assert_eq!(cheated_from_data(&data), Some(false));

        set_cheated(&mut data, true).unwrap();
        assert_eq!(cheated_from_data(&data), Some(true));

        set_cheated(&mut data, false).unwrap();
        assert_eq!(cheated_from_data(&data), Some(false));
    }

    #[test]
    fn missing_block_returns_none_or_an_error() {
        let mut data = Vec::new();
        assert_eq!(cheated_from_data(&data), None);
        assert_eq!(
            set_cheated(&mut data, true),
            Err(String::from(error::MISSING_CHEAT))
        );
        assert_eq!(times_cheated_from_data(&data), None);
        assert_eq!(
            set_times_cheated(&mut data, 1),
            Err(String::from(error::MISSING_CHEAT_COUNT))
        );
    }

    #[test]
    fn reads_and_writes_the_cheat_count_in_block_sixteen() {
        const BLOCK_STRIDE: usize = 512;
        let mut data = vec![0u8; 17 * BLOCK_STRIDE];
        for index in 0..=CHEAT_COUNT_BLOCK_INDEX {
            let marker_offset = index * BLOCK_STRIDE;
            data[marker_offset..marker_offset + BLOCK_MARKER.len()]
                .copy_from_slice(BLOCK_MARKER);
        }

        assert_eq!(times_cheated_from_data(&data), Some(0));
        set_cheated(&mut data, true).unwrap();
        set_times_cheated(&mut data, u32::MAX).unwrap();

        assert_eq!(cheated_from_data(&data), Some(true));
        assert_eq!(times_cheated_from_data(&data), Some(u32::MAX));
    }
}
