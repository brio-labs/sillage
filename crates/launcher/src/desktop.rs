use crate::catalog::App;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

pub fn summon(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("summon", ());
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub fn window_action(window: WebviewWindow, action: &str) -> Result<(), String> {
    match action {
        "show" => {
            window.show().map_err(|e| e.to_string())?;
            #[cfg(debug_assertions)]
            if std::env::var_os("SILLAGE_CHECK_UI").is_some() {
                window
                    .eval(include_str!("../tests/render.js"))
                    .map_err(|e| e.to_string())?;
            }
            window.set_focus()
        }
        #[cfg(debug_assertions)]
        result
            if result.starts_with("check:") && std::env::var_os("SILLAGE_CHECK_UI").is_some() =>
        {
            println!("Webview {result}");
            window
                .app_handle()
                .exit(if result == "check:ok" { 0 } else { 1 });
            Ok(())
        }
        "hide" => window.hide(),
        "drag" => window.start_dragging(),
        "quit" => {
            window.app_handle().exit(0);
            Ok(())
        }
        _ => return Err("Unknown window action".into()),
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn icon(apps: State<'_, Vec<App>>, id: usize) -> Option<String> {
    apps.get(id)?.icon()
}

#[tauri::command]
pub fn launch(window: WebviewWindow, apps: State<'_, Vec<App>>, id: usize) -> Result<(), String> {
    apps.get(id).ok_or("App unavailable")?.launch()?;
    window.hide().map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
pub fn copy(_: &WebviewWindow, text: &str) -> Result<(), String> {
    gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD).set_text(text);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn copy(window: &WebviewWindow, text: &str) -> Result<(), String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    window
        .clipboard()
        .write_text(text.to_owned())
        .map_err(|e| e.to_string())
}

#[cfg(all(target_os = "linux", feature = "overlay"))]
pub fn overlay(window: &WebviewWindow) -> tauri::Result<()> {
    use gtk::prelude::*;
    use gtk_layer_shell::{KeyboardMode, Layer, LayerShell};
    let supported = gtk_layer_shell::is_supported();
    window.manage(Overlay(supported));
    if supported {
        let native = window.gtk_window()?;
        if native.is_realized() {
            native.unrealize();
        }
        native.init_layer_shell();
        native.set_namespace("sillage");
        native.set_layer(Layer::Overlay);
        native.set_keyboard_mode(KeyboardMode::Exclusive);
    }
    Ok(())
}

#[cfg(all(target_os = "linux", feature = "overlay"))]
pub fn chooser_focus(window: &WebviewWindow, choosing: bool) {
    use gtk_layer_shell::{KeyboardMode, LayerShell};
    let handle = window.clone();
    let _ = window.run_on_main_thread(move || {
        if let Ok(native) = handle.gtk_window()
            && native.is_layer_window()
        {
            native.set_keyboard_mode(if choosing {
                KeyboardMode::None
            } else {
                KeyboardMode::Exclusive
            });
        }
    });
}

#[tauri::command]
pub async fn layout(window: WebviewWindow, wide: bool, height: u32) -> Result<(), String> {
    let width = if wide { 1000 } else { 730 };
    let width = window
        .current_monitor()
        .ok()
        .flatten()
        .map_or(width, |screen| {
            let available = (screen.size().width as f64 / screen.scale_factor()) as u32;
            width.min(available.saturating_sub(12))
        });
    let size = tauri::LogicalSize::new(width, height.clamp(286, 526));
    window.set_size(size).map_err(|e| e.to_string())?;
    // A layer surface is centered by its compositor.
    #[cfg(all(target_os = "linux", feature = "overlay"))]
    if window.state::<Overlay>().0 {
        return Ok(());
    }
    window.center().map_err(|e| e.to_string())
}

#[cfg(all(target_os = "linux", feature = "overlay"))]
struct Overlay(bool);

/// Reach the single-instance plugin before starting GTK and WebKit in a
/// second process. Fall back to the plugin's regular startup on any error.
#[cfg(target_os = "linux")]
pub fn activate_resident() -> bool {
    use gtk::{gio, glib::variant::ToVariant};
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return false;
    };
    // This application only uses the callback to show the resident window.
    // Send no process arguments or working directory.
    let args = (Vec::<String>::new(), "").to_variant();
    bus.call_sync(
        Some("io.github.briolabs.sillage.SingleInstance"),
        "/io/github/briolabs/sillage/SingleInstance",
        "org.SingleInstance.DBus",
        "ExecuteCallback",
        Some(&args),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        250,
        gio::Cancellable::NONE,
    )
    .is_ok()
}
