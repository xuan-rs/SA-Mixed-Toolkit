// Reads and writes personal stat fields stored in save data blocks.
// 用于读写存档数据块中的玩家属性字段。

use std::path::Path;

use crate::core::error;

const BLOCK_MARKER: &[u8] = b"BLOCK";
const BLOCK_LENGTH: usize = 5;
const VALUE_LENGTH: usize = 4;
const MONEY_BLOCK_INDEX: usize = 15;
const MONEY_OFFSET_AFTER_MARKER: usize = 4;
const DISPLAYED_MONEY_OFFSET_AFTER_MARKER: usize = 0x10;
const STAT_BLOCK_INDEX: usize = 16;
const HEALTH_BLOCK_INDEX: usize = 2;
const HEALTH_OFFSET_AFTER_MARKER: usize = 0x20;
const ARMOR_OFFSET_AFTER_MARKER: usize = 0x24;
const PRESTIGE_FLOAT_INDEX: usize = 64;
const MUSCLE_FLOAT_INDEX: usize = 23;
const MAX_HEALTH_FLOAT_INDEX: usize = 24;
const STAMINA_FLOAT_INDEX: usize = 22;
const FAT_FLOAT_INDEX: usize = 21;
const SEX_APPEAL_FLOAT_INDEX: usize = 80;
const GAMBLING_FLOAT_INDEX: usize = 81;
// Integer stats are stored after the 82 float stats and indexed from ID 120.
const INT_STAT_BASE_INDEX: usize = 82;
const INT_STAT_START_ID: usize = 120;
const LUNG_CAPACITY_STAT_ID: usize = 225;
const DRIVING_STAT_ID: usize = 160;
const FLYING_STAT_ID: usize = 223;
const BIKE_STAT_ID: usize = 229;
const CYCLING_STAT_ID: usize = 230;
pub const MAX_WEALTH: u32 = 999_999_999;
pub const MAX_PRESTIGE: u32 = 1000;
pub const MAX_MUSCLE: u32 = 1000;
pub const MAX_HEALTH: u32 = 1000;
pub const MAX_HEALTH_BAR: u32 = 176;
pub const MAX_ARMOR: u32 = 150;
pub const MAX_STAMINA: u32 = 1000;
pub const MAX_FAT: u32 = 1000;
pub const MAX_LUNG_CAPACITY: u32 = 1000;
pub const MAX_SEX_APPEAL: u32 = 1000;
pub const MAX_GAMBLING: u32 = 1000;
pub const MAX_DRIVING: u32 = 1000;
pub const MAX_FLYING: u32 = 1000;
pub const MAX_BIKE: u32 = 1000;
pub const MAX_CYCLING: u32 = 1000;

// Finds the byte offset of the Nth `BLOCK` marker in save data.
// 查找存档数据中第 N 个 `BLOCK` 标记的字节偏移。
fn find_block(index: usize, data: &[u8]) -> Option<usize> {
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

fn money_offset(data: &[u8]) -> Option<usize> {
    let offset = find_block(MONEY_BLOCK_INDEX, data)? + BLOCK_LENGTH + MONEY_OFFSET_AFTER_MARKER;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

// Float stats live in a fixed-width table after the stat block marker.
// 浮点属性按固定宽度排列在属性数据块标记之后。
fn float_stat_offset(data: &[u8], float_index: usize) -> Option<usize> {
    let offset = find_block(STAT_BLOCK_INDEX, data)? + BLOCK_LENGTH + float_index * VALUE_LENGTH;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

fn block_value_offset(
    data: &[u8],
    block_index: usize,
    offset_after_marker: usize,
) -> Option<usize> {
    let offset = find_block(block_index, data)? + BLOCK_LENGTH + offset_after_marker;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

fn displayed_money_offset(data: &[u8]) -> Option<usize> {
    block_value_offset(
        data,
        MONEY_BLOCK_INDEX,
        DISPLAYED_MONEY_OFFSET_AFTER_MARKER,
    )
}

// Integer stats follow the float table and are addressed by their game stat ID.
// 整数属性位于浮点表之后，通过游戏内属性 ID 定位。
fn int_stat_offset(data: &[u8], stat_id: usize) -> Option<usize> {
    let index = stat_id.checked_sub(INT_STAT_START_ID)?;
    let offset = find_block(STAT_BLOCK_INDEX, data)?
        + BLOCK_LENGTH
        + INT_STAT_BASE_INDEX * VALUE_LENGTH
        + index * VALUE_LENGTH;
    (offset + VALUE_LENGTH <= data.len()).then_some(offset)
}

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
    let offset =
        displayed_money_offset(data).ok_or_else(|| String::from(error::MISSING_WEALTH))?;
    let value = value.min(MAX_WEALTH);
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn read_float_stat(path: &Path, float_index: usize, max: u32) -> Option<u32> {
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
fn set_float_stat(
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

fn read_block_float(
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
fn set_block_float(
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

fn read_int_stat(path: &Path, stat_id: usize, max: u32) -> Option<u32> {
    let data = std::fs::read(path).ok()?;
    let offset = int_stat_offset(&data, stat_id)?;
    let value = i32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().ok()?);
    Some(value.clamp(0, max as i32) as u32)
}

// Writes a clamped integer stat addressed by its game stat ID.
// 按游戏内属性 ID 写入限制范围的整数属性。
fn set_int_stat(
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

pub fn prestige(path: &Path) -> Option<u32> {
    read_float_stat(path, PRESTIGE_FLOAT_INDEX, MAX_PRESTIGE)
}

pub fn set_prestige(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        PRESTIGE_FLOAT_INDEX,
        value,
        MAX_PRESTIGE,
        error::MISSING_PRESTIGE,
    )
}

pub fn muscle(path: &Path) -> Option<u32> {
    read_float_stat(path, MUSCLE_FLOAT_INDEX, MAX_MUSCLE)
}

pub fn set_muscle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        MUSCLE_FLOAT_INDEX,
        value,
        MAX_MUSCLE,
        error::MISSING_MUSCLE,
    )
}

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

pub fn lung_capacity(path: &Path) -> Option<u32> {
    read_int_stat(path, LUNG_CAPACITY_STAT_ID, MAX_LUNG_CAPACITY)
}

pub fn set_lung_capacity(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        LUNG_CAPACITY_STAT_ID,
        value,
        MAX_LUNG_CAPACITY,
        error::MISSING_LUNG_CAPACITY,
    )
}

pub fn sex_appeal(path: &Path) -> Option<u32> {
    read_float_stat(path, SEX_APPEAL_FLOAT_INDEX, MAX_SEX_APPEAL)
}

pub fn set_sex_appeal(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        SEX_APPEAL_FLOAT_INDEX,
        value,
        MAX_SEX_APPEAL,
        error::MISSING_SEX_APPEAL,
    )
}

pub fn gambling(path: &Path) -> Option<u32> {
    read_float_stat(path, GAMBLING_FLOAT_INDEX, MAX_GAMBLING)
}

pub fn set_gambling(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        GAMBLING_FLOAT_INDEX,
        value,
        MAX_GAMBLING,
        error::MISSING_GAMBLING,
    )
}

pub fn driving(path: &Path) -> Option<u32> {
    read_int_stat(path, DRIVING_STAT_ID, MAX_DRIVING)
}

pub fn set_driving(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        DRIVING_STAT_ID,
        value,
        MAX_DRIVING,
        error::MISSING_DRIVING,
    )
}

pub fn flying(path: &Path) -> Option<u32> {
    read_int_stat(path, FLYING_STAT_ID, MAX_FLYING)
}

pub fn set_flying(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        FLYING_STAT_ID,
        value,
        MAX_FLYING,
        error::MISSING_FLYING,
    )
}

pub fn motorcycle(path: &Path) -> Option<u32> {
    read_int_stat(path, BIKE_STAT_ID, MAX_BIKE)
}

pub fn set_motorcycle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        BIKE_STAT_ID,
        value,
        MAX_BIKE,
        error::MISSING_MOTORCYCLE,
    )
}

pub fn bicycle(path: &Path) -> Option<u32> {
    read_int_stat(path, CYCLING_STAT_ID, MAX_CYCLING)
}

pub fn set_bicycle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        CYCLING_STAT_ID,
        value,
        MAX_CYCLING,
        error::MISSING_BICYCLE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::game::checksum::{CHECKSUM_LENGTH, calculate_checksum};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn write_test_float(data: &mut [u8], index: usize, value: f32) {
        let offset = float_stat_offset(data, index).unwrap();
        data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    }

    fn write_test_block_float(
        data: &mut [u8],
        block_index: usize,
        offset_after_marker: usize,
        value: f32,
    ) {
        let offset = block_value_offset(data, block_index, offset_after_marker).unwrap();
        data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    }

    fn write_test_int(data: &mut [u8], stat_id: usize, value: i32) {
        let offset = int_stat_offset(data, stat_id).unwrap();
        data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    }

    fn build_save_data(money: u32, respect: f32, muscle: f32, max_health: f32) -> Vec<u8> {
        let mut data = vec![0u8; 2048];
        for index in 0..=STAT_BLOCK_INDEX {
            let start = index * 32;
            data[start..start + BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        }

        let money_at = money_offset(&data).unwrap();
        data[money_at..money_at + VALUE_LENGTH].copy_from_slice(&money.to_le_bytes());
        write_test_float(&mut data, PRESTIGE_FLOAT_INDEX, respect);
        write_test_float(&mut data, MUSCLE_FLOAT_INDEX, muscle);
        write_test_float(&mut data, MAX_HEALTH_FLOAT_INDEX, max_health);
        write_test_block_float(
            &mut data,
            HEALTH_BLOCK_INDEX,
            HEALTH_OFFSET_AFTER_MARKER,
            1.0,
        );
        write_test_block_float(
            &mut data,
            HEALTH_BLOCK_INDEX,
            ARMOR_OFFSET_AFTER_MARKER,
            1.0,
        );
        write_test_float(&mut data, STAMINA_FLOAT_INDEX, 1.0);
        write_test_float(&mut data, FAT_FLOAT_INDEX, 1.0);
        write_test_int(&mut data, LUNG_CAPACITY_STAT_ID, 1);
        write_test_float(&mut data, SEX_APPEAL_FLOAT_INDEX, 1.0);
        write_test_float(&mut data, GAMBLING_FLOAT_INDEX, 1.0);
        write_test_int(&mut data, DRIVING_STAT_ID, 1);
        write_test_int(&mut data, FLYING_STAT_ID, 1);
        write_test_int(&mut data, BIKE_STAT_ID, 1);
        write_test_int(&mut data, CYCLING_STAT_ID, 1);
        data
    }

    fn temp_path(tag: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-{}-{}-{}.b",
            tag,
            std::process::id(),
            unique
        ))
    }

    #[test]
    fn wealth_reads_money_from_the_fifteenth_block() {
        let path = temp_path("wealth-read");
        std::fs::write(&path, build_save_data(123_456, 1.0, 1.0, 1.0)).unwrap();

        assert_eq!(wealth(&path), Some(123_456));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn wealth_returns_none_without_the_money_block() {
        let path = temp_path("wealth-missing");
        std::fs::write(&path, vec![0u8; 128]).unwrap();

        assert_eq!(wealth(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_wealth_updates_and_clamps_the_money_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        let offset = money_offset(&data).unwrap();

        set_wealth(&mut data, 987_654).unwrap();
        assert_eq!(
            u32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            987_654
        );

        set_wealth(&mut data, u32::MAX).unwrap();
        assert_eq!(
            u32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            MAX_WEALTH
        );

        crate::core::game::checksum::apply_checksum(&mut data);
        let split = data.len() - CHECKSUM_LENGTH;
        assert_eq!(
            &data[split..],
            &calculate_checksum(&data[..split]).to_le_bytes()
        );
    }

    #[test]
    fn displayed_wealth_uses_its_separate_screen_value_field() {
        let mut data = build_save_data(123_456, 1.0, 1.0, 1.0);
        let actual_money_offset = money_offset(&data).unwrap();
        let displayed_money_offset = displayed_money_offset(&data).unwrap();

        set_displayed_wealth(&mut data, u32::MAX).unwrap();

        assert_eq!(
            u32::from_le_bytes(
                data[actual_money_offset..actual_money_offset + VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            123_456
        );
        assert_eq!(
            u32::from_le_bytes(
                data[displayed_money_offset..displayed_money_offset + VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_WEALTH
        );

        let path = temp_path("displayed-wealth-read");
        std::fs::write(&path, data).unwrap();
        assert_eq!(displayed_wealth(&path), Some(MAX_WEALTH));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn prestige_reads_float_from_the_sixteenth_block() {
        let path = temp_path("prestige-read");
        std::fs::write(&path, build_save_data(100, 777.0, 1.0, 1.0)).unwrap();

        assert_eq!(prestige(&path), Some(777));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn prestige_returns_none_without_the_prestige_block() {
        let mut data = vec![0u8; 1024];
        for index in 0..MONEY_BLOCK_INDEX {
            let start = index * 32;
            data[start..start + BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        }

        let path = temp_path("prestige-missing");
        std::fs::write(&path, &data).unwrap();

        assert_eq!(prestige(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_prestige_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        let offset = float_stat_offset(&data, PRESTIGE_FLOAT_INDEX).unwrap();

        set_prestige(&mut data, 888).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            888.0
        );

        set_prestige(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            MAX_PRESTIGE as f32
        );
    }

    #[test]
    fn muscle_reads_float_from_the_sixteenth_block() {
        let path = temp_path("muscle-read");
        std::fs::write(&path, build_save_data(100, 1.0, 321.0, 1.0)).unwrap();

        assert_eq!(muscle(&path), Some(321));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn muscle_returns_none_without_the_muscle_block() {
        let mut data = vec![0u8; 1024];
        for index in 0..MONEY_BLOCK_INDEX {
            let start = index * 32;
            data[start..start + BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        }

        let path = temp_path("muscle-missing");
        std::fs::write(&path, &data).unwrap();

        assert_eq!(muscle(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_muscle_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        let offset = float_stat_offset(&data, MUSCLE_FLOAT_INDEX).unwrap();

        set_muscle(&mut data, 777).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            777.0
        );

        set_muscle(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            MAX_MUSCLE as f32
        );
    }

    #[test]
    fn max_health_reads_float_from_the_sixteenth_block() {
        let path = temp_path("max-health-read");
        std::fs::write(&path, build_save_data(100, 1.0, 1.0, 150.0)).unwrap();

        assert_eq!(max_health(&path), Some(150));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn max_health_returns_none_without_the_health_block() {
        let mut data = vec![0u8; 1024];
        for index in 0..MONEY_BLOCK_INDEX {
            let start = index * 32;
            data[start..start + BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        }

        let path = temp_path("max-health-missing");
        std::fs::write(&path, &data).unwrap();

        assert_eq!(max_health(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_max_health_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        let offset = float_stat_offset(&data, MAX_HEALTH_FLOAT_INDEX).unwrap();

        set_max_health(&mut data, 120).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            120.0
        );

        set_max_health(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap()),
            MAX_HEALTH as f32
        );
    }

    #[test]
    fn health_reads_float_from_the_second_block() {
        let path = temp_path("health-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_block_float(
            &mut data,
            HEALTH_BLOCK_INDEX,
            HEALTH_OFFSET_AFTER_MARKER,
            150.0,
        );
        std::fs::write(&path, data).unwrap();

        assert_eq!(health(&path), Some(150));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn health_returns_none_without_the_health_block() {
        let path = temp_path("health-missing");
        std::fs::write(&path, vec![0u8; 128]).unwrap();

        assert_eq!(health(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_health_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_health(&mut data, 120).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[block_value_offset(&data, HEALTH_BLOCK_INDEX, HEALTH_OFFSET_AFTER_MARKER)
                    .unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            120.0
        );

        set_health(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[block_value_offset(&data, HEALTH_BLOCK_INDEX, HEALTH_OFFSET_AFTER_MARKER)
                    .unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_HEALTH_BAR as f32
        );
    }

    #[test]
    fn armor_reads_float_from_the_second_block() {
        let path = temp_path("armor-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_block_float(
            &mut data,
            HEALTH_BLOCK_INDEX,
            ARMOR_OFFSET_AFTER_MARKER,
            90.0,
        );
        std::fs::write(&path, data).unwrap();

        assert_eq!(armor(&path), Some(90));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn armor_returns_none_without_the_armor_block() {
        let path = temp_path("armor-missing");
        std::fs::write(&path, vec![0u8; 128]).unwrap();

        assert_eq!(armor(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_armor_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_armor(&mut data, 75).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[block_value_offset(&data, HEALTH_BLOCK_INDEX, ARMOR_OFFSET_AFTER_MARKER)
                    .unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            75.0
        );

        set_armor(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[block_value_offset(&data, HEALTH_BLOCK_INDEX, ARMOR_OFFSET_AFTER_MARKER)
                    .unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_ARMOR as f32
        );
    }

    #[test]
    fn stamina_reads_float_from_the_sixteenth_block() {
        let path = temp_path("stamina-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_float(&mut data, STAMINA_FLOAT_INDEX, 650.0);
        std::fs::write(&path, data).unwrap();

        assert_eq!(stamina(&path), Some(650));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_stamina_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_stamina(&mut data, 432).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, STAMINA_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            432.0
        );

        set_stamina(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, STAMINA_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_STAMINA as f32
        );
    }

    #[test]
    fn fat_reads_float_from_the_sixteenth_block() {
        let path = temp_path("fat-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_float(&mut data, FAT_FLOAT_INDEX, 321.0);
        std::fs::write(&path, data).unwrap();

        assert_eq!(fat(&path), Some(321));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_fat_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_fat(&mut data, 654).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, FAT_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            654.0
        );

        set_fat(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, FAT_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_FAT as f32
        );
    }

    #[test]
    fn lung_capacity_reads_int_stat_225() {
        let path = temp_path("lung-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_int(&mut data, LUNG_CAPACITY_STAT_ID, 777);
        std::fs::write(&path, data).unwrap();

        assert_eq!(lung_capacity(&path), Some(777));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn lung_capacity_returns_none_without_the_stat_block() {
        let mut data = vec![0u8; 1024];
        for index in 0..MONEY_BLOCK_INDEX {
            let start = index * 32;
            data[start..start + BLOCK_MARKER.len()].copy_from_slice(BLOCK_MARKER);
        }

        let path = temp_path("lung-missing");
        std::fs::write(&path, &data).unwrap();

        assert_eq!(lung_capacity(&path), None);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_lung_capacity_updates_and_clamps_the_int_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_lung_capacity(&mut data, 500).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, LUNG_CAPACITY_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            500
        );

        set_lung_capacity(&mut data, u32::MAX).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, LUNG_CAPACITY_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_LUNG_CAPACITY as i32
        );
    }

    #[test]
    fn sex_appeal_reads_float_from_the_sixteenth_block() {
        let path = temp_path("sex-appeal-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_float(&mut data, SEX_APPEAL_FLOAT_INDEX, 456.0);
        std::fs::write(&path, data).unwrap();

        assert_eq!(sex_appeal(&path), Some(456));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_sex_appeal_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_sex_appeal(&mut data, 789).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, SEX_APPEAL_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            789.0
        );

        set_sex_appeal(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, SEX_APPEAL_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_SEX_APPEAL as f32
        );
    }

    #[test]
    fn gambling_reads_float_from_the_sixteenth_block() {
        let path = temp_path("gambling-read");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_float(&mut data, GAMBLING_FLOAT_INDEX, 123.0);
        std::fs::write(&path, data).unwrap();

        assert_eq!(gambling(&path), Some(123));

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn set_gambling_updates_and_clamps_the_float_field() {
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        set_gambling(&mut data, 321).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, GAMBLING_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            321.0
        );

        set_gambling(&mut data, u32::MAX).unwrap();
        assert_eq!(
            f32::from_le_bytes(
                data[float_stat_offset(&data, GAMBLING_FLOAT_INDEX).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_GAMBLING as f32
        );
    }

    #[test]
    fn driving_reads_and_writes_int_stat_160() {
        let path = temp_path("driving");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_int(&mut data, DRIVING_STAT_ID, 456);
        std::fs::write(&path, &data).unwrap();
        assert_eq!(driving(&path), Some(456));

        set_driving(&mut data, 789).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, DRIVING_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            789
        );
        set_driving(&mut data, u32::MAX).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, DRIVING_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            MAX_DRIVING as i32
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn flying_reads_and_writes_int_stat_223() {
        let path = temp_path("flying");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_int(&mut data, FLYING_STAT_ID, 321);
        std::fs::write(&path, &data).unwrap();
        assert_eq!(flying(&path), Some(321));

        set_flying(&mut data, 654).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, FLYING_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            654
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn motorcycle_reads_and_writes_int_stat_229() {
        let path = temp_path("motorcycle");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_int(&mut data, BIKE_STAT_ID, 222);
        std::fs::write(&path, &data).unwrap();
        assert_eq!(motorcycle(&path), Some(222));

        set_motorcycle(&mut data, 555).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, BIKE_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            555
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn bicycle_reads_and_writes_int_stat_230() {
        let path = temp_path("bicycle");
        let mut data = build_save_data(100, 1.0, 1.0, 1.0);
        write_test_int(&mut data, CYCLING_STAT_ID, 111);
        std::fs::write(&path, &data).unwrap();
        assert_eq!(bicycle(&path), Some(111));

        set_bicycle(&mut data, 444).unwrap();
        assert_eq!(
            i32::from_le_bytes(
                data[int_stat_offset(&data, CYCLING_STAT_ID).unwrap()..][..VALUE_LENGTH]
                    .try_into()
                    .unwrap()
            ),
            444
        );
        std::fs::remove_file(path).unwrap();
    }
}
