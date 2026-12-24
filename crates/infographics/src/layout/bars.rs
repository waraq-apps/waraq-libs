//! Bar types: split bar, horizontal bars, stacked bars, count bars, variance bars, bullet bars,
//! value against target.

use super::{B, LINE, Mark, Ts};
use crate::model::{BulletBars, HBars, SplitBar, Stacked100, StackedCount, ValueTarget, VarianceBars};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;
use crate::text;

/// A small caption line. Returns the height it takes including the gap below.
pub(super) fn caption(b: &mut B, y: f32, s: &str) -> f32 {
    let t = if text::has_arabic(s) { s.to_string() } else { s.to_uppercase() };
    let ts = b.ts(9.0, true, b.pal.mute).lines(1);
    let w = b.w;
    let h = b.text(0.0, y, w, b.sp(14.0), &t, &ts);
    h + b.sp(8.0)
}

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

pub(super) fn split_bar(b: &mut B, d: &SplitBar) -> f32 {
    let mut y = 0.0f32;
    if !d.title.trim().is_empty() {
        y += caption(b, y, &d.title);
    }
    if d.segments.iter().any(|s| s.value < 0.0) {
        b.warn("value_negative", "split_bar");
    }
    let segs: Vec<_> = d.segments.iter().filter(|s| s.value > 0.0).collect();
    let total: f64 = segs.iter().map(|s| s.value).sum();
    if segs.is_empty() || total <= 0.0 {
        b.warn("total_zero", "split_bar");
    }
    if segs.len() > 8 {
        b.warn("too_many", "split_bar");
    }
    let bar_h = b.sp(36.0);
    let w = b.w;
    b.begin("Bar");
    let track = b.pal.track;
    b.fill(0.0, y, w, bar_h, track);
    let mut x = 0.0f32;
    let mut legend: Vec<(Rgb, String)> = Vec::new();
    let paper = b.pal.paper;
    for (i, s) in segs.iter().enumerate() {
        let sw = if total > 0.0 { (s.value / total) as f32 * w } else { 0.0 };
        let c = b.tone_or(&s.tone, "blue");
        let last = i + 1 == segs.len();
        let draw_w = if last { sw } else { (sw - 1.0).max(0.0) };
        b.fill(x, y, draw_w, bar_h, c);
        let _ = paper;
        let mut label = s.label.clone();
        if sw >= b.sp(22.0) {
            let on = b.pal.on(c);
            let ts = bold(b, 11.0, on).center().middle();
            b.text(x, y, sw, bar_h, &text::num(s.value), &ts);
        } else {
            label = format!("{} \u{b7} {}", s.label, text::num(s.value));
        }
        legend.push((c, label));
        x += sw;
    }
    b.end();
    let lh = b.legend(0.0, y + bar_h + b.sp(10.0), w, &legend);
    y + bar_h + b.sp(10.0) + lh
}

pub(super) fn h_bars(b: &mut B, d: &HBars) -> f32 {
    let mut y = 0.0f32;
    if !d.title.trim().is_empty() {
        y += caption(b, y, &d.title);
    }
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "h_bars");
        return y + b.sp(30.0);
    }
    if n > 12 {
        b.warn("too_many", "h_bars");
    }
    let w = b.w;
    let lw = w * 0.30;
    let gap = b.sp(12.0);
    let ts_lab = b.ts(11.0, false, b.pal.ink).lines(2);
    let ts_val = bold(b, 11.0, b.pal.ink).middle();
    let mut tw = 0.0f32;
    for r in &d.rows {
        tw = tw.max(b.width_of(&r.text, &ts_val));
    }
    let tw = (tw / 0.94).min(w * 0.28) + b.sp(4.0);
    let x0 = lw + gap;
    let track_w = (w - x0 - tw - b.sp(8.0)).max(b.sp(20.0));
    let max = d.max.filter(|m| *m > 0.0).unwrap_or_else(|| d.rows.iter().map(|r| r.value).fold(0.0, f64::max)).max(1e-9);
    let pitch = if n > 10 { b.sp(24.0) } else { b.sp(30.0) };
    let bar_h = b.sp(16.0);
    b.begin("Bars");
    for (i, r) in d.rows.iter().enumerate() {
        let lines = b.wrap(&r.label, &ts_lab, lw);
        let row_h = pitch.max(b.block_h(&ts_lab, lines.len()) + b.sp(6.0));
        let tsm = ts_lab.middle();
        b.text_lines(0.0, y, lw, row_h, &r.label, lines, &tsm);
        let len = ((r.value.max(0.0) / max) as f32 * track_w).clamp(2.0, track_w.max(2.0));
        let c = b.tone_or(&r.tone, "blue");
        b.rect(x0, y + (row_h - bar_h) / 2.0, len, bar_h, Some(c), None, b.sp(3.0));
        if !r.text.is_empty() {
            b.text(x0 + len + b.sp(8.0), y, tw, row_h, &r.text, &ts_val);
        }
        let _ = i;
        y += row_h;
    }
    b.end();
    y
}

pub(super) fn stacked_100(b: &mut B, d: &Stacked100) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "stacked_100");
        return b.sp(30.0);
    }
    if n > 8 {
        b.warn("too_many", "stacked_100");
    }
    let w = b.w;
    let labw = w * 0.22;
    let ncols = d.rows.iter().map(|r| r.right.len()).max().unwrap_or(0).max(d.heads.len()).min(2);
    let colw = b.sp(54.0);
    let x0 = labw + b.sp(8.0);
    let bar_w = (w - x0 - ncols as f32 * colw - b.sp(8.0)).max(b.sp(40.0));
    let pitch = b.sp(32.0);
    let bar_h = b.sp(18.0);
    let ts_lab = b.ts(11.0, true, b.pal.ink).lines(2).middle();
    let ts_head = b.ts(9.0, false, b.pal.mute).lines(2).center();
    let ts_right = b.ts(11.0, false, b.pal.ink).lines(1).center().middle();
    let mut y = 0.0f32;
    if !d.heads.is_empty() {
        let hh = b.sp(24.0);
        for (j, h) in d.heads.iter().take(2).enumerate() {
            let x = w - (ncols - j.min(ncols.saturating_sub(1))) as f32 * colw;
            b.text(x, y, colw, hh, h, &ts_head.middle());
        }
        y += hh;
    }
    b.begin("Bars");
    let track = b.pal.track;
    for r in &d.rows {
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        let counts: Vec<f64> = r.counts.iter().map(|c| c.max(0.0)).collect();
        let total: f64 = counts.iter().sum();
        let by = y + (pitch - bar_h) / 2.0;
        b.fill(x0, by, bar_w, bar_h, track);
        let last_nz = counts.iter().rposition(|c| *c > 0.0);
        let mut x = x0;
        for (k, c) in counts.iter().enumerate() {
            if *c <= 0.0 || total <= 0.0 {
                continue;
            }
            let sw = (*c / total) as f32 * bar_w;
            let col = d.keys.get(k).map(|key| b.tone_or(&key.tone, "blue")).unwrap_or(b.pal.muted);
            let dw = if Some(k) == last_nz { sw } else { (sw - 1.0).max(0.0) };
            b.fill(x, by, dw, bar_h, col);
            if sw >= b.sp(18.0) {
                let on = b.pal.on(col);
                let ts = bold(b, 9.0, on).center().middle();
                b.text(x, by, sw, bar_h, &text::num(*c), &ts);
            }
            x += sw;
        }
        for (j, t) in r.right.iter().take(ncols).enumerate() {
            let cx = w - (ncols - j) as f32 * colw;
            b.text(cx, y, colw, pitch, t, &ts_right);
        }
        y += pitch;
    }
    b.end();
    let items: Vec<(Rgb, String)> = d.keys.iter().map(|k| (b.tone_or(&k.tone, "blue"), k.label.clone())).collect();
    y += b.sp(6.0);
    y + b.legend(x0, y, w - x0, &items)
}

pub(super) fn stacked_count(b: &mut B, d: &StackedCount) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "stacked_count");
        return b.sp(30.0);
    }
    if n > 12 {
        b.warn("too_many", "stacked_count");
    }
    let w = b.w;
    let labw = w * 0.24;
    let x0 = labw + b.sp(8.0);
    let ts_text = b.ts(10.0, false, b.pal.mute).lines(2).middle();
    let mut tw = 0.0f32;
    for r in &d.rows {
        tw = tw.max(b.width_of(&r.text, &ts_text));
    }
    let tw = (tw / 0.94).min(w * 0.34) + b.sp(4.0);
    let avail = (w - x0 - tw - b.sp(8.0)).max(b.sp(30.0));
    let max_total = d.rows.iter().map(|r| r.counts.iter().map(|c| c.max(0.0)).sum::<f64>()).fold(1.0, f64::max);
    let unit = (b.sp(22.0)).min(avail / max_total as f32);
    let pitch = b.sp(30.0);
    let bar_h = b.sp(16.0);
    let ts_lab = b.ts(11.0, true, b.pal.ink).lines(2).middle();
    let mut y = 0.0f32;
    b.begin("Bars");
    for r in &d.rows {
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        let by = y + (pitch - bar_h) / 2.0;
        let mut x = x0;
        for (k, c) in r.counts.iter().enumerate() {
            if *c <= 0.0 {
                continue;
            }
            let col = d.keys.get(k).map(|key| b.tone_or(&key.tone, "blue")).unwrap_or(b.pal.muted);
            let sw = *c as f32 * unit;
            b.fill(x, by, (sw - 1.0).max(0.5), bar_h, col);
            x += sw;
        }
        b.text(x + b.sp(8.0), y, tw, pitch, &r.text, &ts_text);
        y += pitch;
    }
    b.end();
    let items: Vec<(Rgb, String)> = d.keys.iter().map(|k| (b.tone_or(&k.tone, "blue"), k.label.clone())).collect();
    y += b.sp(6.0);
    y + b.legend(x0, y, w - x0, &items)
}

pub(super) fn variance_bars(b: &mut B, d: &VarianceBars) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "variance_bars");
        return b.sp(30.0);
    }
    if n > 12 {
        b.warn("too_many", "variance_bars");
    }
    let words = strings::words(b.rtl);
    let w = b.w;
    let labw = w * 0.22;
    let numw = b.sp(62.0);
    let neg = d.rows.iter().any(|r| r.pct < 0.0);
    let lm = if neg { b.sp(48.0) } else { 0.0 };
    let ax = labw + 2.0 * numw + b.sp(12.0) + lm;
    let aw = (w - ax - b.sp(52.0)).max(b.sp(40.0));
    let lo = d.min_pct.unwrap_or(-2.0).min(d.rows.iter().map(|r| r.pct).fold(0.0, f64::min));
    let hi = d.max_pct.unwrap_or(10.0).max(d.rows.iter().map(|r| r.pct).fold(0.0, f64::max));
    let hi = if hi <= lo { lo + 1.0 } else { hi };
    let zero_x = ax + ((0.0 - lo) / (hi - lo)) as f32 * aw;
    let pitch = b.sp(34.0);
    let bar_h = b.sp(14.0);
    let ts_head = b.ts(9.0, false, b.pal.mute).lines(1).center();
    let mut y = 0.0f32;
    let hh = b.sp(18.0);
    b.text(labw, y, numw, hh, words.plan, &ts_head);
    b.text(labw + numw, y, numw, hh, words.actual, &ts_head);
    y += hh;
    let total_h = pitch * n as f32;
    let (zs, zc) = (b.pal.line_strong, 1.0);
    b.line(zero_x, y, zero_x, y + total_h, Stroke::new(zs, zc));
    let ts_lab = b.ts(11.0, true, b.pal.ink).lines(2).middle();
    let ts_plan = b.ts(10.0, false, b.pal.mute).lines(1).center().middle();
    let ts_act = b.ts(10.0, true, b.pal.ink).lines(1).center().middle();
    let (mut u_over, mut u_under) = (false, false);
    b.begin("Bars");
    for r in &d.rows {
        if r.tone.trim().is_empty() {
            if r.pct > 0.0 {
                u_over = true;
            } else {
                u_under = true;
            }
        }
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        b.text(labw, y, numw, pitch, &text::num(r.plan), &ts_plan);
        b.text(labw + numw, y, numw, pitch, &text::num(r.actual), &ts_act);
        let default_tone = if r.pct > 0.0 { "bad" } else { "good" };
        let c = b.tone_or(&r.tone, default_tone);
        let x_end = ax + ((r.pct - lo) / (hi - lo)) as f32 * aw;
        let (bx, bw) = if x_end >= zero_x { (zero_x, x_end - zero_x) } else { (x_end, zero_x - x_end) };
        b.fill(bx, y + (pitch - bar_h) / 2.0, bw.max(1.0), bar_h, c);
        let sign = if r.pct > 0.0 { "+" } else { "" };
        let label = format!("{}{}%", sign, text::num(r.pct));
        let lw = b.sp(46.0);
        let ts_v = b.ts(10.0, true, b.pal.ink).lines(1).middle();
        if x_end >= zero_x {
            b.text(x_end + b.sp(5.0), y, lw, pitch, &label, &ts_v);
        } else {
            b.text(x_end - b.sp(5.0) - lw, y, lw, pitch, &label, &ts_v.right());
        }
        y += pitch;
    }
    b.end();
    // What the two colours mean (rows with a tone of their own are the author's to explain).
    let mut key: Vec<(Mark, String)> = Vec::new();
    if u_over {
        key.push((Mark::Dot(b.pal.bad), words.over_plan.to_string()));
    }
    if u_under {
        key.push((Mark::Dot(b.pal.good), words.under_plan.to_string()));
    }
    if !key.is_empty() {
        y += b.sp(8.0);
        y += b.legend_marks(0.0, y, w, &key);
    }
    y
}

pub(super) fn bullet_bars(b: &mut B, d: &BulletBars) -> f32 {
    let n = d.rows.len();
    if n == 0 {
        b.warn("empty", "bullet_bars");
        return b.sp(30.0);
    }
    let words = strings::words(b.rtl);
    let lo = if d.lo >= 100.0 { 0.0 } else { d.lo };
    let w = b.w;
    let mut y = 0.0f32;
    y += caption(b, y, &format!("{} {}%", words.scale_from, text::num(lo)));
    let labw = w * 0.22;
    let rightw = w * 0.24;
    let valw = b.sp(46.0);
    let x0 = labw + b.sp(8.0);
    let tw = (w - x0 - valw - rightw - b.sp(16.0)).max(b.sp(40.0));
    let pitch = b.sp(40.0);
    let th = b.sp(14.0);
    let ts_lab = b.ts(11.0, true, b.pal.ink).lines(2).middle();
    let ts_right = b.ts(10.0, false, b.pal.mute).lines(2).middle();
    let ts_val = bold(b, 11.0, b.pal.ink).lines(1).middle();
    let frac = |v: f64| -> f32 { (((v - lo) / (100.0 - lo)) as f32).clamp(0.0, 1.0) };
    b.begin("Bars");
    for r in &d.rows {
        b.text(0.0, y, labw, pitch, &r.label, &ts_lab);
        let ty = y + (pitch - th) / 2.0;
        let track = b.pal.track;
        b.rfill(x0, ty, tw, th, track, b.sp(3.0));
        let tone = if r.actual >= r.plan {
            "good"
        } else if r.actual < r.plan - 5.0 {
            "bad"
        } else {
            "blue"
        };
        let c = b.pal.tone(tone);
        b.rfill(x0, ty, (frac(r.actual) * tw).max(1.0), th, c, b.sp(3.0));
        let px = x0 + frac(r.plan) * tw;
        let ink = b.pal.ink;
        b.line(px, ty - b.sp(5.0), px, ty + th + b.sp(5.0), Stroke::new(ink, 2.0));
        b.text(x0 + tw + b.sp(8.0), y, valw, pitch, &format!("{}%", text::num(r.actual)), &ts_val);
        b.text(x0 + tw + valw + b.sp(16.0), y, rightw, pitch, &r.right, &ts_right);
        y += pitch;
    }
    b.end();
    let (good, blue, bad, ink) = (b.pal.good, b.pal.blue, b.pal.bad, b.pal.ink);
    let key = vec![
        (Mark::Dot(good), words.on_plan.to_string()),
        (Mark::Dot(blue), words.near_plan.to_string()),
        (Mark::Dot(bad), words.far_below.to_string()),
        (Mark::Tick(ink), words.plan.to_string()),
    ];
    y += b.sp(6.0);
    y + b.legend_marks(0.0, y, w, &key)
}

pub(super) fn value_target(b: &mut B, d: &ValueTarget) -> f32 {
    let words = strings::words(b.rtl);
    let w = b.w;
    let segs: Vec<_> = d.segments.iter().filter(|s| s.value > 0.0).collect();
    let sum: f64 = segs.iter().map(|s| s.value).sum();
    let target = if d.target > 0.0 { d.target } else { sum };
    if segs.is_empty() {
        b.warn("empty", "value_target");
    }
    if sum > target + 1e-9 {
        b.warn("over_target", "value_target");
    }
    let scale = target.max(sum).max(1e-9);
    let mut y = 0.0f32;
    y += caption(b, y, &format!("{}: {}{}", words.target, text::num(target), if d.unit.is_empty() { String::new() } else { format!(" {}", d.unit) }));
    let bar_h = b.sp(44.0);
    let track = b.pal.track;
    b.begin("Bar");
    b.fill(0.0, y, w, bar_h, track);
    // Segments with their labels.
    let ts_lab = b.ts(10.0, false, b.pal.mute).lines(3).center();
    let label_w_min = b.sp(74.0);
    let mut levels = [-1.0e9f32; 2];
    let mut labels: Vec<(f32, f32, usize, Vec<String>, String)> = Vec::new();
    let mut x = 0.0f32;
    let mut label_h_max = 0.0f32;
    for (i, s) in segs.iter().enumerate() {
        let sw = (s.value / scale) as f32 * w;
        let c = b.tone_or(&s.tone, "blue");
        let last = i + 1 == segs.len();
        b.fill(x, y, if last { sw } else { (sw - 1.0).max(0.0) }, bar_h, c);
        let mut label = s.label.clone();
        if sw >= b.sp(30.0) {
            let on = b.pal.on(c);
            let ts = bold(b, 14.0, on).center().middle();
            b.text(x, y, sw, bar_h, &text::num(s.value), &ts);
        } else {
            label = format!("{} \u{b7} {}", s.label, text::num(s.value));
        }
        let lw = sw.max(label_w_min);
        let mut lx = (x + sw / 2.0 - lw / 2.0).clamp(0.0, (w - lw).max(0.0));
        let lines = b.wrap(&label, &ts_lab, lw);
        let lvl = if lx >= levels[0] + 2.0 {
            0
        } else if lx >= levels[1] + 2.0 {
            1
        } else if levels[0] <= levels[1] {
            0
        } else {
            1
        };
        if lx < levels[lvl] + 2.0 {
            lx = (levels[lvl] + 2.0).min((w - lw).max(0.0));
        }
        levels[lvl] = lx + lw;
        label_h_max = label_h_max.max(b.block_h(&ts_lab, lines.len()));
        labels.push((lx, lw, lvl, lines, label));
        x += sw;
    }
    if sum > target + 1e-9 {
        let tx = (target / scale) as f32 * w;
        let ink = b.pal.ink;
        b.line(tx, y - b.sp(4.0), tx, y + bar_h + b.sp(4.0), Stroke::dashed(ink, 1.5));
    }
    b.end();
    let ly = y + bar_h + b.sp(6.0);
    let two = labels.iter().any(|l| l.2 == 1);
    for (lx, lw, lvl, lines, label) in labels {
        let off = lvl as f32 * (label_h_max + b.sp(2.0));
        b.text_lines(lx, ly + off, lw, label_h_max, &label, lines, &ts_lab);
    }
    let second_row = if two { label_h_max + b.sp(2.0) } else { 0.0 };
    y = ly + label_h_max + second_row + b.sp(14.0);
    // Cards.
    let cards: Vec<_> = d.cards.iter().take(5).collect();
    if !cards.is_empty() {
        let n = cards.len();
        let gap = b.sp(10.0);
        let cw = (w - gap * (n as f32 - 1.0)) / n as f32;
        let pad = b.sp(10.0);
        let inner = cw - 2.0 * pad;
        let ts_name = bold(b, 10.0, b.pal.ink).lines(2);
        let ts_text = b.ts(9.0, false, b.pal.mute).lines(3);
        let mut prepared = Vec::new();
        let mut hmax = 0.0f32;
        for c in &cards {
            let vs = b.fit_size(&c.value, 18.0, true, inner);
            let nl = b.wrap(&c.name, &ts_name, inner);
            let tl = b.wrap(&c.text, &ts_text, inner);
            let h = pad + vs * LINE + b.block_h(&ts_name, nl.len()) + b.sp(2.0) + b.block_h(&ts_text, tl.len()) + pad;
            hmax = hmax.max(h);
            prepared.push((vs, nl, tl));
        }
        for (i, c) in cards.iter().enumerate() {
            let (vs, nl, tl) = prepared[i].clone();
            let x = i as f32 * (cw + gap);
            b.begin(&format!("Card {}", i + 1));
            b.card(x, y, cw, hmax);
            let col = b.tone_or(&c.tone, "ink");
            let mut ty = y + pad;
            ty += b.text(x + pad, ty, inner, vs * LINE, &c.value, &bold(b, 18.0, col).lines(1).with_size(vs));
            ty += b.text_lines(x + pad, ty, inner, hmax, &c.name, nl, &ts_name) + b.sp(2.0);
            b.text_lines(x + pad, ty, inner, hmax, &c.text, tl, &ts_text);
            b.end();
        }
        y += hmax + b.sp(10.0);
    }
    if !d.conclusion.trim().is_empty() {
        let ts = bold(b, 11.0, b.pal.bad).lines(2);
        y += b.text(0.0, y, w, b.sp(20.0), &d.conclusion, &ts);
    }
    y
}
