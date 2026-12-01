// Attributes stored in the player's save data.
// Character attributes stored in the player's save data.

use std::path::Path;

use super::player::{
    GAMBLING_FLOAT_INDEX, MAX_GAMBLING, MAX_MUSCLE, MAX_PRESTIGE, MAX_SEX_APPEAL,
    MUSCLE_FLOAT_INDEX, PRESTIGE_FLOAT_INDEX, SEX_APPEAL_FLOAT_INDEX, read_float_stat,
    set_float_stat,
};
use crate::core::error;

pub fn prestige(path: &Path) -> Option<u32> {
    read_float_stat(path, PRESTIGE_FLOAT_INDEX, MAX_PRESTIGE)
}

pub fn set_prestige(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        PRESTIGE_FLOAT_INDEX,
        value,
        MAX_PRESTIGE,
        error::MISSING_PRESTIGE,
    )
}

pub fn muscle(path: &Path) -> Option<u32> {
    read_float_stat(path, MUSCLE_FLOAT_INDEX, MAX_MUSCLE)
}

pub fn set_muscle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        MUSCLE_FLOAT_INDEX,
        value,
        MAX_MUSCLE,
        error::MISSING_MUSCLE,
    )
}

pub fn sex_appeal(path: &Path) -> Option<u32> {
    read_float_stat(path, SEX_APPEAL_FLOAT_INDEX, MAX_SEX_APPEAL)
}

pub fn set_sex_appeal(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        SEX_APPEAL_FLOAT_INDEX,
        value,
        MAX_SEX_APPEAL,
        error::MISSING_SEX_APPEAL,
    )
}

pub fn gambling(path: &Path) -> Option<u32> {
    read_float_stat(path, GAMBLING_FLOAT_INDEX, MAX_GAMBLING)
}

pub fn set_gambling(data: &mut [u8], value: u32) -> Result<(), String> {
    set_float_stat(
        data,
        GAMBLING_FLOAT_INDEX,
        value,
        MAX_GAMBLING,
        error::MISSING_GAMBLING,
    )
}
