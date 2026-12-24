//! Block types added in v0.3: fact cards, flow rows, statement panel.

use super::{B, Ts};
use crate::model::{FlowRows, KvCards, StatementPanel};
use crate::palette::Rgb;
use crate::scene::{HAlign, Stroke, VAlign};
use crate::text;

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

fn caps(s: &str) -> String {
    if text::has_arabic(s) { s.to_string() } else { s.to_uppercase() }
}

struct KvM {
    title: Vec<String>,
    rows: Vec<(Vec<String>, f32, f32)>,
    h: f32,
}

pub(super) fn kv_cards(b: &mut B, d: &KvCards) -> f32 {
    if d.cards.is_empty() {
        b.warn("empty", "kv_cards");
        return b.sp(40.0);
    }
    if d.cards.len() > 12 {
        b.warn("too_many", "kv_cards");
    }
    let cols_cfg = if d.cols == 0 { 3 } else { d.cols.clamp(1, 4) };
    let cards: Vec<&crate::model::KvCard> = d.cards.iter().take(12).collect();
    let cols = cols_cfg.min(cards.len()).max(1);
    let w = b.w;
    let gap = b.sp(12.0);
    let cw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
    let pad = b.sp(14.0);
    let iw = cw - 2.0 * pad;
    let (ink, mute) = (b.pal.ink, b.pal.mute);
    let ts_t = bold(b, 9.0, mute);
    let ts_l = b.ts(11.0, false, mute).lines(2);
    let ts_v = bold(b, 12.0, ink);
    // Measure every card first so a row of cards shares one height.
    let mut ms: Vec<KvM> = Vec::new();
    for c in &cards {
        if c.rows.len() > 8 {
            b.warn("too_many", "kv_cards rows");
        }
        let title = if c.title.trim().is_empty() { Vec::new() } else { b.wrap(&caps(&c.title), &ts_t, iw) };
        let th = if title.is_empty() { 0.0 } else { b.block_h(&ts_t, title.len()) + b.sp(10.0) };
        let mut rows = Vec::new();
        let mut h = pad + th;
        for r in c.rows.iter().take(8) {
            let vw = (b.width_of(&r.value, &ts_v) / 0.94 + 2.0).min(iw * 0.5);
            let lines = b.wrap(&r.text, &ts_l, iw - vw - b.sp(8.0));
            let rh = (b.block_h(&ts_l, lines.len()) + b.sp(8.0)).max(b.sp(22.0));
            h += rh;
            rows.push((lines, vw, rh));
        }
        h += pad - b.sp(2.0);
        ms.push(KvM { title, rows, h });
    }
    let mut y = 0.0f32;
    let line = b.pal.line;
    for (ri, chunk) in ms.chunks(cols).enumerate() {
        let rh = chunk.iter().map(|m| m.h).fold(0.0f32, f32::max);
        for (ci, m) in chunk.iter().enumerate() {
            let card = cards[ri * cols + ci];
            let x = ci as f32 * (cw + gap);
            b.begin("Card");
            b.card(x, y, cw, rh);
            let mut cy = y + pad;
            if !m.title.is_empty() {
                let th = b.block_h(&ts_t, m.title.len());
                b.text_lines(x + pad, cy, iw, th, &caps(&card.title), m.title.clone(), &ts_t);
                cy += th + b.sp(5.0);
                b.line(x + pad, cy, x + pad + iw, cy, Stroke::new(line, 1.0));
                cy += b.sp(5.0);
            }
            for (i, (lines, vw, rh2)) in m.rows.iter().enumerate() {
                let r = &card.rows[i];
                let lh = b.block_h(&ts_l, lines.len());
                b.text_lines(x + pad, cy + (rh2 - lh) / 2.0, iw - vw - b.sp(8.0), lh, &r.text, lines.clone(), &ts_l);
                let vh = b.block_h(&ts_v, 1);
                b.text(x + pad + iw - vw, cy + (rh2 - vh) / 2.0, *vw, vh, &r.value, &ts_v.right());
                cy += rh2;
            }
            b.end();
        }
        y += rh + gap;
    }
    y - gap
}

pub(super) fn statement_panel(b: &mut B, d: &StatementPanel) -> f32 {
    if d.statement.trim().is_empty() {
        b.warn("empty", "statement_panel");
        return b.sp(60.0);
    }
    let w = b.w;
    let pad = b.sp(28.0);
    let iw = w - 2.0 * pad;
    let (bg, ink, mute, accent) = if d.dark {
        let bg = b.pal.inv_bg;
        (bg, b.pal.inv_ink, b.pal.inv_ink.mix(bg, 0.3), b.pal.inv_accent)
    } else {
        let bg = b.pal.soft(b.pal.blue);
        (bg, b.pal.ink, b.pal.ink.mix(bg, 0.25), b.pal.blue.mix(b.pal.ink, 0.25))
    };
    let long = d.statement.chars().count() > 140;
    let ts_k = bold(b, 10.0, accent);
    let ts_s = Ts { size: b.f(if long { 16.0 } else { 20.0 }), bold: true, italic: false, color: ink, h: HAlign::Left, v: VAlign::Top, max_lines: 5 };
    let ts_p = b.ts(13.0, false, mute).lines(3);
    let ts_f = b.ts(10.0, false, mute).lines(1);
    let kicker = if d.kicker.trim().is_empty() { String::new() } else { caps(&d.kicker) };
    let hk = if kicker.is_empty() { 0.0 } else { b.block_h(&ts_k, 1) + b.sp(10.0) };
    let ls = b.wrap(&d.statement, &ts_s, iw);
    let hs = b.block_h(&ts_s, ls.len());
    let rule = b.sp(3.0);
    let has_p = !d.support.trim().is_empty();
    let lp = if has_p { b.wrap(&d.support, &ts_p, iw) } else { Vec::new() };
    let hp = if has_p { b.block_h(&ts_p, lp.len()) + b.sp(10.0) } else { 0.0 };
    let has_f = !d.footer.trim().is_empty();
    let hf = if has_f { b.block_h(&ts_f, 1) + b.sp(22.0) } else { 0.0 };
    let total = pad + hk + hs + b.sp(14.0) + rule + b.sp(12.0) + hp + hf + pad - b.sp(8.0);
    b.begin("Statement");
    b.rfill(0.0, 0.0, w, total, bg, b.sp(12.0));
    let mut y = pad;
    if hk > 0.0 {
        b.text(pad, y, iw, hk, &kicker, &ts_k);
        y += hk;
    }
    b.text_lines(pad, y, iw, hs, &d.statement, ls, &ts_s);
    y += hs + b.sp(14.0);
    b.fill(pad, y, b.sp(40.0), rule, accent);
    y += rule + b.sp(12.0);
    if has_p {
        let h = b.block_h(&ts_p, lp.len());
        b.text_lines(pad, y, iw, h, &d.support, lp, &ts_p);
        y += hp;
    }
    if has_f {
        y += b.sp(6.0);
        let c = bg.mix(ink, 0.25);
        b.line(pad, y, pad + iw, y, Stroke::new(c, 1.0));
        b.text(pad, y + b.sp(8.0), iw, b.block_h(&ts_f, 1), &d.footer, &ts_f);
    }
    b.end();
    total
}

pub(super) fn flow_rows(b: &mut B, d: &FlowRows) -> f32 {
    if d.rows.is_empty() {
        b.warn("empty", "flow_rows");
        return b.sp(40.0);
    }
    if d.rows.len() > 6 {
        b.warn("too_many", "flow_rows");
    }
    let rows: Vec<&crate::model::FlowRow> = d.rows.iter().take(6).collect();
    let w = b.w;
    let (w1, g1, w2, g2) = (w * 0.28, b.sp(12.0), w * 0.34, b.sp(30.0));
    let w3 = w - w1 - g1 - w2 - g2;
    let (x2, x3) = (w1 + g1, w1 + g1 + w2 + g2);
    let (ink, mute) = (b.pal.ink, b.pal.mute);
    let pad = b.sp(12.0);
    let ts_h = bold(b, 9.0, mute);
    let ts_l = bold(b, 12.0, ink).lines(2);
    let ts_tag = bold(b, 9.0, ink);
    let ts_f = b.ts(12.0, false, ink).lines(3);
    let ts_r = bold(b, 12.0, ink).lines(3);
    let mut y = 0.0f32;
    if d.heads.iter().any(|h| !h.trim().is_empty()) {
        let hh = b.block_h(&ts_h, 1);
        for (i, (x, cw)) in [(0.0, w1), (x2, w2), (x3, w3)].into_iter().enumerate() {
            if let Some(h) = d.heads.get(i).filter(|h| !h.trim().is_empty()) {
                b.text(x, y, cw, hh, &caps(h), &ts_h);
            }
        }
        y += hh + b.sp(8.0);
    }
    let min_h = if rows.len() >= 6 { b.sp(56.0) } else { b.sp(72.0) };
    let strip = b.sp(4.0);
    for r in rows {
        let tone = b.tone_or(&r.tone, "blue");
        let soft = b.pal.soft(tone);
        let l1 = b.wrap(&r.label, &ts_l, w1 - 2.0 * pad - strip);
        let tag = r.tag.trim();
        let tag_w = if tag.is_empty() { 0.0 } else { (b.width_of(&caps(tag), &ts_tag) / 0.94 + b.sp(14.0)).min(w1 - 2.0 * pad - strip) };
        let tag_h = if tag.is_empty() { 0.0 } else { b.block_h(&ts_tag, 1) + b.sp(6.0) };
        let h1 = pad + b.block_h(&ts_l, l1.len()) + if tag_h > 0.0 { b.sp(6.0) + tag_h } else { 0.0 } + pad;
        let l2 = b.wrap(&r.fact, &ts_f, w2);
        let h2 = b.block_h(&ts_f, l2.len()) + 2.0 * pad;
        let l3 = b.wrap(&r.result, &ts_r, w3 - 2.0 * pad);
        let h3 = b.block_h(&ts_r, l3.len()) + 2.0 * pad;
        let h = min_h.max(h1).max(h2).max(h3);
        b.begin("Row");
        // Column 1: card with a tone strip and a tag.
        b.card(0.0, y, w1, h);
        b.rfill(b.sp(1.0), y + b.sp(8.0), strip, h - b.sp(16.0), tone, strip / 2.0);
        let tx = strip + pad;
        let lh = b.block_h(&ts_l, l1.len());
        let content_h = lh + if tag_h > 0.0 { b.sp(6.0) + tag_h } else { 0.0 };
        let top = y + (h - content_h) / 2.0;
        b.text_lines(tx, top, w1 - tx - pad, lh, &r.label, l1, &ts_l);
        if tag_h > 0.0 {
            let ty = top + lh + b.sp(6.0);
            b.rfill(tx, ty, tag_w, tag_h, tone, tag_h / 2.0);
            let on = b.pal.on(tone);
            let tts = Ts { color: on, h: HAlign::Center, ..ts_tag };
            b.text(tx, ty + b.sp(3.0), tag_w, b.block_h(&ts_tag, 1), &caps(tag), &tts);
        }
        // Column 2: the fact.
        let fh = b.block_h(&ts_f, l2.len());
        b.text_lines(x2, y + (h - fh) / 2.0, w2, fh, &r.fact, l2, &ts_f);
        // The arrow between the fact and the result.
        let aw = g2 * 0.6;
        b.arrow(w1 + g1 + w2 + (g2 - aw) / 2.0, y + h / 2.0 - b.sp(6.0), aw, b.sp(12.0), mute);
        // Column 3: the result on a soft tone panel.
        b.rfill(x3, y, w3, h, soft, b.sp(8.0));
        let rh = b.block_h(&ts_r, l3.len());
        b.text_lines(x3 + pad, y + (h - rh) / 2.0, w3 - 2.0 * pad, rh, &r.result, l3, &ts_r);
        b.end();
        y += h + b.sp(10.0);
    }
    y - b.sp(10.0)
}

pub(super) fn tier_cards(b: &mut B, d: &crate::model::TierCards) -> f32 {
    if d.tiers.is_empty() {
        b.warn("empty", "tier_cards");
        return b.sp(60.0);
    }
    if d.tiers.len() > 4 {
        b.warn("too_many", "tier_cards");
    }
    let words = crate::strings::words(b.rtl);
    let tiers: Vec<&crate::model::Tier> = d.tiers.iter().take(4).collect();
    let n = tiers.len();
    let w = b.w;
    let (ink, mute) = (b.pal.ink, b.pal.mute);
    let mut y = 0.0f32;
    if !d.lead.trim().is_empty() {
        let ts = bold(b, 13.0, ink).lines(2);
        let lines = b.wrap(&d.lead, &ts, w);
        let h = b.block_h(&ts, lines.len());
        b.text_lines(0.0, 0.0, w, h, &d.lead, lines, &ts);
        y = h + b.sp(12.0);
    }
    let gap = b.sp(12.0);
    let cw = (w - gap * (n as f32 - 1.0)) / n as f32;
    let pad = b.sp(14.0);
    let iw = cw - 2.0 * pad;
    let ts_n = bold(b, 12.0, ink).lines(2);
    let ts_l = b.ts(10.5, false, ink).lines(2);
    let ts_p = bold(b, 10.0, ink).right();
    let ts_none = b.ts(10.5, false, mute).lines(1);
    let pw = b.sp(38.0);
    let bar_h = b.sp(8.0);
    // Measure.
    struct M {
        name: Vec<String>,
        items: Vec<(Vec<String>, f32)>,
        h: f32,
    }
    let mut ms: Vec<M> = Vec::new();
    for t in &tiers {
        if t.items.len() > 8 {
            b.warn("too_many", "tier_cards items");
        }
        let name = b.wrap(&t.name, &ts_n, iw);
        let mut h = pad + b.sp(14.0) + b.block_h(&ts_n, name.len()) + b.sp(10.0);
        let mut items = Vec::new();
        for it in t.items.iter().take(8) {
            let lines = b.wrap(&it.text, &ts_l, if d.text_only { iw - pw } else { iw });
            let ih =
                if d.text_only { b.block_h(&ts_l, lines.len()) + b.sp(8.0) } else { b.block_h(&ts_l, lines.len()) + b.sp(4.0) + bar_h + b.sp(10.0) };
            h += ih;
            let v = it.value.trim().trim_end_matches('%').trim().parse::<f32>().unwrap_or(0.0);
            items.push((lines, v.clamp(0.0, 100.0)));
        }
        if t.items.is_empty() {
            h += b.block_h(&ts_none, 1) + b.sp(6.0);
        }
        h += pad - b.sp(6.0);
        ms.push(M { name, items, h });
    }
    let ch = ms.iter().map(|m| m.h).fold(0.0f32, f32::max);
    let track = b.pal.track;
    for (i, t) in tiers.iter().enumerate() {
        let x = i as f32 * (cw + gap);
        let tone = b.tone_or(&t.tone, "blue");
        let m = &ms[i];
        b.begin("Tier");
        b.card(x, y, cw, ch);
        // Tone strip on top: the colour is a label of the tier, never the only signal (its name is written).
        b.rfill(x + pad, y + pad, b.sp(34.0), b.sp(4.0), tone, b.sp(2.0));
        let mut cy = y + pad + b.sp(14.0);
        let nh = b.block_h(&ts_n, m.name.len());
        b.text_lines(x + pad, cy, iw, nh, &t.name, m.name.clone(), &ts_n);
        cy += nh + b.sp(10.0);
        for (k, (lines, v)) in m.items.iter().enumerate() {
            let it = &t.items[k];
            let lh = b.block_h(&ts_l, lines.len());
            if d.text_only {
                let ph = b.block_h(&ts_p, 1);
                b.text_lines(x + pad, cy, iw - pw, lh, &it.text, lines.clone(), &ts_l);
                b.text(x + pad + iw - pw, cy + (lh - ph) / 2.0, pw, ph, &format!("{}%", text::num(*v as f64)), &ts_p);
                cy += lh + b.sp(8.0);
                continue;
            }
            b.text_lines(x + pad, cy, iw, lh, &it.text, lines.clone(), &ts_l);
            cy += lh + b.sp(4.0);
            let bw = iw - pw;
            b.rfill(x + pad, cy, bw, bar_h, track, bar_h / 2.0);
            b.rfill(x + pad, cy, (bw * v / 100.0).max(b.sp(2.0)), bar_h, tone, bar_h / 2.0);
            let ph = b.block_h(&ts_p, 1);
            b.text(x + pad + bw + b.sp(4.0), cy + bar_h / 2.0 - ph / 2.0, pw - b.sp(4.0), ph, &format!("{}%", text::num(*v as f64)), &ts_p);
            cy += bar_h + b.sp(10.0);
        }
        if t.items.is_empty() {
            b.text(x + pad, cy, iw, b.block_h(&ts_none, 1), words.none, &ts_none);
        }
        b.end();
    }
    y + ch
}
