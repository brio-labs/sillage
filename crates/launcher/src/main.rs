mod calculator;
mod catalog;
mod settings;
mod sources;
mod view;
mod worker;

use gtk::{Image, gdk, glib, prelude::*};
use sillage_retrieval::Evidence;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use view::View;

#[derive(Clone)]
enum Action {
    Launch(usize),
    Copy(String),
    Document(sources::Match),
}

struct Launcher {
    ui: View,
    apps: Vec<catalog::App>,
    actions: RefCell<Vec<Action>>,
    sources: RefCell<Vec<sources::Source>>,
    worker: worker::Worker,
    serial: Cell<u64>,
    navigated: Cell<bool>,
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.briolabs.Sillage.Next")
        .build();
    let instance = std::cell::OnceCell::new();
    app.connect_activate(move |app| {
        let launcher = instance.get_or_init(|| Launcher::new(app));
        launcher.ui.entry.set_text("");
        launcher.show_search();
        launcher.ui.window.present();
        launcher.ui.entry.grab_focus();
    });
    app.run()
}

impl Launcher {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let (worker, replies) = worker::Worker::start();
        let this = Rc::new(Self {
            ui: View::new(app),
            apps: catalog::installed(),
            actions: RefCell::default(),
            sources: RefCell::default(),
            worker,
            serial: Cell::new(0),
            navigated: Cell::new(false),
        });
        this.ui.entry.connect_changed(glib::clone!(
            #[weak]
            this,
            move |_| this.query(false)
        ));
        this.ui.list.connect_row_activated(glib::clone!(
            #[weak]
            this,
            move |_, row| this.activate(row.index())
        ));
        this.ui.list.connect_row_selected(glib::clone!(
            #[weak]
            this,
            move |_, row| {
                let action =
                    row.and_then(|r| this.actions.borrow().get(r.index() as usize).cloned());
                this.ui.hint.set_text(match action {
                    Some(Action::Launch(_)) => "Open  ↵",
                    Some(Action::Copy(_)) => "Copy result  ↵",
                    Some(Action::Document(hit)) => match hit.evidence {
                        Evidence::Title => "Open  Ctrl+O     Copy path  ↵",
                        Evidence::Passage { .. } => "Open  Ctrl+O     Copy passage  ↵",
                    },
                    None => "",
                });
            }
        ));
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[weak]
            this,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, state| this.key(key, state)
        ));
        this.ui.window.add_controller(keys);
        this.connect_settings();
        glib::spawn_future_local(glib::clone!(
            #[weak]
            this,
            async move {
                while let Ok(reply) = replies.recv().await {
                    if reply.serial != this.serial.get() {
                        continue;
                    }
                    match reply.result {
                        Ok((report, hits)) => {
                            let mut status = if report.files == 1 {
                                "1 file".into()
                            } else {
                                format!("{} files", report.files)
                            };
                            if report.skipped > 0 {
                                status.push_str(&format!("  ·  {} skipped", report.skipped));
                            }
                            if report.limited {
                                status.push_str("  ·  Index limit reached");
                            }
                            if this.sources.borrow().is_empty() {
                                status = "Sillage".into();
                            }
                            this.ui.status.set_text(&status);
                            this.render(hits);
                        }
                        Err(_) => this
                            .ui
                            .status
                            .set_text("Index unavailable  ·  Ctrl+R to retry"),
                    }
                }
            }
        ));
        this.query(false);
        this
    }

    fn key(&self, key: gdk::Key, state: gdk::ModifierType) -> glib::Propagation {
        let settings = self.ui.stack.visible_child_name().as_deref() == Some("sources");
        match key {
            gdk::Key::q if state.contains(gdk::ModifierType::CONTROL_MASK) => self.quit(),
            gdk::Key::comma if state.contains(gdk::ModifierType::CONTROL_MASK) => {
                self.show_settings()
            }
            gdk::Key::r if state.contains(gdk::ModifierType::CONTROL_MASK) => self.query(true),
            gdk::Key::Escape if settings => self.show_search(),
            gdk::Key::Escape if !self.ui.entry.text().is_empty() => self.ui.entry.set_text(""),
            gdk::Key::Escape => self.ui.window.set_visible(false),
            _ if settings => return glib::Propagation::Proceed,
            gdk::Key::o if state.contains(gdk::ModifierType::CONTROL_MASK) => {
                self.document_action(true)
            }
            gdk::Key::C
                if state
                    .contains(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::SHIFT_MASK) =>
            {
                self.document_action(false)
            }
            gdk::Key::Up | gdk::Key::Down => {
                let current = self.ui.list.selected_row().map_or(0, |row| row.index());
                let delta = if key == gdk::Key::Down { 1 } else { -1 };
                if let Some(row) = self.ui.list.row_at_index(current + delta) {
                    self.ui.list.select_row(Some(&row));
                    self.navigated.set(true);
                    let bounds = row.allocation();
                    self.ui.scroll.vadjustment().clamp_page(
                        bounds.y() as f64,
                        (bounds.y() + bounds.height() + 12) as f64,
                    );
                }
            }
            gdk::Key::Return | gdk::Key::KP_Enter if !self.ui.sources.has_focus() => {
                if let Some(row) = self.ui.list.selected_row() {
                    self.activate(row.index());
                }
            }
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    }

    fn query(&self, refresh: bool) {
        self.navigated.set(false);
        self.serial.set(self.serial.get() + 1);
        let sources = self.sources.borrow();
        self.render(vec![]);
        if !sources.is_empty() || refresh {
            if refresh {
                self.ui.status.set_text("Updating sources…");
            }
            self.worker.submit(
                self.serial.get(),
                self.ui.entry.text().to_string(),
                &sources,
                refresh,
            );
        } else {
            self.ui.status.set_text("Sillage");
        }
    }

    fn render(&self, hits: Vec<sources::Match>) {
        let query = self.ui.entry.text();
        let list = &self.ui.list;
        let preserve = self
            .navigated
            .get()
            .then(|| list.selected_row())
            .flatten()
            .and_then(|row| self.actions.borrow().get(row.index() as usize).cloned());
        while let Some(child) = list.first_child() {
            list.remove(&child);
        }
        let mut actions = vec![];
        if let Some(answer) = calculator::calculate(&query) {
            list.append(&view::row(
                Image::from_icon_name("accessories-calculator-symbolic"),
                &answer,
                Some(&query),
                "Calculator",
            ));
            actions.push(Action::Copy(answer));
        }
        let ranked = catalog::ranked(&self.apps, &query);
        let mut apps = ranked
            .into_iter()
            .take(if query.trim().is_empty() { 10 } else { 30 })
            .peekable();
        if let Some(&id) = apps.peek()
            && self.apps[id].name.eq_ignore_ascii_case(query.trim())
        {
            self.add_app(id, &mut actions);
            apps.next();
        }
        for hit in hits {
            let title = hit.path.file_name().unwrap_or_default().to_string_lossy();
            let (detail, kind) = match &hit.evidence {
                Evidence::Title => (hit.path.display().to_string(), "File".into()),
                Evidence::Passage { line, text } => (
                    text.trim().chars().take(240).collect(),
                    format!("Line {line}"),
                ),
            };
            let row = view::row(
                Image::from_icon_name("text-x-generic-symbolic"),
                &title,
                Some(&detail),
                &kind,
            );
            row.set_tooltip_text(Some(&hit.path.to_string_lossy()));
            list.append(&row);
            actions.push(Action::Document(hit));
        }
        for id in apps {
            self.add_app(id, &mut actions);
        }
        let selected = match preserve {
            Some(Action::Launch(id)) => actions
                .iter()
                .position(|a| matches!(a, Action::Launch(i) if *i==id))
                .unwrap_or(0),
            _ => 0,
        };
        self.ui
            .empty
            .set_text(if self.apps.is_empty() && query.is_empty() {
                "Add a source to search files  ·  Ctrl+,"
            } else {
                "No matches"
            });
        *self.actions.borrow_mut() = actions;
        list.select_row(list.row_at_index(selected as i32).as_ref());
        if selected == 0 {
            self.ui.scroll.vadjustment().set_value(0.0);
        }
    }

    fn add_app(&self, id: usize, actions: &mut Vec<Action>) {
        let app = &self.apps[id];
        let icon = app.info.icon().map_or_else(
            || Image::from_icon_name("application-x-executable-symbolic"),
            |icon| Image::from_gicon(&icon),
        );
        self.ui
            .list
            .append(&view::row(icon, &app.name, None, "Application"));
        actions.push(Action::Launch(id));
    }

    fn activate(&self, index: i32) {
        let action = self.actions.borrow().get(index as usize).cloned();
        match action {
            Some(Action::Launch(id)) => {
                let context = WidgetExt::display(&self.ui.window).app_launch_context();
                if self.apps[id].info.launch(&[], Some(&context)).is_ok() {
                    self.ui.window.set_visible(false);
                    self.ui.entry.set_text("");
                } else {
                    self.ui.status.set_text("Could not launch this app");
                }
            }
            Some(Action::Copy(answer)) => self.copy(&answer),
            Some(Action::Document(hit)) if hit.current() => self.copy(&hit.copy_text()),
            Some(Action::Document(_)) => {
                self.query(true);
                self.ui.status.set_text("Source changed  ·  Refreshing");
            }
            None => {}
        }
    }

    fn document_action(&self, open: bool) {
        let Some(row) = self.ui.list.selected_row() else {
            return;
        };
        let Some(Action::Document(hit)) = self.actions.borrow().get(row.index() as usize).cloned()
        else {
            return;
        };
        if !hit.current() {
            self.query(true);
            self.ui.status.set_text("Source changed  ·  Refreshing");
            return;
        }
        if open {
            let file = gtk::gio::File::for_path(hit.path);
            let status = self.ui.status.clone();
            let window = self.ui.window.clone();
            gtk::FileLauncher::new(Some(&file)).launch(
                Some(&self.ui.window),
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    if result.is_err() {
                        status.set_text("Could not open this file");
                    } else {
                        window.set_visible(false);
                    }
                },
            );
        } else {
            let path = hit.path.display();
            match hit.evidence {
                Evidence::Passage { line, text } => self.copy(&format!("{path}:{line}\n{text}")),
                Evidence::Title => self.copy(&path.to_string()),
            }
        }
    }

    fn copy(&self, text: &str) {
        self.ui.window.clipboard().set_text(text);
        self.ui.status.set_text("Copied");
    }

    fn quit(&self) {
        if let Some(app) = self.ui.window.application() {
            app.quit();
        }
    }
}
