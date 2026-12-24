//! Planning types: roadmap and dot matrix.

use super::{B, Ts};
use crate::model::{DotMatrix, Roadmap};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

pub(super) fn roadmap(b: &mut B, d: &Roadmap) -> f32 {
    if d.columns.is_empty() {
        b.warn("empty", "roadmap");
        return b.sp(60.0);
    }
    if d.columns.len() > 5 {
        b.warn("too_many", "roadmap");
    }
    let cols: Vec<&crate::model::RoadCol> = d.columns.iter().take(5).collect();
    let n = cols.len();
    let w = b.w;
    let gap = b.sp(16.0);
    let cw = (w - gap * (n as f32 - 1.0)) / n as f32;
    let defaults = ["blue", "good", "teal", "sky", "purple"];
    let ph = b.sp(30.0);
    let pad = b.sp(10.0);
    let ink = b.pal.ink;
    let ts_c = b.ts(11.0, false, ink).lines(4);
    for c in &cols {
        if c.cards.len() > 4 {
            b.warn("too_many", "roadmap cards");
        }
    }
    let rows = cols.iter().map(|c| c.cards.len().min(4)).max().unwrap_or(0);
    // Pills.
    for (i, c) in cols.iter().enumerate() {
        let tone = b.tone_or(&c.tone, defaults[i % defaults.len()]);
        let on = b.pal.on(tone);
        let x = i as f32 * (cw + gap);
        b.begin("Column head");
        b.rfill(x, 0.0, cw, ph, tone, ph / 2.0);
        let size = b.fit_size(&c.head, 11.0, true, cw - b.sp(20.0));
        let ts = Ts { size, bold: true, italic: false, color: on, h: HAlign::Center, v: VAlign::Top, max_lines: 1 };
        b.text(x + b.sp(10.0), (ph - b.block_h(&ts, 1)) / 2.0, cw - b.sp(20.0), b.block_h(&ts, 1), &c.head, &ts);
        b.end();
    }
    let mut y = ph + b.sp(12.0);
    for r in 0..rows {
        let mut meas: Vec<Option<Vec<String>>> = Vec::new();
        let mut rh = b.sp(72.0);
        for c in &cols {
            match c.cards.get(r) {
                Some(t) => {
                    let lines = b.wrap(t, &ts_c, cw - 2.0 * pad);
                    rh = rh.max(b.block_h(&ts_c, lines.len()) + 2.0 * pad);
                    meas.push(Some(lines));
                }
                None => meas.push(None),
            }
        }
        for (i, c) in cols.iter().enumerate() {
            if let Some(lines) = meas[i].take() {
                let x = i as f32 * (cw + gap);
                b.begin("Card");
                b.card(x, y, cw, rh);
                let h = b.block_h(&ts_c, lines.len());
                b.text_lines(x + pad, y + (rh - h) / 2.0, cw - 2.0 * pad, h, &c.cards[r], lines, &ts_c);
                b.end();
            }
        }
        y += rh + b.sp(10.0);
    }
    if rows > 0 { y - b.sp(10.0) } else { ph }
}

pub(super) fn dot_matrix(b: &mut B, d: &DotMatrix) -> f32 {
    if d.rows.is_empty() || d.columns.is_empty() {
        b.warn("empty", "dot_matrix");
        return b.sp(60.0);
    }
    if d.rows.len() > 12 || d.columns.len() > 8 {
        b.warn("too_many", "dot_matrix");
    }
    let rows: Vec<&crate::model::DmRow> = d.rows.iter().take(12).collect();
    let cols: Vec<&String> = d.columns.iter().take(8).collect();
    let nc = cols.len();
    let w = b.w;
    let lw = w * 0.30;
    let g = b.sp(12.0);
    let cell = b.sp(54.0).min((w - lw - 2.0 * g - w * 0.18) / nc as f32).max(b.sp(24.0));
    let tw = (w - lw - 2.0 * g - nc as f32 * cell).max(0.0);
    let (ink, mute) = (b.pal.ink, b.pal.mute);
    let ts_h = bold(b, 9.0, mute).lines(2).center();
    let ts_l = bold(b, 11.0, ink).lines(2);
    let ts_t = b.ts(10.0, false, mute).lines(2);
    let dx = lw + g;
    let mut hh = 0.0f32;
    let mut hm: Vec<Vec<String>> = Vec::new();
    for c in &cols {
        let lines = b.wrap(c, &ts_h, cell - b.sp(4.0));
        hh = hh.max(b.block_h(&ts_h, lines.len()));
        hm.push(lines);
    }
    for (i, c) in cols.iter().enumerate() {
        let x = dx + i as f32 * cell;
        let h = b.block_h(&ts_h, hm[i].len());
        b.text_lines(x + b.sp(2.0), hh - h, cell - b.sp(4.0), h, c, hm[i].clone(), &ts_h);
    }
    let mut y = hh + b.sp(6.0);
    b.hair(0.0, y, w);
    let dd = b.sp(15.0);
    let line = b.pal.line;
    for r in rows {
        let tone = b.tone_or(&r.tone, "blue");
        let on = b.pal.on(tone);
        let ll = b.wrap(&r.label, &ts_l, lw);
        let tl = if tw > 0.0 { b.wrap(&r.text, &ts_t, tw) } else { Vec::new() };
        let rh = (b.block_h(&ts_l, ll.len()).max(b.block_h(&ts_t, tl.len())) + b.sp(12.0)).max(b.sp(30.0));
        b.begin("Row");
        let lh = b.block_h(&ts_l, ll.len());
        b.text_lines(0.0, y + (rh - lh) / 2.0, lw, lh, &r.label, ll, &ts_l);
        for i in 0..nc {
            let (cx, cy) = (dx + i as f32 * cell + cell / 2.0, y + rh / 2.0);
            if r.flags.get(i).copied().unwrap_or(false) {
                b.dot(cx, cy, dd, Some(tone), None);
                b.tick(cx, cy, dd * 0.42, on);
            } else {
                b.line(cx - b.sp(4.0), cy, cx + b.sp(4.0), cy, Stroke::new(b.pal.muted, 2.0));
            }
        }
        if !tl.is_empty() {
            let th = b.block_h(&ts_t, tl.len());
            b.text_lines(dx + nc as f32 * cell + g, y + (rh - th) / 2.0, tw, th, &r.text, tl, &ts_t);
        }
        b.end();
        y += rh;
        b.line(0.0, y, w, y, Stroke::new(line, 1.0));
    }
    // Legend: what a dot and a dash mean.
    if d.legend.iter().any(|l| !l.trim().is_empty()) {
        y += b.sp(10.0);
        let ts = b.ts(10.0, false, mute).lines(1);
        let hl = b.block_h(&ts, 1);
        let mut x = 0.0f32;
        let blue = b.pal.blue;
        let on = b.pal.on(blue);
        let dm = b.sp(13.0);
        if let Some(l) = d.legend.first().filter(|l| !l.trim().is_empty()) {
            b.dot(x + dm / 2.0, y + hl / 2.0, dm, Some(blue), None);
            b.tick(x + dm / 2.0, y + hl / 2.0, dm * 0.42, on);
            let tw = b.width_of(l, &ts) / 0.94 + 3.0;
            b.text(x + dm + b.sp(6.0), y, tw, hl, l, &ts);
            x += dm + b.sp(6.0) + tw + b.sp(18.0);
        }
        if let Some(l) = d.legend.get(1).filter(|l| !l.trim().is_empty()) {
            let cy = y + hl / 2.0;
            b.line(x + b.sp(1.0), cy, x + dm - b.sp(1.0), cy, Stroke::new(b.pal.muted, 2.0));
            let tw = b.width_of(l, &ts) / 0.94 + 3.0;
            b.text(x + dm + b.sp(6.0), y, tw, hl, l, &ts);
        }
        y += hl;
    }
    y
}
