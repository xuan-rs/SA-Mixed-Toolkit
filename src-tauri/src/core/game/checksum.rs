// Shared save checksum helpers.
// 存档校验和计算工具。

pub const CHECKSUM_LENGTH: usize = 4;

// Sums every byte with 32-bit wrapping, matching the game's save checksum.
// 使用 32 位回绕对所有字节求和，与游戏存档校验和保持一致。
pub fn calculate_checksum(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |checksum, &byte| {
        checksum.wrapping_add(u32::from(byte))
    })
}

// Writes the checksum into the last four bytes of the save buffer.
// 将校验和写入存档缓冲区末尾的四个字节。
pub fn apply_checksum(data: &mut [u8]) {
    if data.len() < CHECKSUM_LENGTH {
        return;
    }

    let split = data.len() - CHECKSUM_LENGTH;
    let checksum = calculate_checksum(&data[..split]);
    data[split..].copy_from_slice(&checksum.to_le_bytes());
}
