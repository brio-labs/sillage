use base64::{Engine, engine::general_purpose::STANDARD};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(not(target_os = "linux"))]
mod bundles;
#[cfg(not(target_os = "linux"))]
use bundles as platform;

pub struct App {
    target: platform::Target,
    pub name: String,
    folded: String,
    executable: String,
}

impl App {
    fn new(name: String, executable: String, target: platform::Target) -> Self {
        Self {
            folded: name.to_lowercase(),
            executable: executable.to_lowercase(),
            name,
            target,
        }
    }

    pub fn launch(&self) -> Result<(), String> {
        platform::launch(&self.target).map_err(|_| format!("Could not open {}", self.name))
    }

    pub fn icon(&self) -> Option<String> {
        let png = platform::icon(&self.target)?;
        Some(format!("data:image/png;base64,{}", STANDARD.encode(png)))
    }
}

pub fn installed() -> Vec<App> {
    let mut apps = platform::discover();
    apps.sort_by(|a, b| {
        a.folded
            .cmp(&b.folded)
            .then_with(|| a.target.cmp(&b.target))
    });
    apps.dedup_by(|a, b| a.target == b.target);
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
    } else if name.split_whitespace().any(|word| word.starts_with(query)) {
        Some(2)
    } else if query
        .split_whitespace()
        .all(|word| name.contains(word) || executable.contains(word))
    {
        Some(3)
    } else if query.chars().count() > 1
        && name
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .collect::<String>()
            .starts_with(query)
    {
        Some(4)
    } else {
        None
    }
}

#[test]
fn name_beats_prefix_and_acronym() {
    assert!(score("code", "code", "code").unwrap() < score("code editor", "", "code").unwrap());
    assert_eq!(score("visual studio code", "code", "vsc"), Some(4));
    assert!(score("mozilla firefox", "firefox", "fi") < score("libreoffice", "", "fi"));
    assert_eq!(score("terminal", "foot", "foot"), Some(1));
    assert_eq!(score("terminal", "foot", "rm -rf"), None);
}
