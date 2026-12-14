pub mod config;
pub mod metadata;
pub mod classifier;
pub mod date_resolver;
pub mod renamer;
pub mod scanner;
pub mod undo;

#[cfg(not(test))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}