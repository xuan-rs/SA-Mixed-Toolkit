use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

use crate::core::game::checksum::{CHECKSUM_LENGTH, calculate_checksum};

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
