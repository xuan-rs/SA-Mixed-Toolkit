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
