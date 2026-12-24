//! Graph types: tree (work breakdown) and hub and spokes.

use super::{B, Mark, Ts};
use crate::model::{HubSpoke, WbsTree};
use crate::palette::{Rgb, TONES};
use crate::scene::{HAlign, Stroke, VAlign};
use crate::strings;

fn bold(b: &B, base: f32, color: Rgb) -> Ts {
    Ts { size: b.f(base), bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

/// The tone of a tree item: its `tone`, else its `value` when that names a tone.
fn item_tone(it: &crate::model::Item) -> String {
    let t = it.tone.trim();
    if !t.is_empty() {
        return t.to_string();
    }
    let v = it.value.trim();
    if TONES.contains(&v) || v.starts_with('#') { v.to_string() } else { String::new() }
}

pub(super) fn wbs_tree(b: &mut B, d: &WbsTree) -> f32 {
    if d.branches.is_empty() {
        b.warn("empty", "wbs_tree");
        return b.sp(60.0);
    }
    if d.branches.len() > 6 {
        b.warn("too_many", "wbs_tree");
    }
    let branches: Vec<&crate::model::TreeBranch> = d.branches.iter().take(6).collect();
    let n = branches.len();
    let words = strings::words(b.rtl);
    let w = b.w;
    let gap = b.sp(10.0);
    let bw = (w - gap * (n as f32 - 1.0)) / n as f32;
    let cols = if d.columns == 2 { 2 } else { 1 };
    let (inv_bg, inv_ink, ink) = (b.pal.inv_bg, b.pal.inv_ink, b.pal.ink);
    let strong = b.pal.line_strong;
    // Root box.
    let ts_root = bold(b, 13.0, inv_ink).lines(2).center();
    let mut y = 0.0f32;
    if !d.root.trim().is_empty() {
        let rw = (w * 0.42).max(b.sp(130.0)).min(w);
        let lines = b.wrap(&d.root, &ts_root, rw - b.sp(24.0));
        let rh = b.block_h(&ts_root, lines.len()) + b.sp(18.0);
        b.begin("Root");
        b.rfill((w - rw) / 2.0, 0.0, rw, rh, inv_bg, b.sp(8.0));
        let th = b.block_h(&ts_root, lines.len());
        b.text_lines((w - rw) / 2.0 + b.sp(12.0), (rh - th) / 2.0, rw - b.sp(24.0), th, &d.root, lines, &ts_root);
        b.end();
        y = rh;
    }
    let bus_y = y + b.sp(18.0);
    let head_top = bus_y + b.sp(14.0);
    // Headers.
    let ts_n = bold(b, 11.0, ink).lines(2).center();
    let ts_s = b.ts(9.0, false, ink).lines(1).center();
    let pad = b.sp(8.0);
    let mut hh = 0.0f32;
    let mut heads: Vec<(Vec<String>, Rgb)> = Vec::new();
    for br in &branches {
        let tone = b.tone_or(&br.tone, "blue");
        let lines = b.wrap(&br.name, &ts_n, bw - 2.0 * pad);
        let mut h = b.block_h(&ts_n, lines.len()) + 2.0 * pad;
        if !br.status.trim().is_empty() {
            h += b.block_h(&ts_s, 1) + b.sp(2.0);
        }
        hh = hh.max(h);
        heads.push((lines, tone));
    }
    if d.root.trim().is_empty() {
        // No root: no stem either.
    } else {
        let cx0 = bw / 2.0;
        let cx1 = (n as f32 - 1.0) * (bw + gap) + bw / 2.0;
        b.begin("Connectors");
        b.line(w / 2.0, y, w / 2.0, bus_y, Stroke::new(strong, 1.5));
        b.line(cx0, bus_y, cx1, bus_y, Stroke::new(strong, 1.5));
        for i in 0..n {
            let cx = i as f32 * (bw + gap) + bw / 2.0;
            b.line(cx, bus_y, cx, head_top, Stroke::new(strong, 1.5));
        }
        b.end();
    }
    let item_ts = b.ts(10.0, false, ink).lines(2);
    let dm = b.sp(11.0);
    let icw = (bw - (cols as f32 - 1.0) * b.sp(8.0)) / cols as f32;
    let mut used: [bool; 4] = [false; 4];
    let mut max_items_h = 0.0f32;
    for (i, br) in branches.iter().enumerate() {
        let x = i as f32 * (bw + gap);
        let (lines, tone) = (&heads[i].0, heads[i].1);
        let on = b.pal.on(tone);
        b.begin("Branch");
        b.rfill(x, head_top, bw, hh, tone, b.sp(8.0));
        let nh = b.block_h(&ts_n, lines.len());
        let sh = if br.status.trim().is_empty() { 0.0 } else { b.block_h(&ts_s, 1) + b.sp(2.0) };
        let ty = head_top + (hh - nh - sh) / 2.0;
        let tn = Ts { color: on, ..ts_n };
        b.text_lines(x + pad, ty, bw - 2.0 * pad, nh, &br.name, lines.clone(), &tn);
        if sh > 0.0 {
            let ts = Ts { color: b.on_soft(tone), ..ts_s };
            b.text(x + pad, ty + nh + b.sp(2.0), bw - 2.0 * pad, b.block_h(&ts_s, 1), &br.status, &ts);
        }
        // Items.
        if br.items.len() > 10 {
            b.warn("too_many", "wbs_tree items");
        }
        let items: Vec<&crate::model::Item> = br.items.iter().take(10).collect();
        let mut iy = head_top + hh + b.sp(10.0);
        for pair in items.chunks(cols) {
            let mut row_h = 0.0f32;
            let mut meas: Vec<Vec<String>> = Vec::new();
            for it in pair {
                let lines = b.wrap(&it.text, &item_ts, icw - dm - b.sp(6.0));
                row_h = row_h.max(b.block_h(&item_ts, lines.len()).max(dm) + b.sp(6.0));
                meas.push(lines);
            }
            for (k, it) in pair.iter().enumerate() {
                let ix = x + k as f32 * (icw + b.sp(8.0));
                let tname = item_tone(it);
                let (cx, cy) = (ix + dm / 2.0, iy + (row_h - b.sp(6.0)) / 2.0);
                match tname.as_str() {
                    "good" => {
                        used[0] = true;
                        b.shape_mark(cx, cy, dm, 0, b.pal.good);
                    }
                    "warn" => {
                        used[1] = true;
                        b.shape_mark(cx, cy, dm, 1, b.pal.warn);
                    }
                    "bad" => {
                        used[2] = true;
                        b.shape_mark(cx, cy, dm, 2, b.pal.bad);
                    }
                    other => {
                        if other.is_empty() {
                            used[3] = true;
                        }
                        let c = if other.is_empty() { b.pal.muted } else { b.pal.tone(other) };
                        b.dot(cx, cy, dm * 0.8, Some(c), None);
                    }
                }
                let lh = b.block_h(&item_ts, meas[k].len());
                b.text_lines(ix + dm + b.sp(6.0), iy + (row_h - b.sp(6.0) - lh) / 2.0, icw - dm - b.sp(6.0), lh, &it.text, meas[k].clone(), &item_ts);
            }
            iy += row_h;
        }
        max_items_h = max_items_h.max(iy - (head_top + hh + b.sp(10.0)));
        b.end();
    }
    let mut total = head_top + hh + b.sp(10.0) + max_items_h;
    if used.iter().any(|u| *u) {
        let mut marks: Vec<(Mark, String)> = Vec::new();
        if used[0] {
            marks.push((Mark::Shape(0, b.pal.good), words.done.to_string()));
        }
        if used[1] {
            marks.push((Mark::Shape(1, b.pal.warn), words.partly.to_string()));
        }
        if used[2] {
            marks.push((Mark::Shape(2, b.pal.bad), words.blocked.to_string()));
        }
        if used[3] {
            marks.push((Mark::Dot(b.pal.muted), words.planned.to_string()));
        }
        total += b.sp(8.0);
        total += b.legend_marks(0.0, total, w, &marks);
    }
    total
}

pub(super) fn hub_spoke(b: &mut B, d: &HubSpoke) -> f32 {
    if d.nodes.is_empty() {
        b.warn("empty", "hub_spoke");
        return b.sp(60.0);
    }
    if d.nodes.len() > 6 {
        b.warn("too_many", "hub_spoke");
    }
    let nodes: Vec<&crate::model::HubNode> = d.nodes.iter().take(6).collect();
    let n = nodes.len();
    let w = b.w;
    let cw = w * 0.26;
    let pad = b.sp(8.0);
    let ink = b.pal.ink;
    let ts_t = bold(b, 11.0, ink).lines(2);
    let ts_x = b.ts(10.0, false, ink).lines(3);
    let mut hh = 0.0f32;
    let mut th = 0.0f32;
    let mut meas: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    for nd in &nodes {
        let lt = b.wrap(&nd.title, &ts_t, cw - 2.0 * pad);
        let lx = b.wrap(&nd.text, &ts_x, cw - 2.0 * pad);
        hh = hh.max(b.block_h(&ts_t, lt.len()) + b.sp(12.0));
        th = th.max(if lx.is_empty() { 0.0 } else { b.block_h(&ts_x, lx.len()) + b.sp(12.0) });
        meas.push((lt, lx));
    }
    let ch = (hh + th).max(b.sp(66.0));
    let rc = w * 0.11;
    let ry = rc + ch / 2.0 + b.sp(16.0);
    let rx = (w - cw) / 2.0 - b.sp(4.0);
    let (cx, cy) = (w / 2.0, ry + ch / 2.0);
    let total = 2.0 * ry + ch;
    let strong = b.pal.line_strong;
    let defaults = ["blue", "teal", "good", "purple", "pink", "sky"];
    let pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + 2.0 * std::f32::consts::PI * i as f32 / n as f32;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect();
    b.begin("Spokes");
    for (px, py) in &pos {
        b.line(cx, cy, *px, *py, Stroke::new(strong, 3.0));
    }
    b.end();
    // Centre.
    let (bg, inv_ink) = (b.pal.inv_bg, b.pal.inv_ink);
    b.begin("Hub");
    b.dot(cx, cy, 2.0 * rc, Some(bg), None);
    if !d.centre.trim().is_empty() {
        let ts_c = Ts { size: b.f(12.0), bold: true, italic: false, color: inv_ink, h: HAlign::Center, v: VAlign::Top, max_lines: 3 };
        let iw = rc * 1.55;
        let lines = b.wrap(&d.centre, &ts_c, iw);
        let h = b.block_h(&ts_c, lines.len());
        b.text_lines(cx - iw / 2.0, cy - h / 2.0, iw, h, &d.centre, lines, &ts_c);
    }
    b.end();
    for (i, nd) in nodes.iter().enumerate() {
        let tone = b.tone_or(&nd.tone, defaults[i % defaults.len()]);
        let on = b.pal.on(tone);
        let (x, y) = (pos[i].0 - cw / 2.0, pos[i].1 - ch / 2.0);
        b.begin("Node");
        b.card(x, y, cw, ch);
        b.rfill(x, y, cw, hh, tone, b.sp(8.0));
        b.fill(x, y + hh / 2.0, cw, hh / 2.0, tone);
        let (lt, lx) = (&meas[i].0, &meas[i].1);
        let h1 = b.block_h(&ts_t, lt.len());
        let tt = Ts { color: on, ..ts_t };
        b.text_lines(x + pad, y + (hh - h1) / 2.0, cw - 2.0 * pad, h1, &nd.title, lt.clone(), &tt);
        if !lx.is_empty() {
            let h2 = b.block_h(&ts_x, lx.len());
            b.text_lines(x + pad, y + hh + b.sp(6.0), cw - 2.0 * pad, h2, &nd.text, lx.clone(), &ts_x);
        }
        b.end();
    }
    total
}
