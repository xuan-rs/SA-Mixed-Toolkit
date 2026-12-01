// Skills stored in the player's save data.
// Player and vehicle skills stored in save data.

use std::path::Path;

use super::player::{
    BIKE_STAT_ID, CYCLING_STAT_ID, DRIVING_STAT_ID, FLYING_STAT_ID, LUNG_CAPACITY_STAT_ID,
    MAX_BIKE, MAX_CYCLING, MAX_DRIVING, MAX_FLYING, MAX_LUNG_CAPACITY, read_int_stat, set_int_stat,
};
use crate::core::error;

pub fn lung_capacity(path: &Path) -> Option<u32> {
    read_int_stat(path, LUNG_CAPACITY_STAT_ID, MAX_LUNG_CAPACITY)
}

pub fn set_lung_capacity(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        LUNG_CAPACITY_STAT_ID,
        value,
        MAX_LUNG_CAPACITY,
        error::MISSING_LUNG_CAPACITY,
    )
}

pub fn driving(path: &Path) -> Option<u32> {
    read_int_stat(path, DRIVING_STAT_ID, MAX_DRIVING)
}

pub fn set_driving(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        DRIVING_STAT_ID,
        value,
        MAX_DRIVING,
        error::MISSING_DRIVING,
    )
}

pub fn flying(path: &Path) -> Option<u32> {
    read_int_stat(path, FLYING_STAT_ID, MAX_FLYING)
}

pub fn set_flying(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        FLYING_STAT_ID,
        value,
        MAX_FLYING,
        error::MISSING_FLYING,
    )
}

pub fn motorcycle(path: &Path) -> Option<u32> {
    read_int_stat(path, BIKE_STAT_ID, MAX_BIKE)
}

pub fn set_motorcycle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        BIKE_STAT_ID,
        value,
        MAX_BIKE,
        error::MISSING_MOTORCYCLE,
    )
}

pub fn bicycle(path: &Path) -> Option<u32> {
    read_int_stat(path, CYCLING_STAT_ID, MAX_CYCLING)
}

pub fn set_bicycle(data: &mut [u8], value: u32) -> Result<(), String> {
    set_int_stat(
        data,
        CYCLING_STAT_ID,
        value,
        MAX_CYCLING,
        error::MISSING_BICYCLE,
    )
}
