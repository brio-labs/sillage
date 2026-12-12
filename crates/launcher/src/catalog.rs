use gtk::{gio, prelude::*};

pub struct App {
    pub info: gio::AppInfo,
    pub name: String,
    folded: String,
    executable: String,
}

pub fn installed() -> Vec<App> {
    let mut apps = gio::AppInfo::all()
        .into_iter()
        .filter(|info| info.should_show())
        .map(|info| {
            let name = info.display_name().to_string();
            let executable = info
                .executable()
                .and_then(|path| {
                    path.file_name()
                        .map(|name| name.to_string_lossy().to_lowercase())
                })
                .unwrap_or_default();
            App {
                folded: name.to_lowercase(),
                name,
                executable,
                info,
            }
        })
        .collect::<Vec<_>>();
    apps.sort_by(|a, b| {
        a.folded
            .cmp(&b.folded)
            .then_with(|| a.info.id().cmp(&b.info.id()))
    });
    apps
}

pub fn ranked(apps: &[App], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut hits = apps
        .iter()
        .enumerate()
        .filter_map(|(i, app)| score(&app.folded, &app.executable, &query).map(|score| (score, i)))
        .collect::<Vec<_>>();
    hits.sort_unstable();
    hits.into_iter().map(|(_, i)| i).collect()
}

fn score(name: &str, executable: &str, query: &str) -> Option<u8> {
    if query.is_empty() || name == query {
        Some(0)
    } else if name.starts_with(query) || executable == query {
        Some(1)
    } else if query
        .split_whitespace()
        .all(|word| name.contains(word) || executable.contains(word))
    {
        Some(2)
    } else if query.chars().count() > 1
        && name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .collect::<String>()
            .starts_with(query)
    {
        Some(3)
    } else {
        None
    }
}

#[test]
fn name_beats_prefix_and_acronym() {
    assert!(score("code", "code", "code").unwrap() < score("code editor", "", "code").unwrap());
    assert_eq!(score("visual studio code", "code", "vsc"), Some(3));
    assert_eq!(score("terminal", "foot", "foot"), Some(1));
    assert_eq!(score("terminal", "foot", "rm -rf"), None);
}
