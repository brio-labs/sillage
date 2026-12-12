//! Paths enter through the native picker. The renderer can only act on
//! the current result set, using its serial and a row number.
use crate::{
    calculator, catalog, desktop,
    sources::{Match, Report, Source},
    worker::Worker,
};
use serde::Serialize;
use sillage_retrieval::Evidence;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

pub struct Session {
    worker: Worker,
    sources: Vec<Source>,
    hits: Vec<Match>,
    serial: u64,
    dirty: bool,
}

impl Session {
    fn invalidate(&mut self) {
        self.hits.clear();
        self.serial += 1;
        self.dirty = true;
        // Revoke outstanding work even if the source manager stays open.
        self.worker.submit(self.serial, String::new(), &[], true);
    }
}

#[derive(Clone, Serialize)]
struct Documents {
    serial: u64,
    report: Option<Report>,
    items: Vec<Document>,
}

#[derive(Clone, Serialize)]
struct Document {
    name: String,
    path: String,
    line: Option<i64>,
    excerpt: String,
}

impl From<&Match> for Document {
    fn from(hit: &Match) -> Self {
        let (line, excerpt) = match &hit.evidence {
            Evidence::Title => (None, String::new()),
            Evidence::Passage { line, text } => {
                (Some(*line), text.trim().chars().take(320).collect())
            }
        };
        Self {
            name: hit
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            path: hit.path.display().to_string(),
            line,
            excerpt,
        }
    }
}

pub fn start(app: &AppHandle) {
    let (worker, replies) = Worker::start();
    app.manage(Mutex::new(Session {
        worker,
        sources: vec![],
        hits: vec![],
        serial: 0,
        dirty: false,
    }));
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(reply) = replies.recv().await {
            let state = app.state::<Mutex<Session>>();
            let mut session = state.lock().unwrap();
            if session.serial != reply.serial || session.dirty {
                continue;
            }
            let report = match reply.result {
                Ok((report, hits)) => {
                    session.hits = hits;
                    Some(report)
                }
                Err(_) => None,
            };
            let _ = app.emit(
                "documents",
                Documents {
                    serial: reply.serial,
                    report,
                    items: session.hits.iter().map(Document::from).collect(),
                },
            );
        }
    });
}

#[derive(Serialize)]
pub struct Results {
    apps: Vec<(usize, String)>,
    answer: Option<String>,
    serial: u64,
    searching: bool,
}

#[tauri::command]
pub fn query(
    state: State<'_, Mutex<Session>>,
    apps: State<'_, Vec<catalog::App>>,
    text: String,
    refresh: bool,
) -> Results {
    let mut session = state.lock().unwrap();
    session.serial += 1;
    session.hits.clear();
    let serial = session.serial;
    let searching = !session.sources.is_empty();
    if searching {
        session.worker.submit(
            serial,
            text.clone(),
            &session.sources,
            refresh || session.dirty,
        );
    }
    session.dirty = false;
    Results {
        apps: catalog::ranked(&apps, &text)
            .into_iter()
            .take(if text.is_empty() { apps.len() } else { 60 })
            .map(|id| (id, apps[id].name.clone()))
            .collect(),
        answer: calculator::calculate(&text),
        serial,
        searching,
    }
}

#[tauri::command]
pub fn document(
    window: WebviewWindow,
    state: State<'_, Mutex<Session>>,
    serial: u64,
    id: usize,
    action: &str,
) -> Result<(), String> {
    let session = state.lock().unwrap();
    let hit = session
        .hits
        .get(id)
        .filter(|hit| serial == session.serial && hit.current())
        .ok_or("Source changed. Refreshing…")?;
    let path = hit.path.display();
    match action {
        "open" => {
            open::that_detached(&hit.path).map_err(|_| "Could not open file")?;
            window.hide().map_err(|e| e.to_string())
        }
        "copy" => desktop::copy(&window, &hit.copy_text()),
        "path" => desktop::copy(&window, &path.to_string()),
        "cite" => match &hit.evidence {
            Evidence::Passage { line, text } => {
                desktop::copy(&window, &format!("{path}:{line}\n{text}"))
            }
            _ => desktop::copy(&window, &path.to_string()),
        },
        _ => Err("Unknown action".into()),
    }
}

#[tauri::command]
pub fn copy_calculation(window: WebviewWindow, text: &str) -> Result<(), String> {
    desktop::copy(
        &window,
        &calculator::calculate(text).ok_or("Invalid expression")?,
    )
}

#[tauri::command]
pub fn list_sources(state: State<'_, Mutex<Session>>) -> Vec<(String, bool)> {
    state
        .lock()
        .unwrap()
        .sources
        .iter()
        .map(|s| (s.path.display().to_string(), s.paused))
        .collect()
}

#[tauri::command]
pub async fn choose(
    window: WebviewWindow,
    state: State<'_, Mutex<Session>>,
    folders: bool,
) -> Result<bool, String> {
    #[cfg(all(target_os = "linux", feature = "overlay"))]
    desktop::chooser_focus(&window, true);
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(if folders {
            "Add folders to Sillage"
        } else {
            "Add files to Sillage"
        });
    let selected = if folders {
        picker.blocking_pick_folders()
    } else {
        picker.blocking_pick_files()
    };
    #[cfg(all(target_os = "linux", feature = "overlay"))]
    desktop::chooser_focus(&window, false);
    let _ = window.set_focus();
    let Some(selected) = selected else {
        return Ok(false);
    };
    let mut session = state.lock().unwrap();
    let paths = selected
        .into_iter()
        .map(|file| file.into_path())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Select local files or folders")?;
    for path in paths {
        if !session.sources.iter().any(|source| source.path == path) {
            session.sources.push(Source {
                path,
                paused: false,
            });
        }
    }
    session.invalidate();
    Ok(true)
}

#[tauri::command]
pub fn change_source(
    state: State<'_, Mutex<Session>>,
    id: usize,
    remove: bool,
) -> Result<(), String> {
    let mut session = state.lock().unwrap();
    let source = session.sources.get_mut(id).ok_or("Source unavailable")?;
    if remove {
        session.sources.remove(id);
    } else {
        source.paused ^= true;
    }
    session.invalidate();
    Ok(())
}
