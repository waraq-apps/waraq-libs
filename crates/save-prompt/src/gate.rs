//! The design gate's automatic checks, run on a rendered screen of a program (tests only, `kit` feature):
//!
//! 1. nothing sticks out of the window, no label is wrapped one letter per line, no two controls overlap;
//! 2. every clickable control shows the hand cursor on hover;
//! 3. the Arabic UI shows no Latin text and the English UI no Arabic text (an allowlist for names and code);
//! 4. no forbidden word (the free-of-charge words, the old brand words);
//! 5. no native message box in the source ([`native_dialogs`]).
//!
//! A violation fails the build: [`assert_clean`].

use std::{
    fmt,
    path::{Path, PathBuf},
};

use egui::{CursorIcon, Pos2, Rect, pos2};
use egui_kittest::{Harness, kittest::NodeT};

use crate::Lang;

/// One failed check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub rule: &'static str,
    pub detail: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.rule, self.detail)
    }
}

/// What a program may keep.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Words that may stay in Latin script in the Arabic UI (product names, code); added to [`DEFAULT_LATIN`].
    pub allow_latin: Vec<String>,
    /// Whole texts exempt from the forbidden-words rule.
    pub allow_words: Vec<String>,
    /// Only controls inside this rectangle are tried for the hand cursor (use it when a dialog covers the rest).
    pub region: Option<Rect>,
}

/// Units and file formats that may stay in Latin script in the Arabic UI.
pub const DEFAULT_LATIN: &[&str] = &[
    "Waraq",
    "waraq",
    "waraqapps.com",
    "px",
    "pt",
    "dpi",
    "ppi",
    "MB",
    "KB",
    "GB",
    "ms",
    "fps",
    "Hz",
    "RGB",
    "CMYK",
    "PDF",
    "PNG",
    "JPG",
    "JPEG",
    "SVG",
    "ICC",
];

/// A node of the screen: its role, its text and its rectangle (in points).
#[derive(Clone, Debug)]
pub struct Item {
    pub role: String,
    pub text: String,
    pub rect: Rect,
}

const CLICKABLE: &[&str] =
    &["Button", "Link", "Tab", "MenuItem", "MenuItemCheckBox", "MenuItemRadio", "CheckBox", "RadioButton", "Switch", "ToggleButton"];
const SKIP_TEXT: &[&str] = &["TextInput", "MultilineTextInput", "SearchInput", "PasswordInput", "TextRun", "Window", "GenericContainer", "Unknown"];

/// Every node of the rendered screen that has a rectangle.
pub fn items<S>(h: &Harness<'_, S>) -> Vec<Item> {
    let ppp = h.ctx.pixels_per_point();
    h.root()
        .children_recursive()
        .filter_map(|node| {
            let a = node.accesskit_node();
            let role = format!("{:?}", a.role());
            let text = if role == "Label" { a.value().map(|s| s.to_string()) } else { a.label().map(|s| s.to_string()) }.unwrap_or_default();
            let b = a.bounding_box()?;
            let rect = Rect::from_min_max(pos2(b.x0 as f32 / ppp, b.y0 as f32 / ppp), pos2(b.x1 as f32 / ppp, b.y1 as f32 / ppp));
            Some(Item { role, text, rect })
        })
        .collect()
}

fn short(text: &str) -> String {
    let t: String = text.chars().filter(|c| !matches!(*c, '\u{2066}'..='\u{2069}')).take(40).collect();
    format!("«{t}»")
}

/// Rule 1: layout.
fn layout(all: &[Item], screen: Rect) -> Vec<Violation> {
    let mut out = Vec::new();
    for it in all.iter().filter(|i| i.rect.is_positive() && !matches!(i.role.as_str(), "Window" | "GenericContainer" | "Unknown")) {
        let outside = it.rect.min.x < screen.min.x - 2.0
            || it.rect.min.y < screen.min.y - 2.0
            || it.rect.max.x > screen.max.x + 2.0
            || it.rect.max.y > screen.max.y + 2.0;
        if outside {
            out.push(Violation { rule: "overflow", detail: format!("{} sticks out of the window ({:?})", short(&it.text), it.rect) });
        }
        let letters = it.text.chars().filter(|c| c.is_alphabetic()).count();
        if it.role == "Label" && letters >= 4 && it.rect.width() * 2.5 < it.rect.height() {
            out.push(Violation { rule: "overflow", detail: format!("{} is wrapped one letter per line ({:?})", short(&it.text), it.rect.size()) });
        }
    }
    let clickable: Vec<&Item> = all.iter().filter(|i| CLICKABLE.contains(&i.role.as_str()) && i.rect.is_positive()).collect();
    for (n, a) in clickable.iter().enumerate() {
        for b in &clickable[n + 1..] {
            let common = a.rect.intersect(b.rect);
            if common.is_positive() {
                let smaller = (a.rect.width() * a.rect.height()).min(b.rect.width() * b.rect.height());
                if common.width() * common.height() > 0.3 * smaller {
                    out.push(Violation { rule: "overlap", detail: format!("{} and {} overlap", short(&a.text), short(&b.text)) });
                }
            }
        }
    }
    out
}

/// Rule 2: the hand cursor, by hovering each clickable control.
fn hand<S>(h: &mut Harness<'_, S>, all: &[Item], region: Option<Rect>) -> Vec<Violation> {
    let mut out = Vec::new();
    let targets: Vec<(&Item, Pos2)> = all
        .iter()
        .filter(|i| CLICKABLE.contains(&i.role.as_str()) && i.rect.is_positive())
        .filter(|i| region.is_none_or(|r| r.contains_rect(i.rect)))
        .map(|i| (i, i.rect.center()))
        .collect();
    for (item, at) in targets {
        h.hover_at(at);
        h.step();
        h.step();
        if h.output().platform_output.cursor_icon != CursorIcon::PointingHand {
            out.push(Violation { rule: "hand-cursor", detail: format!("{} ({}) does not show the hand cursor", short(&item.text), item.role) });
        }
    }
    h.remove_cursor();
    h.step();
    out
}

/// The text with the isolated runs (document names) and the allowed words taken out.
fn without_allowed(text: &str, allow: &[String]) -> String {
    let mut depth = 0u32;
    let mut kept = String::new();
    for c in text.chars() {
        match c {
            '\u{2066}'..='\u{2068}' => depth += 1,
            '\u{2069}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => kept.push(c),
            _ => {}
        }
    }
    // E-mail addresses, web addresses, paths and file names or versions with a dot inside are code, not UI text.
    let is_code = |token: &str| {
        let chars: Vec<char> = token.chars().collect();
        token.contains('@') || token.contains('/') || chars.windows(3).any(|w| w[1] == '.' && w[0].is_alphanumeric() && w[2].is_alphanumeric())
    };
    let mut kept = kept.split_whitespace().filter(|token| !is_code(token)).collect::<Vec<_>>().join(" ");
    for word in DEFAULT_LATIN.iter().copied().chain(allow.iter().map(String::as_str)) {
        kept = kept.replace(word, " ");
    }
    kept
}

fn is_arabic(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

/// Rule 3: the language.
fn language(all: &[Item], lang: Lang, allow: &[String]) -> Vec<Violation> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for it in all.iter().filter(|i| !SKIP_TEXT.contains(&i.role.as_str()) && !i.text.trim().is_empty()) {
        if seen.contains(&it.text) {
            continue;
        }
        seen.push(it.text.clone());
        let rest = without_allowed(&it.text, allow);
        if lang.is_rtl() && rest.chars().any(|c| c.is_ascii_alphabetic()) {
            out.push(Violation { rule: "language", detail: format!("Latin text in the Arabic UI: {}", short(&it.text)) });
        }
        if !lang.is_rtl() && rest.chars().any(is_arabic) {
            out.push(Violation { rule: "language", detail: format!("Arabic text in the English UI: {}", short(&it.text)) });
        }
    }
    out
}

// The old brand words are built from pieces so that this file itself passes the repository's brand check.
fn old_brand_word() -> String {
    ["cr", "aft"].concat()
}

fn old_story_word() -> String {
    ["story", "teller"].concat()
}

/// Rule 4: forbidden words.
fn words(all: &[Item], allow: &[String]) -> Vec<Violation> {
    let mut out = Vec::new();
    for it in all.iter().filter(|i| !i.text.trim().is_empty() && !allow.contains(&i.text)) {
        let lower = it.text.to_lowercase();
        let free = lower.split(|c: char| !c.is_alphabetic()).any(|w| w == "free");
        let arabic_free = lower.contains("مجاني") || lower.contains("مجانا") || lower.contains("مجانً");
        if free || arabic_free || lower.contains(&old_brand_word()) || lower.contains(&old_story_word()) {
            out.push(Violation { rule: "forbidden-word", detail: format!("forbidden word in {}", short(&it.text)) });
        }
    }
    out
}

/// All the screen checks (rules 1 to 4) on the screen the harness shows now.
pub fn check<S>(h: &mut Harness<'_, S>, lang: Lang, options: &Options) -> Vec<Violation> {
    let all = items(h);
    let screen = h.ctx.content_rect();
    let mut found = layout(&all, screen);
    found.extend(language(&all, lang, &options.allow_latin));
    found.extend(words(&all, &options.allow_words));
    found.extend(hand(h, &all, options.region));
    found
}

/// Fails with every violation, one per line.
///
/// # Panics
/// When any check fails.
pub fn assert_clean<S>(h: &mut Harness<'_, S>, lang: Lang, options: &Options) {
    let found = check(h, lang, options);
    assert!(found.is_empty(), "design gate failed:\n{}", found.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"));
}

/// Rule 5: native message boxes in the source of a program (`.rs` and `.cs` files under `root`). A file picker is
/// fine (Office uses the system one); a message box is not: use the shared prompt.
#[must_use]
pub fn native_dialogs(root: &Path) -> Vec<Violation> {
    // Written in pieces so that this file does not match itself.
    let patterns: Vec<String> = [
        ("Message", "BoxW"),
        ("Message", "BoxA"),
        ("Message", "BoxExW"),
        ("Message", "BoxIndirect"),
        ("Message", "Box.Show"),
        ("rfd::", "MessageDialog"),
        ("native_dialog::", "MessageDialog"),
        ("tinyfd_", "messageBox"),
        ("msgbox", "::"),
    ]
    .iter()
    .map(|(a, b)| format!("{a}{b}"))
    .collect();
    let mut out = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !matches!(name.as_str(), "target" | ".git" | "node_modules" | "design-shots") {
                    stack.push(path);
                }
            } else if matches!(path.extension().and_then(|e| e.to_str()), Some("rs" | "cs")) && !path.ends_with("save-prompt/src/gate.rs") {
                let Ok(text) = std::fs::read_to_string(&path) else { continue };
                for (n, line) in text.lines().enumerate() {
                    let code = line.trim_start();
                    if code.starts_with("//") {
                        continue;
                    }
                    if let Some(p) = patterns.iter().find(|p| line.contains(p.as_str())) {
                        out.push(Violation { rule: "native-dialog", detail: format!("{}:{} uses {p}", path.display(), n + 1) });
                    }
                }
            }
        }
    }
    out
}
