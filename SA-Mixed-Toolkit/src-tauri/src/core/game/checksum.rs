// Shared save checksum helpers.

pub const CHECKSUM_LENGTH: usize = 4;

pub fn calculate_checksum(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |checksum, &byte| {
        checksum.wrapping_add(u32::from(byte))
    })
}

pub fn apply_checksum(data: &mut [u8]) {
    if data.len() < CHECKSUM_LENGTH {
        return;
    }

    let split = data.len() - CHECKSUM_LENGTH;
    let checksum = calculate_checksum(&data[..split]);
    data[split..].copy_from_slice(&checksum.to_le_bytes());
}
