//! The desktop app's shell: a window over the front end, which is a client
//! of the factory server. What is native lives here: opening a link or an
//! editor on this machine, and the system's notifications.

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// The label Tauri gives the window of `tauri.conf.json`.
const MAIN_WINDOW: &str = "main";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.notification()
                .on_action(move |_| bring_forward(&handle))?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the factory desktop app");
}

/// A click on a notification brings the window back, wherever it was; the
/// front end, which hears the same click, opens the task in it.
fn bring_forward(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
