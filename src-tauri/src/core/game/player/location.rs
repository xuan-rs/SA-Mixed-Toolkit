// Player location info such as current island or house.
// 玩家的所在岛屿或者所在房屋之类的位置信息

use std::path::Path;

use super::player::{
    ISLAND_ID_OFFSET_AFTER_MARKER, LOCATION_BLOCK_INDEX, MAX_ISLAND_ID, VALUE_LENGTH,
    block_value_offset,
};
use crate::core::error;

pub fn current_island(path: &Path) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER)?;
    let bytes = data.get(offset..offset + VALUE_LENGTH)?;
    let island_id = u32::from_le_bytes(bytes.try_into().ok()?);
    (island_id <= MAX_ISLAND_ID).then_some(island_id)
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
