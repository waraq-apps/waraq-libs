//! The *Insert ▸ Infographic* gallery (feature `egui`): a tile per type with a live preview,
//! and a small data editor (fields, then rows and values) that redraws as you type.
//!
//! The widget owns no document. [`show`] returns a [`Payload`] when the user presses
//! *Insert*; the host app turns it into its own object (a Write drawing, a Slides group, a Note
//! object, a PDF figure).

use std::collections::HashMap;

use egui::{Align, Color32, CornerRadius, Id, Layout, RichText, Sense, StrokeKind, Ui, pos2, vec2};
use serde_json::Value;

use crate::editor::{self, ColKind, Table};
use crate::kinds::{ALL, Group, Kind};
use crate::layout::{Options, layout};
use crate::model::Infographic;
use crate::painter;
use crate::palette::{Palette, Rgb, TONES, Theme};
use crate::payload::Payload;
use crate::scene::Scene;
use crate::strings::{self, Words};

const TILE_W: f32 = 196.0;
const TILE_PREVIEW_H: f32 = 120.0;
const TILE_NAME_H: f32 = 24.0;
const TILE_GAP: f32 = 10.0;
/// Width the tiles are laid out at (they are shown reduced).
const TILE_LAYOUT_W: f32 = 360.0;

/// What the host tells the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GalleryEnv {
    /// The UI language is Arabic (right-to-left).
    pub rtl: bool,
    /// The app is in dark mode (the preview starts in the same theme).
    pub dark: bool,
}

#[derive(Clone, Copy)]
enum RowOp {
    Add(usize),
    Delete(usize, usize),
    Move(usize, usize, i32),
}

/// The gallery's state: keep one per open dialog.
pub struct GalleryState {
    pub kind: Kind,
    pub group: Group,
    /// Frame width of the object to insert, in points (0 = the type's default).
    pub width: f32,
    /// The preview theme (`None` = follow the app).
    pub theme: Option<Theme>,
    data: HashMap<(Kind, bool), Value>,
    tiles: HashMap<(Kind, bool, bool), Scene>,
    edit: Option<(Id, String)>,
    last_good: Option<Scene>,
    invalid: bool,
}

impl Default for GalleryState {
    fn default() -> GalleryState {
        GalleryState::new(Kind::KpiCards)
    }
}

impl GalleryState {
    /// A gallery with `kind` selected.
    pub fn new(kind: Kind) -> GalleryState {
        GalleryState {
            kind,
            group: kind.group(),
            width: 0.0,
            theme: None,
            data: HashMap::new(),
            tiles: HashMap::new(),
            edit: None,
            last_good: None,
            invalid: false,
        }
    }

    fn data_mut(&mut self, rtl: bool) -> &mut Value {
        let kind = self.kind;
        self.data.entry((kind, rtl)).or_insert_with(|| kind.sample(rtl).data_value())
    }

    fn frame_width(&self) -> f32 {
        if self.width >= 80.0 { self.width } else { self.kind.default_width() }
    }
}

fn rgb(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

fn group_label(g: Group, w: &Words) -> &'static str {
    match g {
        Group::Numbers => w.tab_numbers,
        Group::Comparison => w.tab_comparison,
        Group::Flow => w.tab_flow,
        Group::Lists => w.tab_lists,
    }
}

fn column(ui: &mut Ui, rtl: bool, width: f32, height: f32, add: impl FnOnce(&mut Ui)) {
    let align = if rtl { Align::Max } else { Align::Min };
    ui.allocate_ui_with_layout(vec2(width, height), Layout::top_down(align), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// Shows the gallery. Returns the object to insert when the user presses *Insert*.
pub fn show(ui: &mut Ui, st: &mut GalleryState, env: &GalleryEnv) -> Option<Payload> {
    let w = strings::words(env.rtl);
    let mut result: Option<Payload> = None;
    ui.horizontal(|ui| {
        for g in [Group::Numbers, Group::Comparison, Group::Flow, Group::Lists] {
            ui.selectable_value(&mut st.group, g, group_label(g, w));
        }
    });
    ui.separator();
    let avail = ui.available_size();
    let tiles_w = (avail.x * 0.46).clamp(220.0, 460.0);
    let gap = 12.0;
    let detail_w = (avail.x - tiles_w - gap).max(240.0);
    let dir = if env.rtl { Layout::right_to_left(Align::Min) } else { Layout::left_to_right(Align::Min) };
    ui.with_layout(dir, |ui| {
        column(ui, env.rtl, tiles_w, avail.y, |ui| tiles(ui, st, env, tiles_w));
        ui.add_space(gap);
        column(ui, env.rtl, detail_w, avail.y, |ui| detail(ui, st, env, w, &mut result));
    });
    result
}

fn tiles(ui: &mut Ui, st: &mut GalleryState, env: &GalleryEnv, width: f32) {
    let theme = st.theme.unwrap_or(if env.dark { Theme::Dark } else { Theme::Light });
    let per_row = (((width + TILE_GAP) / (TILE_W + TILE_GAP)).floor() as usize).max(1);
    let kinds: Vec<Kind> = ALL.iter().copied().filter(|k| k.group() == st.group).collect();
    egui::ScrollArea::vertical().id_salt("waraq-infographics/tiles").auto_shrink([false, false]).show(ui, |ui| {
        let dir = if env.rtl { Layout::right_to_left(Align::Min) } else { Layout::left_to_right(Align::Min) };
        for chunk in kinds.chunks(per_row) {
            ui.with_layout(dir, |ui| {
                for k in chunk {
                    tile(ui, st, env, theme, *k);
                    ui.add_space(TILE_GAP);
                }
            });
            ui.add_space(TILE_GAP);
        }
    });
}

fn tile(ui: &mut Ui, st: &mut GalleryState, env: &GalleryEnv, theme: Theme, kind: Kind) {
    let (rect, resp) = ui.allocate_exact_size(vec2(TILE_W, TILE_PREVIEW_H + TILE_NAME_H), Sense::click());
    let pal = Palette::of(theme);
    let selected = st.kind == kind;
    let visuals = ui.visuals();
    let edge = if selected {
        visuals.selection.stroke.color
    } else if resp.hovered() {
        visuals.widgets.hovered.bg_stroke.color
    } else {
        visuals.widgets.noninteractive.bg_stroke.color
    };
    let width = if selected { 2.0 } else { 1.0 };
    let painter = ui.painter_at(rect);
    painter.rect(rect, CornerRadius::same(8), rgb(pal.paper), egui::Stroke::new(width, edge), StrokeKind::Inside);
    let scene = st.tiles.entry((kind, env.rtl, theme == Theme::Dark)).or_insert_with(|| {
        let opts = Options { width: TILE_LAYOUT_W, theme, rtl: env.rtl, background: false, arabic_digits: false };
        layout(&kind.sample(env.rtl), &opts)
    });
    let pad = 8.0;
    let inner = egui::Rect::from_min_size(rect.min + vec2(pad, pad), vec2(TILE_W - 2.0 * pad, TILE_PREVIEW_H - pad));
    let scale = (inner.width() / scene.width).min(inner.height() / scene.height);
    let drawn = painter::size(scene, scale);
    let origin = pos2(inner.center().x - drawn.x / 2.0, inner.top());
    painter::paint(&painter.with_clip_rect(inner), origin, scale, scene);
    let name_rect = egui::Rect::from_min_size(rect.min + vec2(0.0, TILE_PREVIEW_H), vec2(TILE_W, TILE_NAME_H));
    painter.text(name_rect.center(), egui::Align2::CENTER_CENTER, kind.name(env.rtl), egui::FontId::proportional(12.0), visuals_text(ui));
    if resp.clicked() {
        st.kind = kind;
        st.width = 0.0;
        st.edit = None;
    }
}

fn visuals_text(ui: &Ui) -> Color32 {
    ui.visuals().text_color()
}

fn detail(ui: &mut Ui, st: &mut GalleryState, env: &GalleryEnv, w: &Words, result: &mut Option<Payload>) {
    let kind = st.kind;
    ui.label(RichText::new(kind.name(env.rtl)).strong().size(16.0));
    ui.add_space(4.0);
    let theme = st.theme.unwrap_or(if env.dark { Theme::Dark } else { Theme::Light });
    ui.horizontal(|ui| {
        ui.label(w.width);
        let mut wv = st.frame_width();
        if ui.add(egui::Slider::new(&mut wv, 200.0..=900.0).integer()).changed() {
            st.width = wv;
        }
        if ui.selectable_label(theme == Theme::Light, w.theme_light).clicked() {
            st.theme = Some(Theme::Light);
        }
        if ui.selectable_label(theme == Theme::Dark, w.theme_dark).clicked() {
            st.theme = Some(Theme::Dark);
        }
    });
    ui.add_space(6.0);
    let frame_w = st.frame_width();
    let opts = Options { width: frame_w, theme, rtl: env.rtl, background: false, arabic_digits: false };
    let info = Infographic::from_data(kind, st.data_mut(env.rtl));
    st.invalid = info.is_err();
    if let Ok(info) = &info {
        st.last_good = Some(layout(info, &opts));
    }
    let preview_h = 240.0;
    if let Some(scene) = &st.last_good {
        let pal = Palette::of(theme);
        let avail_w = ui.available_width();
        let scale = (avail_w / (scene.width + 24.0)).min(1.0).min(preview_h / (scene.height + 24.0)).max(0.2);
        let sz = painter::size(scene, scale) + vec2(24.0 * scale, 24.0 * scale);
        let (rect, _) = ui.allocate_exact_size(vec2(avail_w, preview_h.min(sz.y).max(40.0)), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect(rect, CornerRadius::same(8), rgb(pal.paper), egui::Stroke::new(1.0, rgb(pal.line)), StrokeKind::Inside);
        let drawn = painter::size(scene, scale);
        let origin = pos2(rect.center().x - drawn.x / 2.0, rect.top() + 12.0 * scale);
        painter::paint(&p, origin, scale, scene);
        for warn in &scene.warnings {
            let msg = match warn.code {
                "text_cut" => w.warning_cut,
                "too_many" => w.warning_many,
                "labels_mismatch" => w.warning_labels,
                _ => "",
            };
            if !msg.is_empty() {
                ui.colored_label(ui.visuals().warn_fg_color, msg);
            }
        }
    }
    if st.invalid {
        ui.colored_label(ui.visuals().error_fg_color, w.invalid);
    }
    ui.add_space(6.0);
    let insert = ui.add_enabled(!st.invalid, egui::Button::new(RichText::new(w.insert).strong()));
    if insert.clicked() {
        if let Ok(info) = &info {
            *result = Some(Payload::new(info, &opts));
        }
    }
    ui.add_space(8.0);
    ui.label(RichText::new(w.edit_data).strong());
    egui::ScrollArea::vertical().id_salt("waraq-infographics/data").auto_shrink([false, false]).show(ui, |ui| editor_ui(ui, st, env, w));
}

fn editor_ui(ui: &mut Ui, st: &mut GalleryState, env: &GalleryEnv, w: &Words) {
    let kind = st.kind;
    let rtl = env.rtl;
    let sch = editor::schema(kind);
    let mut data = st.data_mut(rtl).clone();
    let mut edit = st.edit.take();
    let mut op: Option<RowOp> = None;
    let field_w = (ui.available_width() - 150.0).max(80.0);
    for f in sch.fields {
        ui.horizontal(|ui| {
            ui.label(f.label(rtl));
            let id = ui.make_persistent_id((kind.id(), "field", f.key));
            let cur = editor::field_text(&data, f);
            if let Some(t) = cell(ui, &mut edit, id, &cur, field_w, f.kind, rtl) {
                editor::set_field(&mut data, f, &t);
            }
        });
    }
    for (ti, t) in sch.tables.iter().enumerate() {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.label(rtl)).strong());
            let n = editor::row_count(&data, t);
            if ui.add_enabled(n < t.max, egui::Button::new(w.add_row)).clicked() {
                op = Some(RowOp::Add(ti));
            }
        });
        let n = editor::row_count(&data, t);
        let per_col = ((ui.available_width() - 110.0) / t.cols.len().max(1) as f32).clamp(60.0, 220.0);
        egui::Grid::new(ui.make_persistent_id((kind.id(), "grid", t.key))).num_columns(t.cols.len() + 2).spacing([6.0, 4.0]).show(ui, |ui| {
            ui.label("");
            for c in t.cols {
                ui.label(RichText::new(c.label(rtl)).weak());
            }
            ui.label("");
            ui.end_row();
            for r in 0..n {
                ui.label(RichText::new(format!("{}", r + 1)).weak());
                for (ci, c) in t.cols.iter().enumerate() {
                    let id = ui.make_persistent_id((kind.id(), t.key, r, ci));
                    let cur = editor::cell_text(&data, t, r, ci);
                    if let Some(txt) = cell(ui, &mut edit, id, &cur, per_col, c.kind, rtl) {
                        editor::set_cell(&mut data, t, r, ci, &txt);
                    }
                }
                ui.horizontal(|ui| {
                    if ui.small_button("\u{2191}").on_hover_text(w.move_up).clicked() {
                        op = Some(RowOp::Move(ti, r, -1));
                    }
                    if ui.small_button("\u{2193}").on_hover_text(w.move_down).clicked() {
                        op = Some(RowOp::Move(ti, r, 1));
                    }
                    if ui.add_enabled(n > t.min, egui::Button::new("\u{2715}").small()).on_hover_text(w.delete_row).clicked() {
                        op = Some(RowOp::Delete(ti, r));
                    }
                });
                ui.end_row();
            }
        });
    }
    if let Some(o) = op {
        apply(&mut data, sch.tables, o);
        edit = None;
    }
    *st.data_mut(rtl) = data;
    st.edit = edit;
}

fn apply(data: &mut Value, tables: &[Table], op: RowOp) {
    match op {
        RowOp::Add(t) => {
            editor::add_row(data, &tables[t]);
        }
        RowOp::Delete(t, r) => {
            editor::delete_row(data, &tables[t], r);
        }
        RowOp::Move(t, r, d) => {
            editor::move_row(data, &tables[t], r, d);
        }
    }
}

/// One editable cell. Returns the new text when the user changed it.
fn cell(ui: &mut Ui, edit: &mut Option<(Id, String)>, id: Id, current: &str, width: f32, kind: ColKind, rtl: bool) -> Option<String> {
    match kind {
        ColKind::Bool => {
            let mut on = current == "1";
            if ui.checkbox(&mut on, "").changed() {
                return Some(if on { "1" } else { "0" }.to_string());
            }
            None
        }
        ColKind::Tone => {
            let mut options: Vec<&str> = vec![""];
            options.extend(TONES);
            choice(ui, current, &options, |t| editor::tone_name(t, rtl).to_string(), width)
        }
        ColKind::Status(list) => choice(ui, current, list, |t| editor::status_name(t, rtl).to_string(), width),
        _ => {
            let mut text = match edit {
                Some((eid, s)) if *eid == id => s.clone(),
                _ => current.to_string(),
            };
            let resp = ui.add(egui::TextEdit::singleline(&mut text).id(id).desired_width(width));
            let changed = resp.changed();
            if resp.has_focus() {
                *edit = Some((id, text.clone()));
            } else if matches!(edit, Some((eid, _)) if *eid == id) {
                *edit = None;
            }
            if changed { Some(text) } else { None }
        }
    }
}

/// A fixed-choice cell: a button that steps through the options (shift = backwards).
fn choice(ui: &mut Ui, current: &str, options: &[&str], name: impl Fn(&str) -> String, width: f32) -> Option<String> {
    let idx = options.iter().position(|o| *o == current).unwrap_or(0);
    let label = if options.contains(&current) { name(current) } else { current.to_string() };
    let resp = ui.add_sized(vec2(width.min(110.0), 20.0), egui::Button::new(label));
    if resp.clicked() && !options.is_empty() {
        let back = ui.input(|i| i.modifiers.shift);
        let n = options.len();
        let next = if back { (idx + n - 1) % n } else { (idx + 1) % n };
        return Some(options[next].to_string());
    }
    None
}
