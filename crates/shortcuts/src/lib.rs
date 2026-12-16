//! The family shortcut rule (owner decision, 16 December 2026): every Waraq program uses the same
//! shortcuts as its market reference, Microsoft Office or the Adobe program.
//!
//! An app keeps its own table, "our shortcut / reference shortcut", and one test checks it:
//!
//! ```
//! use waraq_shortcuts::{Common, Effect, Reference, Shortcut, check};
//!
//! let table = [
//!     Shortcut::common(Common::Undo, "edit.undo"),
//!     Shortcut::common(Common::Save, "file.save"),
//!     Shortcut::common(Common::Close, "file.close"),
//!     // Not a common action: give the reference program's keys and ours.
//!     Shortcut::new("layer.duplicate", &["Cmd+J"], &["Ctrl+J"], Effect::Keeps),
//! ];
//! assert_eq!(Reference::of("photo"), Some(Reference::Photoshop));
//! assert_eq!(check(&table), []);
//! ```
//!
//! Where the reference program uses a common chord for something else (Ctrl+H in Photoshop), the
//! row says what the reference does: `ours` and `reference` must agree, and the two hard rules
//! below still hold.
//!
//! - No shortcut closes a document or discards changes without the save prompt.
//! - Ctrl+Z only undoes, and undo never closes a document.
//!
//! The table only says what an app claims. [`close_asks`] and [`undo_keeps_documents`] try it on the
//! app itself. Shortcuts also work by physical key on an Arabic keyboard layout; each app tests that
//! through its own key handling.

use std::collections::BTreeSet;

/// The program an app takes its shortcuts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    Acrobat,
    Word,
    Excel,
    PowerPoint,
    Outlook,
    OneNote,
    Photoshop,
    Illustrator,
    InDesign,
    Lightroom,
    AfterEffects,
    PremierePro,
    Audition,
    Substance,
}

impl Reference {
    /// The reference of a Waraq product (`write`, `photo`, …). Solid, CAD and Ani take the leading
    /// program of their field and name it in the app's own notes, so they have none here.
    pub fn of(product: &str) -> Option<Self> {
        Some(match product {
            "pdf" => Self::Acrobat,
            "write" => Self::Word,
            "sheets" => Self::Excel,
            "slides" => Self::PowerPoint,
            "mail" => Self::Outlook,
            "note" => Self::OneNote,
            "photo" => Self::Photoshop,
            "vector" => Self::Illustrator,
            "design" => Self::InDesign,
            "light" => Self::Lightroom,
            "effect" => Self::AfterEffects,
            "film" => Self::PremierePro,
            "sound" => Self::Audition,
            "material" | "texture" => Self::Substance,
            _ => return None,
        })
    }
}

/// The actions every program shares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Common {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Save,
    SaveAs,
    Open,
    New,
    Close,
    Print,
    Find,
    Replace,
    SelectAll,
    Help,
    Delete,
}

impl Common {
    pub const ALL: [Self; 16] = [
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Save,
        Self::SaveAs,
        Self::Open,
        Self::New,
        Self::Close,
        Self::Print,
        Self::Find,
        Self::Replace,
        Self::SelectAll,
        Self::Help,
        Self::Delete,
    ];

    /// The shared table: the keys of the action.
    pub const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Undo => &["Ctrl+Z"],
            Self::Redo => &["Ctrl+Y", "Ctrl+Shift+Z"],
            Self::Cut => &["Ctrl+X"],
            Self::Copy => &["Ctrl+C"],
            Self::Paste => &["Ctrl+V"],
            Self::Save => &["Ctrl+S"],
            Self::SaveAs => &["Ctrl+Shift+S"],
            Self::Open => &["Ctrl+O"],
            Self::New => &["Ctrl+N"],
            Self::Close => &["Ctrl+W"],
            Self::Print => &["Ctrl+P"],
            Self::Find => &["Ctrl+F"],
            Self::Replace => &["Ctrl+H"],
            Self::SelectAll => &["Ctrl+A"],
            Self::Help => &["F1"],
            Self::Delete => &["Delete"],
        }
    }

    /// What the action does to the open document.
    pub const fn effect(self) -> Effect {
        match self {
            Self::Undo => Effect::Undo,
            Self::Close => Effect::Closes { asks_first: true },
            _ => Effect::Keeps,
        }
    }
}

/// What a command does to the open document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// The document stays open with its work.
    Keeps,
    /// Undoes one step. Past the first step it does nothing.
    Undo,
    /// Closes a document, quits or throws changes away. `asks_first`: the save prompt comes first
    /// when there is unsaved work.
    Closes { asks_first: bool },
}

/// One row of an app's table.
#[derive(Debug, Clone, Copy)]
pub struct Shortcut<'a> {
    /// The app's command id.
    pub command: &'a str,
    /// The keys the app binds. `Cmd`, `Mod` and `Ctrl` mean the same key.
    pub ours: &'a [&'a str],
    /// The keys the reference program uses for it.
    pub reference: &'a [&'a str],
    pub effect: Effect,
}

impl<'a> Shortcut<'a> {
    pub const fn new(command: &'a str, ours: &'a [&'a str], reference: &'a [&'a str], effect: Effect) -> Self {
        Shortcut { command, ours, reference, effect }
    }

    /// A common action bound as the shared table says.
    pub const fn common(action: Common, command: &'a str) -> Self {
        Shortcut::new(command, action.keys(), action.keys(), action.effect())
    }
}

/// What is wrong with a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Our keys are not the reference program's.
    Differs { command: String },
    /// A shortcut closes or discards without asking.
    ClosesWithoutAsking { command: String, keys: String },
    /// Ctrl+Z is on something that does not undo.
    UndoKeyElsewhere { command: String },
    /// Ctrl+W is on something that does not close with the save prompt.
    CloseKeyElsewhere { command: String },
    /// The table has no undo row, or none for closing, so nothing is checked for it.
    Missing { what: &'static str },
}

/// One chord in a comparable form: `⇧`-free, lower case, modifiers first and in one order.
pub fn chord(text: &str) -> String {
    let text = text.trim();
    // `Ctrl++` and `Ctrl+-`: the last `+` is the key itself.
    let (head, plus) = match text.strip_suffix("++") {
        Some(head) => (head, Some("+")),
        None => (text, None),
    };
    let (mut ctrl, mut alt, mut shift, mut key) = (false, false, false, String::new());
    for part in head.split('+').map(|part| part.trim().to_lowercase()) {
        match part.as_str() {
            "ctrl" | "control" | "cmd" | "command" | "mod" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "del" => key = "delete".into(),
            _ => key = part,
        }
    }
    if let Some(plus) = plus {
        key = plus.into();
    }
    let mut out = String::new();
    for (on, name) in [(ctrl, "ctrl+"), (alt, "alt+"), (shift, "shift+")] {
        if on {
            out.push_str(name);
        }
    }
    out.push_str(&key);
    out
}

fn chords(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|text| chord(text)).collect()
}

/// Every problem of an app's table; empty when it follows the rule.
pub fn check(table: &[Shortcut<'_>]) -> Vec<Problem> {
    let mut problems = Vec::new();
    for row in table {
        let ours = chords(row.ours);
        let command = || row.command.to_string();
        if ours != chords(row.reference) {
            problems.push(Problem::Differs { command: command() });
        }
        if row.effect == (Effect::Closes { asks_first: false }) {
            if let Some(keys) = ours.iter().next() {
                problems.push(Problem::ClosesWithoutAsking { command: command(), keys: keys.clone() });
            }
        }
        if ours.contains("ctrl+z") && row.effect != Effect::Undo {
            problems.push(Problem::UndoKeyElsewhere { command: command() });
        }
        if ours.contains("ctrl+w") && row.effect != (Effect::Closes { asks_first: true }) {
            problems.push(Problem::CloseKeyElsewhere { command: command() });
        }
    }
    if !table.iter().any(|row| row.effect == Effect::Undo) {
        problems.push(Problem::Missing { what: "undo" });
    }
    if !table.iter().any(|row| matches!(row.effect, Effect::Closes { .. })) {
        problems.push(Problem::Missing { what: "close" });
    }
    problems
}

/// Tries "Ctrl+W asks to save" on the app. `app` holds one document with unsaved changes.
/// `press_close` sends the shortcut through the app's own key handling.
///
/// # Errors
/// When the document is gone or no save prompt is shown.
pub fn close_asks<A>(
    app: &mut A,
    press_close: impl FnOnce(&mut A),
    documents: impl Fn(&A) -> usize,
    asking: impl Fn(&A) -> bool,
) -> Result<(), &'static str> {
    let before = documents(app);
    press_close(app);
    if documents(app) < before {
        return Err("closed a document with unsaved changes");
    }
    if !asking(app) {
        return Err("no save prompt");
    }
    Ok(())
}

/// Tries "undo never closes a document" on the app: `undo` is pressed `presses` times, which
/// should be well past the first step.
///
/// # Errors
/// When a press leaves fewer documents open.
pub fn undo_keeps_documents<A>(
    app: &mut A,
    presses: usize,
    mut undo: impl FnMut(&mut A),
    documents: impl Fn(&A) -> usize,
) -> Result<(), &'static str> {
    let before = documents(app);
    for _ in 0..presses {
        undo(app);
        if documents(app) < before {
            return Err("undo closed a document");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Vec<Shortcut<'static>> {
        Common::ALL.iter().map(|action| Shortcut::common(*action, "command")).collect()
    }

    #[test]
    fn the_shared_table_follows_its_own_rule() {
        assert_eq!(check(&shared()), []);
    }

    #[test]
    fn no_two_common_actions_share_a_key() {
        let mut seen = BTreeSet::new();
        for action in Common::ALL {
            for keys in action.keys() {
                assert!(seen.insert(chord(keys)), "{keys}");
            }
        }
    }

    #[test]
    fn spellings_of_one_chord_agree() {
        for text in ["Cmd+Shift+Z", "Mod+Shift+Z", "shift+CTRL+z", "Ctrl + Shift + Z"] {
            assert_eq!(chord(text), "ctrl+shift+z", "{text}");
        }
        assert_eq!(chord("Cmd++"), "ctrl++");
        assert_eq!(chord("Del"), chord("Delete"));
    }

    #[test]
    fn breaking_a_rule_is_reported() {
        let mut table = shared();
        table.push(Shortcut::new("file.discard", &["Ctrl+D"], &["Ctrl+D"], Effect::Closes { asks_first: false }));
        table.push(Shortcut::new("file.revert", &["Ctrl+Z"], &["Ctrl+Z"], Effect::Keeps));
        table.push(Shortcut::new("view.wrap", &["Ctrl+W"], &["Ctrl+W"], Effect::Keeps));
        table.push(Shortcut::new("view.zoom", &["Ctrl+1"], &["Ctrl+0"], Effect::Keeps));
        let found = check(&table);
        let has = |problem: Problem| assert!(found.contains(&problem), "{problem:?} in {found:?}");
        has(Problem::ClosesWithoutAsking { command: "file.discard".into(), keys: "ctrl+d".into() });
        has(Problem::UndoKeyElsewhere { command: "file.revert".into() });
        has(Problem::CloseKeyElsewhere { command: "view.wrap".into() });
        has(Problem::Differs { command: "view.zoom".into() });
        assert_eq!(found.len(), 4);
        assert_eq!(check(&[]), [Problem::Missing { what: "undo" }, Problem::Missing { what: "close" }]);
    }

    #[test]
    fn the_checks_on_an_app_see_a_lost_document() {
        // (open documents, prompt shown)
        let mut app = (1_usize, false);
        assert_eq!(close_asks(&mut app, |app| app.1 = true, |app| app.0, |app| app.1), Ok(()));
        let mut app = (1_usize, false);
        assert!(close_asks(&mut app, |app| app.0 = 0, |app| app.0, |app| app.1).is_err());
        let mut app = (1_usize, false);
        assert!(close_asks(&mut app, |_| {}, |app| app.0, |app| app.1).is_err());
        assert_eq!(undo_keeps_documents(&mut 1, 5, |_| {}, |open| *open), Ok(()));
        assert!(undo_keeps_documents(&mut 1, 5, |open| *open = 0, |open| *open).is_err());
    }

    #[test]
    fn every_product_named_by_the_rule_has_a_reference() {
        for product in ["pdf", "write", "sheets", "slides", "mail", "note", "photo", "vector", "design", "light", "effect", "film", "sound", "material", "texture"] {
            assert!(Reference::of(product).is_some(), "{product}");
        }
    }
}
