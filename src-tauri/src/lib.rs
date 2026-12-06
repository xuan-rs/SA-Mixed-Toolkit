// Tauri application entry point: registers commands and starts the webview.
// Tauri 应用入口：注册命令并启动窗口。

mod commands;
mod core;

use commands::config::{
    color_scheme, get_appearance_settings, get_color_scheme, get_light_dark_transition_speed,
    get_pointer_shadow_settings, get_theme_color_transition_speed, set_appearance_settings,
    set_light_dark_transition_speed, set_pointer_shadow_settings, set_theme_color_transition_speed,
};
use commands::language::{get_language_settings, get_system_language, set_language_settings};
use commands::saves::{
    copy_save, delete_save, get_censorship_flag, get_changed_interior_color, get_frame_counter,
    get_game_speed, get_german_version_flag, get_interior_color_flag,
    get_movie_camera_help, get_mission_pack, get_on_foot_camera_view,
    get_original_interior_color, get_save_slots, get_saves_name, get_tick_time,
    get_vehicle_camera_view, move_save, save_modify, save_modify_apply, save_modify_now_name,
    save_modify_now_version,
};
use commands::stats::{
    get_armor, get_bicycle, get_current_interior_id, get_current_island, get_current_position,
    get_displayed_wealth, get_driving, get_fat, get_flying, get_gambling, get_health,
    get_car_theft_help_shown, get_lung_capacity, get_max_chaos, get_max_health,
    get_max_wanted_level, get_motorcycle, get_muscle, get_prestige,
    get_prostitute_pays_player, get_riot_mode, get_sex_appeal, get_stamina, get_taxi_nitro,
    get_wealth,
};
use commands::time::get_time_state;
use commands::world::{get_cheated, get_times_cheated, get_weather};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_saves_name,
            get_save_slots,
            save_modify,
            save_modify_now_name,
            save_modify_now_version,
            get_german_version_flag,
            get_original_interior_color,
            get_interior_color_flag,
            get_changed_interior_color,
            get_censorship_flag,
            get_movie_camera_help,
            get_mission_pack,
            get_game_speed,
            get_frame_counter,
            get_vehicle_camera_view,
            get_on_foot_camera_view,
            get_tick_time,
            save_modify_apply,
            delete_save,
            move_save,
            copy_save,
            get_wealth,
            get_displayed_wealth,
            get_current_island,
            get_current_interior_id,
            get_current_position,
            get_max_wanted_level,
            get_max_chaos,
            get_car_theft_help_shown,
            get_taxi_nitro,
            get_prostitute_pays_player,
            get_riot_mode,
            get_health,
            get_max_health,
            get_armor,
            get_muscle,
            get_stamina,
            get_fat,
            get_lung_capacity,
            get_prestige,
            get_sex_appeal,
            get_gambling,
            get_driving,
            get_flying,
            get_motorcycle,
            get_bicycle,
            get_time_state,
            get_weather,
            get_cheated,
            get_times_cheated,
            color_scheme,
            get_color_scheme,
            get_pointer_shadow_settings,
            set_pointer_shadow_settings,
            get_appearance_settings,
            set_appearance_settings,
            get_theme_color_transition_speed,
            set_theme_color_transition_speed,
            get_light_dark_transition_speed,
            set_light_dark_transition_speed,
            get_language_settings,
            set_language_settings,
            get_system_language,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
