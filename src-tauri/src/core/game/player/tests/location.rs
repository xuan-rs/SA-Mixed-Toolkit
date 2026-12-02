use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

#[test]
fn current_island_reads_the_u32_after_the_first_block_marker() {
    let path = temp_path("island-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&2u32.to_le_bytes());
    std::fs::write(&path, data).unwrap();

    assert_eq!(current_island(&path), Some(2));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn current_island_returns_none_for_unknown_or_missing_values() {
    let path = temp_path("island-invalid");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&4u32.to_le_bytes());
    std::fs::write(&path, data).unwrap();
    assert_eq!(current_island(&path), None);
    std::fs::remove_file(&path).unwrap();

    std::fs::write(&path, vec![0u8; 128]).unwrap();
    assert_eq!(current_island(&path), None);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn current_interior_id_reads_the_full_u32_value() {
    let path = temp_path("interior-id-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, INTERIOR_ID_OFFSET_AFTER_MARKER).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&u32::MAX.to_le_bytes());
    std::fs::write(&path, data).unwrap();

    assert_eq!(current_interior_id(&path), Some(u32::MAX));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_current_interior_id_writes_a_little_endian_u32() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, INTERIOR_ID_OFFSET_AFTER_MARKER).unwrap();

    set_current_interior_id(&mut data, 19).unwrap();

    assert_eq!(&data[offset..offset + VALUE_LENGTH], &[19, 0, 0, 0]);
    let path = temp_path("interior-id-write");
    std::fs::write(&path, data).unwrap();
    assert_eq!(current_interior_id(&path), Some(19));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_current_interior_id_reports_a_missing_block() {
    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_current_interior_id(&mut missing_block, 0),
        Err(String::from(crate::core::error::MISSING_INTERIOR_ID))
    );
}

#[test]
fn current_position_reads_little_endian_camera_coordinates() {
    let path = temp_path("position-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    for (offset_after_marker, value) in [(0x70, -123.5f32), (0x74, 456.25), (0x78, 78.0)] {
        let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, offset_after_marker).unwrap();
        data[offset..offset + VALUE_LENGTH].copy_from_slice(&value.to_le_bytes());
    }
    std::fs::write(&path, data).unwrap();

    assert_eq!(current_position(&path), Some([-123.5, 456.25, 78.0]));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn current_position_returns_none_for_missing_or_non_finite_coordinates() {
    let path = temp_path("position-invalid");
    std::fs::write(&path, vec![0u8; 128]).unwrap();
    assert_eq!(current_position(&path), None);

    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, 0x74).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&f32::NAN.to_le_bytes());
    std::fs::write(&path, data).unwrap();
    assert_eq!(current_position(&path), None);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_current_position_writes_three_little_endian_floats() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let expected = [-123.5, 456.25, 78.0];

    set_current_position(&mut data, expected).unwrap();

    for (offset_after_marker, expected_value) in [
        (0x70, expected[0]),
        (0x74, expected[1]),
        (0x78, expected[2]),
    ] {
        let offset = block_value_offset(&data, LOCATION_BLOCK_INDEX, offset_after_marker).unwrap();
        let value = f32::from_le_bytes(data[offset..offset + VALUE_LENGTH].try_into().unwrap());
        assert_eq!(value, expected_value);
    }
}

#[test]
fn set_current_position_rejects_non_finite_values_and_missing_blocks() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    assert_eq!(
        set_current_position(&mut data, [1.0, f32::NAN, 3.0]),
        Err(String::from(crate::core::error::INVALID_POSITION))
    );

    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_current_position(&mut missing_block, [1.0, 2.0, 3.0]),
        Err(String::from(crate::core::error::MISSING_POSITION))
    );
}

#[test]
fn set_current_island_writes_a_little_endian_u32() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, ISLAND_ID_OFFSET_AFTER_MARKER).unwrap();
    let path = temp_path("island-write");

    set_current_island(&mut data, 3).unwrap();

    assert_eq!(&data[offset..offset + VALUE_LENGTH], &[3, 0, 0, 0]);
    std::fs::write(&path, data).unwrap();
    assert_eq!(current_island(&path), Some(3));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_current_island_rejects_invalid_ids_and_missing_blocks() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    assert_eq!(
        set_current_island(&mut data, 4),
        Err(String::from(crate::core::error::INVALID_ISLAND_ID))
    );

    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_current_island(&mut missing_block, 0),
        Err(String::from(crate::core::error::MISSING_ISLAND))
    );
}
