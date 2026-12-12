use gtk::{
    Align, Box as Panel, Button, Image, Label,
    Orientation::{Horizontal, Vertical},
    pango::EllipsizeMode,
    prelude::*,
};

pub fn label(text: &str, class: &str) -> Label {
    Label::builder()
        .label(text)
        .css_classes([class])
        .xalign(0.0)
        .build()
}

pub fn flexible(text: &str, class: &str) -> Label {
    let label = label(text, class);
    label.set_hexpand(true);
    label.set_ellipsize(EllipsizeMode::End);
    label.set_single_line_mode(true);
    label
}

pub fn button(icon: &str, tooltip: &str) -> Button {
    Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .valign(Align::Center)
        .build()
}

pub fn row(icon: Image, title: &str, detail: Option<&str>, kind: &str) -> Panel {
    let row = Panel::new(Horizontal, 13);
    row.add_css_class("result");
    icon.set_pixel_size(26);
    row.append(&icon);
    let text = Panel::new(Vertical, 3);
    text.set_valign(Align::Center);
    text.append(&flexible(title, "name"));
    if let Some(detail) = detail {
        text.append(&flexible(detail, "secondary"));
    }
    row.append(&text);
    row.append(&label(kind, "kind"));
    row
}

fn mark() -> gtk::DrawingArea {
    let mark = gtk::DrawingArea::builder()
        .width_request(27)
        .height_request(28)
        .build();
    mark.set_draw_func(|_, cr, _, h| {
        cr.set_line_cap(gtk::cairo::LineCap::Round);
        cr.set_line_width(2.6);
        for i in 0..3 {
            let y = h as f64 / 2.0 + (i as f64 - 1.0) * 5.5;
            cr.set_source_rgb(0.59 + i as f64 * 0.1, 0.55 + i as f64 * 0.1, 1.0);
            cr.move_to(3.0, y + 2.0);
            cr.curve_to(12.0, y + 4.0, 14.0, y - 5.0, 23.0, y - 2.0);
            let _ = cr.stroke();
        }
    });
    mark
}

pub struct View {
    pub window: gtk::ApplicationWindow,
    pub entry: gtk::Entry,
    pub list: gtk::ListBox,
    pub scroll: gtk::ScrolledWindow,
    pub hint: Label,
    pub status: Label,
    pub sources: Button,
    pub stack: gtk::Stack,
    pub roots: Panel,
    pub files: Button,
    pub folders: Button,
    pub refresh: Button,
    pub back: Button,
    pub quit: Button,
    pub empty: Label,
}

impl View {
    pub fn new(app: &gtk::Application) -> Self {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Sillage")
            .default_width(660)
            .default_height(456)
            .resizable(false)
            .decorated(false)
            .hide_on_close(true)
            .build();
        #[cfg(feature = "overlay")]
        if gtk4_layer_shell::is_supported() {
            use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
            window.init_layer_shell();
            window.set_namespace(Some("sillage"));
            window.set_layer(Layer::Overlay);
            window.set_keyboard_mode(KeyboardMode::Exclusive);
        }
        let style = gtk::CssProvider::new();
        style.load_from_data(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &WidgetExt::display(&window),
            &style,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let frame = Panel::new(Vertical, 0);
        frame.add_css_class("frame");
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        let search = Panel::new(Vertical, 0);
        let header = Panel::new(Horizontal, 12);
        header.add_css_class("header");
        header.append(&mark());
        let entry = gtk::Entry::builder()
            .placeholder_text("Search apps and files, or calculate…")
            .hexpand(true)
            .max_length(256)
            .has_frame(false)
            .build();
        header.append(&entry);
        let sources = button("folder-new-symbolic", "Manage sources  ·  Ctrl+,");
        header.append(&sources);
        search.append(&header);
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::Single)
            .activate_on_single_click(true)
            .build();
        let empty = label("No matches", "empty");
        empty.set_halign(Align::Center);
        list.set_placeholder(Some(&empty));
        let scroll = scroller(&list);
        search.append(&scroll);
        stack.add_named(&search, Some("search"));

        let settings = Panel::new(Vertical, 0);
        let toolbar = Panel::new(Horizontal, 12);
        toolbar.add_css_class("header");
        let back = button("go-previous-symbolic", "Back to search  ·  Esc");
        toolbar.append(&back);
        toolbar.append(&flexible("Sources", "heading"));
        let refresh = button("view-refresh-symbolic", "Refresh sources  ·  Ctrl+R");
        toolbar.append(&refresh);
        let quit = button("application-exit-symbolic", "Quit Sillage  ·  Ctrl+Q");
        toolbar.append(&quit);
        settings.append(&toolbar);
        let body = Panel::new(Vertical, 14);
        body.add_css_class("body");
        body.append(&label("Add files or folders", "heading"));
        let notice = label(
            "Sillage reads selected text and code files, including subfolders.\nThe index stays in memory until you quit.",
            "secondary",
        );
        body.append(&notice);
        let actions = Panel::new(Horizontal, 8);
        let files = Button::with_label("Add files…");
        let folders = Button::with_label("Add folders…");
        for button in [&files, &folders] {
            button.add_css_class("primary");
            actions.append(button);
        }
        body.append(&actions);
        let roots = Panel::new(Vertical, 4);
        body.append(&scroller(&roots));
        settings.append(&body);
        stack.add_named(&settings, Some("sources"));
        frame.append(&stack);
        let footer = Panel::new(Horizontal, 12);
        footer.add_css_class("footer");
        let status = flexible("Sillage", "status");
        let hint = label("", "hint");
        footer.append(&status);
        footer.append(&hint);
        frame.append(&footer);
        window.set_child(Some(&frame));
        Self {
            window,
            entry,
            list,
            scroll,
            hint,
            status,
            sources,
            stack,
            roots,
            files,
            folders,
            refresh,
            back,
            quit,
            empty,
        }
    }
}

fn scroller(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(child)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build()
}
