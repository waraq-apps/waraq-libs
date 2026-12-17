//! The general dialog of every Waraq program: a title, a body of form rows, and a row of buttons, on the same card as the
//! save prompt (rounded, soft shadow, dimmed window, ✕ at the end acting as Cancel).
//!
//! ```ignore
//! // when the user asks for Export:
//! self.dialog = Some(Dialog::new("export", "Export").button(Btn::primary("Export")).button(Btn::plain("Cancel").cancel()));
//!
//! // every frame, after the rest of the window:
//! if let Some(dialog) = &mut self.dialog {
//!     let outcome = dialog.show(ctx, lang, |ui| {
//!         form_row(ui, lang, "Name", |ui| ui.text_edit_singleline(&mut self.name));
//!         form_row(ui, lang, "Format", |ui| { /* a combo box: return its response */ });
//!     });
//!     match outcome {
//!         Some(Outcome::Button(0)) => { self.dialog = None; self.export(); }
//!         Some(_) => self.dialog = None, // «إلغاء», Esc or the ✕
//!         None => {}
//!     }
//! }
//! ```
//!
//! Buttons are given from the START edge: the primary first (left in English, right in Arabic), then the others, the
//! cancel button last. Enter presses the primary button (unless another button has the focus), Escape and the ✕ press
//! the button marked [`Btn::cancel`], or give [`Outcome::Closed`] when none is marked. Alt+the underlined letter
//! (English) presses a button with a mnemonic. Sizes come from the kit tokens (`layout.modal_w`, `layout.modal_w_wide`).

use std::hash::Hash;

use egui::{Align, Align2, Area, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Order, Response, Sense, Shadow, Stroke, Ui, Vec2, vec2};
use waraq_egui_kit::{
    Tokens,
    fonts::{Weight, rich},
    lang,
};

use crate::{
    Lang,
    prompt::{BUTTON_H, PADDING, Style, button, close_button},
};

/// One button of the row.
#[derive(Clone, Debug)]
pub struct Btn {
    label: String,
    style: Style,
    mnemonic: Option<(usize, Key)>,
    cancel: bool,
}

impl Btn {
    /// The default button (blue): what Enter presses.
    #[must_use]
    pub fn primary(label: impl Into<String>) -> Self {
        Btn { label: label.into(), style: Style::Primary, mnemonic: None, cancel: false }
    }

    /// An ordinary button.
    #[must_use]
    pub fn plain(label: impl Into<String>) -> Self {
        Btn { label: label.into(), style: Style::Plain, mnemonic: None, cancel: false }
    }

    /// Underlines the letter at `at` (English only) and answers Alt+`key`.
    #[must_use]
    pub fn mnemonic(mut self, at: usize, key: Key) -> Self {
        self.mnemonic = Some((at, key));
        self
    }

    /// Escape and the ✕ press this button.
    #[must_use]
    pub fn cancel(mut self) -> Self {
        self.cancel = true;
        self
    }
}

/// What the person did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The button at this index (in the order given) was pressed.
    Button(usize),
    /// Escape or the ✕, and no button is marked [`Btn::cancel`].
    Closed,
}

/// A dialog card. Make one when it opens, call [`Dialog::show`] every frame, drop it on an [`Outcome`].
#[derive(Debug)]
pub struct Dialog {
    id: Id,
    title: String,
    buttons: Vec<Btn>,
    wide: bool,
    enter_default: bool,
}

impl Dialog {
    /// `id_source` tells two dialogs apart; `title` is the bold line at the top.
    #[must_use]
    pub fn new(id_source: impl Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Dialog { id: Id::new(("waraq-dialog", id_source)), title: title.into(), buttons: Vec::new(), wide: false, enter_default: true }
    }

    /// Adds a button after the ones already given.
    #[must_use]
    pub fn button(mut self, b: Btn) -> Self {
        self.buttons.push(b);
        self
    }

    /// The wide card (`layout.modal_w_wide`), for dialogs with lists or previews.
    #[must_use]
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Whether Enter presses the primary button. Turn it off when the body has a multi-line text field.
    #[must_use]
    pub fn enter_default(mut self, on: bool) -> Self {
        self.enter_default = on;
        self
    }

    /// Draws the card over a dimmed window and holds the rest of the window still while it is open. `body` fills the
    /// middle: use [`form_row`] for label-and-control rows.
    pub fn show(&mut self, ctx: &Context, lang: Lang, body: impl FnOnce(&mut Ui)) -> Option<Outcome> {
        let dark = ctx.global_style().visuals.dark_mode;
        let t = &Tokens::get(dark);
        let screen = ctx.content_rect();
        Area::new(self.id.with("scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, t.color.scrim);
            ui.allocate_rect(screen, Sense::click_and_drag());
        });

        let mut pressed: Option<usize> = None;
        let mut closed = false;
        let mut any_focus = false;
        let width = f32::min(if self.wide { t.data.layout.modal_w_wide } else { t.data.layout.modal_w }, screen.width() - 32.0);
        Area::new(self.id).order(Order::Tooltip).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            let shadow = Shadow { offset: [0, 12], blur: 40, spread: 0, color: Color32::from_black_alpha(if dark { 170 } else { 90 }) };
            let card = Frame::new()
                .fill(t.color.panel)
                .stroke(Stroke::new(1.0, t.color.line))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(PADDING)
                .shadow(shadow)
                .show(ui, |ui| {
                    ui.set_width(width - f32::from(PADDING.left) - f32::from(PADDING.right));
                    lang::root(ui, lang, |ui| {
                        ui.spacing_mut().item_spacing.y = 10.0;
                        // The title leaves room at the end for the ✕.
                        ui.allocate_ui_with_layout(vec2((ui.available_width() - 32.0).max(60.0), 0.0), lang.column_layout(), |ui| {
                            ui.add(egui::Label::new(rich(&self.title, 16.0, Weight::Bold, t.color.ink)).wrap());
                        });
                        ui.add_space(6.0);
                        body(ui);
                        ui.add_space(14.0);
                        // From the end edge backwards, so the first button given sits at the start edge.
                        let from_end = if lang.is_rtl() { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) };
                        let row_width = ui.available_width();
                        ui.allocate_ui_with_layout(vec2(row_width, BUTTON_H), from_end, |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for (i, b) in self.buttons.iter().enumerate().rev() {
                                let mnemonic = if lang.is_rtl() { None } else { b.mnemonic.map(|(at, _)| at) };
                                let r = button(ui, t, &b.label, mnemonic, b.style);
                                any_focus |= r.has_focus();
                                if r.clicked() {
                                    pressed = Some(i);
                                }
                            }
                        });
                    });
                });
            let close_name = lang.pick("Close", "إغلاق");
            if close_button(ui, t, card.response.rect, lang, close_name).clicked() {
                closed = true;
            }
        });

        if pressed.is_none() && !closed {
            match self.keys(ctx, any_focus) {
                Some(Outcome::Button(i)) => pressed = Some(i),
                Some(Outcome::Closed) => closed = true,
                None => {}
            }
        }
        if let Some(i) = pressed {
            return Some(Outcome::Button(i));
        }
        closed.then(|| self.cancel_outcome())
    }

    fn cancel_outcome(&self) -> Outcome {
        self.buttons.iter().position(|b| b.cancel).map_or(Outcome::Closed, Outcome::Button)
    }

    fn keys(&self, ctx: &Context, a_button_has_focus: bool) -> Option<Outcome> {
        ctx.input(|i| {
            if i.key_pressed(Key::Escape) {
                return Some(Outcome::Closed);
            }
            if i.modifiers.alt {
                if let Some(at) = self.buttons.iter().position(|b| b.mnemonic.is_some_and(|(_, k)| i.key_pressed(k))) {
                    return Some(Outcome::Button(at));
                }
            }
            if self.enter_default && !a_button_has_focus && i.key_pressed(Key::Enter) {
                return self.buttons.iter().position(|b| b.style == Style::Primary).map(Outcome::Button);
            }
            None
        })
    }
}

/// The width of the label column in [`form_row`].
const LABEL_W: f32 = 132.0;

/// A form row: the label at the start edge in a fixed column, the control after it (so in Arabic the label is on the
/// right and the control to its left). `add` draws the control and returns its response; the control is named by the
/// label for screen readers (an empty label names nothing: the control carries its own text, like a check box).
pub fn form_row(ui: &mut Ui, lang: Lang, label: &str, add: impl FnOnce(&mut Ui) -> Response) {
    let t = Tokens::of(ui);
    ui.with_layout(lang.row_layout(Align::Center), |ui| {
        let label_id = ui
            .allocate_ui_with_layout(vec2(LABEL_W, 28.0), lang.row_layout(Align::Center), |ui| {
                ui.add(egui::Label::new(rich(label, 13.5, Weight::Medium, t.color.ink)).truncate()).id
            })
            .inner;
        let control = ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), lang.row_layout(Align::Center), add).inner;
        if !label.is_empty() {
            control.labelled_by(label_id);
        }
    });
}
