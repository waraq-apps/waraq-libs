//! Pure layout: data in, [`Scene`] out. No drawing, no fonts, no I/O.
//!
//! Every type lays out left-to-right in logical coordinates with a [`B`] builder; `layout`
//! then mirrors the finished scene for Arabic.

mod bars;
mod blocks;
mod charts;
mod flow;
mod graphs;
mod grid;
mod lists;
mod numbers;
mod plans;
mod ranges;
mod tables;

use crate::kinds::Kind;
use crate::model::Infographic;
use crate::palette::{Palette, Rgb, Theme};
use crate::scene::{HAlign, Pt, Rect, Scene, Shape, Stroke, TextShape, VAlign, Warning};
use crate::text;

/// A legend mark: a dot, a ring or one of the status shapes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Mark {
    Dot(Rgb),
    Ring(Rgb),
    Shape(usize, Rgb),
    /// A short vertical bar: a plan or target marker.
    Tick(Rgb),
    /// The glyph a flow row draws for a state (`done`, `block`, `todo`).
    Flow(&'static str),
    /// The glyph a status row draws (`done`, `partly`, `none`).
    Status(&'static str),
    /// A diamond: a date with no start.
    Diamond(Rgb),
    /// A dashed outline: something missing or vacant.
    Dashed(Rgb),
    /// A word set the way a row label of an outside party is set (italic, muted).
    Italic,
}

/// How to lay an infographic out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Frame width in points. Height follows from the content.
    pub width: f32,
    pub theme: Theme,
    /// Arabic: mirror everything and use right-to-left text.
    pub rtl: bool,
    /// Draw a paper-coloured card behind the infographic (default: transparent frame).
    pub background: bool,
    /// Show digits as Arabic-Indic (٠-٩).
    pub arabic_digits: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { width: 720.0, theme: Theme::Light, rtl: false, background: false, arabic_digits: false }
    }
}

/// The design width every size is defined at.
pub const DESIGN_WIDTH: f32 = 720.0;
/// Line height as a factor of the text size.
pub const LINE: f32 = 1.32;
/// Smallest text size in points.
pub const MIN_TEXT: f32 = 9.0;

/// Text style for [`B::text`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ts {
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub color: Rgb,
    pub h: HAlign,
    pub v: VAlign,
    pub max_lines: usize,
}

impl Ts {
    pub fn center(mut self) -> Ts {
        self.h = HAlign::Center;
        self
    }
    pub fn right(mut self) -> Ts {
        self.h = HAlign::Right;
        self
    }
    pub fn middle(mut self) -> Ts {
        self.v = VAlign::Middle;
        self
    }
    pub fn lines(mut self, n: usize) -> Ts {
        self.max_lines = n;
        self
    }
    pub fn italic(mut self) -> Ts {
        self.italic = true;
        self
    }
    pub fn with_size(mut self, size: f32) -> Ts {
        self.size = size;
        self
    }
}

/// The layout builder.
pub(crate) struct B {
    pub w: f32,
    pub s: f32,
    fsc: f32,
    pub pal: Palette,
    pub rtl: bool,
    ar_digits: bool,
    root: Vec<Shape>,
    stack: Vec<(String, Vec<Shape>)>,
    pub warns: Vec<Warning>,
}

impl B {
    /// `w` is the width the content gets; sizes scale with `frame`, the width of the whole picture.
    fn new(w: f32, frame: f32, o: &Options) -> B {
        let s = frame / DESIGN_WIDTH;
        B {
            w,
            s,
            fsc: s.clamp(0.85, 1.5),
            pal: Palette::of(o.theme),
            rtl: o.rtl,
            ar_digits: o.arabic_digits && o.rtl,
            root: Vec::new(),
            stack: Vec::new(),
            warns: Vec::new(),
        }
    }

    /// A length scaled with the frame width.
    pub fn sp(&self, v: f32) -> f32 {
        v * self.s
    }

    /// A text size scaled with the frame width (clamped), never below 9 pt.
    pub fn f(&self, base: f32) -> f32 {
        (base * self.fsc).max(MIN_TEXT)
    }

    /// A text style.
    pub fn ts(&self, base: f32, bold: bool, color: Rgb) -> Ts {
        Ts { size: self.f(base), bold, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 2 }
    }

    /// A tone, or `default` when the data leaves it empty.
    pub fn tone_or(&self, tone: &str, default: &str) -> Rgb {
        if tone.trim().is_empty() { self.pal.tone(default) } else { self.pal.tone(tone.trim()) }
    }

    /// The soft secondary text colour on a filled card.
    pub fn on_soft(&self, fill: Rgb) -> Rgb {
        let on = self.pal.on(fill);
        let soft = fill.mix(on, 0.85);
        if soft.contrast(fill) >= 4.5 { soft } else { on }
    }

    pub fn warn(&mut self, code: &'static str, detail: &str) {
        self.warns.push(Warning { code, detail: detail.to_string() });
    }

    fn push(&mut self, sh: Shape) {
        match self.stack.last_mut() {
            Some((_, v)) => v.push(sh),
            None => self.root.push(sh),
        }
    }

    /// Starts a named group.
    pub fn begin(&mut self, name: &str) {
        self.stack.push((name.to_string(), Vec::new()));
    }

    /// Ends the current group.
    pub fn end(&mut self) {
        if let Some((name, children)) = self.stack.pop() {
            if !children.is_empty() {
                self.push(Shape::Group { name, children });
            }
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgb>, stroke: Option<Stroke>, radius: f32) {
        self.push(Shape::Rect { r: Rect::new(x, y, w.max(0.0), h.max(0.0)), radius, fill, stroke });
    }

    /// A filled rectangle.
    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        self.rect(x, y, w, h, Some(c), None, 0.0);
    }

    /// A rounded filled rectangle.
    pub fn rfill(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, radius: f32) {
        self.rect(x, y, w, h, Some(c), None, radius);
    }

    /// A card: paper with a hairline edge.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (paper, line) = (self.pal.paper, self.pal.line);
        let r = self.sp(8.0);
        self.rect(x, y, w, h, Some(paper), Some(Stroke::new(line, 1.0)), r);
    }

    pub fn ellipse(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgb>, stroke: Option<Stroke>) {
        self.push(Shape::Ellipse { r: Rect::new(x, y, w, h), fill, stroke });
    }

    /// A circle by its centre.
    pub fn dot(&mut self, cx: f32, cy: f32, d: f32, fill: Option<Rgb>, stroke: Option<Stroke>) {
        self.ellipse(cx - d / 2.0, cy - d / 2.0, d, d, fill, stroke);
    }

    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, stroke: Stroke) {
        self.push(Shape::Line { a: (x1, y1), b: (x2, y2), stroke });
    }

    /// A hairline across `x..x+w`.
    pub fn hair(&mut self, x: f32, y: f32, w: f32) {
        let c = self.pal.line;
        self.line(x, y, x + w, y, Stroke::new(c, 1.0));
    }

    /// A closed filled polygon.
    pub fn poly(&mut self, pts: Vec<Pt>, fill: Rgb, keep: bool) {
        self.push(Shape::Poly { pts, closed: true, fill: Some(fill), stroke: None, keep });
    }

    /// An open polyline (tick marks and the like).
    pub fn polyline(&mut self, pts: Vec<Pt>, stroke: Stroke, keep: bool) {
        self.push(Shape::Poly { pts, closed: false, fill: None, stroke: Some(stroke), keep });
    }

    /// A tick mark centred at (cx, cy) with half-size `r`.
    pub fn tick(&mut self, cx: f32, cy: f32, r: f32, color: Rgb) {
        let pts = vec![(cx - r * 0.55, cy + r * 0.02), (cx - r * 0.12, cy + r * 0.45), (cx + r * 0.6, cy - r * 0.4)];
        self.polyline(pts, Stroke::new(color, (r * 0.28).max(1.2)), true);
    }

    /// A right-pointing arrow (block arrow) in a box; mirroring points it left.
    pub fn arrow(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        let neck = h * 0.5;
        let head = (w * 0.45).min(h);
        let (t, bt) = (y + (h - neck) / 2.0, y + (h + neck) / 2.0);
        let pts = vec![(x, t), (x + w - head, t), (x + w - head, y), (x + w, y + h / 2.0), (x + w - head, y + h), (x + w - head, bt), (x, bt)];
        self.poly(pts, c, false);
    }

    /// Replaces digits when the Arabic-Indic option is on.
    fn loc(&self, s: &str) -> String {
        let t = if self.ar_digits { text::arabic_digits(s) } else { s.to_string() };
        if self.rtl { text::isolate_numbers(&t) } else { t }
    }

    /// Breaks `s` into lines for width `w` (with digit localisation).
    pub fn wrap(&mut self, s: &str, ts: &Ts, w: f32) -> Vec<String> {
        let s = self.loc(s);
        let (lines, cut) = text::wrap(&s, ts.size, ts.bold, w, ts.max_lines);
        if cut {
            self.warn("text_cut", &s);
        }
        lines
    }

    /// The height of a block of `n` lines.
    pub fn block_h(&self, ts: &Ts, n: usize) -> f32 {
        ts.size * LINE * n as f32
    }

    /// Estimated width of `s` for this style.
    pub fn width_of(&self, s: &str, ts: &Ts) -> f32 {
        text::width(&self.loc(s), ts.size, ts.bold)
    }

    /// Draws text in a box. Returns the height the lines take.
    pub fn text(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, ts: &Ts) -> f32 {
        let lines = self.wrap(s, ts, w);
        self.text_lines(x, y, w, h, s, lines, ts)
    }

    /// Draws already broken lines. Returns the height they take.
    #[allow(clippy::too_many_arguments)]
    pub fn text_lines(&mut self, x: f32, y: f32, w: f32, h: f32, full: &str, lines: Vec<String>, ts: &Ts) -> f32 {
        let used = self.block_h(ts, lines.len());
        let text = if lines.iter().any(|l| l.ends_with('\u{2026}')) { lines.join(" ") } else { self.loc(full) };
        let (ty, th) = match ts.v {
            VAlign::Top => (y, used.max(h.min(used))),
            VAlign::Middle => (y + (h - used) / 2.0, used),
            VAlign::Bottom => (y + h - used, used),
        };
        self.push(Shape::Text(TextShape {
            rect: Rect::new(x, ty, w, th),
            text,
            lines,
            size: ts.size,
            line_height: ts.size * LINE,
            bold: ts.bold,
            italic: ts.italic && !self.rtl,
            color: ts.color,
            halign: ts.h,
            valign: VAlign::Top,
            rtl: false,
        }));
        used
    }

    /// Height that `s` would take in width `w`, without drawing.
    pub fn measure(&mut self, s: &str, ts: &Ts, w: f32) -> f32 {
        let lines = self.wrap(s, ts, w);
        self.block_h(ts, lines.len())
    }

    /// Shrinks a text size until `s` fits on one line of width `w` (not below 9 pt).
    pub fn fit_size(&self, s: &str, base: f32, bold: bool, w: f32) -> f32 {
        let mut size = self.f(base);
        let st = self.loc(s);
        while size > MIN_TEXT && text::width(&st, size, bold) > w * 0.96 {
            size -= 0.5;
        }
        size.max(MIN_TEXT)
    }

    /// A status mark whose shape differs from every other (colour never carries it alone):
    /// 0 tick in a disc, 1 half disc, 2 cross in a disc, 3 ring, 4 diamond, 5 square.
    pub fn shape_mark(&mut self, cx: f32, cy: f32, d: f32, idx: usize, c: Rgb) {
        let paper = self.pal.paper;
        match idx % 6 {
            0 => {
                self.dot(cx, cy, d, Some(c), None);
                let on = self.pal.on(c);
                self.tick(cx, cy, d * 0.42, on);
            }
            1 => {
                self.dot(cx, cy, d, Some(paper), Some(Stroke::new(c, 2.0)));
                let r = d / 2.0 - 1.0;
                let pts: Vec<(f32, f32)> = (0..=12)
                    .map(|k| {
                        let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 12.0;
                        (cx + r * a.cos(), cy + r * a.sin())
                    })
                    .collect();
                self.poly(pts, c, false);
            }
            2 => {
                self.dot(cx, cy, d, Some(c), None);
                let on = self.pal.on(c);
                let k = d * 0.22;
                self.line(cx - k, cy - k, cx + k, cy + k, Stroke::new(on, (d * 0.14).max(1.4)));
                self.line(cx - k, cy + k, cx + k, cy - k, Stroke::new(on, (d * 0.14).max(1.4)));
            }
            3 => {
                self.dot(cx, cy, d, Some(paper), Some(Stroke::new(c, 2.0)));
            }
            4 => {
                let h = d / 2.0;
                self.poly(vec![(cx, cy - h), (cx + h, cy), (cx, cy + h), (cx - h, cy)], c, false);
            }
            _ => {
                self.rfill(cx - d / 2.0, cy - d / 2.0, d, d, c, d * 0.18);
            }
        }
    }

    /// A flowing legend of `(colour, label)` swatches. Returns its height.
    pub fn legend(&mut self, x: f32, y: f32, w: f32, items: &[(Rgb, String)]) -> f32 {
        let marks: Vec<(Mark, String)> = items.iter().map(|(c, l)| (Mark::Dot(*c), l.clone())).collect();
        self.legend_marks(x, y, w, &marks)
    }

    /// A flowing legend whose marks may be dots, rings or shapes. Returns its height.
    pub fn legend_marks(&mut self, x: f32, y: f32, w: f32, items: &[(Mark, String)]) -> f32 {
        let ts = self.ts(10.0, false, self.pal.mute).lines(1);
        let row_h = self.sp(20.0).max(self.block_h(&ts, 1));
        let d = self.sp(10.0);
        let paper = self.pal.paper;
        let mut cx = 0.0f32;
        let mut cy = 0.0f32;
        for (mark, label) in items {
            let dm = if matches!(mark, Mark::Shape(..) | Mark::Flow(_) | Mark::Status(_) | Mark::Diamond(_) | Mark::Dashed(_) | Mark::Italic) {
                d * 1.5
            } else {
                d
            };
            let tw = (self.width_of(label, &ts) / 0.94 + 3.0).min(w - dm - 6.0);
            let iw = dm + self.sp(6.0) + tw + self.sp(16.0);
            if cx > 0.0 && cx + iw > w {
                cx = 0.0;
                cy += row_h;
            }
            let (mx, my) = (x + cx + dm / 2.0, y + cy + row_h / 2.0);
            match mark {
                Mark::Dot(c) => self.dot(mx, my, d, Some(*c), None),
                Mark::Ring(c) => self.dot(mx, my, d, Some(paper), Some(Stroke::new(*c, 2.0))),
                Mark::Shape(i, c) => self.shape_mark(mx, my, dm, *i, *c),
                Mark::Flow(s) => flow::state_glyph(self, mx, my, dm, s),
                Mark::Status(s) => lists::dot_glyph(self, mx, my, dm, s),
                Mark::Diamond(c) => self.shape_mark(mx, my, dm, 4, *c),
                Mark::Dashed(c) => self.dot(mx, my, dm * 0.85, None, Some(Stroke::dashed(*c, 1.5))),
                Mark::Italic => {
                    let mute = self.pal.mute;
                    // Arabic has no italic: the sample word is only muted.
                    let (word, ts) = (if self.rtl { "أب" } else { "Ab" }, self.ts(10.0, false, mute).lines(1).middle());
                    let ts = if self.rtl { ts } else { ts.italic() };
                    self.text(x + cx, y + cy, dm, row_h, word, &ts);
                }
                Mark::Tick(c) => self.line(mx, my - d * 0.7, mx, my + d * 0.7, Stroke::new(*c, 2.0)),
            }
            self.text(x + cx + dm + self.sp(6.0), y + cy, tw, row_h, label, &ts.middle());
            cx += iw;
        }
        cy + row_h
    }

    fn finish_shapes(self) -> (Vec<Shape>, Vec<Warning>) {
        (self.root, self.warns)
    }
}

fn collect_text(shapes: &[Shape], out: &mut Vec<String>) {
    for s in shapes {
        match s {
            Shape::Text(t) => {
                if !t.text.trim().is_empty() {
                    out.push(t.text.clone());
                }
            }
            Shape::Group { children, .. } => collect_text(children, out),
            _ => {}
        }
    }
}

/// Lays an infographic out.
pub fn layout(info: &Infographic, opts: &Options) -> Scene {
    let width = if opts.width.is_finite() { opts.width.clamp(80.0, 4000.0) } else { DESIGN_WIDTH };
    // An inner margin for every picture, so a stroke on an edge shape is never cut by the frame.
    let pad = if opts.background { 12.0 } else { 4.0 } * width / DESIGN_WIDTH;
    let inner = (width - 2.0 * pad).max(60.0);
    let mut b = B::new(inner, width, opts);
    let content_h = match info {
        Infographic::KpiCards(d) => numbers::kpi_cards(&mut b, d),
        Infographic::StatRows(d) => numbers::stat_rows(&mut b, d),
        Infographic::ProcessCards(d) => numbers::process_cards(&mut b, d),
        Infographic::ScenarioCards(d) => numbers::scenario_cards(&mut b, d),
        Infographic::QuarterTiles(d) => numbers::quarter_tiles(&mut b, d),
        Infographic::SplitBar(d) => bars::split_bar(&mut b, d),
        Infographic::HBars(d) => bars::h_bars(&mut b, d),
        Infographic::Stacked100(d) => bars::stacked_100(&mut b, d),
        Infographic::StackedCount(d) => bars::stacked_count(&mut b, d),
        Infographic::VarianceBars(d) => bars::variance_bars(&mut b, d),
        Infographic::Waterfall(d) => ranges::waterfall(&mut b, d),
        Infographic::RangeDots(d) => ranges::range_dots(&mut b, d),
        Infographic::GanttRange(d) => ranges::gantt_range(&mut b, d),
        Infographic::BulletBars(d) => bars::bullet_bars(&mut b, d),
        Infographic::ValueTarget(d) => bars::value_target(&mut b, d),
        Infographic::Waffle(d) => grid::waffle(&mut b, d),
        Infographic::Treemap(d) => grid::treemap(&mut b, d),
        Infographic::StageColumns(d) => flow::stage_columns(&mut b, d),
        Infographic::Timeline(d) => flow::timeline(&mut b, d),
        Infographic::Tracker(d) => flow::tracker(&mut b, d),
        Infographic::Chain(d) => flow::chain(&mut b, d),
        Infographic::DotRow(d) => flow::dot_row(&mut b, d),
        Infographic::PersonRow(d) => flow::person_row(&mut b, d),
        Infographic::StatusTable(d) => lists::status_table(&mut b, d),
        Infographic::StatusDots(d) => lists::status_dots(&mut b, d),
        Infographic::StatusPills(d) => lists::status_pills(&mut b, d),
        Infographic::NumberedPoints(d) => lists::numbered_points(&mut b, d),
        Infographic::Decisions(d) => lists::decisions(&mut b, d),
        Infographic::CalloutBand(d) => lists::callout_band(&mut b, d),
        Infographic::ClusteredColumns(d) => charts::clustered_columns(&mut b, d),
        Infographic::KvCards(d) => blocks::kv_cards(&mut b, d),
        Infographic::FlowRows(d) => blocks::flow_rows(&mut b, d),
        Infographic::StatementPanel(d) => blocks::statement_panel(&mut b, d),
        Infographic::WbsTree(d) => graphs::wbs_tree(&mut b, d),
        Infographic::HubSpoke(d) => graphs::hub_spoke(&mut b, d),
        Infographic::DotMatrix(d) => plans::dot_matrix(&mut b, d),
        Infographic::Roadmap(d) => plans::roadmap(&mut b, d),
        Infographic::HeatTable(d) => tables::heat_table(&mut b, d),
        Infographic::TierCards(d) => blocks::tier_cards(&mut b, d),
        Infographic::PriorityMatrix(d) => charts::priority_matrix(&mut b, d),
        Infographic::Table(d) => tables::table(&mut b, d),
    };
    let content_h = {
        let cav = info.caveat().trim().to_string();
        if cav.is_empty() {
            b.warn("no_caveat", "");
            content_h
        } else {
            let mute = b.pal.mute;
            let mut ts = b.ts(9.0, false, mute).lines(3);
            ts.italic = !opts.rtl;
            let w = b.w;
            let lines = b.wrap(&cav, &ts, w);
            let h = b.block_h(&ts, lines.len());
            let y = content_h + b.sp(10.0);
            b.text_lines(0.0, y, w, h, &cav, lines, &ts);
            y + h + b.sp(3.0)
        }
    };
    let kind: Kind = info.kind();
    let (mut shapes, warnings) = b.finish_shapes();

    let mut parts: Vec<String> = Vec::new();
    collect_text(&shapes, &mut parts);
    let mut alt = text::strip_isolates(&format!("{}: {}", kind.name(opts.rtl), parts.join(if opts.rtl { "، " } else { ", " })));
    if alt.chars().count() > 600 {
        alt = alt.chars().take(600).collect::<String>() + "\u{2026}";
    }

    let mut height = content_h.max(1.0);
    for s in shapes.iter_mut() {
        s.translate(pad, pad);
    }
    height += 2.0 * pad;
    if opts.background {
        let pal = Palette::of(opts.theme);
        shapes.insert(
            0,
            Shape::Rect {
                r: Rect::new(0.0, 0.0, width, height),
                radius: 8.0 * width / DESIGN_WIDTH,
                fill: Some(pal.paper),
                stroke: Some(Stroke::new(pal.line, 1.0)),
            },
        );
    }
    if opts.rtl {
        for s in shapes.iter_mut() {
            s.mirror(width);
        }
    }
    Scene { width, height, theme: opts.theme, rtl: opts.rtl, name: format!("Waraq infographic: {}", kind.id()), alt, shapes, warnings }
}
