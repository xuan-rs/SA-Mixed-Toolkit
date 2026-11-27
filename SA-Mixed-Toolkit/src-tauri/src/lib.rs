mod core;

use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

static SAVE_ID: Mutex<i8> = Mutex::new(0);

#[tauri::command]
fn get_saves_name() -> Vec<String> {
    core::game::saves::get_saves_name()
}

#[tauri::command]
fn save_modify(save_id: i8) -> String {
    // If the result is "Ok", display the modifiable items in the archive
    // If it's anything else, report an error and display the result
    // println!("Debug: {}", save_id);

    let mut id = SAVE_ID.lock().unwrap();
    *id = save_id;

    let save_path: &str = &core::game::saves::get_save_path(&save_id);
    if core::fs::path_is_exists(&save_path) {
        String::from("Ok")
    } else {
        String::from("存档不存在...")
    }
}

#[tauri::command]
fn save_modify_now_name() -> String {
    // String::from("吴梓穆")
    let id = SAVE_ID.lock().unwrap();
    format!("{}", *id)
}

#[tauri::command]
fn save_modify_now_version() -> String {
    String::from("PC 1.0 US")
}

#[tauri::command]
fn send_notification(app: AppHandle) {
    // 向前端广播一个名为 "scan-started" 的事件，可以携带数据
    app.emit("scan-started", "正在扫描本地音乐库...").unwrap();
    
    // 也可以广播一个带有复杂对象的事件
    #[derive(Clone, serde::Serialize)]
    struct ScanProgress { current: u32, total: u32 }
    app.emit("scan-progress", ScanProgress { current: 10, total: 100 }).unwrap();
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_saves_name,
            save_modify,
            save_modify_now_name,
            save_modify_now_version
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
