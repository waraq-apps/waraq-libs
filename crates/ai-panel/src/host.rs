//! What an app gives the panel: the open document to read, the places to insert and replace, the licence
//! answer and a few remembered settings. Each app implements this once.

use crate::chat::Context;

pub trait Host {
    /// The app's name, for the instructions and the consent line.
    fn app_name(&self) -> String;
    /// The open document and the selection, read when the person sends (never before).
    fn context(&self) -> Context;
    /// Puts text at the caret as one undoable step.
    fn insert(&mut self, text: &str);
    /// Puts text just after the selection (a new paragraph) as one undoable step. Apps without a selection model
    /// keep this default, which inserts at the caret.
    fn insert_after_selection(&mut self, text: &str) {
        self.insert(text);
    }
    /// Replaces the selection as one undoable step; `false` when nothing is selected.
    fn replace_selection(&mut self, text: &str) -> bool;
    /// Undoes the last insert or replace the panel made.
    fn undo(&mut self);
    /// Whether the AI add-on is licensed (the `ai` feature); the owner always is.
    fn allowed(&self) -> bool;
    /// Remembered values: the chosen model, the consent given, the last provider.
    fn setting(&self, key: &str) -> Option<String>;
    fn set_setting(&mut self, key: &str, value: &str);
    /// Puts text on the clipboard.
    fn copy(&mut self, text: &str);
    /// Whether what is on the clipboard now was marked private by the app that put it there (password managers do
    /// this on Windows: excluded from history and from cloud sync). The clipboard watch never offers such text.
    fn clipboard_is_private(&mut self) -> bool {
        false
    }
    /// The text on the clipboard, read only when the person asks to insert or replace from it.
    fn clipboard(&mut self) -> Option<String> {
        None
    }
}
