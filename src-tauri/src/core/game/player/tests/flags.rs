use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

#[test]
fn player_flags_read_zero_as_false_and_nonzero_as_true() {
    let path = temp_path("player-flags-read");
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let taxi_offset =
        block_byte_offset(&data, LOCATION_BLOCK_INDEX, TAXI_NITRO_OFFSET_AFTER_MARKER).unwrap();
    let prostitute_offset = block_byte_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER,
    )
    .unwrap();

    data[taxi_offset] = 0;
    data[prostitute_offset] = 7;
    std::fs::write(&path, &data).unwrap();
    assert_eq!(taxi_nitro(&path), Some(false));
    assert_eq!(prostitute_pays_player(&path), Some(true));

    std::fs::remove_file(path).unwrap();
}

#[test]
fn player_flag_setters_write_boolean_bytes_and_report_missing_blocks() {
    let mut data = build_save_data(100, 1.0, 1.0, 1.0);
    let taxi_offset =
        block_byte_offset(&data, LOCATION_BLOCK_INDEX, TAXI_NITRO_OFFSET_AFTER_MARKER).unwrap();
    let prostitute_offset = block_byte_offset(
        &data,
        LOCATION_BLOCK_INDEX,
        PROSTITUTE_PAYS_PLAYER_OFFSET_AFTER_MARKER,
    )
    .unwrap();

    set_taxi_nitro(&mut data, true).unwrap();
    set_prostitute_pays_player(&mut data, false).unwrap();
    assert_eq!(data[taxi_offset], 1);
    assert_eq!(data[prostitute_offset], 0);

    let mut missing_block = vec![0u8; 128];
    assert_eq!(
        set_taxi_nitro(&mut missing_block, false),
        Err(String::from(crate::core::error::MISSING_TAXI_NITRO))
    );
    assert_eq!(
        set_prostitute_pays_player(&mut missing_block, false),
        Err(String::from(
            crate::core::error::MISSING_PROSTITUTE_PAYS_PLAYER
        ))
    );
}
