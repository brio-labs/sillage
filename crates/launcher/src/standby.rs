//! Keep the search session alive without retaining an idle desktop webview.
use crate::desktop;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder, async_runtime};

#[derive(Default)]
pub struct Standby {
    timer: Mutex<Option<async_runtime::JoinHandle<()>>>,
    retiring: AtomicBool,
    pending: AtomicBool,
}

fn delay() -> Duration {
    #[cfg(debug_assertions)]
    if std::env::var_os("SILLAGE_TEST_STANDBY").is_some() {
        return Duration::from_secs(2);
    }
    Duration::from_secs(60)
}

impl Standby {
    pub fn schedule(&self, window: &WebviewWindow) {
        self.cancel();
        let app = window.app_handle().clone();
        *self.timer.lock().unwrap() = Some(async_runtime::spawn(async move {
            tokio::time::sleep(delay()).await;
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let state = handle.state::<Self>();
                if let Some(window) = handle.get_webview_window("main")
                    && matches!(window.is_visible(), Ok(false))
                {
                    state.retiring.store(true, Ordering::Release);
                    if window.destroy().is_err() {
                        state.retiring.store(false, Ordering::Release);
                    }
                }
            });
        }));
    }

    fn cancel(&self) {
        if let Some(timer) = self.timer.lock().unwrap().take() {
            timer.abort();
        }
    }

    // Window destruction is asynchronous. Do not lose a shortcut that arrives
    // between destroy() and the last-window exit request.
    pub fn wake(&self, app: &AppHandle) {
        self.cancel();
        if self.retiring.load(Ordering::Acquire) {
            self.pending.store(true, Ordering::Release);
            return;
        }
        if let Some(window) = app.get_webview_window("main") {
            desktop::toggle(&window);
        } else if let Err(error) = Self::rebuild(app) {
            eprintln!("Could not restore the launcher: {error}");
        }
    }

    pub fn retired(&self, app: &AppHandle) -> bool {
        if !self.retiring.swap(false, Ordering::AcqRel) {
            return false;
        }
        if self.pending.swap(false, Ordering::AcqRel) {
            summon(app);
        }
        true
    }

    fn rebuild(app: &AppHandle) -> tauri::Result<()> {
        let config = &app.config().app.windows[0];
        let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
        desktop::configure(&window)
    }
}

pub fn summon(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || handle.state::<Standby>().wake(&handle));
}
