use super::App;
use std::path::PathBuf;
use walkdir::WalkDir;

pub(super) type Target = PathBuf;

#[cfg(target_os = "macos")]
fn locations() -> (Vec<PathBuf>, &'static str) {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }
    (roots, "app")
}

#[cfg(windows)]
fn locations() -> (Vec<PathBuf>, &'static str) {
    let roots = ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|dir| PathBuf::from(dir).join("Microsoft/Windows/Start Menu/Programs"))
        .collect();
    (roots, "lnk")
}

pub(super) fn discover() -> Vec<App> {
    let (roots, extension) = locations();
    let mut apps = Vec::new();
    for root in roots {
        let mut entries = WalkDir::new(root).max_depth(6).into_iter();
        while let Some(Ok(entry)) = entries.find(Result::is_ok) {
            let path = entry.path();
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
            {
                continue;
            }
            if entry.file_type().is_dir() {
                entries.skip_current_dir();
            }
            let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if !name.starts_with('.') {
                apps.push(App::new(name.into(), name.into(), path.to_owned()));
            }
        }
    }
    apps
}

pub(super) fn launch(path: &Target) -> Result<(), ()> {
    open::that_detached(path).map_err(|_| ())
}

pub(super) fn icon(path: &Target) -> Option<Vec<u8>> {
    let pixels = file_icon_provider::get_file_icon(path, 56).ok()?;
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, pixels.width, pixels.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels.pixels).ok()?;
    writer.finish().ok()?;
    Some(data)
}
