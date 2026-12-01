use crate::core::game::player::player::*;
use crate::core::game::player::test_support::*;
use crate::core::game::player::*;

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
