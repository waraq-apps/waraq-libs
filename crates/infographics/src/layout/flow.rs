//! Flow types: stage columns, timeline, tracker, step chain, dot row, team row.

use super::{B, LINE, Mark, Ts};
use crate::model::{Chain, DotRow, PersonRow, StageColumns, Timeline, Tracker};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;
use crate::text;

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

pub(super) fn stage_columns(b: &mut B, d: &StageColumns) -> f32 {
    let n = d.stages.len();
    if n == 0 {
        b.warn("empty", "stage_columns");
        return b.sp(40.0);
    }
    if n > 6 {
        b.warn("too_many", "stage_columns");
    }
    let w = b.w;
    let gap = b.sp(36.0);
    let cw = (w - gap * (n as f32 - 1.0)) / n as f32;
    let maxc = d.stages.iter().map(|s| s.count.max(0.0)).fold(0.0, f64::max).max(1e-9);
    let maxh = b.sp(130.0);
    let big = b.f(20.0);
    let count_h = big * LINE;
    let baseline = count_h + b.sp(4.0) + maxh;
    let ts_lab = bold(b, 11.0, b.pal.ink).center().lines(2);
    let mut label_h = 0.0f32;
    let mut label_lines = Vec::new();
    for s in &d.stages {
        let l = b.wrap(&s.label, &ts_lab, cw);
        label_h = label_h.max(b.block_h(&ts_lab, l.len()));
        label_lines.push(l);
    }
    let arrow_c = b.pal.line_strong.mix(b.pal.paper, 0.45);
    b.begin("Columns");
    for (i, s) in d.stages.iter().enumerate() {
        let h = ((s.count.max(0.0) / maxc) as f32 * maxh).max(b.sp(6.0));
        let x = i as f32 * (cw + gap);
        let fill = if i + 1 == n && n >= 3 { b.pal.good } else { b.pal.ramp(i, n.saturating_sub(1).max(2)) };
        b.begin(&format!("Stage {}", i + 1));
        b.fill(x, baseline - h, cw, h, fill);
        let ink = b.pal.ink;
        let tc = bold(b, 20.0, ink).center();
        b.text(x, baseline - h - count_h - b.sp(2.0), cw, count_h, &text::num(s.count), &tc);
        b.text_lines(x, baseline + b.sp(6.0), cw, label_h, &s.label, label_lines[i].clone(), &ts_lab);
        b.end();
    }
    for i in 0..(if d.plain { 0 } else { n.saturating_sub(1) }) {
        let prev = d.stages[i].count;
        let next = d.stages[i + 1].count;
        let pct = if prev > 0.0 { (next / prev * 100.0).round() as i64 } else { 0 };
        let gx = i as f32 * (cw + gap) + cw;
        let ay = baseline - b.sp(24.0);
        b.arrow(gx + b.sp(4.0), ay - b.sp(7.0), gap - b.sp(8.0), b.sp(14.0), arrow_c);
        let tp = bold(b, 10.0, b.pal.good).center();
        b.text(gx, ay - b.sp(7.0) - b.sp(16.0), gap, b.sp(14.0), &format!("{pct}%"), &tp);
    }
    b.end();
    let mut y = baseline + b.sp(6.0) + label_h + b.sp(14.0);
    if !d.left.is_empty() {
        let ts_l = b.ts(9.0, false, b.pal.mute).lines(3).center();
        let lw = cw + gap * 0.6;
        let mut hmax = 0.0f32;
        let mut prepared = Vec::new();
        for i in 0..n.saturating_sub(1) {
            if let Some(l) = d.left.get(i) {
                let count = l.count.unwrap_or_else(|| (d.stages[i].count - d.stages[i + 1].count).max(0.0));
                let full = format!("{} {}", text::num(count), l.text);
                let lines = b.wrap(&full, &ts_l, lw);
                hmax = hmax.max(b.block_h(&ts_l, lines.len()));
                prepared.push((i, full, lines));
            }
        }
        b.begin("Left at each step");
        for (i, full, lines) in prepared {
            let cx = i as f32 * (cw + gap) + cw + gap / 2.0;
            b.text_lines(cx - lw / 2.0, y, lw, hmax, &full, lines, &ts_l);
        }
        b.end();
        y += hmax;
    }
    y
}

pub(super) fn timeline(b: &mut B, d: &Timeline) -> f32 {
    let words = strings::words(b.rtl);
    if d.events.is_empty() {
        b.warn("empty", "timeline");
        return b.sp(60.0);
    }
    if d.events.len() > 12 {
        b.warn("too_many", "timeline");
    }
    let w = b.w;
    let span = if d.span_days > 0.0 { d.span_days } else { d.events.iter().map(|e| e.day).fold(1.0, f64::max) };
    let inset = b.sp(44.0);
    let aw = (w - 2.0 * inset).max(b.sp(40.0));
    let xof = |day: f64| -> f32 { inset + ((day / span) as f32).clamp(0.0, 1.0) * aw };
    let lbw = b.sp(104.0);
    let lvh = b.sp(44.0);
    let mut idx: Vec<usize> = (0..d.events.len()).collect();
    idx.sort_by(|a, c| d.events[*a].day.partial_cmp(&d.events[*c].day).unwrap_or(std::cmp::Ordering::Equal));
    // Levels on each side.
    let mut ends_up = [f32::MIN; 4];
    let mut ends_dn = [f32::MIN; 4];
    let mut placed: Vec<(usize, usize, f32)> = Vec::new(); // (event, level, label left)
    for &k in &idx {
        let e = &d.events[k];
        let x = xof(e.day);
        let left = (x - lbw / 2.0).clamp(0.0, (w - lbw).max(0.0));
        let ends = if e.done { &mut ends_up } else { &mut ends_dn };
        let mut lvl = ends.iter().position(|end| left >= *end + b.sp(4.0)).unwrap_or(usize::MAX);
        if lvl == usize::MAX {
            lvl = (0..4).min_by(|a, c| ends[*a].partial_cmp(&ends[*c]).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
        }
        ends[lvl] = left + lbw;
        placed.push((k, lvl, left));
    }
    let up_levels = placed.iter().filter(|p| d.events[p.0].done).map(|p| p.1 + 1).max().unwrap_or(0);
    let dn_levels = placed.iter().filter(|p| !d.events[p.0].done).map(|p| p.1 + 1).max().unwrap_or(0);
    let y_axis = up_levels as f32 * lvh + b.sp(24.0);
    let total_h = y_axis + b.sp(30.0) + dn_levels as f32 * lvh + b.sp(20.0);
    let line_c = b.pal.line_strong;
    b.begin("Axis");
    b.line(inset - b.sp(8.0), y_axis, w - inset + b.sp(8.0), y_axis, Stroke::new(line_c, 2.0));
    let ts_tick = b.ts(9.0, false, b.pal.mute).lines(1).center();
    for t in &d.ticks {
        let x = xof(t.day);
        b.line(x, y_axis - b.sp(4.0), x, y_axis + b.sp(4.0), Stroke::new(line_c, 1.5));
        b.text(x - b.sp(30.0), y_axis + b.sp(6.0), b.sp(60.0), b.sp(14.0), &t.label, &ts_tick);
    }
    b.end();
    let (good, blue, paper, ink, mute) = (b.pal.good, b.pal.blue, b.pal.paper, b.pal.ink, b.pal.mute);
    b.begin("Events");
    for (k, lvl, left) in placed {
        let e = &d.events[k];
        let x = xof(e.day);
        b.begin(&format!("Event {}", k + 1));
        let top = if e.done { y_axis - b.sp(14.0) - (lvl as f32 + 1.0) * lvh } else { y_axis + b.sp(30.0) + lvl as f32 * lvh };
        if e.done {
            b.line(x, y_axis - b.sp(5.0), x, top + lvh - b.sp(4.0), Stroke::new(line_c, 1.0));
        } else {
            b.line(x, y_axis + b.sp(5.0), x, top, Stroke::new(line_c, 1.0));
        }
        let d_sz = b.sp(11.0);
        if e.done {
            b.dot(x, y_axis, d_sz, Some(good), None);
        } else {
            b.dot(x, y_axis, d_sz, Some(paper), Some(Stroke::new(blue, 2.0)));
        }
        let ts_d = b.ts(9.0, false, mute).lines(1).center();
        let ts_n = bold(b, 10.0, ink).center();
        let mut ty = top;
        ty += b.text(left, ty, lbw, lvh, &e.label, &ts_d);
        ty += b.text(left, ty, lbw, lvh, &e.name, &ts_n);
        if !e.detail.is_empty() {
            b.text(left, ty, lbw, lvh, &e.detail, &ts_d);
        }
        b.end();
    }
    b.end();
    if let Some(t) = &d.today {
        let x = xof(t.day);
        let bad = b.pal.bad;
        b.begin("Today");
        b.line(x, 0.0, x, total_h - b.sp(16.0), Stroke::dashed(bad, 1.5));
        let label: &str = if t.label.is_empty() { words.today } else { t.label.as_str() };
        let tt = bold(b, 9.0, bad).center();
        b.text(x - b.sp(40.0), total_h - b.sp(15.0), b.sp(80.0), b.sp(14.0), label, &tt);
        b.end();
    }
    total_h
}

pub(super) fn state_glyph(b: &mut B, cx: f32, cy: f32, d: f32, state: &str) {
    let (good, bad, paper, strong) = (b.pal.good, b.pal.bad, b.pal.paper, b.pal.line_strong);
    // The same shapes every status uses: a tick in a disc, a cross in a disc, an empty ring.
    match state {
        "done" => b.shape_mark(cx, cy, d, 0, good),
        "block" => b.shape_mark(cx, cy, d, 2, bad),
        _ => b.dot(cx, cy, d, Some(paper), Some(Stroke::new(strong, 1.5))),
    }
}

pub(super) fn tracker(b: &mut B, d: &Tracker) -> f32 {
    let n = d.stages.len();
    if n == 0 || d.rows.is_empty() {
        b.warn("empty", "tracker");
        return b.sp(40.0);
    }
    if n > 6 || d.rows.len() > 8 {
        b.warn("too_many", "tracker");
    }
    let w = b.w;
    let labw = w * 0.22;
    let notew = w * 0.28;
    let x0 = labw + b.sp(8.0);
    let ax = (w - notew - b.sp(8.0) - x0).max(b.sp(40.0));
    let sc = ax / n as f32;
    let ts_head = bold(b, 9.0, b.pal.mute).center().lines(2).middle();
    let mut y = 0.0f32;
    let hh = b.sp(28.0);
    for (k, s) in d.stages.iter().enumerate() {
        b.text(x0 + k as f32 * sc, y, sc, hh, s, &ts_head);
    }
    y += hh;
    let pitch = b.sp(40.0);
    let dd = b.sp(20.0);
    let ts_lab = bold(b, 11.0, b.pal.ink).lines(2).middle();
    let ts_note = b.ts(10.0, false, b.pal.mute).lines(2).middle();
    let line_c = b.pal.line;
    b.begin("Rows");
    for r in &d.rows {
        let cy = y + pitch / 2.0;
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        if n > 1 {
            b.line(x0 + sc / 2.0, cy, x0 + sc * (n as f32 - 0.5), cy, Stroke::new(line_c, 2.0));
        }
        for k in 0..n {
            let st = r.states.get(k).map(String::as_str).unwrap_or("todo");
            state_glyph(b, x0 + sc * (k as f32 + 0.5), cy, dd, st);
        }
        b.text(x0 + ax + b.sp(8.0), y, notew, pitch, &r.note, &ts_note);
        y += pitch;
    }
    b.end();
    let words = strings::words(b.rtl);
    let key = vec![
        (Mark::Flow("done"), words.done.to_string()),
        (Mark::Flow("block"), words.blocked.to_string()),
        (Mark::Flow("todo"), words.todo.to_string()),
    ];
    y += b.sp(6.0);
    y + b.legend_marks(0.0, y, w, &key)
}

pub(super) fn chain(b: &mut B, d: &Chain) -> f32 {
    let words = strings::words(b.rtl);
    if d.items.is_empty() {
        b.warn("empty", "chain");
        return b.sp(40.0);
    }
    let w = b.w;
    let pad = b.sp(10.0);
    let dd = b.sp(20.0);
    let mut head_h = 0.0f32;
    let ts_title = bold(b, 10.0, b.pal.mute);
    if !d.title.trim().is_empty() {
        head_h = b.block_h(&ts_title, 1) + b.sp(8.0);
    }
    let ts_item = b.ts(12.0, false, b.pal.ink).lines(2).middle();
    let tx = pad + dd + b.sp(10.0);
    let tw = w - tx - pad;
    // Row heights follow the text: one line is tight, two lines get what they need.
    let rows: Vec<(Vec<String>, f32)> = d
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let label = if d.numbered { format!("{}. {}", i + 1, it.text) } else { it.text.clone() };
            let lines = b.wrap(&label, &ts_item, tw);
            let h = (b.block_h(&ts_item, lines.len()) + b.sp(8.0)).max(dd + b.sp(8.0));
            (lines, h)
        })
        .collect();
    let body_h: f32 = rows.iter().map(|r| r.1).sum();
    let card_h = pad + head_h + body_h + pad;
    b.begin("Chain");
    b.card(0.0, 0.0, w, card_h);
    let mut y = pad;
    if head_h > 0.0 {
        let t = if text::has_arabic(&d.title) { d.title.clone() } else { d.title.to_uppercase() };
        b.text(pad, y, w - 2.0 * pad, head_h, &t, &ts_title);
        y += head_h;
    }
    let line_c = b.pal.line_strong;
    let n = d.items.len();
    // Centres first, so each connector can run to the next glyph.
    let mut centres: Vec<f32> = Vec::with_capacity(n);
    let mut yy = y;
    for (_, h) in &rows {
        centres.push(yy + h / 2.0);
        yy += h;
    }
    for (i, ((lines, h), it)) in rows.into_iter().zip(d.items.iter()).enumerate() {
        let cy = centres[i];
        if i + 1 < n {
            let nc = centres[i + 1];
            b.line(pad + dd / 2.0, cy + dd / 2.0, pad + dd / 2.0, nc - dd / 2.0, Stroke::new(line_c, 1.5));
        }
        state_glyph(b, pad + dd / 2.0, cy, dd, &it.state);
        let label = if d.numbered { format!("{}. {}", i + 1, it.text) } else { it.text.clone() };
        b.text_lines(tx, y, tw, h, &label, lines, &ts_item);
        y += h;
    }
    b.end();
    let items = vec![
        (Mark::Flow("done"), words.done.to_string()),
        (Mark::Flow("block"), words.blocked.to_string()),
        (Mark::Flow("todo"), words.todo.to_string()),
    ];
    let lh = b.legend_marks(0.0, card_h + b.sp(8.0), w, &items);
    card_h + b.sp(8.0) + lh
}

pub(super) fn dot_row(b: &mut B, d: &DotRow) -> f32 {
    // Each group has its own colour AND its own shape.
    let mut dots: Vec<(usize, Rgb)> = Vec::new();
    let mut legend: Vec<(usize, Rgb, String)> = Vec::new();
    for (gi, g) in d.groups.iter().enumerate() {
        let c = b.tone_or(&g.tone, "blue");
        for _ in 0..g.count.min(300) {
            dots.push((gi, c));
        }
        legend.push((gi, c, format!("{} \u{b7} {}", g.label, g.count)));
    }
    if dots.is_empty() {
        b.warn("empty", "dot_row");
        return b.sp(40.0);
    }
    if dots.len() > 60 {
        b.warn("too_many", "dot_row");
    }
    let w = b.w;
    let dd = b.sp(22.0);
    let pitch = b.sp(32.0);
    let per = (((w + (pitch - dd)) / pitch).floor() as usize).max(1);
    b.begin("Dots");
    for (i, (gi, c)) in dots.iter().enumerate() {
        let (col, row) = (i % per, i / per);
        b.begin("Dot");
        b.shape_mark(col as f32 * pitch + dd / 2.0, row as f32 * pitch + dd / 2.0, dd, *gi, *c);
        b.end();
    }
    b.end();
    let rows = dots.len().div_ceil(per);
    let y = rows as f32 * pitch + b.sp(6.0);
    let key: Vec<(Mark, String)> = legend.into_iter().map(|(gi, c, l)| (Mark::Shape(gi, c), l)).collect();
    y + b.legend_marks(0.0, y, w, &key)
}

pub(super) fn person_row(b: &mut B, d: &PersonRow) -> f32 {
    let count = d.count.min(48) as usize;
    if count == 0 {
        b.warn("empty", "person_row");
        return b.sp(40.0);
    }
    if count > 12 {
        b.warn("too_many", "person_row");
    }
    if d.missing as usize > count {
        b.warn("value_clamped", "person_row missing");
    }
    // The labels must match the figures: none are dropped and none left without a name.
    if !d.labels.is_empty() && d.labels.len() != count {
        b.warn("labels_mismatch", "person_row");
    }
    let missing = (d.missing as usize).min(count);
    let w = b.w;
    let pitch = b.sp(80.0);
    let per = ((w / pitch).floor() as usize).max(1);
    let fig_h = b.sp(50.0);
    let ts_l = b.ts(10.0, false, b.pal.ink).lines(2).center();
    let label_h = b.block_h(&ts_l, 2);
    let row_h = fig_h + b.sp(6.0) + label_h + b.sp(10.0);
    let (blue, bad) = (b.pal.blue, b.pal.bad);
    b.begin("Team");
    for i in 0..count {
        let (col, row) = (i % per, i / per);
        let cx = col as f32 * pitch + pitch / 2.0;
        let top = row as f32 * row_h;
        let is_missing = i >= count - missing;
        b.begin(&format!("Person {}", i + 1));
        let head = b.sp(18.0);
        let (fill, stroke) = if is_missing { (None, Some(Stroke::dashed(bad, 1.5))) } else { (Some(blue), None) };
        b.ellipse(cx - head / 2.0, top, head, head, fill, stroke);
        let bw = b.sp(32.0);
        b.rect(cx - bw / 2.0, top + b.sp(21.0), bw, fig_h - b.sp(21.0), fill, stroke, b.sp(13.0));
        if let Some(l) = d.labels.get(i) {
            b.text(cx - pitch / 2.0 + b.sp(3.0), top + fig_h + b.sp(6.0), pitch - b.sp(6.0), label_h, l, &ts_l);
        }
        b.end();
    }
    b.end();
    let rows = count.div_ceil(per);
    let mut h = rows as f32 * row_h - b.sp(10.0);
    // What the dashed red figures are.
    if missing > 0 {
        let words = strings::words(b.rtl);
        let key = vec![(Mark::Dot(blue), words.filled.to_string()), (Mark::Dashed(bad), words.vacant.to_string())];
        h += b.sp(10.0);
        h += b.legend_marks(0.0, h, w, &key);
    }
    h
}
