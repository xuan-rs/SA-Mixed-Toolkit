// Tauri commands exposing personal stat readers.
// 向前端暴露玩家属性读取命令。

use std::path::Path;

use crate::commands::saves::current_save_path;
use crate::core::game::stats;

#[tauri::command]
pub fn get_wealth() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::wealth(Path::new(&save_path))
}

#[tauri::command]
pub fn get_displayed_wealth() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::displayed_wealth(Path::new(&save_path))
}

#[tauri::command]
pub fn get_current_island() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::current_island(Path::new(&save_path))
}

#[tauri::command]
pub fn get_current_interior_id() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::current_interior_id(Path::new(&save_path))
}

#[tauri::command]
pub fn get_current_position() -> Option<[f32; 3]> {
    let save_path = current_save_path()?;
    stats::current_position(Path::new(&save_path))
}

#[tauri::command]
pub fn get_max_wanted_level() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::max_wanted_level(Path::new(&save_path))
}

#[tauri::command]
pub fn get_max_chaos() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::max_chaos(Path::new(&save_path))
}

#[tauri::command]
pub fn get_car_theft_help_shown() -> Option<bool> {
    let save_path = current_save_path()?;
    stats::car_theft_help_shown(Path::new(&save_path))
}

#[tauri::command]
pub fn get_taxi_nitro() -> Option<bool> {
    let save_path = current_save_path()?;
    stats::taxi_nitro(Path::new(&save_path))
}

#[tauri::command]
pub fn get_prostitute_pays_player() -> Option<bool> {
    let save_path = current_save_path()?;
    stats::prostitute_pays_player(Path::new(&save_path))
}

#[tauri::command]
pub fn get_riot_mode() -> Option<bool> {
    let save_path = current_save_path()?;
    stats::riot_mode(Path::new(&save_path))
}

#[tauri::command]
pub fn get_health() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::health(Path::new(&save_path))
}

#[tauri::command]
pub fn get_max_health() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::max_health(Path::new(&save_path))
}

#[tauri::command]
pub fn get_armor() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::armor(Path::new(&save_path))
}

#[tauri::command]
pub fn get_muscle() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::muscle(Path::new(&save_path))
}

#[tauri::command]
pub fn get_stamina() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::stamina(Path::new(&save_path))
}

#[tauri::command]
pub fn get_fat() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::fat(Path::new(&save_path))
}

#[tauri::command]
pub fn get_lung_capacity() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::lung_capacity(Path::new(&save_path))
}

#[tauri::command]
pub fn get_prestige() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::prestige(Path::new(&save_path))
}

#[tauri::command]
pub fn get_sex_appeal() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::sex_appeal(Path::new(&save_path))
}

#[tauri::command]
pub fn get_gambling() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::gambling(Path::new(&save_path))
}

#[tauri::command]
pub fn get_driving() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::driving(Path::new(&save_path))
}

#[tauri::command]
pub fn get_flying() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::flying(Path::new(&save_path))
}

#[tauri::command]
pub fn get_motorcycle() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::motorcycle(Path::new(&save_path))
}

#[tauri::command]
pub fn get_bicycle() -> Option<u32> {
    let save_path = current_save_path()?;
    stats::bicycle(Path::new(&save_path))
}
