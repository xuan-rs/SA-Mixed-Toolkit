use super::player::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn write_test_float(data: &mut [u8], index: usize, value: f32) {
    let offset = float_stat_offset(data, index).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
}

pub fn write_test_block_float(
    data: &mut [u8],
    block_index: usize,
    offset_after_marker: usize,
    value: f32,
) {
    let offset = block_value_offset(data, block_index, offset_after_marker).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
}

pub fn write_test_int(data: &mut [u8], stat_id: usize, value: i32) {
    let offset = int_stat_offset(data, stat_id).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
}

pub fn build_save_data(money: u32, respect: f32, muscle: f32, max_health: f32) -> Vec<u8> {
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

pub fn temp_path(tag: &str) -> PathBuf {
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
