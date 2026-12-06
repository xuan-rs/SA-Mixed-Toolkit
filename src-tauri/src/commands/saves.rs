// Tauri commands for save browsing, editing, and slot operations.
// 用于存档浏览、编辑与槽位操作的 Tauri 命令。

use std::path::Path;
use std::sync::Mutex;

use crate::core;
use crate::core::error;

static SAVE_ID: Mutex<i8> = Mutex::new(0);

// Returns the path of the save selected through `save_modify`.
// 返回通过 `save_modify` 选中的存档路径。
pub(crate) fn current_save_path() -> Option<String> {
    let id = SAVE_ID.lock().ok()?;
    Some(core::game::saves::get_save_path(&id))
}

// Lists every existing save slot with its title.
// 列出所有现有存档槽位及其标题。
#[tauri::command]
pub fn get_saves_name() -> Vec<core::game::saves::SaveEntry> {
    core::game::saves::get_saves_name()
}

// Returns the title of each of the eight slots, including empty ones.
// 返回八个槽位的标题，包含空槽位。
#[tauri::command]
pub fn get_save_slots() -> Vec<String> {
    core::game::saves::get_save_slots()
}

// Stores the selected save ID and verifies that the slot file exists.
// 记录当前选中的存档编号，并检查对应槽位文件是否存在。
#[tauri::command]
pub fn save_modify(save_id: i8) -> String {
    // "Ok" means the save can be edited; anything else is shown as an error.
    let mut id = SAVE_ID.lock().unwrap();
    *id = save_id;

    let save_path = core::game::saves::get_save_path(&save_id);
    if core::fs::path_is_exists(&save_path) {
        String::from("Ok")
    } else {
        String::from(error::SAVE_NOT_FOUND)
    }
}

// Reads the title of the currently selected save.
// 读取当前选中存档的标题。
#[tauri::command]
pub fn save_modify_now_name() -> String {
    let id = SAVE_ID.lock().unwrap();
    let save_path_str = core::game::saves::get_save_path(&*id);
    let save_path = Path::new(&save_path_str);

    core::game::saves::save_title(save_path)
}

// Reads the version signature of the currently selected save.
// 读取当前选中存档的版本签名。
#[tauri::command]
pub fn save_modify_now_version() -> String {
    let id = SAVE_ID.lock().unwrap();
    let save_path_str = core::game::saves::get_save_path(&*id);
    let save_path = Path::new(&save_path_str);

    core::game::saves::save_version(save_path)
}

#[tauri::command]
pub fn get_german_version_flag() -> Option<u8> {
    let save_path = current_save_path()?;
    core::game::saves::german_version_flag(Path::new(&save_path))
}

#[tauri::command]
pub fn get_original_interior_color() -> Option<u32> {
    let save_path = current_save_path()?;
    core::game::saves::original_interior_color(Path::new(&save_path))
}

#[tauri::command]
pub fn get_interior_color_flag() -> Option<u8> {
    let save_path = current_save_path()?;
    core::game::saves::interior_color_flag(Path::new(&save_path))
}

#[tauri::command]
pub fn get_changed_interior_color() -> Option<u32> {
    let save_path = current_save_path()?;
    core::game::saves::changed_interior_color(Path::new(&save_path))
}

#[tauri::command]
pub fn get_censorship_flag() -> Option<u8> {
    let save_path = current_save_path()?;
    core::game::saves::censorship_flag(Path::new(&save_path))
}

#[tauri::command]
pub fn get_movie_camera_help() -> Option<u8> {
    let save_path = current_save_path()?;
    core::game::saves::movie_camera_help(Path::new(&save_path))
}

#[tauri::command]
pub fn get_mission_pack() -> Option<u8> {
    let save_path = current_save_path()?;
    core::game::saves::mission_pack(Path::new(&save_path))
}

#[tauri::command]
pub fn get_game_speed() -> Option<f32> {
    let save_path = current_save_path()?;
    core::game::saves::game_speed(Path::new(&save_path))
}

#[tauri::command]
pub fn get_frame_counter() -> Option<u32> {
    let save_path = current_save_path()?;
    core::game::saves::frame_counter(Path::new(&save_path))
}

#[tauri::command]
pub fn get_vehicle_camera_view() -> Option<u32> {
    let save_path = current_save_path()?;
    core::game::saves::vehicle_camera_view(Path::new(&save_path))
}

#[tauri::command]
pub fn get_on_foot_camera_view() -> Option<u32> {
    let save_path = current_save_path()?;
    core::game::saves::on_foot_camera_view(Path::new(&save_path))
}

#[tauri::command]
pub fn get_tick_time() -> Option<f32> {
    let save_path = current_save_path()?;
    core::game::saves::tick_time(Path::new(&save_path))
}

// Applies edited metadata and stats to the selected save slot.
// 将修改后的元数据与属性写入选中的存档槽位。
#[tauri::command]
pub fn save_modify_apply(
    save_name: String,
    save_version: String,
    save_wealth: u32,
    save_displayed_wealth: u32,
    save_island_id: u32,
    save_interior_id: u32,
    save_position_x: f32,
    save_position_y: f32,
    save_position_z: f32,
    save_max_wanted_level: u32,
    save_max_chaos: u32,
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
    save_time_state: core::game::world::time::TimeState,
    save_previous_weather: u16,
    save_current_weather: u16,
    save_forced_weather: u16,
    save_weather_timer: u32,
    save_german_version_flag: u8,
    save_original_interior_color: u32,
    save_interior_color_flag: u8,
    save_changed_interior_color: u32,
    save_censorship_flag: u8,
    save_movie_camera_help: u8,
    save_mission_pack: u8,
    save_game_speed: f32,
    save_frame_counter: u32,
    save_vehicle_camera_view: u32,
    save_on_foot_camera_view: u32,
    save_tick_time: f32,
    save_cheated: bool,
    save_car_theft_help_shown: bool,
    save_taxi_nitro: bool,
    save_prostitute_pays_player: bool,
    save_riot_mode: bool,
    save_times_cheated: u32,
    target_slot: i8,
) -> String {
    if save_name.trim().is_empty() {
        return String::from(error::EMPTY_SAVE_TITLE);
    }
    if !(0..8).contains(&target_slot) {
        return String::from(error::INVALID_SLOT);
    }

    let id = SAVE_ID.lock().unwrap();
    let source_path_str = core::game::saves::get_save_path(&*id);
    let target_path_str = core::game::saves::get_save_path(&target_slot);
    let source_path = Path::new(&source_path_str);
    let target_path = Path::new(&target_path_str);

    let stats = core::game::saves::SaveStats {
        wealth: Some(save_wealth),
        displayed_wealth: Some(save_displayed_wealth),
        island_id: Some(save_island_id),
        interior_id: Some(save_interior_id),
        position: Some([save_position_x, save_position_y, save_position_z]),
        max_wanted_level: Some(save_max_wanted_level),
        max_chaos: Some(save_max_chaos),
        car_theft_help_shown: Some(save_car_theft_help_shown),
        taxi_nitro: Some(save_taxi_nitro),
        prostitute_pays_player: Some(save_prostitute_pays_player),
        riot_mode: Some(save_riot_mode),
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
        time_state: Some(save_time_state),
        previous_weather: Some(save_previous_weather),
        current_weather: Some(save_current_weather),
        forced_weather: Some(save_forced_weather),
        weather_timer: Some(save_weather_timer),
        german_version_flag: Some(save_german_version_flag),
        original_interior_color: Some(save_original_interior_color),
        interior_color_flag: Some(save_interior_color_flag),
        changed_interior_color: Some(save_changed_interior_color),
        censorship_flag: Some(save_censorship_flag),
        movie_camera_help: Some(save_movie_camera_help),
        mission_pack: Some(save_mission_pack),
        game_speed: Some(save_game_speed),
        frame_counter: Some(save_frame_counter),
        vehicle_camera_view: Some(save_vehicle_camera_view),
        on_foot_camera_view: Some(save_on_foot_camera_view),
        tick_time: Some(save_tick_time),
        cheated: Some(save_cheated),
        times_cheated: Some(save_times_cheated),
    };

    match core::game::saves::save_to_slot(
        source_path,
        target_path,
        &save_name,
        &save_version,
        &stats,
    ) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

// Deletes a save slot through the platform-specific delete path.
// 通过平台对应的删除方式移除存档槽位。
#[tauri::command]
pub fn delete_save(save_id: i8) -> String {
    match core::game::saves::delete_save(&save_id) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

// Moves a save to another slot.
// 将存档移动到另一个槽位。
#[tauri::command]
pub fn move_save(source_save_id: i8, target_slot: i8) -> String {
    match core::game::saves::move_save(&source_save_id, &target_slot) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}

// Copies a save to another slot.
// 将存档复制到另一个槽位。
#[tauri::command]
pub fn copy_save(source_save_id: i8, target_slot: i8) -> String {
    match core::game::saves::copy_save(&source_save_id, &target_slot) {
        Ok(()) => String::from("Ok"),
        Err(error) => error,
    }
}
