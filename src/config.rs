//! Minimal INI reader/writer that stays compatible with the original BIDE.ini.

use eframe::egui::Color32;
use std::collections::BTreeMap;
use std::path::PathBuf;

const DARK_CHROME: &str = "#353535";
const DARK_BG: &str = "#303841";
const DARK_TEXT: &str = "White";
const DARK_CARET: &str = "#F98909";
const LIGHT_CHROME: &str = "light grey";
const LIGHT_BG: &str = "white";
const LIGHT_TEXT: &str = "black";
const LIGHT_CARET: &str = "black";

pub struct Config {
    sections: BTreeMap<String, BTreeMap<String, String>>,
    path: PathBuf,
}

fn ini_path() -> PathBuf {
    // Keep the ini next to the executable, like the Python version did.
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("BIDE.ini")))
        .unwrap_or_else(|| PathBuf::from("BIDE.ini"))
}

fn parse_color(s: &str, fallback: Color32) -> Color32 {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            if let Ok(v) = u32::from_str_radix(hex, 16) {
                return Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
            }
        }
    }
    match s.to_ascii_lowercase().as_str() {
        "white" => Color32::WHITE,
        "black" => Color32::BLACK,
        "light grey" | "light gray" | "lightgrey" | "lightgray" => Color32::from_rgb(211, 211, 211),
        _ => fallback,
    }
}

impl Config {
    pub fn load() -> Self {
        let path = ini_path();
        let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        if let Ok(text) = std::fs::read_to_string(&path) {
            let mut cur = String::new();
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                    continue;
                }
                if line.starts_with('[') && line.ends_with(']') {
                    cur = line[1..line.len() - 1].to_owned();
                } else if let Some((k, v)) = line.split_once('=') {
                    sections.entry(cur.clone()).or_default().insert(k.trim().to_owned(), v.trim().to_owned());
                }
            }
        }
        let mut c = Self { sections, path };
        c.defaults();
        c
    }

    fn defaults(&mut self) {
        let set = |c: &mut Self, s: &str, k: &str, v: &str| {
            c.sections.entry(s.into()).or_default().entry(k.into()).or_insert_with(|| v.into());
        };
        set(self, "mode", "mode_value", "2");
        set(self, "mode", "self_color", DARK_CHROME);
        set(self, "mode", "bg_color", DARK_BG);
        set(self, "mode", "text_color", DARK_TEXT);
        set(self, "mode", "line_color", DARK_CARET);
        set(self, "warp_word", "warp_word_value", "1");
        set(self, "warp_word", "word_nwc", "none");
        set(self, "winfo", "winfo_width", "800");
        set(self, "winfo", "winfo_height", "470");
    }

    fn get(&self, s: &str, k: &str) -> &str {
        self.sections.get(s).and_then(|m| m.get(k)).map(String::as_str).unwrap_or("")
    }

    fn put(&mut self, s: &str, k: &str, v: &str) {
        self.sections.entry(s.into()).or_default().insert(k.into(), v.into());
    }

    pub fn save(&self) {
        let mut out = String::new();
        for (sec, kv) in &self.sections {
            out.push_str(&format!("[{sec}]\r\n"));
            for (k, v) in kv {
                out.push_str(&format!("{k} = {v}\r\n"));
            }
            out.push_str("\r\n");
        }
        let _ = std::fs::write(&self.path, out);
    }

    pub fn is_dark(&self) -> bool {
        self.get("mode", "bg_color").eq_ignore_ascii_case(DARK_BG)
            || self.get("mode", "text_color").eq_ignore_ascii_case("white")
    }

    pub fn set_dark(&mut self, dark: bool) {
        let (chrome, bg, text, caret) = if dark {
            (DARK_CHROME, DARK_BG, DARK_TEXT, DARK_CARET)
        } else {
            (LIGHT_CHROME, LIGHT_BG, LIGHT_TEXT, LIGHT_CARET)
        };
        self.put("mode", "mode_value", if dark { "2" } else { "1" });
        self.put("mode", "self_color", chrome);
        self.put("mode", "bg_color", bg);
        self.put("mode", "text_color", text);
        self.put("mode", "line_color", caret);
    }

    pub fn chrome_color(&self) -> Color32 {
        parse_color(self.get("mode", "self_color"), Color32::from_gray(0x35))
    }
    pub fn bg_color(&self) -> Color32 {
        parse_color(self.get("mode", "bg_color"), Color32::from_rgb(0x30, 0x38, 0x41))
    }
    pub fn text_color(&self) -> Color32 {
        parse_color(self.get("mode", "text_color"), Color32::WHITE)
    }
    pub fn caret_color(&self) -> Color32 {
        parse_color(self.get("mode", "line_color"), Color32::from_rgb(0xF9, 0x89, 0x09))
    }

    pub fn window_size(&self) -> (u32, u32) {
        let w = self.get("winfo", "winfo_width").parse().unwrap_or(800).max(800);
        let h = self.get("winfo", "winfo_height").parse().unwrap_or(470).max(450);
        (w, h)
    }

    pub fn set_window(&mut self, w: u32, h: u32) {
        self.put("winfo", "winfo_width", &w.to_string());
        self.put("winfo", "winfo_height", &h.to_string());
    }
}
