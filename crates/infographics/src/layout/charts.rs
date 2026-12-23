//! Chart types added in v0.3: clustered columns.

use super::{B, Ts};
use crate::model::ClusteredColumns;
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;

pub(super) fn clustered_columns(b: &mut B, d: &ClusteredColumns) -> f32 {
    if d.cats.is_empty() {
        b.warn("empty", "clustered_columns");
        return b.sp(60.0);
    }
    if d.cats.len() > 12 {
        b.warn("too_many", "clustered_columns");
    }
    let words = strings::words(b.rtl);
    let w = b.w;
    let tone_a = b.tone_or(d.tones.first().map(String::as_str).unwrap_or(""), "muted");
    let tone_b = b.tone_or(d.tones.get(1).map(String::as_str).unwrap_or(""), "blue");
    let mut y = 0.0f32;
    // What the columns show: the title, with the unit after it.
    let head = match (d.title.trim(), d.unit.trim()) {
        ("", "") => String::new(),
        (t, "") => t.to_string(),
        ("", u) => u.to_string(),
        (t, u) => format!("{t} ({u})"),
    };
    if !head.is_empty() {
        y += super::bars::caption(b, y, &head);
    }
    // Legend (series names), if given.
    let names: Vec<(Rgb, String)> = d
        .legend
        .iter()
        .take(2)
        .enumerate()
        .filter(|(_, n)| !n.trim().is_empty())
        .map(|(i, n)| (if i == 0 { tone_a } else { tone_b }, n.clone()))
        .collect();
    if !names.is_empty() {
        y += b.legend(0.0, y, w, &names) + b.sp(8.0);
    }
    let n = d.cats.len().min(24);
    let mut vmax = d.max.filter(|m| m.is_finite() && *m > 0.0).unwrap_or(0.0);
    if vmax <= 0.0 {
        for c in d.cats.iter().take(n) {
            for v in [c.a, c.b].into_iter().flatten() {
                if v.is_finite() {
                    vmax = vmax.max(v);
                }
            }
        }
    }
    if vmax <= 0.0 {
        vmax = 1.0;
    }
    let pitch = w / n as f32;
    let colw = (pitch * 0.36).min(b.sp(40.0));
    let gap = b.sp(4.0);
    let pairw = 2.0 * colw + gap;
    let ph = b.sp(170.0);
    let vts_size = {
        let longest = d
            .cats
            .iter()
            .take(n)
            .flat_map(|c| [c.a, c.b])
            .flatten()
            .map(|v| crate::text::num(v))
            .max_by_key(|t| t.chars().count())
            .unwrap_or_default();
        b.fit_size(&longest, 10.5, true, colw + gap)
    };
    let vts = Ts { size: vts_size, bold: true, italic: false, color: b.pal.ink, h: HAlign::Center, v: VAlign::Top, max_lines: 1 };
    let top = b.block_h(&vts, 1) + b.sp(4.0);
    let base_y = y + top + ph;
    b.begin("Columns");
    // Gridlines at a third, two thirds and the top of the scale.
    let line = b.pal.line;
    // Where the value labels sit: (left, right, top, bottom).
    let mut zones: Vec<(f32, f32, f32, f32)> = Vec::new();
    for (i, c) in d.cats.iter().take(n).enumerate() {
        let x0 = i as f32 * pitch + (pitch - pairw) / 2.0;
        for (k, val) in [c.a, c.b].into_iter().enumerate() {
            if let Some(v) = val.filter(|v| v.is_finite()) {
                let x = x0 + k as f32 * (colw + gap);
                let h = (ph * (v.max(0.0) / vmax) as f32).min(ph);
                let th = b.block_h(&vts, 1);
                let ty = base_y - h - th - b.sp(2.0);
                let tw = (b.width_of(&crate::text::num(v), &vts) / 0.94 + 4.0).min(colw + gap);
                let cx = x - gap / 2.0 + (colw + gap) / 2.0;
                zones.push((cx - tw / 2.0, cx + tw / 2.0, ty - b.sp(1.0), ty + th + b.sp(1.0)));
            }
        }
    }
    // A gridline stops where a label sits and leaves no short stub between two labels.
    let min_seg = b.sp(28.0);
    let margin = b.sp(5.0);
    for k in 1..=3 {
        let gy = base_y - ph * k as f32 / 3.0;
        let mut cuts: Vec<(f32, f32)> = zones.iter().filter(|z| gy >= z.2 && gy <= z.3).map(|z| (z.0 - margin, z.1 + margin)).collect();
        cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut x = 0.0f32;
        let mut segs: Vec<(f32, f32)> = Vec::new();
        for (l, r) in cuts {
            if l > x {
                segs.push((x, l));
            }
            x = x.max(r);
        }
        if x < w {
            segs.push((x, w));
        }
        for (l, r) in segs {
            if r - l >= min_seg {
                b.line(l, gy, r, gy, Stroke::new(line, 1.0));
            }
        }
    }
    let na_ts = Ts { size: b.f(9.0), bold: false, italic: false, color: b.pal.mute, h: HAlign::Center, v: VAlign::Top, max_lines: 1 };
    let cts = Ts { size: b.f(10.0), bold: false, italic: false, color: b.pal.mute, h: HAlign::Center, v: VAlign::Top, max_lines: 2 };
    let mut labels_h = 0.0f32;
    for (i, c) in d.cats.iter().take(n).enumerate() {
        let x0 = i as f32 * pitch + (pitch - pairw) / 2.0;
        for (k, (val, tone)) in [(c.a, tone_a), (c.b, tone_b)].into_iter().enumerate() {
            let x = x0 + k as f32 * (colw + gap);
            match val.filter(|v| v.is_finite()) {
                Some(v) => {
                    if v < 0.0 {
                        b.warn("value_negative", &c.label);
                    }
                    let h = (ph * (v.max(0.0) / vmax) as f32).min(ph);
                    b.rfill(x, base_y - h, colw, h, tone, b.sp(2.0));
                    let t = crate::text::num(v);
                    let tx = x - gap / 2.0;
                    let (th, ty) = (b.block_h(&vts, 1), base_y - h - b.block_h(&vts, 1) - b.sp(2.0));
                    // A paper patch keeps a gridline from running through the figure.
                    let pw = (b.width_of(&t, &vts) / 0.94 + 4.0).min(colw + gap);
                    let paper = b.pal.paper;
                    b.fill(tx + (colw + gap - pw) / 2.0, ty, pw, th, paper);
                    b.text(tx, ty, colw + gap, th, &t, &vts);
                }
                None => {
                    b.text(x - gap / 2.0, base_y - b.block_h(&na_ts, 1) - b.sp(2.0), colw + gap, b.block_h(&na_ts, 1), words.na, &na_ts);
                }
            }
        }
        let lh = b.measure(&c.label, &cts, pitch);
        labels_h = labels_h.max(lh);
        b.text(i as f32 * pitch, base_y + b.sp(6.0), pitch, lh, &c.label, &cts);
    }
    let axis = b.pal.line_strong;
    b.line(0.0, base_y, w, base_y, Stroke::new(axis, 1.2));
    b.end();
    base_y + b.sp(6.0) + labels_h + b.sp(2.0)
}

/// The quadrant of a point, in the order of the quadrant names: top left, top right, bottom left,
/// bottom right (x grows to the right, y grows upwards).
fn quadrant_of(p: &crate::model::PmPoint) -> usize {
    (if p.x >= 50.0 { 1 } else { 0 }) + (if p.y >= 50.0 { 0 } else { 2 })
}

/// A point without a tone takes the colour of its quadrant, and the quadrant's name is written
/// next to it in the list, so colour is never the only signal.
const QUADRANT_TONES: [&str; 4] = ["good", "blue", "sky", "muted"];

pub(super) fn priority_matrix(b: &mut B, d: &crate::model::PriorityMatrix) -> f32 {
    if d.points.is_empty() {
        b.warn("empty", "priority_matrix");
        return b.sp(60.0);
    }
    if d.points.len() > 14 {
        b.warn("too_many", "priority_matrix");
    }
    let words = strings::words(b.rtl);
    let pts: Vec<&crate::model::PmPoint> = d.points.iter().take(14).collect();
    let w = b.w;
    let (ink, mute, line) = (b.pal.ink, b.pal.mute, b.pal.line);
    let margin = b.sp(34.0);
    let s = (w * 0.56).min(b.sp(400.0));
    let ts_ax = Ts { size: b.f(10.0), bold: true, italic: false, color: ink, h: HAlign::Left, v: VAlign::Top, max_lines: 1 };
    let ts_lh = Ts { size: b.f(9.0), bold: false, italic: false, color: mute, h: HAlign::Left, v: VAlign::Top, max_lines: 1 };
    // Y axis title above the plot.
    let mut y0 = 0.0f32;
    if !d.y_label.trim().is_empty() {
        let h = b.block_h(&ts_ax, 1);
        b.text(0.0, 0.0, s + margin, h, &d.y_label, &ts_ax);
        y0 = h + b.sp(8.0);
    }
    let x0 = margin;
    b.begin("Plot");
    b.rect(x0, y0, s, s, Some(b.pal.paper), Some(Stroke::new(line, 1.0)), 0.0);
    let sl = b.pal.line_strong;
    b.line(x0 + s / 2.0, y0, x0 + s / 2.0, y0 + s, Stroke::new(sl, 1.0));
    b.line(x0, y0 + s / 2.0, x0 + s, y0 + s / 2.0, Stroke::new(sl, 1.0));
    // Quadrant names in the corners.
    let ts_q = Ts { size: b.f(9.0), bold: true, italic: false, color: mute, h: HAlign::Left, v: VAlign::Top, max_lines: 1 };
    let qh = b.block_h(&ts_q, 1);
    let qw = s / 2.0 - b.sp(12.0);
    let qs = [
        (x0 + b.sp(6.0), y0 + b.sp(5.0), HAlign::Left),
        (x0 + s / 2.0 + b.sp(6.0), y0 + b.sp(5.0), HAlign::Right),
        (x0 + b.sp(6.0), y0 + s - qh - b.sp(5.0), HAlign::Left),
        (x0 + s / 2.0 + b.sp(6.0), y0 + s - qh - b.sp(5.0), HAlign::Right),
    ];
    for (k, (qx, qy, ha)) in qs.iter().enumerate() {
        if let Some(name) = d.quadrants.get(k).filter(|q| !q.trim().is_empty()) {
            let t = if crate::text::has_arabic(name) { name.clone() } else { name.to_uppercase() };
            b.text(*qx, *qy, qw, qh, &t, &Ts { h: *ha, ..ts_q });
        }
    }
    // Low / high marks on the y axis (in the margin) and the x axis (under the plot).
    b.text(0.0, y0, margin - b.sp(4.0), b.block_h(&ts_lh, 1), words.high, &ts_lh);
    b.text(0.0, y0 + s - b.block_h(&ts_lh, 1), margin - b.sp(4.0), b.block_h(&ts_lh, 1), words.low, &ts_lh);
    let xh = b.block_h(&ts_lh, 1);
    b.text(x0, y0 + s + b.sp(4.0), s / 2.0, xh, words.low, &ts_lh);
    b.text(x0 + s / 2.0, y0 + s + b.sp(4.0), s / 2.0, xh, words.high, &Ts { h: HAlign::Right, ..ts_lh });
    let mut bottom = y0 + s + b.sp(4.0) + xh;
    if !d.x_label.trim().is_empty() {
        let h = b.block_h(&ts_ax, 1);
        b.text(x0, bottom + b.sp(2.0), s, h, &d.x_label, &Ts { h: HAlign::Center, ..ts_ax });
        bottom += b.sp(2.0) + h;
    }
    b.end();
    // Points: numbered circles, nudged apart.
    let r = b.sp(11.0);
    let mut pos: Vec<(f32, f32)> = Vec::new();
    for p in &pts {
        let (px, py) = (p.x.clamp(0.0, 100.0) as f32, p.y.clamp(0.0, 100.0) as f32);
        if p.x < 0.0 || p.x > 100.0 || p.y < 0.0 || p.y > 100.0 {
            b.warn("value_clamped", &p.label);
        }
        pos.push((x0 + s * px / 100.0, y0 + s * (1.0 - py / 100.0)));
    }
    for _ in 0..3 {
        for i in 0..pos.len() {
            for j in 0..i {
                let (dx, dy) = (pos[i].0 - pos[j].0, pos[i].1 - pos[j].1);
                if dx.abs() < 2.0 * r && dy.abs() < 2.0 * r && (dx * dx + dy * dy).sqrt() < 2.0 * r {
                    if dx.abs() >= dy.abs() {
                        pos[i].0 += if dx >= 0.0 { r } else { -r };
                    } else {
                        pos[i].1 += if dy >= 0.0 { r } else { -r };
                    }
                    pos[i].0 = pos[i].0.clamp(x0 + r, x0 + s - r);
                    pos[i].1 = pos[i].1.clamp(y0 + r, y0 + s - r);
                }
            }
        }
    }
    let ts_n = Ts { size: b.f(10.0), bold: true, italic: false, color: ink, h: HAlign::Center, v: VAlign::Top, max_lines: 1 };
    b.begin("Points");
    for (i, p) in pts.iter().enumerate() {
        let tone = b.tone_or(&p.tone, QUADRANT_TONES[quadrant_of(p)]);
        let on = b.pal.on(tone);
        let (cx, cy) = pos[i];
        let num = if p.n == 0 { i as u32 + 1 } else { p.n };
        b.dot(cx, cy, 2.0 * r, Some(tone), Some(Stroke::new(b.pal.paper, 1.5)));
        let tsn = Ts { color: on, ..ts_n };
        let h = b.block_h(&tsn, 1);
        b.text(cx - r, cy - h / 2.0, 2.0 * r, h, &num.to_string(), &tsn);
    }
    b.end();
    // Legend: one line per point.
    let lx = x0 + s + b.sp(26.0);
    let lw = w - lx;
    let ts_l = b.ts(11.0, false, ink).lines(1);
    let ts_s = b.ts(9.0, false, mute).lines(1);
    let mut ly = y0;
    let sm = b.sp(9.0);
    b.begin("Legend");
    for (i, p) in pts.iter().enumerate() {
        let tone = b.tone_or(&p.tone, QUADRANT_TONES[quadrant_of(p)]);
        let on = b.pal.on(tone);
        let num = if p.n == 0 { i as u32 + 1 } else { p.n };
        let rr = b.sp(9.0);
        b.dot(lx + rr, ly + rr + b.sp(1.0), 2.0 * rr, Some(tone), None);
        let tsn = Ts { size: b.f(9.0), color: on, ..ts_n };
        let h = b.block_h(&tsn, 1);
        b.text(lx, ly + rr + b.sp(1.0) - h / 2.0, 2.0 * rr, h, &num.to_string(), &tsn);
        let tx = lx + 2.0 * rr + sm;
        let th = b.block_h(&ts_l, 1);
        b.text(tx, ly, lw - (tx - lx), th, &p.label, &ts_l);
        let qi = quadrant_of(p);
        if let Some(q) = d.quadrants.get(qi).filter(|q| !q.trim().is_empty()) {
            b.text(tx, ly + th, lw - (tx - lx), b.block_h(&ts_s, 1), q, &ts_s);
        }
        ly += (th + b.block_h(&ts_s, 1)).max(2.0 * rr) + b.sp(8.0);
    }
    b.end();
    bottom.max(ly - b.sp(8.0))
}
