use super::App;
use gtk::{gio, prelude::*};

pub(super) type Target = String;

pub(super) fn discover() -> Vec<App> {
    gio::AppInfo::all()
        .into_iter()
        .filter(|app| app.should_show())
        .filter_map(|app| {
            let id = app.id()?.to_string();
            let command = app.executable();
            let executable = command.file_name().unwrap_or_default().to_string_lossy();
            Some(App::new(
                app.display_name().to_string(),
                executable.into_owned(),
                id,
            ))
        })
        .collect()
}

pub(super) fn launch(id: &Target) -> Result<(), ()> {
    gio::DesktopAppInfo::new(id)
        .ok_or(())?
        .launch(&[], None::<&gio::AppLaunchContext>)
        .map_err(|_| ())
}

pub(super) fn icon(id: &Target) -> Option<Vec<u8>> {
    let icon = gio::DesktopAppInfo::new(id)?.icon()?;
    gtk::IconTheme::default()?
        .lookup_by_gicon(&icon, 56, gtk::IconLookupFlags::FORCE_SIZE)?
        .load_icon()
        .ok()?
        .save_to_bufferv("png", &[])
        .ok()
}
