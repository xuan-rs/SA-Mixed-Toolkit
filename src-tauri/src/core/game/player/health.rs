// Health stored in the player's save data.
// Health and condition values stored in the player's save data.

use std::path::Path;

use super::player::{
    ARMOR_OFFSET_AFTER_MARKER, FAT_FLOAT_INDEX, HEALTH_BLOCK_INDEX, HEALTH_OFFSET_AFTER_MARKER,
    MAX_ARMOR, MAX_FAT, MAX_HEALTH, MAX_HEALTH_BAR, MAX_HEALTH_FLOAT_INDEX, MAX_STAMINA,
    STAMINA_FLOAT_INDEX, read_block_float, read_float_stat, set_block_float, set_float_stat,
};
use crate::core::error;

pub fn max_health(path: &Path) -> Option<u32> {
    read_float_stat(path, MAX_HEALTH_FLOAT_INDEX, MAX_HEALTH)
}

pub fn set_max_health(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        MAX_HEALTH_FLOAT_INDEX,
        value,
        MAX_HEALTH,
        error::MISSING_MAX_HEALTH,
    )
}

pub fn health(path: &Path) -> Option<u32> {
    read_block_float(
        path,
        HEALTH_BLOCK_INDEX,
        HEALTH_OFFSET_AFTER_MARKER,
        MAX_HEALTH_BAR,
    )
}

pub fn set_health(data: &mut [u8], value: u32) -> Result<(), String> {
    set_block_float(
        data,
        HEALTH_BLOCK_INDEX,
        HEALTH_OFFSET_AFTER_MARKER,
        value,
        MAX_HEALTH_BAR,
        error::MISSING_HEALTH,
    )
}

pub fn armor(path: &Path) -> Option<u32> {
    read_block_float(
        path,
        HEALTH_BLOCK_INDEX,
        ARMOR_OFFSET_AFTER_MARKER,
        MAX_ARMOR,
    )
}

pub fn set_armor(data: &mut [u8], value: u32) -> Result<(), String> {
    set_block_float(
        data,
        HEALTH_BLOCK_INDEX,
        ARMOR_OFFSET_AFTER_MARKER,
        value,
        MAX_ARMOR,
        error::MISSING_ARMOR,
    )
}

pub fn stamina(path: &Path) -> Option<u32> {
    read_float_stat(path, STAMINA_FLOAT_INDEX, MAX_STAMINA)
}

pub fn set_stamina(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        STAMINA_FLOAT_INDEX,
        value,
        MAX_STAMINA,
        error::MISSING_STAMINA,
    )
}

pub fn fat(path: &Path) -> Option<u32> {
    read_float_stat(path, FAT_FLOAT_INDEX, MAX_FAT)
}

pub fn set_fat(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(data, FAT_FLOAT_INDEX, value, MAX_FAT, error::MISSING_FAT)
}
