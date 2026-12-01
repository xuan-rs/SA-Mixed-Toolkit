use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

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
