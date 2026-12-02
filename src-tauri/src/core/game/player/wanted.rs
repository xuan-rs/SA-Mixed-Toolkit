use std::path::Path;

use super::player::{
    block_value_offset, LOCATION_BLOCK_INDEX, MAX_WANTED_LEVEL_OFFSET_AFTER_MARKER, VALUE_LENGTH,
};
use crate::core::error;

pub fn max_wanted_level(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        MAX_WANTED_LEVEL_OFFSET_AFTER_MARKER,
    )?;
    let bytes = data.get(offset..offset + VALUE_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn set_max_wanted_level(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = block_value_offset(
        data,
        LOCATION_BLOCK_INDEX,
        MAX_WANTED_LEVEL_OFFSET_AFTER_MARKER,
    )
    .ok_or_else(|| String::from(error::MISSING_MAX_WANTED_LEVEL))?;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}
