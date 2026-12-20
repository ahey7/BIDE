#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;

use config::Config;
use eframe::egui::{
    self, text::CCursorRange, text::LayoutJob, Color32, FontId, Key, KeyboardShortcut, Modifiers,
    TextEdit, TextFormat, TextureHandle, ViewportCommand,
};
use std::path::PathBuf;

const INSERTED_TEXT: &str = "@echo off\n";
const ZOOM_MIN: u32 = 10;
const ZOOM_MAX: u32 = 50;
const ZOOM_DEFAULT: u32 = 20;
const ZOOM_STEP: u32 = 5;

#[derive(Clone, Copy, PartialEq)]
enum FindMode {
    Hidden,
    Find,
    Replace,
}

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    None,
    About,
    Commands,
    Shortcuts,
}

#[derive(Clone, Copy, PartialEq)]
enum Confirm {
    None,
    Exit,
    ClearAll,
    DeleteFile,
}

struct Icons {
    new: TextureHandle,
    open: TextureHandle,
    save: TextureHandle,
    print: TextureHandle,
    cut: TextureHandle,
    copy: TextureHandle,
    paste: TextureHandle,
    undo: TextureHandle,
    redo: TextureHandle,
    run: TextureHandle,
    cmd: TextureHandle,
    find: TextureHandle,
    replace: TextureHandle,
    clear_all: TextureHandle,
    zoom_in: TextureHandle,
    zoom_out: TextureHandle,
    about: TextureHandle,
    theme_light: TextureHandle,
    theme_dark: TextureHandle,
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let img = image::load_from_memory(bytes).expect("bad icon").to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture(name, color, egui::TextureOptions::LINEAR)
}

macro_rules! icon {
    ($ctx:expr, $n:literal) => {
        load_tex($ctx, $n, include_bytes!(concat!("../assets/icons/", $n, ".png")))
    };
}

impl Icons {
    fn load(ctx: &egui::Context) -> Self {
        Self {
            new: icon!(ctx, "new"),
            open: icon!(ctx, "open"),
            save: icon!(ctx, "save"),
            print: icon!(ctx, "print"),
            cut: icon!(ctx, "cut"),
            copy: icon!(ctx, "copy"),
            paste: icon!(ctx, "paste"),
            undo: icon!(ctx, "undo"),
            redo: icon!(ctx, "redo"),
            run: icon!(ctx, "run"),
            cmd: icon!(ctx, "cmd"),
            find: icon!(ctx, "find"),
            replace: icon!(ctx, "replace"),
            clear_all: icon!(ctx, "clear_all"),
            zoom_in: icon!(ctx, "zoom_in"),
            zoom_out: icon!(ctx, "zoom_out"),
            about: icon!(ctx, "about"),
            theme_light: icon!(ctx, "theme_light"),
            theme_dark: icon!(ctx, "theme_dark"),
        }
    }
}

struct App {
    cfg: Config,
    icons: Icons,
    text: String,
    file_path: Option<PathBuf>,
    zoom: u32,
    find_mode: FindMode,
    find_text: String,
    replace_text: String,
    match_case: bool,
    highlight: String,
    dialog: Dialog,
    confirm: Confirm,
    info: Option<(String, String)>,
    editor_id: egui::Id,
    focus_editor: bool,
    allowed_to_close: bool,
}

fn editor_id() -> egui::Id {
    egui::Id::new("bide_editor")
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = Config::load();
        let app = Self {
            icons: Icons::load(&cc.egui_ctx),
            cfg,
            text: INSERTED_TEXT.to_owned(),
            file_path: None,
            zoom: ZOOM_DEFAULT,
            find_mode: FindMode::Hidden,
            find_text: String::new(),
            replace_text: String::new(),
            match_case: false,
            highlight: String::new(),
            dialog: Dialog::None,
            confirm: Confirm::None,
            info: None,
            editor_id: editor_id(),
            focus_editor: true,
            allowed_to_close: false,
        };
        app.apply_theme(&cc.egui_ctx);
        app
    }

    // ---------- theme ----------
    fn apply_theme(&self, ctx: &egui::Context) {
        let dark = self.cfg.is_dark();
        let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let chrome = self.cfg.chrome_color();
        visuals.panel_fill = chrome;
        visuals.window_fill = chrome;
        visuals.extreme_bg_color = self.cfg.bg_color();
        visuals.selection.bg_fill = Color32::from_rgb(0xF9, 0x89, 0x09).linear_multiply(0.55);
        visuals.text_cursor.color = self.cfg.caret_color();
        visuals.text_cursor.width = if dark { 4.0 } else { 2.0 };
        ctx.set_visuals(visuals);
    }

    fn set_theme(&mut self, ctx: &egui::Context, dark: bool) {
        self.cfg.set_dark(dark);
        self.cfg.save();
        self.apply_theme(ctx);
    }

    // ---------- title ----------
    fn title(&self) -> String {
        match &self.file_path {
            Some(p) => format!("{} - BIDE", p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()),
            None => "Untitled - BIDE".to_owned(),
        }
    }

    // ---------- file ops ----------
    fn new_window(&self) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
    }

    fn open_file(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Open")
            .add_filter("Batch File", &["bat", "cmd"])
            .pick_file();
        if let Some(path) = picked {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    self.text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
                    self.file_path = Some(path);
                }
                Err(e) => self.info = Some(("Open".into(), format!("Cannot open file: {e}"))),
            }
        }
    }

    fn write_to(&mut self, path: PathBuf) {
        // Batch files expect CRLF line endings.
        let data = self.text.replace("\r\n", "\n").replace('\n', "\r\n");
        match std::fs::write(&path, data) {
            Ok(_) => self.file_path = Some(path),
            Err(e) => self.info = Some(("Save".into(), format!("Cannot save file: {e}"))),
        }
    }

    fn save(&mut self) {
        match self.file_path.clone() {
            Some(p) => self.write_to(p),
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Save As")
            .set_file_name("Untitled.bat")
            .add_filter("Batch File", &["bat", "cmd"])
            .save_file();
        if let Some(mut path) = picked {
            if path.extension().is_none() {
                path.set_extension("bat");
            }
            self.write_to(path);
        }
    }

    fn print_file(&mut self) {
        match &self.file_path {
            None => self.info = Some(("Print".into(), "Save the file first then print".into())),
            Some(p) => {
                #[cfg(windows)]
                {
                    let _ = std::process::Command::new("powershell")
                        .args(["-NoProfile", "-Command", "Start-Process", "-FilePath"])
                        .arg(format!("'{}'", p.display()))
                        .args(["-Verb", "Print"])
                        .spawn();
                }
                #[cfg(not(windows))]
                {
                    let _ = std::process::Command::new("lp").arg(p).spawn();
                }
            }
        }
    }

    fn run(&mut self) {
        match &self.file_path {
            None => self.info = Some(("Run".into(), "Save the file before run".into())),
            Some(p) => {
                #[cfg(windows)]
                {
                    let _ = std::process::Command::new("cmd").arg("/C").arg("start").arg("").arg(p).spawn();
                }
                #[cfg(not(windows))]
                {
                    let _ = std::process::Command::new("sh").arg(p).spawn();
                }
            }
        }
    }

    fn terminal(&self) {
        #[cfg(windows)]
        {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into());
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "cmd", "/K"])
                .current_dir(home)
                .spawn();
        }
    }

    fn clear_all(&mut self) {
        self.text = INSERTED_TEXT.to_owned();
    }

    fn delete_file(&mut self) {
        if let Some(p) = self.file_path.take() {
            let _ = std::fs::remove_file(p);
        }
        self.text = INSERTED_TEXT.to_owned();
    }

    // ---------- editing helpers ----------
    fn char_range(&self, ctx: &egui::Context) -> Option<(usize, usize)> {
        let state = TextEdit::load_state(ctx, self.editor_id)?;
        let r = state.cursor.char_range()?;
        let (a, b) = (r.primary.index, r.secondary.index);
        Some((a.min(b), a.max(b)))
    }

    fn byte_idx(s: &str, ci: usize) -> usize {
        s.char_indices().nth(ci).map(|(i, _)| i).unwrap_or(s.len())
    }

    fn selected_text(&self, ctx: &egui::Context) -> Option<String> {
        let (a, b) = self.char_range(ctx)?;
        if a == b {
            return None;
        }
        Some(self.text[Self::byte_idx(&self.text, a)..Self::byte_idx(&self.text, b)].to_owned())
    }

    fn set_cursor(&self, ctx: &egui::Context, a: usize, b: usize) {
        let mut state = TextEdit::load_state(ctx, self.editor_id).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::two(
            egui::text::CCursor::new(a),
            egui::text::CCursor::new(b),
        )));
        state.store(ctx, self.editor_id);
    }

    fn do_copy(&self, ctx: &egui::Context) {
        if let Some(s) = self.selected_text(ctx) {
            ctx.copy_text(s);
        }
    }

    fn do_cut(&mut self, ctx: &egui::Context) {
        if let Some((a, b)) = self.char_range(ctx) {
            if a != b {
                self.do_copy(ctx);
                let (ba, bb) = (Self::byte_idx(&self.text, a), Self::byte_idx(&self.text, b));
                self.text.replace_range(ba..bb, "");
                self.set_cursor(ctx, a, a);
            }
        }
    }

    fn do_paste(&mut self, ctx: &egui::Context) {
        let clip = arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default();
        if clip.is_empty() {
            return;
        }
        let (a, b) = self.char_range(ctx).unwrap_or((self.text.chars().count(), self.text.chars().count()));
        let (ba, bb) = (Self::byte_idx(&self.text, a), Self::byte_idx(&self.text, b));
        self.text.replace_range(ba..bb, &clip);
        let pos = a + clip.chars().count();
        self.set_cursor(ctx, pos, pos);
    }

    fn do_select_all(&self, ctx: &egui::Context) {
        self.set_cursor(ctx, 0, self.text.chars().count());
    }

    fn do_undo(&mut self, ctx: &egui::Context, redo: bool) {
        if let Some(mut state) = TextEdit::load_state(ctx, self.editor_id) {
            let mut undoer = state.undoer();
            let cur = (state.cursor.char_range().unwrap_or_default(), self.text.clone());
            let step = if redo { undoer.redo(&cur) } else { undoer.undo(&cur) };
            if let Some((range, text)) = step {
                self.text = text.clone();
                state.cursor.set_char_range(Some(*range));
            }
            state.set_undoer(undoer);
            state.store(ctx, self.editor_id);
        }
    }

    // ---------- find / replace ----------
    fn open_find(&mut self, ctx: &egui::Context, mode: FindMode) {
        if let Some(sel) = self.selected_text(ctx) {
            if !sel.contains('\n') {
                self.find_text = sel;
            }
        }
        self.find_mode = mode;
    }

    fn matches(text: &str, needle: &str, match_case: bool) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        if needle.is_empty() {
            return out;
        }
        let (h, n) = if match_case {
            (text.to_owned(), needle.to_owned())
        } else {
            (text.to_ascii_lowercase(), needle.to_ascii_lowercase())
        };
        let mut start = 0;
        while let Some(pos) = h[start..].find(&n) {
            let s = start + pos;
            out.push((s, s + n.len()));
            start = s + n.len();
        }
        out
    }

    fn replace_all(&mut self) {
        let m = Self::matches(&self.text, &self.find_text, self.match_case);
        for (s, e) in m.into_iter().rev() {
            self.text.replace_range(s..e, &self.replace_text);
        }
    }

    // ---------- shortcuts ----------
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let cs = |k| KeyboardShortcut::new(Modifiers::COMMAND, k);
        let css = |k| KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, k);
        let consume = |s: KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(&s));

        // Shift variants first so they win over the plain ones.
        if consume(css(Key::S)) { self.save_as(); }
        if consume(css(Key::H)) { self.open_find(ctx, FindMode::Replace); }
        if consume(css(Key::Z)) { self.do_undo(ctx, true); }
        if consume(css(Key::Delete)) { if self.file_path.is_some() { self.confirm = Confirm::DeleteFile; } }
        if consume(cs(Key::N)) { self.new_window(); }
        if consume(cs(Key::O)) { self.open_file(); }
        if consume(cs(Key::S)) { self.save(); }
        if consume(cs(Key::P)) { self.print_file(); }
        if consume(cs(Key::F)) { self.open_find(ctx, FindMode::Find); }
        if consume(cs(Key::R)) { self.terminal(); }
        if consume(cs(Key::Delete)) { self.request_clear(); }
        if consume(cs(Key::Num0)) { self.zoom = ZOOM_DEFAULT; }
        if consume(cs(Key::Plus)) || consume(cs(Key::Equals)) { self.zoom_by(true); }
        if consume(cs(Key::Minus)) { self.zoom_by(false); }
        if consume(KeyboardShortcut::new(Modifiers::NONE, Key::F5)) { self.run(); }
    }

    fn zoom_by(&mut self, up: bool) {
        if up {
            self.zoom = (self.zoom + ZOOM_STEP).min(ZOOM_MAX);
        } else {
            self.zoom = self.zoom.saturating_sub(ZOOM_STEP).max(ZOOM_MIN);
        }
    }

    fn request_clear(&mut self) {
        if self.file_path.is_some() {
            self.confirm = Confirm::ClearAll;
        } else {
            self.clear_all();
        }
    }

    // ---------- UI pieces ----------
    fn tool_button(&self, ui: &mut egui::Ui, tex: &TextureHandle, tip: &str, enabled: bool) -> bool {
        let btn = egui::ImageButton::new(egui::load::SizedTexture::new(tex.id(), egui::vec2(30.0, 30.0))).frame(false);
        let resp = ui.add_enabled(enabled, btn).on_hover_text(tip);
        resp.clicked()
    }

    fn sep(ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.separator();
        ui.add_space(2.0);
    }

    fn menu_bar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.add(egui::Button::new("New").shortcut_text("Ctrl+N")).clicked() { self.new_window(); ui.close_menu(); }
                if ui.add(egui::Button::new("Open").shortcut_text("Ctrl+O")).clicked() { self.open_file(); ui.close_menu(); }
                if ui.add(egui::Button::new("Save").shortcut_text("Ctrl+S")).clicked() { self.save(); ui.close_menu(); }
                if ui.add(egui::Button::new("Save As").shortcut_text("Ctrl+Shift+S")).clicked() { self.save_as(); ui.close_menu(); }
                ui.separator();
                if ui.add(egui::Button::new("Print").shortcut_text("Ctrl+P")).clicked() { self.print_file(); ui.close_menu(); }
                ui.separator();
                if ui.add(egui::Button::new("Exit").shortcut_text("Alt+F4")).clicked() { self.confirm = Confirm::Exit; ui.close_menu(); }
            });
            ui.menu_button("Edit", |ui| {
                if ui.add(egui::Button::new("Cut").shortcut_text("Ctrl+X")).clicked() { self.do_cut(ctx); ui.close_menu(); }
                if ui.add(egui::Button::new("Copy").shortcut_text("Ctrl+C")).clicked() { self.do_copy(ctx); ui.close_menu(); }
                if ui.add(egui::Button::new("Paste").shortcut_text("Ctrl+V")).clicked() { self.do_paste(ctx); ui.close_menu(); }
                if ui.add(egui::Button::new("Select All").shortcut_text("Ctrl+A")).clicked() { self.do_select_all(ctx); ui.close_menu(); }
                ui.separator();
                if ui.add(egui::Button::new("Undo").shortcut_text("Ctrl+Z")).clicked() { self.do_undo(ctx, false); ui.close_menu(); }
                if ui.add(egui::Button::new("Redo").shortcut_text("Ctrl+Shift+Z")).clicked() { self.do_undo(ctx, true); ui.close_menu(); }
                ui.separator();
                if ui.add(egui::Button::new("Find").shortcut_text("Ctrl+F")).clicked() { self.open_find(ctx, FindMode::Find); ui.close_menu(); }
                if ui.add(egui::Button::new("Replace").shortcut_text("Ctrl+Shift+H")).clicked() { self.open_find(ctx, FindMode::Replace); ui.close_menu(); }
                ui.separator();
                if ui.add(egui::Button::new("Clear All").shortcut_text("Ctrl+Delete")).clicked() { self.request_clear(); ui.close_menu(); }
                let has_file = self.file_path.is_some();
                if ui.add_enabled(has_file, egui::Button::new("Delete File").shortcut_text("Ctrl+Shift+Delete")).clicked() {
                    self.confirm = Confirm::DeleteFile;
                    ui.close_menu();
                }
            });
            ui.menu_button("Tools", |ui| {
                if ui.add(egui::Button::new("Run").shortcut_text("F5")).clicked() { self.run(); ui.close_menu(); }
                if ui.add(egui::Button::new("Terminal").shortcut_text("Ctrl+R")).clicked() { self.terminal(); ui.close_menu(); }
                ui.separator();
                ui.menu_button("Zoom", |ui| {
                    if ui.add_enabled(self.zoom < ZOOM_MAX, egui::Button::new("Zoom In").shortcut_text("Ctrl++")).clicked() { self.zoom_by(true); ui.close_menu(); }
                    if ui.add_enabled(self.zoom > ZOOM_MIN, egui::Button::new("Zoom Out").shortcut_text("Ctrl+-")).clicked() { self.zoom_by(false); ui.close_menu(); }
                    if ui.add(egui::Button::new("Restore").shortcut_text("Ctrl+0")).clicked() { self.zoom = ZOOM_DEFAULT; ui.close_menu(); }
                });
            });
            ui.menu_button("Themes", |ui| {
                if ui.add(egui::Button::image_and_text(egui::load::SizedTexture::new(self.icons.theme_light.id(), egui::vec2(18.0, 18.0)), "Light")).clicked() {
                    self.set_theme(ctx, false); ui.close_menu();
                }
                if ui.add(egui::Button::image_and_text(egui::load::SizedTexture::new(self.icons.theme_dark.id(), egui::vec2(18.0, 18.0)), "Dark")).clicked() {
                    self.set_theme(ctx, true); ui.close_menu();
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Commands").clicked() { self.dialog = Dialog::Commands; ui.close_menu(); }
                if ui.button("Shortcut Keys").clicked() { self.dialog = Dialog::Shortcuts; ui.close_menu(); }
                ui.separator();
                if ui.button("About").clicked() { self.dialog = Dialog::About; ui.close_menu(); }
            });
        });
    }

    fn toolbar(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let i = &self.icons;
            let (new, open, save, print) = (i.new.clone(), i.open.clone(), i.save.clone(), i.print.clone());
            let (cut, copy, paste, undo, redo) = (i.cut.clone(), i.copy.clone(), i.paste.clone(), i.undo.clone(), i.redo.clone());
            let (run, cmd, find, replace, clear) = (i.run.clone(), i.cmd.clone(), i.find.clone(), i.replace.clone(), i.clear_all.clone());
            let (zin, zout, about) = (i.zoom_in.clone(), i.zoom_out.clone(), i.about.clone());

            if self.tool_button(ui, &new, "New (Ctrl+N)", true) { self.new_window(); }
            if self.tool_button(ui, &open, "Open (Ctrl+O)", true) { self.open_file(); }
            if self.tool_button(ui, &save, "Save (Ctrl+S)", true) { self.save(); }
            Self::sep(ui);
            if self.tool_button(ui, &cut, "Cut (Ctrl+X)", true) { self.do_cut(ctx); }
            if self.tool_button(ui, &copy, "Copy (Ctrl+C)", true) { self.do_copy(ctx); }
            if self.tool_button(ui, &paste, "Paste (Ctrl+V)", true) { self.do_paste(ctx); }
            Self::sep(ui);
            if self.tool_button(ui, &undo, "Undo (Ctrl+Z)", true) { self.do_undo(ctx, false); }
            if self.tool_button(ui, &redo, "Redo (Ctrl+Shift+Z)", true) { self.do_undo(ctx, true); }
            Self::sep(ui);
            if self.tool_button(ui, &run, "Run (F5)", true) { self.run(); }
            if self.tool_button(ui, &cmd, "Terminal (Ctrl+R)", true) { self.terminal(); }
            Self::sep(ui);
            if self.tool_button(ui, &find, "Find (Ctrl+F)", true) { self.open_find(ctx, FindMode::Find); }
            if self.tool_button(ui, &replace, "Replace (Ctrl+Shift+H)", true) { self.open_find(ctx, FindMode::Replace); }
            if self.tool_button(ui, &clear, "Clear All (Ctrl+Delete)", true) { self.request_clear(); }
            Self::sep(ui);
            let can_in = self.zoom < ZOOM_MAX;
            let can_out = self.zoom > ZOOM_MIN;
            if self.tool_button(ui, &zin, "Zoom In (Ctrl++)", can_in) { self.zoom_by(true); }
            if self.tool_button(ui, &zout, "Zoom Out (Ctrl+-)", can_out) { self.zoom_by(false); }
            Self::sep(ui);
            if self.tool_button(ui, &print, "Print (Ctrl+P)", true) { self.print_file(); }
            Self::sep(ui);
            if self.tool_button(ui, &about, "About", true) { self.dialog = Dialog::About; }
        });
    }

    fn find_window(&mut self, ctx: &egui::Context) {
        if self.find_mode == FindMode::Hidden {
            return;
        }
        let mut open = true;
        let replacing = self.find_mode == FindMode::Replace;
        egui::Window::new(if replacing { "Find & Replace" } else { "Find" })
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::RIGHT_TOP, [-16.0, 90.0])
            .show(ctx, |ui| {
                egui::Grid::new("find_grid").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
                    ui.label("Find:");
                    let r = ui.add(TextEdit::singleline(&mut self.find_text).desired_width(220.0));
                    if r.changed() || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                        self.highlight = self.find_text.clone();
                    }
                    ui.end_row();
                    if replacing {
                        ui.label("Replace:");
                        ui.add(TextEdit::singleline(&mut self.replace_text).desired_width(220.0));
                        ui.end_row();
                    }
                });
                ui.checkbox(&mut self.match_case, "Match case");
                let count = Self::matches(&self.text, &self.find_text, self.match_case).len();
                ui.horizontal(|ui| {
                    if ui.button("Find all").clicked() {
                        self.highlight = self.find_text.clone();
                    }
                    if replacing && ui.button("Replace all").clicked() {
                        self.replace_all();
                        self.highlight.clear();
                    }
                    ui.weak(format!("{count} match(es)"));
                });
            });
        if !open {
            self.find_mode = FindMode::Hidden;
            self.highlight.clear();
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        match self.dialog {
            Dialog::None => {}
            Dialog::About => {
                let mut open = true;
                egui::Window::new("About BIDE").open(&mut open).collapsible(false).resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        egui::Grid::new("about").striped(true).num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                            ui.strong("Property"); ui.strong("Value"); ui.end_row();
                            ui.label("Application"); ui.label("BIDE"); ui.end_row();
                            ui.label("Product Name"); ui.label("BIDE (Batch Integrated Development Environment)"); ui.end_row();
                            ui.label("Version"); ui.label(env!("CARGO_PKG_VERSION")); ui.end_row();
                            ui.label("Built with"); ui.label("Rust + egui"); ui.end_row();
                        });
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| if ui.button("   OK   ").clicked() { self.dialog = Dialog::None; });
                    });
                if !open { self.dialog = Dialog::None; }
            }
            Dialog::Commands => {
                let mut open = true;
                egui::Window::new("Commands").open(&mut open).collapsible(false)
                    .default_size([620.0, 420.0])
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            egui::Grid::new("cmds").striped(true).num_columns(2).spacing([20.0, 4.0]).show(ui, |ui| {
                                ui.strong("Command"); ui.strong("Description"); ui.end_row();
                                for (c, d) in commands::COMMANDS {
                                    ui.monospace(*c); ui.label(*d); ui.end_row();
                                }
                            });
                        });
                    });
                if !open { self.dialog = Dialog::None; }
            }
            Dialog::Shortcuts => {
                let mut open = true;
                egui::Window::new("Shortcut Keys").open(&mut open).collapsible(false)
                    .default_size([340.0, 420.0])
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            egui::Grid::new("keys").striped(true).num_columns(2).spacing([30.0, 4.0]).show(ui, |ui| {
                                ui.strong("Function"); ui.strong("Keys"); ui.end_row();
                                for (f, k) in [
                                    ("New File", "Ctrl + N"), ("Open File", "Ctrl + O"), ("Save File", "Ctrl + S"),
                                    ("Save as File", "Ctrl + Shift + S"), ("Print Page", "Ctrl + P"), ("Close", "Alt + F4"),
                                    ("Cut Text", "Ctrl + X"), ("Copy Text", "Ctrl + C"), ("Paste Text", "Ctrl + V"),
                                    ("Select All Text", "Ctrl + A"), ("Undo", "Ctrl + Z"), ("Redo", "Ctrl + Shift + Z"),
                                    ("Find", "Ctrl + F"), ("Replace", "Ctrl + Shift + H"), ("Clear All", "Ctrl + Delete"),
                                    ("Delete File", "Ctrl + Shift + Delete"), ("Run Program", "F5"), ("Terminal", "Ctrl + R"),
                                    ("Zoom In", "Ctrl + +"), ("Zoom Out", "Ctrl + -"), ("Restore Zoom", "Ctrl + 0"),
                                ] {
                                    ui.label(f); ui.monospace(k); ui.end_row();
                                }
                            });
                        });
                    });
                if !open { self.dialog = Dialog::None; }
            }
        }

        // Simple info box (replaces tkinter showinfo)
        if let Some((title, msg)) = self.info.clone() {
            egui::Window::new(title).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(msg);
                    ui.add_space(6.0);
                    if ui.button("   OK   ").clicked() { self.info = None; }
                });
        }

        // Confirmations
        if self.confirm != Confirm::None {
            let (title, msg) = match self.confirm {
                Confirm::Exit => ("Exit".to_owned(), "Are you sure you want to exit?".to_owned()),
                Confirm::ClearAll => ("Clear".to_owned(), "Are you sure you want to clear all?".to_owned()),
                Confirm::DeleteFile => (
                    "Delete".to_owned(),
                    format!(
                        "Are you sure you want to delete {}?",
                        self.file_path.as_ref().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
                    ),
                ),
                Confirm::None => unreachable!(),
            };
            let mut decision: Option<bool> = None;
            egui::Window::new(title).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(msg);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("   OK   ").clicked() { decision = Some(true); }
                        if ui.button(" Cancel ").clicked() { decision = Some(false); }
                    });
                });
            if let Some(ok) = decision {
                let which = self.confirm;
                self.confirm = Confirm::None;
                if ok {
                    match which {
                        Confirm::Exit => { self.allowed_to_close = true; ctx.send_viewport_cmd(ViewportCommand::Close); }
                        Confirm::ClearAll => self.clear_all(),
                        Confirm::DeleteFile => self.delete_file(),
                        Confirm::None => {}
                    }
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.send_viewport_cmd(ViewportCommand::Title(self.title()));

        // Window close: mirror original behaviour (ask only when a file is open).
        if ctx.input(|i| i.viewport().close_requested()) && !self.allowed_to_close {
            if self.file_path.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.confirm = Confirm::Exit;
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && (self.allowed_to_close || self.file_path.is_none()) {
            if let Some(r) = ctx.input(|i| i.viewport().inner_rect) {
                self.cfg.set_window(r.width() as u32, r.height() as u32);
                self.cfg.save();
            }
        }

        let modal_open = self.confirm != Confirm::None;
        if !modal_open {
            self.handle_shortcuts(ctx);
        }

        egui::TopBottomPanel::top("menu").show(ctx, |ui| self.menu_bar(ctx, ui));
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(3.0);
            self.toolbar(ctx, ui);
            ui.add_space(3.0);
        });

        let font = FontId::monospace(self.zoom as f32 * 0.85);
        let text_color = self.cfg.text_color();
        let highlight = self.highlight.clone();
        let match_case = self.match_case;
        let id = self.editor_id;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(self.cfg.bg_color()).inner_margin(egui::Margin::same(5.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    let mut layouter = |ui: &egui::Ui, text: &str, _wrap: f32| {
                        let mut job = LayoutJob::default();
                        job.wrap.max_width = f32::INFINITY;
                        let plain = TextFormat { font_id: font.clone(), color: text_color, ..Default::default() };
                        let hl = TextFormat {
                            font_id: font.clone(),
                            color: Color32::WHITE,
                            background: Color32::from_rgb(0xF9, 0x89, 0x09),
                            ..Default::default()
                        };
                        let mut last = 0;
                        for (s, e) in App::matches(text, &highlight, match_case) {
                            if s > last { job.append(&text[last..s], 0.0, plain.clone()); }
                            job.append(&text[s..e], 0.0, hl.clone());
                            last = e;
                        }
                        if last < text.len() { job.append(&text[last..], 0.0, plain); }
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let out = TextEdit::multiline(&mut self.text)
                        .id(id)
                        .font(font.clone())
                        .text_color(text_color)
                        .frame(false)
                        .desired_width(f32::INFINITY)
                        .desired_rows(24)
                        .lock_focus(true)
                        .layouter(&mut layouter)
                        .show(ui);
                    if self.focus_editor {
                        out.response.request_focus();
                        self.focus_editor = false;
                    }
                    // Right click context menu (Cut / Copy / Paste / ...)
                    out.response.context_menu(|ui| {
                        if ui.button("Cut").clicked() { self.do_cut(ctx); ui.close_menu(); }
                        if ui.button("Copy").clicked() { self.do_copy(ctx); ui.close_menu(); }
                        if ui.button("Paste").clicked() { self.do_paste(ctx); ui.close_menu(); }
                        if ui.button("Select All").clicked() { self.do_select_all(ctx); ui.close_menu(); }
                        ui.separator();
                        if ui.button("Undo").clicked() { self.do_undo(ctx, false); ui.close_menu(); }
                        if ui.button("Redo").clicked() { self.do_undo(ctx, true); ui.close_menu(); }
                        ui.separator();
                        if ui.button("Find").clicked() { self.open_find(ctx, FindMode::Find); ui.close_menu(); }
                        if ui.button("Replace").clicked() { self.open_find(ctx, FindMode::Replace); ui.close_menu(); }
                        ui.separator();
                        if ui.button("Clear All").clicked() { self.request_clear(); ui.close_menu(); }
                    });
                });
            });

        self.find_window(ctx);
        self.dialogs(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let cfg = Config::load();
    let (w, h) = cfg.window_size();

    let icon = image::load_from_memory(include_bytes!("../assets/BIDE.png"))
        .ok()
        .map(|i| {
            let i = i.to_rgba8();
            egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
        });

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([w as f32, h as f32])
        .with_min_inner_size([800.0, 450.0])
        .with_title("Untitled - BIDE");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    eframe::run_native(
        "BIDE",
        eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(|cc| Box::new(App::new(cc))),
    )
}
