use crate::{Launcher, sources::Source, view};
use gtk::{gio, glib, prelude::*};
use std::rc::Rc;

impl Launcher {
    pub fn connect_settings(self: &Rc<Self>) {
        let this = self;
        self.ui.sources.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.show_settings()
        ));
        self.ui.back.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.show_search()
        ));
        self.ui.quit.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.quit()
        ));
        self.ui.refresh.connect_clicked(glib::clone!(
            #[weak]
            this,
            move |_| this.query(true)
        ));
        for (button, folders) in [(&self.ui.files, false), (&self.ui.folders, true)] {
            button.connect_clicked(glib::clone!(
                #[weak]
                this,
                move |_| {
                    glib::spawn_future_local(glib::clone!(
                        #[weak]
                        this,
                        async move {
                            let dialog = gtk::FileDialog::builder()
                                .title(if folders { "Add folders" } else { "Add files" })
                                .accept_label("Add and index")
                                .modal(true)
                                .build();
                            let parent = Some(&this.ui.window);
                            #[cfg(feature = "overlay")]
                            this.chooser_focus(true);
                            let result = if folders {
                                dialog.select_multiple_folders_future(parent).await
                            } else {
                                dialog.open_multiple_future(parent).await
                            };
                            #[cfg(feature = "overlay")]
                            this.chooser_focus(false);
                            match result {
                                Ok(items) => this.add(items),
                                Err(err) if err.matches(gtk::DialogError::Dismissed) => {}
                                Err(_) => this.ui.status.set_text("Could not select sources"),
                            }
                        }
                    ));
                }
            ));
        }
    }

    #[cfg(feature = "overlay")]
    fn chooser_focus(&self, selecting: bool) {
        use gtk4_layer_shell::{KeyboardMode, LayerShell};
        if self.ui.window.is_layer_window() {
            self.ui.window.set_keyboard_mode(if selecting {
                KeyboardMode::None
            } else {
                KeyboardMode::Exclusive
            });
        }
    }

    fn add(self: &Rc<Self>, items: gio::ListModel) {
        let mut roots = self.sources.borrow_mut();
        for item in items.iter::<gio::File>().flatten() {
            if let Some(path) = item.path()
                && !roots.iter().any(|source| source.path == path)
            {
                roots.push(Source {
                    path,
                    paused: false,
                });
            }
        }
        drop(roots);
        self.render_sources();
        self.query(true);
    }

    pub fn show_search(&self) {
        self.ui.stack.set_visible_child_name("search");
        self.ui.entry.grab_focus();
        self.ui.hint.set_visible(true);
    }

    pub fn show_settings(&self) {
        self.ui.stack.set_visible_child_name("sources");
        self.ui.hint.set_visible(false);
        self.ui.files.grab_focus();
    }

    fn render_sources(self: &Rc<Self>) {
        let panel = &self.ui.roots;
        while let Some(child) = panel.first_child() {
            panel.remove(&child);
        }
        let this = self;
        for (i, source) in self.sources.borrow().iter().enumerate() {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let name = view::flexible(&source.path.to_string_lossy(), "name");
            name.set_ellipsize(gtk::pango::EllipsizeMode::Start);
            name.set_tooltip_text(Some(&source.path.to_string_lossy()));
            line.append(&name);
            if source.paused {
                line.append(&view::label("Paused", "secondary"));
            }
            let pause = if source.paused {
                view::button("media-playback-start-symbolic", "Resume")
            } else {
                view::button("media-playback-pause-symbolic", "Pause")
            };
            let remove = view::button("list-remove-symbolic", "Remove from index");
            for (button, delete) in [(pause, false), (remove, true)] {
                button.connect_clicked(glib::clone!(
                    #[weak]
                    this,
                    move |_| {
                        let mut roots = this.sources.borrow_mut();
                        if delete {
                            roots.remove(i);
                        } else {
                            roots[i].paused ^= true;
                        }
                        drop(roots);
                        this.render_sources();
                        this.query(true);
                    }
                ));
                line.append(&button);
            }
            panel.append(&line);
        }
    }
}
