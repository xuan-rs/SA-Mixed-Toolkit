use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

#[test]
fn car_theft_help_shown_reads_zero_as_false_and_nonzero_as_true() {
    let path = temp_path("car-theft-help-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset = block_byte_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER,
    )
    .unwrap();

    data[offset] = 0;
    std::fs::write(&path, &data).unwrap();
    assert_eq!(car_theft_help_shown(&path), Some(false));

    data[offset] = 7;
    std::fs::write(&path, &data).unwrap();
    assert_eq!(car_theft_help_shown(&path), Some(true));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn set_car_theft_help_shown_writes_a_boolean_byte_and_reports_missing_block() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let offset = block_byte_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        CAR_THEFT_HELP_SHOWN_OFFSET_AFTER_MARKER,
    )
    .unwrap();

    set_car_theft_help_shown(&mut data, true).unwrap();
    assert_eq!(data[offset], 1);
    set_car_theft_help_shown(&mut data, false).unwrap();
    assert_eq!(data[offset], 0);

    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_car_theft_help_shown(&mut missing_block, false),
        Err(String::from(
            crate::core::error::MISSING_CAR_THEFT_HELP_SHOWN
        ))
    );
}
