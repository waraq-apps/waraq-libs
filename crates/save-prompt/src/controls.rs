//! The small shared controls: the settings gear, the update icon, the theme toggle and the account card. Their
//! icons come from `waraq-icons` (one reference for every program: `settings`, `dark_mode` / `light_mode`,
//! `refresh`), in full colour, and none is painted here. Every control follows the theme and the reading
//! direction, shows the hand cursor and has an accessible name.

use egui::{
    Align, Align2, Color32, ColorImage, Context, Frame, Margin, Pos2, Response, Sense, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2,
    WidgetInfo, WidgetType, pos2, vec2,
};
use waraq_egui_kit::{
    Tokens,
    fonts::{Weight, font, rich},
};

use crate::{
    Lang,
    hand::Hand,
    prompt::{Style, button},
};

/// The side of an icon button.
pub const ICON_SLOT: f32 = 32.0;

/// The side of the icon inside its slot, the size of the other title-bar icons.
pub const ICON_SIDE: f32 = 20.0;

/// The pictures made so far: (id, pixels, dark, mirrored) -> texture.
type Made = std::collections::HashMap<(&'static str, u32, bool, bool), TextureHandle>;

/// The shared set's drawing of `id` at `side` points, in its full colours, made once and kept in the context.
fn picture(ctx: &Context, id: &'static str, side: f32, dark: bool, mirrored: bool) -> Option<TextureHandle> {
    let size = side.round().clamp(1.0, 256.0) as u16;
    let px = (f32::from(size) * ctx.pixels_per_point()).round().max(1.0) as u32;
    let key = (id, px, dark, mirrored);
    let store = egui::Id::new("waraq-save-prompt-icons");
    if let Some(found) = ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).get(&key).cloned()) {
        return Some(found);
    }
    let theme = if dark { waraq_icons::Theme::Dark } else { waraq_icons::Theme::Light };
    let text = waraq_icons::svg(id, size, theme, mirrored)?;
    let tree = resvg::usvg::Tree::from_str(&text, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / tree.size().width().max(1.0);
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let image = ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data());
    let handle = ctx.load_texture(format!("save-prompt-icon-{id}-{px}-{dark}-{mirrored}"), image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).insert(key, handle.clone()));
    Some(handle)
}

/// Paints the set's `id` centred in `rect`, `ICON_SIDE` square: the same size and vertical centre for every control.
fn paint_icon(ui: &Ui, rect: egui::Rect, id: &'static str, rtl: bool) {
    let square = egui::Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIDE));
    if let Some(texture) = picture(ui.ctx(), id, ICON_SIDE, ui.visuals().dark_mode, rtl) {
        let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(texture.id(), square, uv, Color32::WHITE);
    }
}

/// A number inside an Arabic line, kept in its own left-to-right order.
fn ltr(text: &str) -> String {
    format!("\u{2066}{text}\u{2069}")
}

/// A square slot for an icon: hover disc, focus ring, hand cursor, tooltip and accessible name.
fn slot(ui: &mut Ui, t: &Tokens, name: &str) -> (egui::Rect, Response, Color32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ICON_SLOT, ICON_SLOT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let response = response.hand().on_hover_text(name);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, t.corner("r-sm"), t.color.hover);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, t.corner("r-sm"), Stroke::new(1.5, t.color.focus), egui::StrokeKind::Inside);
    }
    let ink = if response.hovered() { t.color.ink } else { t.color.mute };
    (rect, response, ink)
}

/// The fixed words of the controls.
#[derive(Clone, Copy, Debug)]
pub struct ControlWords {
    pub settings: &'static str,
    pub to_dark: &'static str,
    pub to_light: &'static str,
    pub no_update: &'static str,
    pub update: &'static str,
    pub checking: &'static str,
}

#[must_use]
pub fn control_words(lang: Lang) -> ControlWords {
    ControlWords {
        settings: lang.pick("Settings", "الإعدادات"),
        to_dark: lang.pick("Dark mode", "الوضع الداكن"),
        to_light: lang.pick("Light mode", "الوضع الفاتح"),
        no_update: lang.pick("No updates. Check now", "لا توجد تحديثات. تحقق الآن"),
        update: lang.pick("Update available", "يتوفر تحديث"),
        checking: lang.pick("Checking for updates…", "جارٍ التحقق من التحديثات…"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The gear

/// The settings gear: the set's `settings` icon. Returns the response to test `.clicked()`.
pub fn gear_button(ui: &mut Ui, lang: Lang) -> Response {
    let t = &Tokens::of(ui);
    let (rect, response, _) = slot(ui, t, control_words(lang).settings);
    paint_icon(ui, rect, "settings", lang.is_rtl());
    response
}

// ---------------------------------------------------------------------------------------------------------------
// The theme toggle

/// The theme toggle: one icon button. In the light theme it shows the set's `dark_mode` (click for dark), in the
/// dark theme `light_mode` (click for light). Returns the theme to switch to when clicked.
pub fn theme_toggle(ui: &mut Ui, lang: Lang, dark: bool) -> Option<bool> {
    let t = &Tokens::of(ui);
    let w = control_words(lang);
    let (rect, response, _) = slot(ui, t, if dark { w.to_light } else { w.to_dark });
    paint_icon(ui, rect, if dark { "light_mode" } else { "dark_mode" }, lang.is_rtl());
    response.clicked().then_some(!dark)
}

// ---------------------------------------------------------------------------------------------------------------
// The update icon

/// What the update icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateState {
    /// Up to date: the icon in its normal colours.
    None,
    /// This many updates are waiting: a blue icon with the number.
    Available(u32),
    /// Looking for updates: a spinner.
    Checking,
}

/// The update icon: the set's `refresh`, in its normal colours when idle (it can be clicked), with a count badge
/// when an update is waiting and a spinner while checking. Returns the response to test `.clicked()` (check now, or open the update).
pub fn update_icon(ui: &mut Ui, lang: Lang, state: UpdateState) -> Response {
    let t = &Tokens::of(ui);
    let w = control_words(lang);
    let name = match state {
        UpdateState::None => w.no_update.to_string(),
        UpdateState::Available(n) if n > 1 => format!("{} ({})", w.update, if lang.is_rtl() { ltr(&n.to_string()) } else { n.to_string() }),
        UpdateState::Available(_) => w.update.to_string(),
        UpdateState::Checking => w.checking.to_string(),
    };
    let (rect, response, _) = slot(ui, t, &name);
    let c = rect.center();
    match state {
        UpdateState::None => paint_icon(ui, rect, "refresh", lang.is_rtl()),
        UpdateState::Available(n) => {
            paint_icon(ui, rect, "refresh", lang.is_rtl());
            // The count on the corner at the end.
            let badge = if lang.is_rtl() { c + vec2(-8.0, -8.0) } else { c + vec2(8.0, -8.0) };
            let text = if n > 9 { "9+".to_string() } else { n.to_string() };
            // The kit's blue badge is white with a blue ring; a program's accent fills it and brings the ink that reads on it.
            let (fill, ring, ink) = match crate::accent(ui.ctx()) {
                Some(a) => (a.solid, Color32::WHITE, a.ink),
                None => (Color32::WHITE, t.color.blue, t.color.blue),
            };
            ui.painter().circle_filled(badge, 6.5, fill);
            ui.painter().circle_stroke(badge, 6.5, Stroke::new(1.5, ring));
            ui.painter().text(badge, Align2::CENTER_CENTER, text, font(9.0, Weight::Bold), ink);
        }
        UpdateState::Checking => {
            let time = ui.input(|i| i.time) as f32;
            ui.ctx().request_repaint();
            let start = time * 4.5;
            let points: Vec<Pos2> =
                (0..=28).map(|k| start + k as f32 / 28.0 * std::f32::consts::PI * 1.5).map(|a| c + vec2(a.cos(), a.sin()) * 9.0).collect();
            ui.painter().add(Shape::line(points, Stroke::new(2.0, crate::accent(ui.ctx()).map_or(t.color.blue, |a| a.solid))));
        }
    }
    response
}

// ---------------------------------------------------------------------------------------------------------------
// The account card

/// Who is signed in.
#[derive(Clone, Copy, Debug)]
pub struct Account<'a> {
    pub name: &'a str,
    pub email: &'a str,
}

const AVATAR: f32 = 40.0;

/// The account card: the initial in a disc, the name and the e-mail each on one line cut off with an ellipsis
/// (they never push the button aside), and one button at the end (sign out, manage…). Returns the button's
/// response.
pub fn account_card(ui: &mut Ui, lang: Lang, who: &Account<'_>, action: &str) -> Response {
    let t = &Tokens::of(ui);
    let outer = ui.available_width();
    let mut result = None;
    Frame::new()
        .fill(t.color.panel)
        .stroke(Stroke::new(1.0, t.color.line))
        .corner_radius(t.corner("r-lg"))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(outer - 28.0);
            let width = ui.available_width();
            ui.allocate_ui_with_layout(vec2(width, AVATAR), lang.row_layout(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                avatar(ui, t, who.name);
                let label_w = ui
                    .painter()
                    .layout_no_wrap(action.to_string(), font(13.5, Weight::Medium), Color32::WHITE)
                    .size()
                    .x;
                let button_w = (label_w + 32.0).max(88.0);
                let text_w = (ui.available_width() - button_w - 12.0).max(40.0);
                ui.allocate_ui_with_layout(vec2(text_w, AVATAR), lang.column_layout(), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(rich(who.name, 14.5, Weight::SemiBold, t.color.ink)).truncate());
                    ui.add(egui::Label::new(rich(who.email, 12.5, Weight::Regular, t.color.mute)).truncate());
                });
                let free = ui.available_width() - button_w;
                if free > 0.0 {
                    ui.add_space(free);
                }
                result = Some(button(ui, t, action, None, Style::Plain));
            });
        });
    result.expect("the card always draws its button")
}

fn avatar(ui: &mut Ui, t: &Tokens, name: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(AVATAR), Sense::hover());
    let initial: String = name.trim().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    let (fill, ink) = crate::accent(ui.ctx()).map_or((t.color.blue, t.color.blue_ink), |a| (a.solid, a.ink));
    ui.painter().circle_filled(rect.center(), AVATAR / 2.0, fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, initial, font(17.0, Weight::SemiBold), ink);
}

