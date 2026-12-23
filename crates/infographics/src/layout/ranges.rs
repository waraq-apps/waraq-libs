//! Range types: range chart (bars between dates), waterfall, range dots.

use super::{B, Mark};
use crate::model::{GanttRange, RangeDots, Waterfall};
use crate::palette::Rgb;
use crate::scene::Stroke;
use crate::strings;
use crate::text;

// ---------------------------------------------------------------------------------------------
// Dates (ISO `YYYY-MM-DD`, proleptic Gregorian, as a day count since 1970-01-01)
// ---------------------------------------------------------------------------------------------

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// The day count of an ISO date, or `None` when it is empty or not a real date (1900 to 2200).
pub(super) fn parse_date(s: &str) -> Option<i64> {
    let mut it = s.trim().split('-');
    let (y, m, d) = (it.next()?, it.next()?, it.next()?);
    if it.next().is_some() || y.len() != 4 || m.len() > 2 || d.len() > 2 {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    if !(1900..=2200).contains(&y) || !(1..=12).contains(&m) || d < 1 {
        return None;
    }
    let z = days_from_civil(y, m, d);
    (civil_from_days(z) == (y, m, d)).then_some(z)
}

fn date_label(days: i64, rtl: bool) -> String {
    let (_, m, d) = civil_from_days(days);
    format!("{} {}", d, strings::words(rtl).months[(m - 1).clamp(0, 11) as usize])
}

fn is_blank(s: &Option<String>) -> bool {
    s.as_deref().map(|t| t.trim().is_empty()).unwrap_or(true)
}

// ---------------------------------------------------------------------------------------------
// Range chart
// ---------------------------------------------------------------------------------------------

/// A step between gridlines that keeps the labels apart.
fn tick_step(span: f64, wanted: f64, max_ticks: f64) -> f64 {
    let mut step = if wanted.is_finite() && wanted >= 1.0 {
        wanted.round()
    } else {
        let nice = [1.0, 2.0, 7.0, 14.0, 30.0, 61.0, 91.0, 183.0, 365.0, 730.0];
        nice.iter().copied().find(|s| span / s <= 7.0).unwrap_or(1825.0)
    };
    let mut guard = 0;
    while span / step > max_ticks && guard < 40 {
        step *= 2.0;
        guard += 1;
    }
    step
}

pub(super) fn gantt_range(b: &mut B, d: &GanttRange) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "gantt_range");
        return b.sp(30.0);
    }
    if n > 16 {
        b.warn("too_many", "gantt_range");
    }
    let words = strings::words(b.rtl);
    let rtl = b.rtl;
    let rows: Vec<(Option<i64>, Option<i64>)> =
        d.rows.iter().map(|r| (r.from.as_deref().and_then(parse_date), r.to.as_deref().and_then(parse_date))).collect();
    let bad = d.rows.iter().zip(rows.iter()).any(|(r, (f, t))| (!is_blank(&r.from) && f.is_none()) || (!is_blank(&r.to) && t.is_none()));
    if bad {
        b.warn("bad_date", "gantt_range");
    }
    let today = d.today.as_deref().and_then(parse_date);

    // The window: the given start and end, else the span of the data.
    let mut all: Vec<i64> = rows.iter().flat_map(|(f, t)| [*f, *t]).flatten().collect();
    all.extend(today);
    let (lo, hi) = match (parse_date(&d.start), parse_date(&d.end)) {
        (Some(a), Some(c)) if c > a => (a, c),
        _ => match (all.iter().min(), all.iter().max()) {
            (Some(&a), Some(&c)) if c > a => (a, c),
            (Some(&a), _) => (a, a + 30),
            _ => {
                b.warn("bad_date", "gantt_range");
                (0, 30)
            }
        },
    };
    let span = (hi - lo) as f64;
    let (lo_f, hi_f) = (lo as f64 - span * 0.03, hi as f64 + span * 0.03);

    let w = b.w;
    let labw = w * 0.34;
    let tx0 = labw + b.sp(8.0);
    let tw = (w - tx0 - b.sp(28.0)).max(b.sp(40.0));
    let px = |day: f64| -> f32 { tx0 + (((day - lo_f) / (hi_f - lo_f)) as f32) * tw };
    let px_clamped = |day: f64| -> f32 { px(day).clamp(tx0, tx0 + tw) };

    let ts_tick = b.ts(9.0, false, b.pal.mute).lines(1).center();
    let max_ticks = ((tw / b.sp(62.0)).floor() as f64).max(2.0);
    let step = tick_step(span, d.tick_days, max_ticks);
    let mut ticks: Vec<i64> = Vec::new();
    let mut t = lo as f64;
    while t <= hi as f64 && ticks.len() < 40 {
        ticks.push(t.round() as i64);
        t += step;
    }

    // Head: the dates.
    let head = b.sp(16.0);
    let y0 = head + b.sp(4.0);
    let pitch = b.sp(22.0);
    let bh = b.sp(12.0);
    let y_end = y0 + pitch * n as f32;
    b.begin("Grid");
    for &tk in &ticks {
        let x = px(tk as f64);
        let label = date_label(tk, rtl);
        let lw = (b.width_of(&label, &ts_tick) / 0.94 + 3.0).max(b.sp(30.0));
        b.text(x - lw / 2.0, 0.0, lw, head, &label, &ts_tick.middle());
        let c = b.pal.line;
        b.line(x, y0 - b.sp(2.0), x, y_end, Stroke::new(c, 1.0));
    }
    b.end();

    let soon = if d.soon_days.is_finite() && d.soon_days >= 1.0 { d.soon_days } else { 7.0 };
    let (mut u_done, mut u_plan, mut u_soon, mut u_over) = (false, false, false, false);
    let (mut u_diamond, mut u_ext) = (false, false);
    let paper = b.pal.paper;
    let mut diamond_c: Option<Rgb> = None;
    // Room for the status glyph in front of every row label.
    let gw = b.sp(14.0);
    let ts_lab = b.ts(10.0, false, b.pal.ink).lines(1).middle();
    let ts_note = b.ts(9.0, false, b.pal.mute).lines(1).middle();
    b.begin("Bars");
    for (i, r) in d.rows.iter().enumerate() {
        let y = y0 + pitch * i as f32;
        let yb = y + (pitch - bh) / 2.0;
        let yc = y + pitch / 2.0;
        let mut ts = ts_lab;
        if r.external {
            u_ext = true;
            ts = ts.italic();
            ts.color = b.pal.mute;
        }
        b.text(gw + b.sp(4.0), y, labw - gw - b.sp(4.0), pitch, &r.label, &ts);

        let (from, to) = rows[i];
        // The tone: the row's own, else from the state and the end date.
        let name = if !r.tone.trim().is_empty() {
            r.tone.trim().to_string()
        } else if r.done {
            u_done = true;
            "good".to_string()
        } else {
            match (to, today) {
                (Some(e), Some(td)) if e < td => {
                    u_over = true;
                    "bad".to_string()
                }
                (Some(e), Some(td)) if ((e - td) as f64) <= soon => {
                    u_soon = true;
                    "warn".to_string()
                }
                _ => {
                    u_plan = true;
                    "blue".to_string()
                }
            }
        };
        let c = b.pal.tone(&name);
        // The status is also a shape, so it does not rest on colour alone.
        match name.as_str() {
            "good" => b.shape_mark(gw / 2.0, yc, gw * 0.85, 0, c),
            "bad" => b.shape_mark(gw / 2.0, yc, gw * 0.85, 2, c),
            "warn" => b.shape_mark(gw / 2.0, yc, gw * 0.85, 1, c),
            _ => b.shape_mark(gw / 2.0, yc, gw * 0.85, 3, c),
        }
        match (from, to) {
            (Some(f), Some(e)) => {
                let (f, e) = if e < f { (e, f) } else { (f, e) };
                let (xf, xe) = (px(f as f64), px(e as f64));
                let (x1, x2) = (xf.clamp(tx0, tx0 + tw), xe.clamp(tx0, tx0 + tw));
                let bw = (x2 - x1).max(b.sp(4.0));
                b.rfill(x1, yb, bw, bh, c, bh / 2.0);
                let on = b.pal.on(c);
                if xf < tx0 {
                    let pts = vec![(x1 + b.sp(8.0), yb + b.sp(3.0)), (x1 + b.sp(4.0), yc), (x1 + b.sp(8.0), yb + bh - b.sp(3.0))];
                    b.poly(pts, on, false);
                }
                if xe > tx0 + tw {
                    let x = x1 + bw;
                    let pts = vec![(x - b.sp(8.0), yb + b.sp(3.0)), (x - b.sp(4.0), yc), (x - b.sp(8.0), yb + bh - b.sp(3.0))];
                    b.poly(pts, on, false);
                }
            }
            (None, Some(e)) => {
                u_diamond = true;
                diamond_c = Some(c);
                let cx = px_clamped(e as f64);
                let h = b.sp(7.0);
                let pts = vec![(cx, yb - b.sp(1.0)), (cx + h, yc), (cx, yb + bh + b.sp(1.0)), (cx - h, yc)];
                b.poly(pts, c, false);
            }
            (Some(f), None) => {
                // Only a start: an open bar up to today (or the end of the window).
                let x1 = px_clamped(f as f64);
                let stop = match today {
                    Some(td) if td > f => px_clamped(td as f64),
                    _ => (x1 + b.sp(40.0)).min(tx0 + tw),
                };
                let bw = (stop - x1).max(b.sp(8.0));
                let mute = b.pal.mute;
                b.rect(x1, yb, bw, bh, None, Some(Stroke::new(mute, 1.5)), bh / 2.0);
                let note = words.end_not_recorded;
                let nw = (b.width_of(note, &ts_note) / 0.94 + 3.0).max(b.sp(20.0));
                let gap = b.sp(6.0);
                // A paper patch keeps the gridlines from running through the words.
                let ph = b.sp(14.0);
                if x1 + bw + gap + nw <= w {
                    b.fill(x1 + bw + gap - 1.0, yc - ph / 2.0, nw + 2.0, ph, paper);
                    b.text(x1 + bw + gap, y, nw, pitch, note, &ts_note);
                } else if x1 - gap - nw >= tx0 {
                    b.fill(x1 - gap - nw - 1.0, yc - ph / 2.0, nw + 2.0, ph, paper);
                    b.text(x1 - gap - nw, y, nw, pitch, note, &ts_note.right());
                }
            }
            (None, None) => {}
        }
    }
    b.end();

    // Today.
    let mut y = y_end;
    if let Some(td) = today {
        let tdf = td as f64;
        if tdf >= lo_f && tdf <= hi_f {
            let x = px(tdf);
            let ink = b.pal.ink;
            b.line(x, y0 - b.sp(3.0), x, y_end + b.sp(2.0), Stroke::new(ink, 2.0));
            let ts = b.ts(9.0, true, b.pal.ink).lines(1).center().middle();
            let label = words.today;
            let lw = (b.width_of(label, &ts) / 0.94 + 6.0).max(b.sp(30.0));
            let lx = (x - lw / 2.0).clamp(0.0, (w - lw).max(0.0));
            b.text(lx, y_end + b.sp(3.0), lw, b.sp(14.0), label, &ts);
            y = y_end + b.sp(18.0);
        }
    }

    // What the colours and marks mean (only those used).
    let mut key: Vec<(Mark, String)> = Vec::new();
    if u_done {
        key.push((Mark::Shape(0, b.pal.good), words.done.to_string()));
    }
    if u_plan {
        key.push((Mark::Shape(3, b.pal.blue), words.planned.to_string()));
    }
    if u_soon {
        key.push((Mark::Shape(1, b.pal.warn), words.due_soon.to_string()));
    }
    if u_over {
        key.push((Mark::Shape(2, b.pal.bad), words.overdue.to_string()));
    }
    if u_diamond {
        key.push((Mark::Diamond(diamond_c.unwrap_or(b.pal.blue)), words.date_only.to_string()));
    }
    if u_ext {
        key.push((Mark::Italic, words.outside.to_string()));
    }
    if !key.is_empty() {
        y += b.sp(6.0);
        y += b.legend_marks(0.0, y, w, &key);
    }
    y
}

// ---------------------------------------------------------------------------------------------
// Waterfall
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum StepKind {
    Total,
    Sub,
    Delta,
}

struct Col {
    kind: StepKind,
    /// The level the column starts from (deltas) or `None` for a column standing on the base.
    from: Option<f64>,
    to: f64,
}

pub(super) fn waterfall(b: &mut B, d: &Waterfall) -> f32 {
    let n = d.steps.len();
    if n == 0 {
        b.warn("empty", "waterfall");
        return b.sp(30.0);
    }
    if n > 12 {
        b.warn("too_many", "waterfall");
    }
    let words = strings::words(b.rtl);
    let fin = |v: f64| if v.is_finite() { v } else { 0.0 };

    // The running levels.
    let mut cols: Vec<Col> = Vec::with_capacity(n);
    let mut run = 0.0f64;
    let mut mismatch = false;
    for s in &d.steps {
        let v = s.value.map(fin);
        let col = match s.kind.trim() {
            "total" => {
                let t = v.unwrap_or(run);
                Col { kind: StepKind::Total, from: None, to: t }
            }
            "subtotal" => {
                if let Some(v) = v {
                    if (v - run).abs() > 0.01 * run.abs().max(1.0) {
                        mismatch = true;
                    }
                }
                Col { kind: StepKind::Sub, from: None, to: run }
            }
            _ => {
                let a = run;
                Col { kind: StepKind::Delta, from: Some(a), to: a + v.unwrap_or(0.0) }
            }
        };
        run = col.to;
        cols.push(col);
    }
    if mismatch {
        b.warn("subtotal_mismatch", "waterfall");
    }

    // The scale.
    let mut lo_v = f64::INFINITY;
    let mut hi_v = f64::NEG_INFINITY;
    for c in &cols {
        for v in [c.to, c.from.unwrap_or(c.to)] {
            lo_v = lo_v.min(v);
            hi_v = hi_v.max(v);
        }
    }
    if let Some(t) = d.target.filter(|t| t.is_finite()) {
        lo_v = lo_v.min(t);
        hi_v = hi_v.max(t);
    }
    let (lo, hi) = if d.from_zero {
        (lo_v.min(0.0), hi_v.max(0.0))
    } else {
        let pad = ((hi_v - lo_v) * 0.08).max(1e-9);
        (lo_v - pad, hi_v)
    };
    let hi = if hi <= lo { lo + 1.0 } else { hi };

    let w = b.w;
    let lab_h = b.sp(16.0);
    let ch = b.sp(190.0);
    let ytop = lab_h;
    let yv = |v: f64| -> f32 { ytop + (((hi - v) / (hi - lo)) as f32).clamp(0.0, 1.0) * ch };
    let slot = w / n as f32;
    let cw = slot * 0.7;
    let base = if d.from_zero { 0.0 } else { lo };
    let y_base = yv(base);
    let unit = d.unit.trim();

    let ts_val = b.ts(10.0, true, b.pal.ink).lines(1).center().middle();
    let mut level_line: Vec<(f32, f64)> = Vec::new();
    b.begin("Columns");
    for (i, (c, s)) in cols.iter().zip(d.steps.iter()).enumerate() {
        let x = slot * i as f32 + (slot - cw) / 2.0;
        let (a, z) = (c.from.unwrap_or(base), c.to);
        let (top, bot) = (a.max(z), a.min(z));
        let up = z >= a;
        let color = if !s.tone.trim().is_empty() {
            b.pal.tone(s.tone.trim())
        } else {
            match c.kind {
                StepKind::Delta if up => b.pal.good,
                StepKind::Delta => b.pal.bad,
                _ => b.pal.blue,
            }
        };
        let (y1, y2) = (yv(top), yv(bot));
        b.fill(x, y1, cw, (y2 - y1).max(1.0), color);
        let shown = match c.kind {
            StepKind::Delta => {
                let v = z - a;
                format!("{}{}{}", if v > 0.0 { "+" } else { "" }, text::num(v), unit)
            }
            _ => format!("{}{}", text::num(z), unit),
        };
        let below = c.kind == StepKind::Delta && !up;
        let ly = if below { y2 + b.sp(1.0) } else { y1 - lab_h };
        b.text(slot * i as f32, ly, slot, lab_h, &shown, &ts_val);
        level_line.push((x + cw, z));
    }
    b.end();

    // Connectors from each column's end level to the next column.
    let lc = b.pal.line_strong;
    b.begin("Connectors");
    for i in 0..n.saturating_sub(1) {
        let (x1, lvl) = level_line[i];
        let x2 = slot * (i + 1) as f32 + (slot - cw) / 2.0;
        let y = yv(lvl);
        b.line(x1, y, x2, y, Stroke::new(lc, 1.0));
    }
    b.end();
    b.line(0.0, y_base, w, y_base, Stroke::new(lc, 1.0));

    // The target.
    if let Some(t) = d.target.filter(|t| t.is_finite()) {
        let y = yv(t);
        let mute = b.pal.mute;
        b.line(0.0, y, w, y, Stroke::dashed(mute, 1.2));
        let label = format!("{} {}{}", words.target, text::num(t), unit);
        let ts = b.ts(9.0, true, b.pal.mute).lines(1).middle();
        let tw = (b.width_of(&label, &ts) / 0.94 + 3.0).min(w);
        b.text(0.0, y - b.sp(14.0), tw, b.sp(14.0), &label, &ts);
    }

    // The step names.
    let ya = ytop + ch + lab_h + b.sp(4.0);
    let ts_name = b.ts(9.0, false, b.pal.mute).lines(2).center();
    let mut h_names = b.block_h(&ts_name, 1);
    for (i, s) in d.steps.iter().enumerate() {
        let lines = b.wrap(&s.label, &ts_name, slot - b.sp(4.0));
        h_names = h_names.max(b.block_h(&ts_name, lines.len()));
        b.text_lines(slot * i as f32 + b.sp(2.0), ya, slot - b.sp(4.0), b.block_h(&ts_name, lines.len()), &s.label, lines, &ts_name);
    }
    let mut y = ya + h_names;
    if !d.from_zero {
        y += b.sp(6.0);
        let ts = b.ts(9.0, false, b.pal.mute).lines(1);
        let note = format!("{} {}{}", words.scale_from, text::num(lo), unit);
        y += b.text(0.0, y, w, b.sp(14.0), &note, &ts);
    }
    y
}

// ---------------------------------------------------------------------------------------------
// Range dots
// ---------------------------------------------------------------------------------------------

/// The median of some numbers (the mean of the two middle ones for an even count).
fn median_of(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let k = s.len();
    Some(if k % 2 == 1 { s[k / 2] } else { (s[k / 2 - 1] + s[k / 2]) / 2.0 })
}

pub(super) fn range_dots(b: &mut B, d: &RangeDots) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "range_dots");
        return b.sp(30.0);
    }
    if n > 14 {
        b.warn("too_many", "range_dots");
    }
    let words = strings::words(b.rtl);
    let log = d.scale.trim() == "log";
    let vals: Vec<f64> = d.rows.iter().flat_map(|r| r.values.iter().copied()).filter(|v| v.is_finite()).collect();
    let vmin = vals.iter().copied().fold(f64::INFINITY, f64::min);
    let vmax = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (vmin, vmax) = if vals.is_empty() { (0.0, 100.0) } else { (vmin, vmax) };
    let mut lo: f64;
    let mut hi: f64;
    if log {
        if vals.iter().any(|v| *v <= 0.0) {
            b.warn("value_negative", "range_dots");
        }
        let pos_min = vals.iter().copied().filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min);
        lo = d.min.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(if pos_min.is_finite() { pos_min } else { 1.0 });
        hi = d.max.filter(|v| v.is_finite()).unwrap_or(vmax.max(lo));
        if hi <= lo {
            hi = lo * 10.0;
        }
    } else {
        lo = d.min.filter(|v| v.is_finite()).unwrap_or(vmin.min(0.0));
        hi = d.max.filter(|v| v.is_finite()).unwrap_or(vmax);
        if hi <= lo {
            hi = lo + 1.0;
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        lo = 0.0;
        hi = 100.0;
    }
    let frac = |v: f64| -> f32 {
        let f = if log { (v.max(lo).ln() - lo.ln()) / (hi.ln() - lo.ln()) } else { (v - lo) / (hi - lo) };
        if f.is_finite() { (f as f32).clamp(0.0, 1.0) } else { 0.0 }
    };

    let w = b.w;
    let ncols = d.rows.iter().map(|r| r.cols.len()).max().unwrap_or(0).min(3);
    let colw = b.sp(54.0);
    let labw = w * 0.30;
    let x0 = labw + b.sp(8.0);
    let plotw = (w - x0 - ncols as f32 * colw - b.sp(54.0)).max(b.sp(40.0));
    let x_of = |v: f64| -> f32 { x0 + frac(v) * plotw };

    let accent = b.pal.blue;
    let first = b.pal.mute;
    let ramp = |j: usize, k: usize| -> Rgb { if k <= 1 { accent } else { first.mix(accent, j as f32 / (k - 1) as f32) } };

    let mut y = 0.0f32;
    if !d.title.trim().is_empty() {
        y += super::bars::caption(b, y, &d.title);
    }
    if !d.legend.is_empty() {
        let m = d.legend.len();
        let items: Vec<(Rgb, String)> = d.legend.iter().enumerate().map(|(i, l)| (ramp(i, m), l.clone())).collect();
        let hl = d.rows.iter().find(|r| !r.tone.trim().is_empty()).map(|r| b.pal.tone(r.tone.trim()));
        let mut items = items;
        if let (Some(c), false) = (hl, d.highlight.trim().is_empty()) {
            items.push((c, d.highlight.clone()));
        }
        y += b.legend(0.0, y, w, &items) + b.sp(4.0);
    }
    // A given median wins; otherwise the median of every plotted dot, computed here.
    let given = d.median.filter(|m| m.is_finite());
    let med = given.or_else(|| if d.show_median { median_of(&vals) } else { None });
    if let Some(m) = med {
        let ts = b.ts(9.0, true, b.pal.ink).lines(1).center().middle();
        let name = if given.is_some() { words.median } else { words.median_all };
        let label = format!("{} {}", name, text::num(m));
        let lw = (b.width_of(&label, &ts) / 0.94 + 6.0).max(b.sp(40.0));
        let lx = (x_of(m) - lw / 2.0).clamp(0.0, (w - lw).max(0.0));
        b.text(lx, y, lw, b.sp(14.0), &label, &ts);
        y += b.sp(16.0);
    }
    if d.col_heads.iter().any(|h| !h.trim().is_empty()) {
        let ts_head = b.ts(9.0, true, b.pal.mute).lines(2).middle().right();
        for (j, h) in d.col_heads.iter().take(ncols).enumerate() {
            let x = w - (ncols - j) as f32 * colw;
            b.text(x, y, colw - b.sp(4.0), b.sp(24.0), h, &ts_head);
        }
        y += b.sp(26.0);
    }

    let pitch = b.sp(32.0);
    let y0 = y;
    let y_end = y0 + pitch * n as f32;
    let steps = if d.ticks.is_finite() && d.ticks >= 1.0 { (d.ticks.round() as usize).min(8) } else { 4 };
    let ts_tick = b.ts(9.0, false, b.pal.mute).lines(1).center().middle();
    let line = b.pal.line;
    b.begin("Grid");
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let v = if log { lo * (hi / lo).powf(t) } else { lo + (hi - lo) * t };
        let xv = x_of(v);
        b.line(xv, y0, xv, y_end, Stroke::new(line, 1.0));
        let label = text::num(v);
        let lw = (b.width_of(&label, &ts_tick) / 0.94 + 3.0).max(b.sp(24.0));
        b.text(xv - lw / 2.0, y_end + b.sp(2.0), lw, b.sp(14.0), &label, &ts_tick);
    }
    b.end();
    if let Some(m) = med {
        let ink = b.pal.ink;
        let x = x_of(m);
        b.line(x, y0 - b.sp(2.0), x, y_end + b.sp(1.0), Stroke::dashed(ink, 1.2));
    }

    let ts_lab = b.ts(10.0, true, b.pal.ink).lines(2).middle();
    let ts_end = b.ts(10.0, true, b.pal.ink).lines(1).middle();
    let ts_col = b.ts(10.0, false, b.pal.ink).lines(1).middle().right();
    let track = b.pal.line_strong.mix(b.pal.paper, 0.45);
    let paper = b.pal.paper;
    b.begin("Rows");
    for (i, r) in d.rows.iter().enumerate() {
        let y = y0 + pitch * i as f32;
        let yc = y + pitch / 2.0;
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        let pts: Vec<f64> = r.values.iter().copied().filter(|v| v.is_finite()).collect();
        if !pts.is_empty() {
            let xs: Vec<f32> = pts.iter().map(|v| x_of(*v)).collect();
            let (xmin, xmax) = (xs.iter().copied().fold(f32::INFINITY, f32::min), xs.iter().copied().fold(f32::NEG_INFINITY, f32::max));
            let lh = b.sp(3.0);
            b.fill(xmin, yc - lh / 2.0, (xmax - xmin).max(0.5), lh, track);
            let k = xs.len();
            for (j, x) in xs.iter().enumerate() {
                let last = j + 1 == k;
                let color = if last && !r.tone.trim().is_empty() { b.pal.tone(r.tone.trim()) } else { ramp(j, k) };
                let dia = if last { b.sp(11.0) } else { b.sp(9.0) };
                b.dot(*x, yc, dia, Some(color), Some(Stroke::new(paper, 1.5)));
            }
            if !r.end_label.trim().is_empty() {
                // A paper patch keeps the median line from running through the label.
                let lw = (b.width_of(&r.end_label, &ts_end) / 0.94 + 4.0).min(b.sp(44.0));
                b.fill(xmax + b.sp(10.0) - 1.0, yc - b.sp(7.0), lw + 2.0, b.sp(14.0), paper);
                b.text(xmax + b.sp(10.0), y, b.sp(44.0), pitch, &r.end_label, &ts_end);
            }
        }
        for (j, c) in r.cols.iter().take(ncols).enumerate() {
            let x = w - (ncols - j) as f32 * colw;
            b.text(x, y, colw - b.sp(4.0), pitch, c, &ts_col);
        }
    }
    b.end();
    y_end + b.sp(18.0)
}
