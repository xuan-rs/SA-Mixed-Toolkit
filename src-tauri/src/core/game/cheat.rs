// Reads and writes the "has ever cheated" flag stored in the first save block.
// 用于读写存档首个数据块中的“是否曾作弊”标记。

use std::path::Path;

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const CHEAT_FLAG_OFFSET_AFTER_MARKER: usize = 0x90;

// Locates the first block payload that follows the `BLOCK` marker.
// 定位第一个 `BLOCK` 标记之后的数据区。
fn block_base(data: &[u8]) -> Option<usize> {
    let marker = data
        .windows(BLOCK_MARKER.len())
        .position(|window| window == BLOCK_MARKER)?;
    Some(marker + BLOCK_LENGTH)
}

// Resolves the writable cheat flag byte inside the first block.
// 获取首个数据块内可写入的作弊标记字节偏移。
fn cheat_offset(data: &[u8]) -> Option<usize> {
    let offset = block_base(data)? + CHEAT_FLAG_OFFSET_AFTER_MARKER;
    (offset < data.len()).then_some(offset)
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
    }
}
