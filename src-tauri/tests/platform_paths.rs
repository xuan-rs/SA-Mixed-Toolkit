// Verifies platform-specific user paths and locale selection
// 用于验证平台用户目录与系统语言选择。

#[path = "../src/core/config.rs"]
mod config;
#[path = "../src/core/env.rs"]
mod env;
#[path = "../src/core/language_manager.rs"]
mod language_manager;

// Keeps the detected system locale inside the dictionaries supported by the UI
// 确保检测到的系统语言属于界面支持的词典。
#[test]
fn system_locale_is_supported() {
    assert!(language_manager::LANGUAGES.contains(&language_manager::system_locale().as_str()));
}

// Keeps the persisted config inside the platform-specific application data directory
// 确保持久化配置位于平台专属的应用数据目录中。
#[test]
fn config_file_uses_application_data_directory() {
    let config_file = env::config_file().expect("application data directory should be available");
    let app_data = env::appdata().expect("application data directory should be available");

    assert_eq!(config_file, app_data.join("config.json"));
    assert_eq!(app_data.file_name().unwrap(), "sa-mixed-toolkit");
}

// Keeps GTA save files inside the platform-resolved Documents folder
// 确保存档位于平台解析出的 Documents 用户目录中。
#[test]
fn save_directory_uses_documents_folder() {
    let save_directory = env::gtasa_user_files().expect("Documents directory should be available");

    assert_eq!(
        save_directory.file_name().unwrap(),
        "GTA San Andreas User Files"
    );
    assert_eq!(
        save_directory.parent().unwrap().file_name().unwrap(),
        "Documents"
    );
}
