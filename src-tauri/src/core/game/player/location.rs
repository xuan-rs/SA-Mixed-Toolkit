// Player location info such as current island or house.
// 玩家的所在岛屿或者所在房屋之类的位置信息

use std::path::Path;

use super::player::{
    block_value_offset, INTERIOR_ID_OFFSET_AFTER_MARKER, ISLAND_ID_OFFSET_AFTER_MARKER,
    LOCATION_BLOCK_INDEX, MAX_ISLAND_ID, VALUE_LENGTH,
};
use crate::core::error;

const CAMERA_X_OFFSET_AFTER_MARKER: usize = 0x0070;
const CAMERA_Y_OFFSET_AFTER_MARKER: usize = 0x0074;
const CAMERA_Z_OFFSET_AFTER_MARKER: usize = 0x0078;

pub fn current_island(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER)?;
    let bytes = data.get(offset..offset + VALUE_LENGTH)?;
    let island_id = u32::from_le_bytes(bytes.try_into().ok()?);
    (island_id <= MAX_ISLAND_ID).then_some(island_id)
}

pub fn current_interior_id(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, INTERIOR_ID_OFFSET_AFTER_MARKER)?;
    let bytes = data.get(offset..offset + VALUE_LENGTH)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn set_current_interior_id(data: &mut [u8], interior_id: u32) -> Result<(), String> {
    let offset = block_value_offset(data, LOCATION_BLOCK_INDEX, INTERIOR_ID_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_INTERIOR_ID))?;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&interior_id.to_le_bytes());
    Ok(())
}

pub fn current_position(path: &Path) -> Option<[f32; 3]> {
    let data = std::fs::read(path).ok()?;
    let mut position = [0.0; 3];

    for (index, relative_offset) in [
        CAMERA_X_OFFSET_AFTER_MARKER,
        CAMERA_Y_OFFSET_AFTER_MARKER,
        CAMERA_Z_OFFSET_AFTER_MARKER,
    ]
    .into_iter()
    .enumerate()
    {
        let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, relative_offset)?;
        let bytes = data.get(offset..offset + VALUE_LENGTH)?;
        let coordinate = f32::from_le_bytes(bytes.try_into().ok()?);
        if !coordinate.is_finite() {
            return None;
        }
        position[index] = coordinate;
    }

    Some(position)
}

pub fn set_current_position(data: &mut [u8], position: [f32; 3]) -> Result<(), String> {
    if position.iter().any(|coordinate| !coordinate.is_finite()) {
        return Err(String::from(error::INVALID_POSITION));
    }

    let x_offset = block_value_offset(data, LOCATION_BLOCK_INDEX, CAMERA_X_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_POSITION))?;
    let y_offset = block_value_offset(data, LOCATION_BLOCK_INDEX, CAMERA_Y_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_POSITION))?;
    let z_offset = block_value_offset(data, LOCATION_BLOCK_INDEX, CAMERA_Z_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_POSITION))?;

    for (offset, coordinate) in [x_offset, y_offset, z_offset].into_iter().zip(position) {
        data[offset..offset + VALUE_LENGTH].copy_from_slice(&coordinate.to_le_bytes());
    }

    Ok(())
}

pub fn set_current_island(data: &mut [u8], island_id: u32) -> Result<(), String> {
    if island_id > MAX_ISLAND_ID {
        return Err(String::from(error::INVALID_ISLAND_ID));
    }

    let offset = block_value_offset(data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER)
        .ok_or_else(|| String::from(error::MISSING_ISLAND))?;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&island_id.to_le_bytes());
    Ok(())
}
