// Reads and writes personal stat fields stored in save data blocks.
// 用于读写存档数据块中的玩家属性字段。

use std::path::Path;

pub(super) const BLOCK_MARKER: &[u8] = b"BLOCK";
pub(super) const BLOCK_LENGTH: usize = 5;
pub(super) const VALUE_LENGTH: usize = 4;
pub(super) const LOCATION_BLOCK_INDEX: usize = 0;
pub(super) const ISLAND_ID_OFFSET_AFTER_MARKER: usize = 0x006C;
pub(super) const INTERIOR_ID_OFFSET_AFTER_MARKER: usize = 0x00C4;
pub(super) const MAX_WANTED_LEVEL_OFFSET_AFTER_MARKER: usize = 0x00E4;
pub(super) const MAX_CHAOS_OFFSET_AFTER_MARKER: usize = 0x00E8;
pub(super) const RIOT_MODE_OFFSET_AFTER_MARKER: usize = 0x00E0;
pub(super) const CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER: usize = 0x0134;
pub(super) const TAXI_NITRO_OFFSET_AFTER_MARKER: usize = 0x0135;
pub(super) const PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER: usize = 0x0136;
pub(super) const MAX_ISLAND_ID: u32 = 3;
pub(super) const MONEY_BLOCK_INDEX: usize = 15;
pub(super) const MONEY_OFFSET_AFTER_MARKER: usize = 4;
pub(super) const DISPLAYED_MONEY_OFFSET_AFTER_MARKER: usize = 0x10;
pub(super) const STAT_BLOCK_INDEX: usize = 16;
pub(super) const HEALTH_BLOCK_INDEX: usize = 2;
pub(super) const HEALTH_OFFSET_AFTER_MARKER: usize = 0x20;
pub(super) const ARMOR_OFFSET_AFTER_MARKER: usize = 0x24;
pub(super) const PRESTIGE_FLOAT_INDEX: usize = 64;
pub(super) const MUSCLE_FLOAT_INDEX: usize = 23;
pub(super) const MAX_HEALTH_FLOAT_INDEX: usize = 24;
pub(super) const STAMINA_FLOAT_INDEX: usize = 22;
pub(super) const FAT_FLOAT_INDEX: usize = 21;
pub(super) const SEX_APPEAL_FLOAT_INDEX: usize = 80;
pub(super) const GAMBLING_FLOAT_INDEX: usize = 81;
// Integer stats are stored after the 82 float stats and indexed from ID 120.
pub(super) const INT_STAT_BASE_INDEX: usize = 82;
pub(super) const INT_STAT_START_ID: usize = 120;
pub(super) const LUNG_CAPACITY_STAT_ID: usize = 225;
pub(super) const DRIVING_STAT_ID: usize = 160;
pub(super) const FLYING_STAT_ID: usize = 223;
pub(super) const BIKE_STAT_ID: usize = 229;
pub(super) const CYCLING_STAT_ID: usize = 230;
pub(super) const MAX_WEALTH: u32 = 999_999_999;
pub(super) const MAX_PRESTIGE: u32 = 1000;
pub(super) const MAX_MUSCLE: u32 = 1000;
pub(super) const MAX_HEALTH: u32 = 1000;
pub(super) const MAX_HEALTH_BAR: u32 = 176;
pub(super) const MAX_ARMOR: u32 = 150;
pub(super) const MAX_STAMINA: u32 = 1000;
pub(super) const MAX_FAT: u32 = 1000;
pub(super) const MAX_LUNG_CAPACITY: u32 = 1000;
pub(super) const MAX_SEX_APPEAL: u32 = 1000;
pub(super) const MAX_GAMBLING: u32 = 1000;
pub(super) const MAX_DRIVING: u32 = 1000;
pub(super) const MAX_FLYING: u32 = 1000;
pub(super) const MAX_BIKE: u32 = 1000;
pub(super) const MAX_CYCLING: u32 = 1000;

// Finds the byte offset of the Nth `BLOCK` marker in save data.
// 查找存档数据中第 N 个 `BLOCK` 标记的字节偏移。
pub(super) fn find_block(index: usize, data: &[u8]) -> Option<usize> {
    let mut start = 0usize;
    let mut marker = 0usize;

    for _ in 0..=index {
        let relative = data
            .get(start..)?
            .windows(BLOCK_MARKER.len())
            .position(|window| window == BLOCK_MARKER)?;
        marker = start + relative;
        start = marker + BLOCK_MARKER.len();
    }

    Some(marker)
}

pub(super) fn money_offset(data: &[u8]) -> Option<usize> {
    let offset = find_block(MONEY_BLOCK_INDEX, data)? + BLOCK_LENGTH + MONEY_OFFSET_AFTER_MARKER;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

// Float stats live in a fixed-width table after the stat block marker.
// 浮点属性按固定宽度排列在属性数据块标记之后。
pub(super) fn float_stat_offset(data: &[u8], float_index: usize) -> Option<usize> {
    let offset = find_block(STAT_BLOCK_INDEX, data)? + BLOCK_LENGTH + float_index * VALUE_LENGTH;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

pub(super) fn block_value_offset(
    data: &[u8],
    block_index: usize,
    offset_after_marker: usize,
) -> Option<usize> {
    let offset = find_block(block_index, data)? + BLOCK_LENGTH + offset_after_marker;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

pub(super) fn block_byte_offset(
    data: &[u8],
    block_index: usize,
    offset_after_marker: usize,
) -> Option<usize> {
    let offset = find_block(block_index, data)?
        .checked_add(BLOCK_LENGTH)?
        .checked_add(offset_after_marker)?;
    (offset < data.len()).then_some(offset)
}

pub(super) fn displayed_money_offset(data: &[u8]) -> Option<usize> {
    block_value_offset(data, MONEY_BLOCK_INDEX, DISPLAYED_MONEY_OFFSET_AFTER_MARKER)
}

// Integer stats follow the float table and are addressed by their game stat ID.
// 整数属性位于浮点表之后，通过游戏内属性 ID 定位。
pub(super) fn int_stat_offset(data: &[u8], stat_id: usize) -> Option<usize> {
    let index = stat_id.checked_sub(INT_STAT_START_ID)?;
    let offset = find_block(STAT_BLOCK_INDEX, data)?
        + BLOCK_LENGTH
        + INT_STAT_BASE_INDEX * VALUE_LENGTH
        + index * VALUE_LENGTH;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

pub(super) fn read_float_stat(path: &Path, float_index: usize, max: u32) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = float_stat_offset(&data, float_index)?;
    let value = f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().ok()?);
    if !value.is_finite() {
        return None;
    }

    Some(value.round().clamp(0.0, max as f32) as u32)
}

// Writes a clamped float stat and reports a translatable missing-block key.
// 写入限制范围的浮点属性，并在数据块缺失时返回可翻译的错误码。
pub(super) fn set_float_stat(
    data: &mut [u8],
    float_index: usize,
    value: u32,
    max: u32,
    missing: &str,
) -> Result<(), String> {
    let offset = float_stat_offset(data, float_index).ok_or_else(|| String::from(missing))?;
    let value = value.min(max) as f32;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

pub(super) fn read_block_float(
    path: &Path,
    block_index: usize,
    offset_after_marker: usize,
    max: u32,
) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = block_value_offset(&data, block_index, offset_after_marker)?;
    let value = f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().ok()?);
    if !value.is_finite() {
        return None;
    }

    Some(value.round().clamp(0.0, max as f32) as u32)
}

// Same as set_float_stat, but for values stored in a specific data block.
// 与 set_float_stat 类似，但用于写入指定数据块中的数值。
pub(super) fn set_block_float(
    data: &mut [u8],
    block_index: usize,
    offset_after_marker: usize,
    value: u32,
    max: u32,
    missing: &str,
) -> Result<(), String> {
    let offset = block_value_offset(data, block_index, offset_after_marker)
        .ok_or_else(|| String::from(missing))?;
    let value = value.min(max) as f32;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

pub(super) fn read_int_stat(path: &Path, stat_id: usize, max: u32) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = int_stat_offset(&data, stat_id)?;
    let value = i32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().ok()?);
    Some(value.clamp(0, max as i32) as u32)
}

// Writes a clamped integer stat addressed by its game stat ID.
// 按游戏内属性 ID 写入限制范围的整数属性。
pub(super) fn set_int_stat(
    data: &mut [u8],
    stat_id: usize,
    value: u32,
    max: u32,
    missing: &str,
) -> Result<(), String> {
    let offset = int_stat_offset(data, stat_id).ok_or_else(|| String::from(missing))?;
    let value = value.min(max) as i32;
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}
