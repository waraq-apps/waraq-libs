//! The small shared controls: the settings gear, the update icon, the sun/moon theme toggle and the account
//! card. Every one draws itself (no image files), follows the theme and the reading direction, shows the hand
//! cursor and has an accessible name.

use egui::{
    Align, Align2, Color32, Frame, Margin, Pos2, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, WidgetType,
    epaint::Mesh,
    pos2, vec2,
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

/// The settings gear: eight teeth round a ring. Returns the response to test `.clicked()`.
pub fn gear_button(ui: &mut Ui, lang: Lang) -> Response {
    let t = &Tokens::of(ui);
    let (rect, response, ink) = slot(ui, t, control_words(lang).settings);
    paint_gear(ui, rect.center(), 9.5, ink);
    response
}

fn paint_gear(ui: &Ui, c: Pos2, r: f32, ink: Color32) {
    let painter = ui.painter();
    // The ring.
    painter.circle_stroke(c, r * 0.62, Stroke::new(r * 0.36, ink));
    // The teeth: eight small blocks round the ring.
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        let out = vec2(cos, sin);
        let side = vec2(-sin, cos);
        let (inner, outer, half) = (r * 0.62, r, r * 0.17);
        let points = vec![c + out * inner - side * half, c + out * outer - side * half, c + out * outer + side * half, c + out * inner + side * half];
        painter.add(Shape::convex_polygon(points, ink, Stroke::NONE));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The theme toggle

/// The sun and moon toggle: one icon button. In the light theme it shows the moon (click for dark), in the dark
/// theme the sun (click for light). Returns the theme to switch to when clicked.
pub fn theme_toggle(ui: &mut Ui, lang: Lang, dark: bool) -> Option<bool> {
    let t = &Tokens::of(ui);
    let w = control_words(lang);
    let (rect, response, ink) = slot(ui, t, if dark { w.to_light } else { w.to_dark });
    if dark {
        paint_sun(ui, rect.center(), 5.0, ink);
    } else {
        paint_moon(ui, rect.center(), 8.5, ink);
    }
    response.clicked().then_some(!dark)
}

fn paint_sun(ui: &Ui, c: Pos2, r: f32, ink: Color32) {
    let painter = ui.painter();
    painter.circle_filled(c, r, ink);
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let dir = vec2(angle.cos(), angle.sin());
        painter.line_segment([c + dir * (r + 2.5), c + dir * (r + 5.5)], Stroke::new(1.6, ink));
    }
}

/// A crescent: the part of a circle that a second circle, moved up and to the end, leaves uncovered. Built as a
/// strip of quads between the two arcs, so it needs no background colour.
fn paint_moon(ui: &Ui, c: Pos2, r: f32, ink: Color32) {
    let c1 = c;
    let c2 = c + vec2(r * 0.55, -r * 0.45);
    let r2 = r * 0.85;
    let steps = 72;
    let on = |centre: Pos2, radius: f32, i: usize| {
        let angle = i as f32 * std::f32::consts::TAU / steps as f32;
        centre + vec2(angle.cos(), angle.sin()) * radius
    };
    // Outer arc: the points of circle 1 outside circle 2, in order round the circle (starting after a gap).
    let outside: Vec<usize> = (0..steps).filter(|&i| on(c1, r, i).distance(c2) > r2).collect();
    let inside: Vec<usize> = (0..steps).filter(|&i| on(c2, r2, i).distance(c1) < r).collect();
    if outside.len() < 3 || inside.len() < 3 {
        return;
    }
    // Rotate each run so it is contiguous (it may wrap past step 0).
    let run = |mut v: Vec<usize>| {
        if let Some(gap) = (1..v.len()).find(|&k| v[k] != v[k - 1] + 1) {
            v.rotate_left(gap);
        }
        v
    };
    let outer: Vec<Pos2> = run(outside).into_iter().map(|i| on(c1, r, i)).collect();
    let inner_pts: Vec<Pos2> = run(inside).into_iter().map(|i| on(c2, r2, i)).collect();
    // Pair each outer point with the inner point at the same fraction, the inner arc running the other way.
    let (first_o, last_o) = (outer[0], outer[outer.len() - 1]);
    let forward = inner_pts[0].distance(last_o) + inner_pts[inner_pts.len() - 1].distance(first_o);
    let backward = inner_pts[0].distance(first_o) + inner_pts[inner_pts.len() - 1].distance(last_o);
    let inner: Vec<Pos2> = if forward < backward { inner_pts.iter().rev().copied().collect() } else { inner_pts };
    let at = |v: &[Pos2], f: f32| v[((v.len() - 1) as f32 * f).round() as usize];
    let n = 24;
    let mut mesh = Mesh::default();
    for k in 0..=n {
        let f = k as f32 / n as f32;
        mesh.colored_vertex(at(&outer, f), ink);
        mesh.colored_vertex(at(&inner, f), ink);
    }
    for k in 0..n as u32 {
        let a = k * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    ui.painter().add(Shape::mesh(mesh));
}

// ---------------------------------------------------------------------------------------------------------------
// The update icon

/// What the update icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateState {
    /// Up to date: a grey icon.
    None,
    /// This many updates are waiting: a blue icon with the number.
    Available(u32),
    /// Looking for updates: a spinner.
    Checking,
}

/// The update icon: grey when there is nothing, blue with a count when there is an update, a spinner while
/// checking. Returns the response to test `.clicked()` (check now, or open the update).
pub fn update_icon(ui: &mut Ui, lang: Lang, state: UpdateState) -> Response {
    let t = &Tokens::of(ui);
    let w = control_words(lang);
    let name = match state {
        UpdateState::None => w.no_update.to_string(),
        UpdateState::Available(n) if n > 1 => format!("{} ({})", w.update, if lang.is_rtl() { ltr(&n.to_string()) } else { n.to_string() }),
        UpdateState::Available(_) => w.update.to_string(),
        UpdateState::Checking => w.checking.to_string(),
    };
    let (rect, response, grey) = slot(ui, t, &name);
    let c = rect.center();
    match state {
        UpdateState::None => paint_arrow_disc(ui, c, 9.0, grey, None),
        UpdateState::Available(n) => {
            paint_arrow_disc(ui, c, 9.0, t.color.blue, Some(t.color.blue_ink));
            // The count on the corner at the end.
            let badge = if lang.is_rtl() { c + vec2(-8.0, -8.0) } else { c + vec2(8.0, -8.0) };
            let text = if n > 9 { "9+".to_string() } else { n.to_string() };
            ui.painter().circle_filled(badge, 6.5, t.color.danger);
            ui.painter().circle_stroke(badge, 6.5, Stroke::new(1.0, t.color.panel));
            ui.painter().text(badge, Align2::CENTER_CENTER, text, font(9.0, Weight::Bold), Color32::WHITE);
        }
        UpdateState::Checking => {
            let time = ui.input(|i| i.time) as f32;
            ui.ctx().request_repaint();
            let start = time * 4.5;
            let points: Vec<Pos2> =
                (0..=28).map(|k| start + k as f32 / 28.0 * std::f32::consts::PI * 1.5).map(|a| c + vec2(a.cos(), a.sin()) * 9.0).collect();
            ui.painter().add(Shape::line(points, Stroke::new(2.0, t.color.blue)));
        }
    }
    response
}

/// A disc with a down arrow (the update).
fn paint_arrow_disc(ui: &Ui, c: Pos2, r: f32, fill: Color32, ink: Option<Color32>) {
    let painter = ui.painter();
    let arrow = ink.unwrap_or(Color32::WHITE);
    painter.circle_filled(c, r, fill);
    let stroke = Stroke::new(1.8, arrow);
    painter.line_segment([c + vec2(0.0, -4.0), c + vec2(0.0, 3.5)], stroke);
    painter.line_segment([c + vec2(-3.5, 0.0), c + vec2(0.0, 3.8)], stroke);
    painter.line_segment([c + vec2(3.5, 0.0), c + vec2(0.0, 3.8)], stroke);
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
    ui.painter().circle_filled(rect.center(), AVATAR / 2.0, t.color.blue);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, initial, font(17.0, Weight::SemiBold), t.color.blue_ink);
}

