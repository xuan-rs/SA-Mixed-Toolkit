use std::path::Path;

use super::player::{
    LOCATION_BLOCK_INDEX, PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER,
    RIOT_MODE_OFFSET_AFTER_MARKER, TAXI_NITRO_OFFSET_AFTER_MARKER, block_byte_offset,
};
use crate::core::error;

fn read_flag(path: &Path, offset_after_marker: usize) -> Option<bool> {
    let data = std::fs::read(path).ok()?;
    let offset = block_byte_offset(&data, LOCATION_BLOCK_INDEX, offset_after_marker)?;
    Some(data[offset] != 0)
}

fn write_flag(
    data: &mut [u8],
    offset_after_marker: usize,
    value: bool,
    missing_key: &str,
) -> Result<(), String> {
    let offset = block_byte_offset(data, LOCATION_BLOCK_INDEX, offset_after_marker)
        .ok_or_else(|| String::from(missing_key))?;
    data[offset] = u8::from(value);
    Ok(())
}

pub fn taxi_nitro(path: &Path) -> Option<bool> {
    read_flag(path, TAXI_NITRO_OFFSET_AFTER_MARKER)
}

pub fn set_taxi_nitro(data: &mut [u8], value: bool) -> Result<(), String> {
    write_flag(
        data,
        TAXI_NITRO_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_TAXI_NITRO,
    )
}

pub fn prostitute_pays_player(path: &Path) -> Option<bool> {
    read_flag(path, PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER)
}

pub fn set_prostitute_pays_player(data: &mut [u8], value: bool) -> Result<(), String> {
    write_flag(
        data,
        PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_PROSTITUTE_PAYS_PLAYER,
    )
}

pub fn riot_mode(path: &Path) -> Option<bool> {
    read_flag(path, RIOT_MODE_OFFSET_AFTER_MARKER)
}

pub fn set_riot_mode(data: &mut [u8], value: bool) -> Result<(), String> {
    write_flag(
        data,
        RIOT_MODE_OFFSET_AFTER_MARKER,
        value,
        error::MISSING_RIOT_MODE,
    )
}
