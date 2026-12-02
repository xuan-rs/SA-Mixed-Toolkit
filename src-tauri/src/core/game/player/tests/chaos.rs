use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

#[test]
fn max_chaos_reads_the_full_u32_range() {
    let path = temp_path("max-chaos-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, MAX_CHAOS_OFFSET_AFTER_MARKER).unwrap();
    data[offset..offset + VALUE_LENGTH].copy_from_slice(&u32::MAX.to_le_bytes());
    std::fs::write(&path, data).unwrap();

    assert_eq!(max_chaos(&path), Some(u32::MAX));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_max_chaos_writes_u32_bounds_and_reports_missing_block() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset =
        block_value_offset(&data, LOCATION_BLOCK_INDEX, MAX_CHAOS_OFFSET_AFTER_MARKER).unwrap();

    set_max_chaos(&mut data, u32::MAX).unwrap();
    assert_eq!(&data[offset..offset + VALUE_LENGTH], &[255, 255, 255, 255]);

    set_max_chaos(&mut data, 0).unwrap();
    assert_eq!(&data[offset..offset + VALUE_LENGTH], &[0, 0, 0, 0]);

    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_max_chaos(&mut missing_block, 0),
        Err(String::from(crate::core::error::MISSING_MAX_CHAOS))
    );
}
