//! Area types: waffle grid and treemap.

use super::bars::caption;
use super::{B, LINE, Mark, Ts};
use crate::model::{Treemap, Waffle};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;
use crate::text;

pub(super) fn waffle(b: &mut B, d: &Waffle) -> f32 {
    let per: usize = if d.per_row == 0 { 10 } else { d.per_row.clamp(1, 40) as usize };
    let mut cells: Vec<Rgb> = Vec::new();
    let mut legend: Vec<(Rgb, String)> = Vec::new();
    for g in &d.groups {
        let c = b.tone_or(&g.tone, "blue");
        for _ in 0..g.count.min(400) {
            cells.push(c);
        }
        legend.push((c, format!("{} \u{b7} {}", g.label, g.count)));
    }
    if cells.is_empty() {
        b.warn("empty", "waffle");
        return b.sp(30.0);
    }
    if cells.len() > 200 {
        b.warn("too_many", "waffle");
    }
    let gap = b.sp(5.0);
    let w = b.w;
    let sq = b.sp(22.0).min((w - gap * (per as f32 - 1.0)) / per as f32);
    let bad = b.pal.bad;
    b.begin("Grid");
    for (i, c) in cells.iter().enumerate() {
        let (col, row) = (i % per, i / per);
        let stroke = if (i as u32) < d.outlined { Some(Stroke::new(bad, 2.0)) } else { None };
        b.rect(col as f32 * (sq + gap), row as f32 * (sq + gap), sq, sq, Some(*c), stroke, b.sp(2.0));
    }
    b.end();
    let rows = cells.len().div_ceil(per);
    let y = rows as f32 * (sq + gap) + b.sp(6.0);
    let mut key: Vec<(Mark, String)> = legend.into_iter().map(|(c, l)| (Mark::Dot(c), l)).collect();
    if d.outlined > 0 {
        let label = if d.outlined_label.trim().is_empty() { strings::words(b.rtl).outlined.to_string() } else { d.outlined_label.clone() };
        key.push((Mark::Ring(bad), format!("{} \u{b7} {}", label, d.outlined.min(cells.len() as u32))));
    }
    y + b.legend_marks(0.0, y, w, &key)
}

/// Squarified treemap (Bruls, Huizing, van Wijk). `values` must be sorted descending and
/// positive. Returns one rectangle `(x, y, w, h)` per value, in the same order.
pub fn squarify(values: &[f64], x: f32, y: f32, w: f32, h: f32) -> Vec<(f32, f32, f32, f32)> {
    let total: f64 = values.iter().sum();
    if values.is_empty() || total <= 0.0 || w <= 0.0 || h <= 0.0 {
        return vec![(x, y, 0.0, 0.0); values.len()];
    }
    let scale = f64::from(w) * f64::from(h) / total;
    let areas: Vec<f64> = values.iter().map(|v| v * scale).collect();
    let mut out: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(areas.len());
    let (mut rx, mut ry, mut rw, mut rh) = (f64::from(x), f64::from(y), f64::from(w), f64::from(h));
    let worst = |row: &[f64], side: f64| -> f64 {
        let s: f64 = row.iter().sum();
        let rmax = row.iter().cloned().fold(f64::MIN, f64::max);
        let rmin = row.iter().cloned().fold(f64::MAX, f64::min);
        let s2 = s * s;
        let side2 = side * side;
        ((side2 * rmax) / s2).max(s2 / (side2 * rmin))
    };
    let mut i = 0usize;
    while i < areas.len() {
        let side = rw.min(rh).max(1e-9);
        let mut end = i + 1;
        let mut cur = worst(&areas[i..end], side);
        while end < areas.len() {
            let next = worst(&areas[i..=end], side);
            if next <= cur {
                cur = next;
                end += 1;
            } else {
                break;
            }
        }
        let sum_row: f64 = areas[i..end].iter().sum();
        if rw >= rh {
            let cw = sum_row / rh.max(1e-9);
            let mut yy = ry;
            for a in &areas[i..end] {
                let hh = a / cw.max(1e-9);
                out.push((rx as f32, yy as f32, cw as f32, hh as f32));
                yy += hh;
            }
            rx += cw;
            rw -= cw;
        } else {
            let rhh = sum_row / rw.max(1e-9);
            let mut xx = rx;
            for a in &areas[i..end] {
                let ww = a / rhh.max(1e-9);
                out.push((xx as f32, ry as f32, ww as f32, rhh as f32));
                xx += ww;
            }
            ry += rhh;
            rh -= rhh;
        }
        i = end;
    }
    out
}

pub(super) fn treemap(b: &mut B, d: &Treemap) -> f32 {
    let words = strings::words(b.rtl);
    let mut y = 0.0f32;
    if !d.title.trim().is_empty() {
        y += caption(b, y, &d.title);
    }
    let mut items: Vec<(String, f64, String)> = d.items.iter().filter(|i| i.value > 0.0).map(|i| (i.name.clone(), i.value, i.note.clone())).collect();
    items.sort_by(|a, c| c.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(&c.0)));
    let total: f64 = items.iter().map(|i| i.1).sum();
    if items.is_empty() || total <= 0.0 {
        b.warn("empty", "treemap");
        return y + b.sp(40.0);
    }
    // Merge items under 1.5% of the total into one "Other" box (when there are two or more).
    let small: Vec<usize> = items.iter().enumerate().filter(|(_, i)| i.1 / total < 0.015).map(|(k, _)| k).collect();
    if small.len() >= 2 && items.len() - small.len() >= 1 {
        let merged: f64 = small.iter().map(|k| items[*k].1).sum();
        let keep: Vec<(String, f64, String)> = items.iter().enumerate().filter(|(k, _)| !small.contains(k)).map(|(_, i)| i.clone()).collect();
        items = keep;
        items.push((words.other.to_string(), merged, String::new()));
    }
    if items.len() > 20 {
        b.warn("too_many", "treemap");
    }
    let w = b.w;
    let pw = if d.ranked { w * 0.62 } else { w };
    let ph = (pw * 0.45).max(b.sp(160.0));
    let values: Vec<f64> = items.iter().map(|i| i.1).collect();
    let rects = squarify(&values, 0.0, y, pw, ph);
    let unit = if d.unit.is_empty() { String::new() } else { format!(" {}", d.unit) };
    let inset = b.sp(1.0);
    // Boxes too small for their words get a number and a line in the key below.
    let mut keyed: Vec<usize> = Vec::new();
    b.begin("Treemap");
    for (i, (name, value, note)) in items.iter().enumerate() {
        let (rx, ry, rw, rh) = rects[i];
        let is_other = name == words.other && i + 1 == items.len();
        let fill = if is_other { b.pal.muted } else { b.pal.ramp(i.min(5), 6) };
        let on = b.pal.on(fill);
        b.begin(&format!("Box {}", i + 1));
        b.fill(rx + inset, ry + inset, (rw - 2.0 * inset).max(0.0), (rh - 2.0 * inset).max(0.0), fill);
        if rw > b.sp(64.0) && rh > b.sp(36.0) {
            let tw = rw - b.sp(12.0);
            let ts_n = Ts { size: b.f(11.0), bold: true, italic: false, color: on, h: HAlign::Left, v: VAlign::Top, max_lines: 2 };
            let mut ty = ry + b.sp(6.0);
            ty += b.text(rx + b.sp(6.0), ty, tw, rh, name, &ts_n);
            let ts_v = b.ts(10.0, false, b.on_soft(fill)).lines(1);
            let line2 = format!("{}{}", text::num(*value), unit);
            ty += b.text(rx + b.sp(6.0), ty, tw, rh, &line2, &ts_v);
            if !note.is_empty() && ty + b.f(9.0) * LINE < ry + rh {
                let ts_s = b.ts(9.0, false, b.on_soft(fill)).lines(1);
                b.text(rx + b.sp(6.0), ty, tw, rh, note, &ts_s);
            }
        } else {
            keyed.push(i);
            let nb = b.sp(16.0);
            if rw >= nb && rh >= nb {
                let ts = Ts { size: b.f(9.0), bold: true, italic: false, color: on, h: HAlign::Center, v: VAlign::Middle, max_lines: 1 };
                b.text(rx, ry, rw, rh, &keyed.len().to_string(), &ts);
            }
        }
        b.end();
    }
    b.end();
    if d.ranked {
        // The side list shows each box's share of the whole, so it adds to the boxes (their values)
        // instead of repeating them.
        let x = pw + b.sp(24.0);
        let lw = w - x;
        let n = items.len().min(4);
        let pitch = (ph / 4.0).min(b.sp(60.0));
        let vw = b.sp(64.0).min(lw * 0.45);
        let blue = b.pal.blue;
        b.begin("Ranked");
        for (i, (name, value, note)) in items.iter().take(n).enumerate() {
            let ry = y + i as f32 * pitch;
            let share = value / total * 100.0;
            let share_t = if share >= 10.0 { format!("{share:.0}%") } else { format!("{share:.1}%") };
            let size = b.fit_size(&share_t, 22.0, true, vw);
            let tv = Ts { size, bold: true, italic: false, color: blue, h: HAlign::Left, v: VAlign::Middle, max_lines: 1 };
            b.text(x, ry, vw, pitch, &share_t, &tv);
            let ts_n = b.ts(11.0, true, b.pal.ink).lines(2);
            let nh = b.measure(name, &ts_n, lw - vw);
            let ts_s = b.ts(9.0, false, b.pal.mute).lines(1);
            let sh = if note.is_empty() { 0.0 } else { b.block_h(&ts_s, 1) };
            let top = ry + (pitch - nh - sh) / 2.0;
            b.text(x + vw, top, lw - vw, nh, name, &ts_n);
            if !note.is_empty() {
                b.text(x + vw, top + nh, lw - vw, sh, note, &ts_s);
            }
        }
        b.end();
    }
    let mut end = y + ph;
    if !keyed.is_empty() {
        // The key: number, name and value, in two columns.
        end += b.sp(8.0);
        let colw = w / 2.0;
        let ts_k = b.ts(10.0, false, b.pal.ink).lines(1).middle();
        let row_h = b.sp(18.0);
        let nbw = b.sp(22.0);
        b.begin("Key");
        for (k, i) in keyed.iter().enumerate() {
            let (name, value, _) = &items[*i];
            let (col, row) = (k % 2, k / 2);
            let (kx, ky) = (col as f32 * colw, end + row as f32 * row_h);
            let ts_n = b.ts(10.0, true, b.pal.mute).lines(1).middle();
            b.text(kx, ky, nbw, row_h, &(k + 1).to_string(), &ts_n);
            let label = format!("{} \u{b7} {}{}", name, text::num(*value), unit);
            b.text(kx + nbw, ky, colw - nbw - b.sp(8.0), row_h, &label, &ts_k);
        }
        b.end();
        end += keyed.len().div_ceil(2) as f32 * row_h;
    }
    end
}
