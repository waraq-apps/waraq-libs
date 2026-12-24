//! Table types: heat table and the general table.

use super::{B, Ts};
use crate::model::{DataTable, HeatTable};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;
use crate::text;

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

pub(super) fn heat_table(b: &mut B, d: &HeatTable) -> f32 {
    if d.rows.is_empty() || d.columns.is_empty() {
        b.warn("empty", "heat_table");
        return b.sp(60.0);
    }
    if d.rows.len() > 14 || d.columns.len() > 6 {
        b.warn("too_many", "heat_table");
    }
    let words = strings::words(b.rtl);
    let rows: Vec<&crate::model::HeatRow> = d.rows.iter().take(14).collect();
    let cols: Vec<&String> = d.columns.iter().take(6).collect();
    let nc = cols.len();
    let w = b.w;
    let lw = w * 0.34;
    let cw = (w - lw) / nc as f32;
    let (hi, lo) = (if d.hi.is_finite() { d.hi } else { 60.0 }, if d.lo.is_finite() { d.lo } else { 30.0 });
    let (inv_bg, inv_ink, ink, mute) = (b.pal.inv_bg, b.pal.inv_ink, b.pal.ink, b.pal.mute);
    let good = b.pal.good;
    let soft = b.pal.soft(good);
    let on_good = b.pal.on(good);
    let pitch = if rows.len() > 10 { b.sp(20.0) } else { b.sp(26.0) };
    // Header.
    let ts_h = bold(b, 10.0, inv_ink).lines(2).center();
    let mut heads: Vec<Vec<String>> = Vec::new();
    let mut hh = b.sp(30.0);
    for (i, c) in cols.iter().enumerate() {
        let label = match d.counts.get(i).filter(|n| n.is_finite() && **n >= 0.0) {
            Some(n) => format!("{} ({} = {})", c, words.n_label, text::num(*n)),
            None => c.to_string(),
        };
        let lines = b.wrap(&label, &ts_h, cw - b.sp(8.0));
        hh = hh.max(b.block_h(&ts_h, lines.len()) + b.sp(12.0));
        heads.push(lines);
    }
    b.begin("Header");
    b.rect(0.0, 0.0, w, hh, Some(inv_bg), None, 0.0);
    for (i, lines) in heads.into_iter().enumerate() {
        let h = b.block_h(&ts_h, lines.len());
        let label = cols[i].clone();
        b.text_lines(lw + i as f32 * cw + b.sp(4.0), (hh - h) / 2.0, cw - b.sp(8.0), h, &label, lines, &ts_h);
    }
    b.end();
    let ts_l = b.ts(11.0, false, ink).lines(1);
    let ts_v = bold(b, 11.0, ink).center();
    let ts_m = b.ts(10.0, false, mute).lines(1).center();
    let line = b.pal.line;
    let mut y = hh;
    for r in rows {
        b.begin("Row");
        let lh = b.block_h(&ts_l, 1);
        b.text(b.sp(6.0), y + (pitch - lh) / 2.0, lw - b.sp(12.0), lh, &r.label, &ts_l);
        for i in 0..nc {
            let x = lw + i as f32 * cw;
            match r.values.get(i).copied().flatten().filter(|v| v.is_finite()) {
                Some(v) => {
                    if v < 0.0 {
                        b.warn("value_negative", &r.label);
                    }
                    let v = v.clamp(0.0, 100.0);
                    let t = format!("{}%", text::num(v));
                    let (fill, ts) = if v >= hi {
                        (Some(good), Ts { color: on_good, ..ts_v })
                    } else if v >= lo {
                        (Some(soft), ts_v)
                    } else {
                        (None, Ts { bold: false, color: mute, ..ts_v })
                    };
                    if let Some(f) = fill {
                        b.rect(x + b.sp(2.0), y + b.sp(2.0), cw - b.sp(4.0), pitch - b.sp(4.0), Some(f), None, b.sp(3.0));
                    }
                    let th = b.block_h(&ts, 1);
                    b.text(x, y + (pitch - th) / 2.0, cw, th, &t, &ts);
                }
                None => {
                    let th = b.block_h(&ts_m, 1);
                    b.text(x, y + (pitch - th) / 2.0, cw, th, words.na, &ts_m);
                }
            }
        }
        b.end();
        y += pitch;
        b.line(0.0, y, w, y, Stroke::new(line, 1.0));
    }
    // Legend: what the two fills mean.
    y += b.sp(10.0);
    let ts = b.ts(10.0, false, mute).lines(1);
    let hl = b.block_h(&ts, 1);
    let sq = b.sp(12.0);
    let mut x = 0.0f32;
    let t1 = format!("{}% {}", text::num(hi), words.and_above);
    let t2 = format!("{} {} {}%", text::num(lo), words.to_word, text::num((hi - 1.0).max(lo)));
    for (k, t) in [t1, t2].iter().enumerate() {
        let cy = y + hl / 2.0;
        if k == 0 {
            b.rfill(x, cy - sq / 2.0, sq, sq, good, b.sp(2.0));
        } else {
            b.rect(x, cy - sq / 2.0, sq, sq, Some(soft), Some(Stroke::new(good, 1.2)), b.sp(2.0));
        }
        let tw = b.width_of(t, &ts) / 0.94 + 3.0;
        b.text(x + sq + b.sp(6.0), y, tw, hl, t, &ts);
        x += sq + b.sp(6.0) + tw + b.sp(18.0);
    }
    y + hl
}

pub(super) fn table(b: &mut B, d: &DataTable) -> f32 {
    let ncols = d.header.len().max(d.rows.iter().map(|r| r.cells.len()).max().unwrap_or(0)).min(6);
    if d.rows.is_empty() || ncols == 0 {
        b.warn("empty", "table");
        return b.sp(60.0);
    }
    if d.rows.len() > 16 {
        b.warn("too_many", "table");
    }
    let rows: Vec<&crate::model::DataRow> = d.rows.iter().take(16).collect();
    let w = b.w;
    let (inv_bg, inv_ink, ink) = (b.pal.inv_bg, b.pal.inv_ink, b.pal.ink);
    let dot_w = if d.status { b.sp(26.0) } else { 0.0 };
    let aw = w - dot_w;
    // Column widths: given percentages, normalised; equal when missing or invalid.
    let mut pc: Vec<f64> = (0..ncols).map(|i| d.widths.get(i).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0)).collect();
    if pc.iter().any(|v| *v <= 0.0) {
        pc = vec![1.0; ncols];
    }
    let total: f64 = pc.iter().sum();
    let ws: Vec<f32> = pc.iter().map(|v| (*v / total) as f32 * aw).collect();
    let mut xs: Vec<f32> = Vec::new();
    let mut acc = dot_w;
    for cw in &ws {
        xs.push(acc);
        acc += cw;
    }
    let pad = b.sp(8.0);
    let ts_h = bold(b, 10.0, inv_ink).lines(2);
    let mut hh = b.sp(28.0);
    let mut heads: Vec<Vec<String>> = Vec::new();
    for i in 0..ncols {
        let t = d.header.get(i).map(String::as_str).unwrap_or("");
        let lines = if t.is_empty() { Vec::new() } else { b.wrap(t, &ts_h, ws[i] - 2.0 * pad) };
        hh = hh.max(b.block_h(&ts_h, lines.len()) + b.sp(12.0));
        heads.push(lines);
    }
    let has_head = d.header.iter().any(|h| !h.trim().is_empty());
    let mut y = 0.0f32;
    if has_head {
        b.begin("Header");
        b.rect(0.0, 0.0, w, hh, Some(inv_bg), None, 0.0);
        for (i, lines) in heads.into_iter().enumerate() {
            if lines.is_empty() {
                continue;
            }
            let h = b.block_h(&ts_h, lines.len());
            b.text_lines(xs[i] + pad, (hh - h) / 2.0, ws[i] - 2.0 * pad, h, &d.header[i], lines, &ts_h);
        }
        b.end();
        y = hh;
    }
    let ts_c = b.ts(11.0, false, ink).lines(3);
    let ts_b = Ts { bold: true, ..ts_c };
    let line = b.pal.line;
    let dm = b.sp(13.0);
    let last = rows.len().saturating_sub(1);
    let mut used = [false; 3];
    for (ri, r) in rows.into_iter().enumerate() {
        let total = d.total_row && ri == last && ri > 0;
        let mut meas: Vec<Vec<String>> = Vec::new();
        let mut rh = b.sp(30.0);
        for i in 0..ncols {
            let t = r.cells.get(i).map(String::as_str).unwrap_or("");
            let ts = if (i == 0 && d.bold_first) || total { &ts_b } else { &ts_c };
            let lines = if t.is_empty() { Vec::new() } else { b.wrap(t, ts, ws[i] - 2.0 * pad) };
            rh = rh.max(b.block_h(ts, lines.len()) + b.sp(14.0));
            meas.push(lines);
        }
        b.begin("Row");
        if total {
            let (bg, sl) = (b.pal.track, b.pal.line_strong);
            b.rect(0.0, y, w, rh, Some(bg), None, 0.0);
            b.line(0.0, y, w, y, Stroke::new(sl, 1.5));
        }
        if d.status {
            let cx = dot_w / 2.0;
            let cy = y + rh / 2.0;
            match r.tone.trim() {
                "good" => {
                    used[0] = true;
                    b.shape_mark(cx, cy, dm, 0, b.pal.good)
                }
                "warn" => {
                    used[1] = true;
                    b.shape_mark(cx, cy, dm, 1, b.pal.warn)
                }
                "bad" => {
                    used[2] = true;
                    b.shape_mark(cx, cy, dm, 2, b.pal.bad)
                }
                other => {
                    let c = if other.is_empty() { b.pal.muted } else { b.pal.tone(other) };
                    b.dot(cx, cy, dm * 0.8, Some(c), None);
                }
            }
        }
        for (i, lines) in meas.into_iter().enumerate() {
            if lines.is_empty() {
                continue;
            }
            let ts = if (i == 0 && d.bold_first) || total { &ts_b } else { &ts_c };
            let h = b.block_h(ts, lines.len());
            b.text_lines(xs[i] + pad, y + (rh - h) / 2.0, ws[i] - 2.0 * pad, h, &r.cells[i], lines, ts);
        }
        b.end();
        y += rh;
        b.line(0.0, y, w, y, Stroke::new(line, 1.0));
    }
    // What the status marks mean (only those used).
    if d.status {
        let words = crate::strings::words(b.rtl);
        let mut key: Vec<(super::Mark, String)> = Vec::new();
        if used[0] {
            key.push((super::Mark::Shape(0, b.pal.good), words.sev_good.to_string()));
        }
        if used[1] {
            key.push((super::Mark::Shape(1, b.pal.warn), words.sev_warn.to_string()));
        }
        if used[2] {
            key.push((super::Mark::Shape(2, b.pal.bad), words.sev_bad.to_string()));
        }
        if !key.is_empty() {
            y += b.sp(8.0);
            y += b.legend_marks(0.0, y, w, &key);
        }
    }
    y
}
