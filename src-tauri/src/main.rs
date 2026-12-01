// Native binary entry that hands control to the Tauri library.
// 原生程序入口，将控制权交给 Tauri 库。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sa_mixed_toolkit_lib::run()
}
