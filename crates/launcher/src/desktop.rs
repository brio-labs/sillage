use crate::catalog::App;
use tauri::{Emitter, Manager, State, WebviewWindow};

pub fn configure(window: &WebviewWindow) -> tauri::Result<()> {
    #[cfg(all(target_os = "linux", feature = "overlay"))]
    overlay(window)?;
    place(window, false, 90, true)?;
    Ok(())
}

pub fn toggle(window: &WebviewWindow) {
    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
        let _ = dismiss(window);
        return;
    }
    let _ = window.emit("summon", ());
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn dismiss(window: &WebviewWindow) -> tauri::Result<()> {
    window.hide()?;
    crate::session::forget_results(window);
    window.state::<crate::standby::Standby>().schedule(window);
    window.emit("dismissed", ())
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
        "hide" => dismiss(&window),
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
    dismiss(&window).map_err(|e| e.to_string())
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
        native.set_anchor(gtk_layer_shell::Edge::Top, true);
        let top = window.current_monitor()?.map_or(100, |m| {
            let height = m.size().height as f64 / m.scale_factor();
            ((height - 492.0).max(0.0) / 2.0) as i32
        });
        native.set_layer_shell_margin(gtk_layer_shell::Edge::Top, top);
        // Request initial focus when summoned. Once focused, allow normal
        // keyboard switching on compositors supporting on-demand input.
        if gtk_layer_shell::protocol_version() >= 4 {
            native.connect_focus_in_event(|w, _| {
                w.set_keyboard_mode(KeyboardMode::OnDemand);
                gtk::glib::Propagation::Proceed
            });
            native.connect_unmap(|w| w.set_keyboard_mode(KeyboardMode::Exclusive));
        }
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

// Keep the input in one place as results appear below it. Reposition
// only at startup or when switching to/from the wider preview.
#[tauri::command]
pub async fn layout(window: WebviewWindow, wide: bool, height: u32) -> Result<(), String> {
    place(&window, wide, height, false).map_err(|e| e.to_string())
}

pub fn place(window: &WebviewWindow, wide: bool, height: u32, initial: bool) -> tauri::Result<()> {
    let width = if wide { 960 } else { 620 };
    let height = height.clamp(90, 492);
    let Some(screen) = window.current_monitor()? else {
        return window.set_size(tauri::LogicalSize::new(width, height));
    };
    let scale = screen.scale_factor();
    let area = screen.work_area();
    let available = area.size.to_logical::<u32>(scale);
    let size = tauri::LogicalSize::new(width.min(available.width), height.min(available.height));
    let old = window.inner_size()?.to_logical::<u32>(scale);
    if size != old {
        window.set_size(size)?;
    }
    #[cfg(all(target_os = "linux", feature = "overlay"))]
    if window.state::<Overlay>().0 {
        return Ok(());
    }
    if initial || old.width != size.width {
        let start = area.position.to_logical::<i32>(scale);
        let x = start.x + (available.width - size.width) as i32 / 2;
        let y = start.y + available.height.saturating_sub(492) as i32 / 2;
        window.set_position(tauri::LogicalPosition::new(x, y))?;
    }
    Ok(())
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
