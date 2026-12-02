use std::path::Path;

use super::player::{
    CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER, LOCATION_BLOCK_INDEX, block_byte_offset,
};
use crate::core::error;

pub fn car_theft_help_shown(path: &Path) -> Option<bool> {
    let data = std::fs::read(path).ok()?;
    let offset = block_byte_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER,
    )?;
    Some(data[offset] != 0)
}

pub fn set_car_theft_help_shown(data: &mut [u8], shown: bool) -> Result<(), String> {
    let offset = block_byte_offset(
        data,
        LOCATION_BLOCK_INDEX,
        CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER,
    )
    .ok_or_else(|| String::from(error::MISSING_CAR_THEFT_HELP_SHOWN))?;
    data[offset] = u8::from(shown);
    Ok(())
}
