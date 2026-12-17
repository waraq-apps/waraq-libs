//! The unsaved-changes prompt of every Waraq program: one question, three answers.
//!
//! ```ignore
//! // when the user closes a document or quits with unsaved changes:
//! self.prompt = Some(SavePrompt::new("مستند1").icon(self.icon.id()));
//!
//! // every frame, after the rest of the window:
//! if let Some(prompt) = &mut self.prompt {
//!     match prompt.show(ctx, lang) {
//!         Some(Answer::Save) => { self.prompt = None; self.save_then_close(); }
//!         Some(Answer::DontSave) => { self.prompt = None; self.close_without_saving(); }
//!         Some(Answer::Cancel) => self.prompt = None,
//!         None => {}
//!     }
//! }
//! ```
//!
//! [`hand`] holds the rule every program follows: a clickable control shows the hand cursor on hover.

pub mod hand;
mod icon;
mod prompt;

pub use icon::load_icon;
pub use prompt::{Answer, SavePrompt, Words, question, words};
pub use waraq_egui_kit::Lang;
