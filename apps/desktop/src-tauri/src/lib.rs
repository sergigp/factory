//! The desktop app's shell: a window over the front end, which is a client
//! of the factory server. What is native lives here: opening a link or an
//! editor on this machine.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running the factory desktop app");
}
