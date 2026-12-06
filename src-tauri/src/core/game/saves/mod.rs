// Save module facade: filesystem metadata plus copy, move, and delete helpers.
// 存档模块入口：提供元数据读取以及复制、移动和删除操作。

mod format;
mod slots;
mod transfer;

pub use format::{
    SaveStats, changed_interior_color, censorship_flag, frame_counter, game_speed,
    german_version_flag, interior_color_flag, mission_pack, movie_camera_help,
    on_foot_camera_view, original_interior_color, save_title, save_version, tick_time,
    vehicle_camera_view,
};
pub use slots::{SaveEntry, get_save_path, get_save_slots, get_saves_name};
pub use transfer::{copy_save, delete_save, move_save, save_to_slot};
