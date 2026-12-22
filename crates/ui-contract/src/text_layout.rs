//! One line of text laid out as a menu row lays out its label, for painters of the app's own.
//!
//! A custom painter (a grid cell, a context menu, a list of file types) **must lay its text out through
//! [`layout`]**, not with raw galley calls such as `LayoutJob::simple_singleline` or `Painter::layout_job`. A raw job
//! has no paragraph direction and no bidi isolation, so a neutral run of an Arabic row, such as the "." and the
//! parentheses of «مصنّف (‎.xlsx)», lands on the wrong side of its Latin neighbours and reads "(xlsx.)".

use crate::primitives::{TextLayout, TextRun};
use crate::runtime::env::Env;
use crate::style::{StyleColor, TypeRole};
use egui::Ui;
use waraq_i18n::Direction;

/// First strong isolate and pop directional isolate: the text reads in the direction of its own first strong letter
/// and does not reorder what is around it.
fn isolated(text: &str) -> String {
    format!("\u{2068}{text}\u{2069}")
}

/// Lays `text` out on the lines of `max_width` (`f32::INFINITY` for one line) in the face of `role`, in the colour of
/// the scope's text, as a menu row lays out its label: the paragraph runs in `direction`, the text sits between
/// bidi isolates (FSI and PDI), and the font, size and theme are the scope's. Paint the layout's `galley` at the
/// position you choose.
///
/// Custom painters must use this instead of raw galley calls (see the module's note).
pub fn layout(ui: &Ui, text: &str, role: TypeRole, direction: Direction, max_width: f32) -> TextLayout {
    laid(ui, text, role, direction, None, max_width)
}

/// [`layout`] with the text in `color`, which a style function resolves (`StyleCx::color`).
pub fn layout_colored(ui: &Ui, text: &str, role: TypeRole, direction: Direction, color: StyleColor, max_width: f32) -> TextLayout {
    laid(ui, text, role, direction, Some(color), max_width)
}

fn laid(ui: &Ui, text: &str, role: TypeRole, direction: Direction, color: Option<StyleColor>, max_width: f32) -> TextLayout {
    let env = Env::of(ui);
    let ctx = ui.ctx();
    let isolated = isolated(text);
    let mut run = TextRun::new(isolated.as_str()).role(role);
    if let Some(color) = color {
        run = run.color(color);
    }
    crate::primitives::text::layout_in(ctx, &env, &run, direction, max_width)
}
