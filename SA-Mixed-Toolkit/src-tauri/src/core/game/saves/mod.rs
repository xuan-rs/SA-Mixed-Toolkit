mod format;
mod slots;
mod transfer;

pub use format::{SaveStats, save_title, save_version};
pub use slots::{SaveEntry, get_save_path, get_save_slots, get_saves_name};
pub use transfer::{copy_save, delete_save, move_save, save_to_slot};
