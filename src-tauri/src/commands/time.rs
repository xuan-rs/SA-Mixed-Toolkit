// Tauri commands exposing the full in-game clock and calendar snapshot.
// 向前端暴露完整的游戏内时间与日历快照读取命令。

use std::path::Path;

use crate::commands::saves::current_save_path;
use crate::core::game::world::time;

// Returns the selected save's clock, date, copied timestamp, and system time.
// 返回当前存档的时间、日期、复制时间与系统时间。
#[tauri::command]
pub fn get_time_state() -> Option<time::TimeState> {
    let save_path = current_save_path()?;
    time::time(Path::new(&save_path))
}
