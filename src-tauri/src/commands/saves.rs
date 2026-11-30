// Tauri commands for save browsing, editing, and slot operations.

use std::path::Path;
use std::sync::Mutex;

use crate::core;

static SAVE_ID: Mutex<i8> = Mutex::new(0);

pub(crate) fn current_save_path() -> Option<String> {
    let id = SAVE_ID.lock().ok()?;
    Some(core::game::saves::get_save_path(&id))
}

#[tauri::command]
pub fn get_saves_name() -> Vec<core::game::saves::SaveEntry> {
    core::game::saves::get_saves_name()
}

#[tauri::command]
pub fn get_save_slots() -> Vec<String> {
    core::game::saves::get_save_slots()
}

#[tauri::command]
pub fn save_modify(save_id: i8) -> String {
    // "Ok" means the save can be edited; anything else is shown as an error.
    let mut id = SAVE_ID.lock().unwrap();
    *id = save_id;

    let save_path = core::game::saves::get_save_path(&save_id);
    if core::fs::path_is_exists(&save_path) {
        String::from("Ok")
    } else {
        String::from("存档不存在...")
    }
}

#[tauri::command]
pub fn save_modify_now_name() -> String {
    let id = SAVE_ID.lock().unwrap();
    let save_path_str = core::game::saves::get_save_path(&*id);
    let save_path = Path::new(&save_path_str);

    core::game::saves::save_title(save_path)
}

#[tauri::command]
pub fn save_modify_now_version() -> String {
    let id = SAVE_ID.lock().unwrap();
    let save_path_str = core::game::saves::get_save_path(&*id);
    let save_path = Path::new(&save_path_str);

    core::game::saves::save_version(save_path)
}

#[tauri::command]
pub fn save_modify_apply(
    save_name: String,
    save_version: String,
    save_wealth: u32,
    save_prestige: u32,
    save_muscle: u32,
    save_max_health: u32,
    save_health: u32,
    save_armor: u32,
    save_stamina: u32,
    save_fat: u32,
    save_lung_capacity: u32,
    save_sex_appeal: u32,
    save_gambling: u32,
    save_driving: u32,
    save_flying: u32,
    save_motorcycle: u32,
    save_bicycle: u32,
    save_minute_length: u32,
    save_hour: u8,
    save_minute: u8,
    save_weekday: u8,
    target_slot: i8,
) -> String {
    if save_name.trim().is_empty() {
        return String::from("存档标题不能为空");
    }
    if !(0..8).contains(&target_slot) {
        return String::from("无效的存档槽位");
    }

    let id = SAVE_ID.lock().unwrap();
    let source_path_str = core::game::saves::get_save_path(&*id);
    let target_path_str = core::game::saves::get_save_path(&target_slot);
    let source_path = Path::new(&source_path_str);
    let target_path = Path::new(&target_path_str);

    let stats = core::game::saves::SaveStats {
        wealth: Some(save_wealth),
        prestige: Some(save_prestige),
        muscle: Some(save_muscle),
        max_health: Some(save_max_health),
        health: Some(save_health),
        armor: Some(save_armor),
        stamina: Some(save_stamina),
        fat: Some(save_fat),
        lung_capacity: Some(save_lung_capacity),
        sex_appeal: Some(save_sex_appeal),
        gambling: Some(save_gambling),
        driving: Some(save_driving),
        flying: Some(save_flying),
        motorcycle: Some(save_motorcycle),
        bicycle: Some(save_bicycle),
        minute_length: Some(save_minute_length),
        hour: Some(save_hour),
        minute: Some(save_minute),
        weekday: Some(save_weekday),
    };

    match core::game::saves::save_to_slot(source_path, target_path, &save_name, &save_version, &stats) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn delete_save(save_id: i8) -> String {
    match core::game::saves::delete_save(&save_id) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn move_save(source_save_id: i8, target_slot: i8) -> String {
    match core::game::saves::move_save(&source_save_id, &target_slot) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

#[tauri::command]
pub fn copy_save(source_save_id: i8, target_slot: i8) -> String {
    match core::game::saves::copy_save(&source_save_id, &target_slot) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}
