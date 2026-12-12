#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod calculator;
mod catalog;
mod desktop;
mod session;
mod sources;
mod worker;

use tauri::{Manager, WindowEvent};

fn main() {
    #[cfg(target_os = "linux")]
    if desktop::activate_resident() {
        return;
    }
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            desktop::summon(app)
        }))
        .plugin(tauri_plugin_dialog::init());
    #[cfg(not(target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_clipboard_manager::init());
    builder
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            #[cfg(all(target_os = "linux", feature = "overlay"))]
            desktop::overlay(&app.get_webview_window("main").unwrap())?;
            app.manage(catalog::installed());
            session::start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            desktop::window_action,
            desktop::icon,
            desktop::launch,
            session::query,
            session::document,
            session::preview,
            desktop::layout,
            session::copy_calculation,
            session::choose,
            session::change_source,
            session::list_sources,
        ])
        .build(tauri::generate_context!())
        .expect("Sillage could not start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if matches!(_event, tauri::RunEvent::Reopen { .. }) {
                desktop::summon(_app);
            }
        });
}
