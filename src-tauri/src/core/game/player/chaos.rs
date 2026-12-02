use std::path::Path;

use super::player::{
    LOCATION_BLOCK_INDEX, MAX_CHAOS_OFFSET_AFTER_MARKER, VALUE_LENGTH, block_value_offset,
};
use crate::core::error;

pub fn max_chaos(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, MAX_CHAOS_OFFSET_AFTER_MARKER)?;
    let bytes = data.get(offset..offset + VALUE_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn set_max_chaos(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = block_value_offset(data, LOCATION_BLOCK_INDEX, MAX_CHAOS_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_MAX_CHAOS))?;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}
