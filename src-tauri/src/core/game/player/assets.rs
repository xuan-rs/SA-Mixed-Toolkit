// Player assets stored in save data.

use std::path::Path;

use super::player::{MAX_WEALTH, VALUE_LENGTH, displayed_money_offset, money_offset};
use crate::core::error;

pub fn wealth(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = money_offset(&data)?;
    Some(u32::from_le_bytes(
        data[offset..offset + VALUE_LENGTH].try_into().ok()?,
    ))
}

pub fn set_wealth(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = money_offset(data).ok_or_else(|| String::from(error::MISSING_WEALTH))?;
    let value = value.min(MAX_WEALTH);
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

pub fn displayed_wealth(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = displayed_money_offset(&data)?;
    Some(u32::from_le_bytes(
        data[offset..offset + VALUE_LENGTH].try_into().ok()?,
    ))
}

pub fn set_displayed_wealth(data: &mut [u8], value: u32) -> Result<(), String> {
    let offset = displayed_money_offset(data).ok_or_else(|| String::from(error::MISSING_WEALTH))?;
    let value = value.min(MAX_WEALTH);
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}
