//! The card: the program's icon, a bold question, a lighter second line and the three answers.

use egui::{
    Align, Align2, Area, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin, Order, Rect, Response, Sense, Shadow, Stroke, TextureId, Ui,
    Vec2, WidgetInfo, WidgetType,
    load::SizedTexture,
    pos2,
    text::{LayoutJob, TextFormat},
    vec2,
};
use waraq_egui_kit::{
    Tokens,
    fonts::{Weight, font, rich},
    lang,
};

use crate::{Lang, hand::Hand};

/// What the user chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Save, then go on with what the user was doing (close the document, quit).
    Save,
    /// Go on without saving.
    DontSave,
    /// Stay where you are. Escape and the ✕ of the card give this too.
    Cancel,
}

/// The fixed words of the prompt.
#[derive(Clone, Copy, Debug)]
pub struct Words {
    pub save: &'static str,
    pub dont_save: &'static str,
    pub cancel: &'static str,
    /// The ✕ of the card: what a screen reader says (it acts as Cancel).
    pub close: &'static str,
    /// The second line.
    pub detail: &'static str,
}

#[must_use]
pub fn words(lang: Lang) -> Words {
    Words {
        save: lang.pick("Save", "حفظ"),
        dont_save: lang.pick("Don't Save", "عدم الحفظ"),
        cancel: lang.pick("Cancel", "إلغاء"),
        close: lang.pick("Close", "إغلاق"),
        detail: lang.pick("If you don't save, your changes will be lost.", "إذا لم تحفظ، ستفقد التغييرات"),
    }
}

/// The longest name shown; a longer one keeps its start and its end.
const LONGEST_NAME: usize = 40;

/// The name kept on one line, as its own run: an Arabic name in an English sentence (or the reverse) keeps its
/// own order and never moves the question mark or the quotes.
fn isolated(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let shown: String = if chars.len() > LONGEST_NAME {
        let head = LONGEST_NAME * 2 / 3;
        let tail = LONGEST_NAME - head - 1;
        chars[..head].iter().chain(['…'].iter()).chain(&chars[chars.len() - tail..]).collect()
    } else {
        name.to_string()
    };
    // First-strong isolate: the name's own first letter decides its direction.
    format!("\u{2068}{shown}\u{2069}")
}

/// The bold question: «هل تريد حفظ التغييرات على "مستند1"؟».
#[must_use]
pub fn question(lang: Lang, name: &str) -> String {
    let name = isolated(name);
    match lang {
        Lang::Ar => format!("هل تريد حفظ التغييرات على \"{name}\"؟"),
        Lang::En => format!("Do you want to save the changes to \"{name}\"?"),
    }
}

const CARD_WIDTH: f32 = 460.0;
pub(crate) const PADDING: Margin = Margin { left: 24, right: 24, top: 20, bottom: 20 };
const ICON: f32 = 40.0;
const CLOSE: f32 = 28.0;
pub(crate) const BUTTON_H: f32 = 32.0;

/// The prompt of one document. Make one when the user closes a document with unsaved changes, call
/// [`SavePrompt::show`] every frame, and drop it with the answer.
#[derive(Debug)]
pub struct SavePrompt {
    name: String,
    icon: Option<TextureId>,
    focused: bool,
}

impl SavePrompt {
    /// `name` is the document's name as the user knows it («مستند1», "poster.psd").
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        SavePrompt { name: name.into(), icon: None, focused: false }
    }

    /// The program's icon, shown at the start of the card (see [`crate::load_icon`]).
    #[must_use]
    pub fn icon(mut self, texture: TextureId) -> Self {
        self.icon = Some(texture);
        self
    }

    /// Draws the card over a dimmed window and holds the rest of the window still while it is open.
    ///
    /// Enter saves, Escape cancels, Alt+S / Alt+N / Alt+C (the underlined letters) pick an answer, Tab walks the
    /// buttons. Returns the answer once.
    pub fn show(&mut self, ctx: &Context, lang: Lang) -> Option<Answer> {
        let t = &Tokens::get(ctx.global_style().visuals.dark_mode);
        let w = words(lang);
        let screen = ctx.content_rect();
        Area::new(Id::new("waraq-save-prompt-scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, t.color.scrim);
            ui.allocate_rect(screen, Sense::click_and_drag());
        });

        let mut answer = None;
        let width = f32::min(CARD_WIDTH, screen.width() - 32.0);
        Area::new(Id::new("waraq-save-prompt")).order(Order::Tooltip).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            let shadow = Shadow {
                offset: [0, 12],
                blur: 40,
                spread: 0,
                color: Color32::from_black_alpha(if ctx.global_style().visuals.dark_mode { 170 } else { 90 }),
            };
            let card = Frame::new()
                .fill(t.color.panel)
                .stroke(Stroke::new(1.0, t.color.line))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(PADDING)
                .shadow(shadow)
                .show(ui, |ui| {
                    ui.set_width(width - f32::from(PADDING.left) - f32::from(PADDING.right));
                    lang::root(ui, lang, |ui| self.body(ui, lang, t, &w, &mut answer));
                });
            if close_button(ui, t, card.response.rect, lang, w.close).clicked() {
                answer = Some(Answer::Cancel);
            }
        });

        if answer.is_none() {
            answer = keys(ctx);
        }
        answer
    }

    fn body(&mut self, ui: &mut Ui, lang: Lang, t: &Tokens, w: &Words, answer: &mut Option<Answer>) {
        ui.with_layout(lang.row_layout(Align::Min), |ui| {
            if let Some(texture) = self.icon {
                ui.add(egui::Image::new(SizedTexture::new(texture, vec2(ICON, ICON))));
                ui.add_space(16.0);
            }
            // Room at the end for the ✕ of the card.
            let text_width = (ui.available_width() - CLOSE).max(60.0);
            ui.allocate_ui_with_layout(vec2(text_width, 0.0), lang.column_layout(), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.add(egui::Label::new(rich(question(lang, &self.name), 16.0, Weight::Bold, t.color.ink)).wrap());
                ui.add(egui::Label::new(rich(w.detail, 13.0, Weight::Regular, t.color.mute)).wrap());
            });
        });
        ui.add_space(22.0);

        // The buttons sit at the end of the card, in the order of Office: Save, Don't Save, Cancel from the
        // reading side (left to right in English, right to left in Arabic).
        let from_end = if lang.is_rtl() { Layout::left_to_right(Align::Center) } else { Layout::right_to_left(Align::Center) };
        let width = ui.available_width();
        ui.allocate_ui_with_layout(vec2(width, BUTTON_H), from_end, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let english = !lang.is_rtl();
            if button(ui, t, w.cancel, english.then_some(0), Style::Plain).clicked() {
                *answer = Some(Answer::Cancel);
            }
            if button(ui, t, w.dont_save, english.then_some(2), Style::Plain).clicked() {
                *answer = Some(Answer::DontSave);
            }
            let save = button(ui, t, w.save, english.then_some(0), Style::Primary);
            if !self.focused {
                self.focused = true;
                save.request_focus();
            }
            if save.clicked() {
                *answer = Some(Answer::Save);
            }
        });
    }
}

/// Enter (when no button has the focus), Escape and the Alt letters.
fn keys(ctx: &Context) -> Option<Answer> {
    let nothing_focused = ctx.memory(|m| m.focused()).is_none();
    ctx.input(|i| {
        if i.key_pressed(Key::Escape) || (i.modifiers.alt && i.key_pressed(Key::C)) {
            Some(Answer::Cancel)
        } else if i.modifiers.alt && i.key_pressed(Key::N) {
            Some(Answer::DontSave)
        } else if i.modifiers.alt && (i.key_pressed(Key::S) || i.key_pressed(Key::Y)) {
            Some(Answer::Save)
        } else if i.key_pressed(Key::Enter) && nothing_focused {
            Some(Answer::Save)
        } else {
            None
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    Primary,
    Plain,
}

/// A button of the card: the label with one underlined letter (the Alt key), the hand cursor.
pub(crate) fn button(ui: &mut Ui, t: &Tokens, label: &str, mnemonic: Option<usize>, style: Style) -> Response {
    let (fill, hover, stroke, ink) = match style {
        Style::Primary => match crate::accent(ui.ctx()) {
            Some(a) => (a.solid, a.hover, a.solid, a.ink),
            None => (t.color.blue, t.color.blue_hover, t.color.blue, t.color.blue_ink),
        },
        Style::Plain => (t.color.panel, t.color.hover, t.color.line, t.color.ink),
    };
    let radius = t.corner("r-sm");
    let size = 13.5;
    let mut job = LayoutJob::default();
    let chars: Vec<char> = label.chars().collect();
    let part = |range: std::ops::Range<usize>, underline: bool| {
        let text: String = chars[range].iter().collect();
        let format = TextFormat {
            font_id: font(size, Weight::Medium),
            color: ink,
            underline: if underline { Stroke::new(1.0, ink) } else { Stroke::NONE },
            ..TextFormat::default()
        };
        (text, format)
    };
    let pieces = match mnemonic {
        Some(at) if at < chars.len() => vec![part(0..at, false), part(at..at + 1, true), part(at + 1..chars.len(), false)],
        _ => vec![part(0..chars.len(), false)],
    };
    for (text, format) in pieces.into_iter().filter(|(text, _)| !text.is_empty()) {
        job.append(&text, 0.0, format);
    }
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for (state, bg) in [(&mut widgets.inactive, fill), (&mut widgets.hovered, hover), (&mut widgets.active, hover)] {
            state.weak_bg_fill = bg;
            state.bg_fill = bg;
            state.bg_stroke = Stroke::new(1.0, stroke);
            state.corner_radius = radius;
            state.expansion = 0.0;
        }
        ui.add(egui::Button::new(job).min_size(vec2(88.0, BUTTON_H)).corner_radius(radius)).hand()
    })
    .inner
}

/// The ✕ in the corner at the end of the card (right in English, left in Arabic): no box, a soft disc on hover.
/// It answers Cancel.
pub(crate) fn close_button(ui: &mut Ui, t: &Tokens, card: Rect, lang: Lang, name: &str) -> Response {
    let inset = 12.0;
    let x = if lang.is_rtl() { card.left() + inset } else { card.right() - inset - CLOSE };
    let rect = Rect::from_min_size(pos2(x, card.top() + inset), vec2(CLOSE, CLOSE));
    let response = ui.interact(rect, ui.id().with("waraq-close"), Sense::click()).hand();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.circle_filled(rect.center(), CLOSE / 2.0, t.color.hover);
    }
    let ink = if response.hovered() { t.color.ink } else { t.color.mute };
    let arm = 5.0;
    let c = rect.center();
    let stroke = Stroke::new(1.5, ink);
    painter.line_segment([c + vec2(-arm, -arm), c + vec2(arm, arm)], stroke);
    painter.line_segment([c + vec2(-arm, arm), c + vec2(arm, -arm)], stroke);
    response
}
