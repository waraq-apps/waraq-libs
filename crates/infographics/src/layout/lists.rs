//! List types: status table, status dots, status pills, numbered points, decisions, callout.

use super::{B, Mark, Ts};
use crate::model::{CalloutBand, Decisions, NumberedPoints, StatusDots, StatusPills, StatusTable};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;
use crate::text;

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

pub(super) fn status_table(b: &mut B, d: &StatusTable) -> f32 {
    if d.rows.is_empty() {
        b.warn("empty", "status_table");
        return b.sp(40.0);
    }
    if d.rows.len() > 12 {
        b.warn("too_many", "status_table");
    }
    let w = b.w;
    let pad = b.sp(10.0);
    let (w1, w2) = (w * 0.42, w * 0.16);
    let w3 = w - w1 - w2;
    let xs = [0.0, w1, w1 + w2];
    let ws = [w1, w2, w3];
    let mut y = 0.0f32;
    if !d.heads.is_empty() {
        let hh = b.sp(30.0);
        let (bg, fg) = (b.pal.inv_bg, b.pal.inv_ink);
        b.begin("Header");
        b.fill(0.0, y, w, hh, bg);
        let ts = bold(b, 10.0, fg).middle();
        for (k, h) in d.heads.iter().take(3).enumerate() {
            b.text(xs[k] + pad, y, ws[k] - 2.0 * pad, hh, h, &ts);
        }
        b.end();
        y += hh;
    }
    let ts_a = b.ts(11.0, true, b.pal.ink).lines(3);
    let ts_e = b.ts(10.0, false, b.pal.mute).lines(3);
    b.begin("Rows");
    for r in &d.rows {
        let la = b.wrap(&r.action, &ts_a, w1 - 2.0 * pad);
        let le = b.wrap(&r.evidence, &ts_e, w3 - 2.0 * pad);
        let ha = b.block_h(&ts_a, la.len());
        let he = b.block_h(&ts_e, le.len());
        let rh = (ha.max(he) + 2.0 * b.sp(8.0)).max(b.sp(34.0));
        let tone = b.tone_or(&r.tone, "muted");
        b.text_lines(pad, y + (rh - ha) / 2.0, w1 - 2.0 * pad, ha, &r.action, la, &ts_a);
        let cell_pad = b.sp(6.0);
        let ch = (rh - 2.0 * cell_pad).min(b.sp(26.0)).max(b.sp(18.0));
        // "Not started" is the grey outline every design uses for it; the others are filled.
        let outline = r.tone.trim().is_empty() || r.tone.trim() == "muted";
        let paper = b.pal.paper;
        let strong = b.pal.line_strong;
        if outline {
            b.rect(xs[1] + pad / 2.0, y + (rh - ch) / 2.0, w2 - pad, ch, Some(paper), Some(Stroke::new(strong, 1.5)), b.sp(4.0));
        } else {
            b.rfill(xs[1] + pad / 2.0, y + (rh - ch) / 2.0, w2 - pad, ch, tone, b.sp(4.0));
        }
        let on = if outline { b.pal.ink } else { b.pal.on(tone) };
        let ts_s = bold(b, 9.0, on).center().middle();
        b.text(xs[1] + pad / 2.0, y + (rh - ch) / 2.0, w2 - pad, ch, &r.status, &ts_s);
        b.text_lines(xs[2] + pad, y + (rh - he) / 2.0, w3 - 2.0 * pad, he, &r.evidence, le, &ts_e);
        y += rh;
        b.hair(0.0, y, w);
    }
    b.end();
    y
}

pub(super) fn dot_glyph(b: &mut B, cx: f32, cy: f32, d: f32, status: &str) {
    let (good, warn, paper, strong) = (b.pal.good, b.pal.warn, b.pal.paper, b.pal.line_strong);
    // One shape per status in every design: tick in a disc, half disc, empty ring.
    match status {
        "done" => b.shape_mark(cx, cy, d, 0, good),
        "partly" => b.shape_mark(cx, cy, d, 1, warn),
        _ => b.dot(cx, cy, d, Some(paper), Some(Stroke::new(strong, 1.5))),
    }
}

pub(super) fn status_dots(b: &mut B, d: &StatusDots) -> f32 {
    let words = strings::words(b.rtl);
    if d.rows.is_empty() {
        b.warn("empty", "status_dots");
        return b.sp(40.0);
    }
    if d.rows.len() > 14 {
        b.warn("too_many", "status_dots");
    }
    let w = b.w;
    let gap = b.sp(12.0);
    let wi = w * 0.36;
    let wo = w * 0.16;
    let dd = b.sp(18.0);
    let xd = wi + wo + 2.0 * gap;
    let xn = xd + dd + gap;
    let wn = (w - xn).max(b.sp(40.0));
    let ts_i = b.ts(11.0, true, b.pal.ink).lines(2);
    let ts_o = b.ts(10.0, false, b.pal.mute).lines(2);
    let ts_n = b.ts(10.0, false, b.pal.mute).lines(2);
    let mut y = 0.0f32;
    b.begin("Rows");
    for r in &d.rows {
        let li = b.wrap(&r.item, &ts_i, wi);
        let lo = b.wrap(&r.owner, &ts_o, wo);
        let ln = b.wrap(&r.note, &ts_n, wn);
        let hmax = b.block_h(&ts_i, li.len()).max(b.block_h(&ts_o, lo.len())).max(b.block_h(&ts_n, ln.len()));
        let rh = (hmax + b.sp(14.0)).max(b.sp(34.0));
        let cy = y + rh / 2.0;
        let hi = b.block_h(&ts_i, li.len());
        b.text_lines(0.0, cy - hi / 2.0, wi, hi, &r.item, li, &ts_i);
        let ho = b.block_h(&ts_o, lo.len());
        b.text_lines(wi + gap, cy - ho / 2.0, wo, ho, &r.owner, lo, &ts_o);
        dot_glyph(b, xd + dd / 2.0, cy, dd, &r.status);
        let hn = b.block_h(&ts_n, ln.len());
        b.text_lines(xn, cy - hn / 2.0, wn, hn, &r.note, ln, &ts_n);
        y += rh;
        b.hair(0.0, y, w);
    }
    b.end();
    let labels: Vec<String> = if d.legend.len() >= 3 {
        d.legend.iter().take(3).cloned().collect()
    } else {
        vec![words.done.to_string(), words.partly.to_string(), words.not_started.to_string()]
    };
    let items =
        vec![(Mark::Status("done"), labels[0].clone()), (Mark::Status("partly"), labels[1].clone()), (Mark::Status("none"), labels[2].clone())];
    let lh = b.legend_marks(0.0, y + b.sp(8.0), w, &items);
    y + b.sp(8.0) + lh
}

pub(super) fn status_pills(b: &mut B, d: &StatusPills) -> f32 {
    if d.rows.is_empty() {
        b.warn("empty", "status_pills");
        return b.sp(40.0);
    }
    if d.rows.len() > 10 {
        b.warn("too_many", "status_pills");
    }
    let w = b.w;
    let gap = b.sp(14.0);
    let w1 = w * 0.32;
    let w3 = w * 0.22;
    let w2 = w - w1 - w3 - 2.0 * gap;
    let ts_n = b.ts(11.0, true, b.pal.ink).lines(2);
    let ts_s = b.ts(9.0, false, b.pal.mute).lines(1);
    let ts_m = b.ts(10.0, false, b.pal.ink).lines(3);
    let pitch = b.sp(52.0);
    let mut y = 0.0f32;
    b.begin("Rows");
    for r in &d.rows {
        let ln = b.wrap(&r.name, &ts_n, w1);
        let hn = b.block_h(&ts_n, ln.len());
        let has_sub = !r.sub.trim().is_empty();
        let hs = if has_sub { b.block_h(&ts_s, 1) } else { 0.0 };
        let lm = b.wrap(&r.note, &ts_m, w2);
        let hm = b.block_h(&ts_m, lm.len());
        let rh = pitch.max(hn + hs + b.sp(16.0)).max(hm + b.sp(16.0));
        let cy = y + rh / 2.0;
        let top = cy - (hn + hs) / 2.0;
        b.text_lines(0.0, top, w1, hn, &r.name, ln, &ts_n);
        if has_sub {
            b.text(0.0, top + hn, w1, hs, &r.sub, &ts_s);
        }
        b.text_lines(w1 + gap, cy - hm / 2.0, w2, hm, &r.note, lm, &ts_m);
        let tone = b.tone_or(&r.tone, "muted");
        let ph = b.sp(26.0);
        let px = w - w3;
        b.rfill(px, cy - ph / 2.0, w3, ph, tone, ph / 2.0);
        let on = b.pal.on(tone);
        let ts_p = bold(b, 10.0, on).center().middle();
        b.text(px + b.sp(6.0), cy - ph / 2.0, w3 - b.sp(12.0), ph, &r.pill, &ts_p);
        y += rh;
        b.hair(0.0, y, w);
    }
    b.end();
    y
}

pub(super) fn numbered_points(b: &mut B, d: &NumberedPoints) -> f32 {
    if d.items.is_empty() {
        b.warn("empty", "numbered_points");
        return b.sp(40.0);
    }
    if d.items.len() > 8 {
        b.warn("too_many", "numbered_points");
    }
    let w = b.w;
    let cd = b.sp(28.0);
    let gap = b.sp(14.0);
    let tx = cd + gap;
    let tw = (w - tx).max(b.sp(40.0));
    let ts_l = b.ts(12.0, true, b.pal.ink).lines(2);
    let ts_t = b.ts(11.0, false, b.pal.mute).lines(4);
    let mut y = 0.0f32;
    b.begin("Points");
    for (i, p) in d.items.iter().enumerate() {
        let ll = if p.lead.trim().is_empty() { Vec::new() } else { b.wrap(&p.lead, &ts_l, tw) };
        let lt = b.wrap(&p.text, &ts_t, tw);
        let hl = if ll.is_empty() { 0.0 } else { b.block_h(&ts_l, ll.len()) };
        let ht = if p.text.trim().is_empty() { 0.0 } else { b.block_h(&ts_t, lt.len()) };
        let rh = (hl + ht).max(cd);
        let tone = b.tone_or(&p.tone, "blue");
        b.begin(&format!("Point {}", i + 1));
        b.dot(cd / 2.0, y + cd / 2.0, cd, Some(tone), None);
        let on = b.pal.on(tone);
        let ts_c = bold(b, 12.0, on).center().middle();
        b.text(0.0, y, cd, cd, &text::num((i + 1) as f64), &ts_c);
        let top = y + (rh - hl - ht) / 2.0;
        if hl > 0.0 {
            b.text_lines(tx, top, tw, hl, &p.lead, ll, &ts_l);
        }
        if ht > 0.0 {
            b.text_lines(tx, top + hl, tw, ht, &p.text, lt, &ts_t);
        }
        b.end();
        y += rh + b.sp(14.0);
    }
    b.end();
    y - b.sp(14.0)
}

pub(super) fn decisions(b: &mut B, d: &Decisions) -> f32 {
    if d.decisions.is_empty() && d.title.trim().is_empty() {
        b.warn("empty", "decisions");
        return b.sp(60.0);
    }
    if d.decisions.len() > 6 {
        b.warn("too_many", "decisions");
    }
    let w = b.w;
    let pad = b.sp(26.0);
    let iw = w - 2.0 * pad;
    let (bg, ink, accent) = (b.pal.inv_bg, b.pal.inv_ink, b.pal.inv_accent);
    let soft = ink.mix(bg, 0.3);
    let ts_k = bold(b, 9.0, accent);
    let ts_t = bold(b, 22.0, ink).lines(2);
    let ts_d = b.ts(12.0, false, ink).lines(3);
    let nw = b.sp(34.0);
    let ts_n = bold(b, 16.0, accent);
    let ts_c = b.ts(11.0, false, soft).lines(3).italic();
    // Measure first so the panel can be drawn behind.
    let kicker = if d.kicker.trim().is_empty() {
        String::new()
    } else if text::has_arabic(&d.kicker) {
        d.kicker.clone()
    } else {
        d.kicker.to_uppercase()
    };
    let hk = if kicker.is_empty() { 0.0 } else { b.block_h(&ts_k, 1) + b.sp(8.0) };
    let lt = if d.title.trim().is_empty() { Vec::new() } else { b.wrap(&d.title, &ts_t, iw) };
    let ht = if lt.is_empty() { 0.0 } else { b.block_h(&ts_t, lt.len()) + b.sp(16.0) };
    let mut items: Vec<(Vec<String>, f32)> = Vec::new();
    let mut hd = 0.0f32;
    for s in &d.decisions {
        let l = b.wrap(s, &ts_d, iw - nw);
        let h = b.block_h(&ts_d, l.len()).max(b.block_h(&ts_n, 1)) + b.sp(12.0);
        hd += h;
        items.push((l, h));
    }
    let lc = if d.conclusion.trim().is_empty() { Vec::new() } else { b.wrap(&d.conclusion, &ts_c, iw) };
    let hc = if lc.is_empty() { 0.0 } else { b.block_h(&ts_c, lc.len()) + b.sp(26.0) };
    let total = pad + hk + ht + hd + hc + pad - if hc > 0.0 { 0.0 } else { b.sp(12.0) };
    b.begin("Decisions");
    b.rfill(0.0, 0.0, w, total, bg, b.sp(10.0));
    let mut y = pad;
    if hk > 0.0 {
        b.text(pad, y, iw, hk, &kicker, &ts_k);
        y += hk;
    }
    if ht > 0.0 {
        let hh = ht - b.sp(16.0);
        b.text_lines(pad, y, iw, hh, &d.title, lt, &ts_t);
        y += ht;
    }
    for (i, (l, h)) in items.into_iter().enumerate() {
        let hl = b.block_h(&ts_d, l.len());
        let num = format!("{:02}", i + 1);
        b.text(pad, y, nw, h, &num, &ts_n);
        b.text_lines(pad + nw, y, iw - nw, hl, &d.decisions[i], l, &ts_d);
        y += h;
    }
    if hc > 0.0 {
        y += b.sp(6.0);
        b.line(pad, y, w - pad, y, Stroke::new(ink.mix(bg, 0.7), 1.0));
        y += b.sp(14.0);
        b.text_lines(pad, y, iw, hc, &d.conclusion, lc, &ts_c);
    }
    b.end();
    total
}

pub(super) fn callout_band(b: &mut B, d: &CalloutBand) -> f32 {
    if d.text.trim().is_empty() && d.label.trim().is_empty() {
        b.warn("empty", "callout_band");
        return b.sp(40.0);
    }
    let w = b.w;
    let tone = b.tone_or(&d.tone, "good");
    let fill = b.pal.soft(tone);
    let ink = b.pal.ink;
    let rule = b.sp(4.0);
    let pad = b.sp(16.0);
    let tx = rule + pad;
    let tw = w - tx - pad;
    let ts_l = bold(b, 10.0, ink);
    let ts_t = b.ts(12.0, false, ink).lines(5);
    let label = if d.label.trim().is_empty() {
        String::new()
    } else if text::has_arabic(&d.label) {
        d.label.clone()
    } else {
        d.label.to_uppercase()
    };
    let hl = if label.is_empty() { 0.0 } else { b.block_h(&ts_l, 1) + b.sp(4.0) };
    let lt = b.wrap(&d.text, &ts_t, tw);
    let ht = if d.text.trim().is_empty() { 0.0 } else { b.block_h(&ts_t, lt.len()) };
    let h = hl + ht + 2.0 * b.sp(12.0);
    b.begin("Callout");
    b.fill(0.0, 0.0, w, h, fill);
    b.fill(0.0, 0.0, rule, h, tone);
    let mut y = b.sp(12.0);
    if hl > 0.0 {
        b.text(tx, y, tw, hl, &label, &ts_l);
        y += hl;
    }
    if ht > 0.0 {
        b.text_lines(tx, y, tw, ht, &d.text, lt, &ts_t);
    }
    b.end();
    h
}
