mod core;

#[tauri::command]
fn get_saves_name() -> Vec<String> {
    core::saves::get_saves_name()
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_saves_name])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
