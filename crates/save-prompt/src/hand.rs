//! The rule: **every clickable control shows the hand cursor on hover.**
//!
//! Buttons, menu entries, tabs, list rows, icons, links, the close ✕ of a panel: anything the user can click.
//! Text boxes keep the text cursor, resize edges their resize cursor, and a disabled control keeps the arrow.
//! egui draws the arrow by default, so a control you draw yourself (or add with `Sense::click()`) calls `.hand()`:
//!
//! ```ignore
//! use waraq_save_prompt::hand::Hand;
//!
//! let response = ui.add(egui::Button::new("Open")).hand();
//! let row = ui.interact(rect, id, egui::Sense::click()).hand();
//! ```

use egui::{CursorIcon, Response};

/// `.hand()` on the response of a clickable control.
pub trait Hand {
    /// The hand cursor while the pointer is over the control, unless the control is disabled.
    #[must_use]
    fn hand(self) -> Self;
}

impl Hand for Response {
    fn hand(self) -> Self {
        if self.enabled() { self.on_hover_cursor(CursorIcon::PointingHand) } else { self }
    }
}

/// The same as [`Hand::hand`], for a call in the middle of an expression.
#[must_use]
pub fn hand(response: Response) -> Response {
    response.hand()
}

/// Turns the rule on for the whole program: egui then shows the hand over every control that takes a click or a
/// drag (text boxes keep their text cursor). Call it once after the theme is applied, and again after each
/// `theme::apply`, because applying a theme replaces the style.
pub fn enable(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| style.visuals.interact_cursor = Some(CursorIcon::PointingHand));
}
