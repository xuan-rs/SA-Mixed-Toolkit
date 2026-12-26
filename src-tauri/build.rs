// Configures Tauri build-time attributes for the current target platform
// 按当前目标平台配置 Tauri 构建时属性。

// Runs the Tauri build script with platform-specific attributes
// 使用平台专属属性运行 Tauri 构建脚本。
fn main() {
    #[cfg(windows)]
    let attributes = tauri_build::Attributes::new().windows_attributes(
        tauri_build::WindowsAttributes::new().window_icon_path("icons/icon.ico"),
    );
    #[cfg(not(windows))]
    let attributes = tauri_build::Attributes::new();

    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
