use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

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
