// Stable error keys shared with the frontend translation dictionaries.
// 前后端共用的稳定错误码，由前端按当前界面语言翻译。

pub const SAVE_NOT_FOUND: &str = "error.save_not_found";
pub const EMPTY_SAVE_TITLE: &str = "error.empty_save_title";
pub const INVALID_SLOT: &str = "error.invalid_slot";
pub const SAME_SLOT: &str = "error.same_slot";

pub const READ_SAVE: &str = "error.read_save";
pub const INCOMPLETE_SAVE: &str = "error.incomplete_save";
pub const UNKNOWN_SAVE_VERSION: &str = "error.unknown_save_version";
pub const WRITE_SAVE: &str = "error.write_save";
pub const READ_SOURCE_SAVE: &str = "error.read_source_save";
pub const WRITE_TARGET_SLOT: &str = "error.write_target_slot";
pub const RECYCLE_BIN: &str = "error.recycle_bin";
// Used by the non-Windows delete fallback; unused on the Windows-only build.
// 供非 Windows 删除回退使用；仅 Windows 构建时不会调用。
#[cfg_attr(windows, allow(dead_code))]
pub const DELETE_SAVE: &str = "error.delete_save";

pub const MISSING_TIME: &str = "error.missing_time";
pub const MISSING_WEEKDAY: &str = "error.missing_weekday";
pub const MISSING_MINUTE_LENGTH: &str = "error.missing_minute_length";
pub const MISSING_WEATHER: &str = "error.missing_weather";
pub const INVALID_WEATHER: &str = "error.invalid_weather";
pub const MISSING_CHEAT: &str = "error.missing_cheat";
pub const MISSING_CHEAT_COUNT: &str = "error.missing_cheat_count";

pub const MISSING_WEALTH: &str = "error.missing_wealth";
pub const MISSING_PRESTIGE: &str = "error.missing_prestige";
pub const MISSING_MUSCLE: &str = "error.missing_muscle";
pub const MISSING_MAX_HEALTH: &str = "error.missing_max_health";
pub const MISSING_HEALTH: &str = "error.missing_health";
pub const MISSING_ARMOR: &str = "error.missing_armor";
pub const MISSING_STAMINA: &str = "error.missing_stamina";
pub const MISSING_FAT: &str = "error.missing_fat";
pub const MISSING_LUNG_CAPACITY: &str = "error.missing_lung_capacity";
pub const MISSING_SEX_APPEAL: &str = "error.missing_sex_appeal";
pub const MISSING_GAMBLING: &str = "error.missing_gambling";
pub const MISSING_DRIVING: &str = "error.missing_driving";
pub const MISSING_FLYING: &str = "error.missing_flying";
pub const MISSING_MOTORCYCLE: &str = "error.missing_motorcycle";
pub const MISSING_BICYCLE: &str = "error.missing_bicycle";
pub const MISSING_ISLAND: &str = "error.missing_island";
pub const INVALID_ISLAND_ID: &str = "error.invalid_island_id";
pub const MISSING_INTERIOR_ID: &str = "error.missing_interior_id";
pub const MISSING_MAX_WANTED_LEVEL: &str = "error.missing_max_wanted_level";
pub const MISSING_MAX_CHAOS: &str = "error.missing_max_chaos";
pub const MISSING_CAR_THEFT_HELP_SHOWN: &str = "error.missing_car_theft_help_shown";
pub const MISSING_TAXI_NITRO: &str = "error.missing_taxi_nitro";
pub const MISSING_PROSTITUTE_PAYS_PLAYER: &str = "error.missing_prostitute_pays_player";
pub const MISSING_RIOT_MODE: &str = "error.missing_riot_mode";
pub const MISSING_POSITION: &str = "error.missing_position";
pub const INVALID_POSITION: &str = "error.invalid_position";
pub const MISSING_GERMAN_VERSION_FLAG: &str = "error.missing_german_version_flag";
pub const INVALID_GERMAN_VERSION_FLAG: &str = "error.invalid_german_version_flag";
pub const MISSING_MISSION_PACK: &str = "error.missing_mission_pack";
pub const MISSING_GAME_SPEED: &str = "error.missing_game_speed";
pub const INVALID_GAME_SPEED: &str = "error.invalid_game_speed";
pub const MISSING_FRAME_COUNTER: &str = "error.missing_frame_counter";
pub const MISSING_ORIGINAL_INTERIOR_COLOR: &str = "error.missing_original_interior_color";
pub const MISSING_INTERIOR_COLOR_FLAG: &str = "error.missing_interior_color_flag";
pub const MISSING_CHANGED_INTERIOR_COLOR: &str = "error.missing_changed_interior_color";
pub const MISSING_CENSORSHIP_FLAG: &str = "error.missing_censorship_flag";
pub const MISSING_MOVIE_CAMERA_HELP: &str = "error.missing_movie_camera_help";
pub const MISSING_VEHICLE_CAMERA_VIEW: &str = "error.missing_vehicle_camera_view";
pub const INVALID_VEHICLE_CAMERA_VIEW: &str = "error.invalid_vehicle_camera_view";
pub const MISSING_ON_FOOT_CAMERA_VIEW: &str = "error.missing_on_foot_camera_view";
pub const INVALID_ON_FOOT_CAMERA_VIEW: &str = "error.invalid_on_foot_camera_view";
pub const MISSING_TICK_TIME: &str = "error.missing_tick_time";
pub const INVALID_TICK_TIME: &str = "error.invalid_tick_time";
