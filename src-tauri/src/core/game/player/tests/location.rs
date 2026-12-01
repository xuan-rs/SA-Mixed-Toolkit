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
