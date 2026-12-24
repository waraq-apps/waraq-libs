//! Number-led types: KPI cards, stat rows, process cards, scenario cards, quarter tiles.

use super::{B, LINE, Ts};
use crate::model::{KpiCards, ProcessCards, QuarterTiles, ScenarioCards, StatRows};
use crate::scene::{HAlign, VAlign};
use crate::strings;
use crate::text;

fn big(size: f32, color: crate::palette::Rgb) -> Ts {
    Ts { size, bold: true, italic: false, color, h: HAlign::Left, v: VAlign::Top, max_lines: 1 }
}

/// Progress of card `i` in percent, when given and finite.
fn prog_of(d: &KpiCards, i: usize) -> Option<f64> {
    d.progress.get(i).copied().flatten().filter(|p| p.is_finite() && *p >= 0.0)
}

pub(super) fn kpi_cards(b: &mut B, d: &KpiCards) -> f32 {
    let n = d.items.len();
    if n == 0 {
        b.warn("empty", "kpi_cards");
        return b.sp(40.0);
    }
    if n > 6 {
        b.warn("too_many", "kpi_cards");
    }
    let per = if n <= 4 { n } else { n.div_ceil(2) };
    let gap = b.sp(12.0);
    let cw = (b.w - gap * (per as f32 - 1.0)) / per as f32;
    let pad = b.sp(12.0);
    let inner = cw - 2.0 * pad;
    let ts_text = b.ts(10.0, false, b.pal.mute).lines(3);
    let words = strings::words(b.rtl);
    let ts_prog = b.ts(9.0, true, b.pal.ink).lines(1);
    let prog_h = b.block_h(&ts_prog, 1);
    let mut y = 0.0f32;
    for (ri, row) in d.items.chunks(per).enumerate() {
        let mut hmax = 0.0f32;
        let mut prepared = Vec::new();
        for it in row {
            let size = b.fit_size(&it.value, 30.0, true, inner);
            let lines = b.wrap(&it.text, &ts_text, inner);
            let mut h = pad + size * LINE + b.sp(4.0) + b.block_h(&ts_text, lines.len()) + pad;
            if prog_of(d, ri * per + prepared.len()).is_some() {
                h += b.sp(8.0) + b.sp(6.0) + b.sp(4.0) + prog_h;
            }
            hmax = hmax.max(h);
            prepared.push((size, lines));
        }
        for (ci, it) in row.iter().enumerate() {
            let x = ci as f32 * (cw + gap);
            let (size, lines) = prepared[ci].clone();
            b.begin(&format!("Card {}", ri * per + ci + 1));
            b.card(x, y, cw, hmax);
            let color = b.tone_or(&it.tone, "ink");
            b.text(x + pad, y + pad, inner, size * LINE, &it.value, &big(size, color));
            let ty = y + pad + size * LINE + b.sp(4.0);
            b.text_lines(x + pad, ty, inner, hmax, &it.text, lines, &ts_text);
            if let Some(p) = prog_of(d, ri * per + ci) {
                let bar_h = b.sp(6.0);
                let ly = y + hmax - pad - prog_h;
                let by = ly - b.sp(4.0) - bar_h;
                let (track, fill) = (b.pal.track, b.pal.blue);
                b.rfill(x + pad, by, inner, bar_h, track, bar_h / 2.0);
                b.rfill(x + pad, by, (inner * (p.clamp(0.0, 100.0) as f32) / 100.0).max(bar_h), bar_h, fill, bar_h / 2.0);
                let label = format!("{}% {}", text::num(p), words.of_target);
                b.text(x + pad, ly, inner, prog_h, &label, &ts_prog);
            }
            b.end();
        }
        y += hmax + gap;
    }
    y - gap
}

pub(super) fn stat_rows(b: &mut B, d: &StatRows) -> f32 {
    if d.items.is_empty() {
        b.warn("empty", "stat_rows");
        return b.sp(40.0);
    }
    if d.items.len() > 5 {
        b.warn("too_many", "stat_rows");
    }
    // The value on the left, its words on the right: the rows use the whole width.
    let w = b.w;
    let gap = b.sp(12.0);
    let vmax = w * 0.46;
    let size = d.items.iter().map(|it| b.fit_size(&it.value, 34.0, true, vmax)).fold(f32::MAX, f32::min);
    let vw = (d.items.iter().map(|it| b.width_of(&it.value, &big(size, b.pal.ink))).fold(0.0f32, f32::max) / 0.94 + b.sp(6.0)).min(vmax);
    let tx = vw + b.sp(16.0);
    let tw = (w - tx).max(b.sp(30.0));
    let ts_text = b.ts(12.0, false, b.pal.mute).lines(3).middle();
    let mut y = 0.0f32;
    for (i, it) in d.items.iter().enumerate() {
        if i > 0 {
            b.hair(0.0, y, w);
        }
        let lines = b.wrap(&it.text, &ts_text, tw);
        let val_h = size * LINE;
        let h = val_h.max(b.block_h(&ts_text, lines.len())) + 2.0 * gap;
        b.begin(&format!("Row {}", i + 1));
        let color = b.tone_or(&it.tone, "ink");
        b.text(0.0, y, vw, h, &it.value, &big(size, color).middle());
        b.text_lines(tx, y, tw, h, &it.text, lines, &ts_text);
        b.end();
        y += h;
    }
    y
}

pub(super) fn process_cards(b: &mut B, d: &ProcessCards) -> f32 {
    let n = d.cards.len();
    if n == 0 {
        b.warn("empty", "process_cards");
        return b.sp(40.0);
    }
    if n > 4 {
        b.warn("too_many", "process_cards");
    }
    let per = n.min(4);
    let gap = b.sp(36.0);
    let cw = (b.w - gap * (per as f32 - 1.0)) / per as f32;
    let pad = b.sp(14.0);
    let arrow_c = b.pal.line_strong.mix(b.pal.paper, 0.45);
    let ts_title_base = b.ts(13.0, true, b.pal.ink).lines(2);
    let ts_text_base = b.ts(10.0, false, b.pal.ink).lines(3);
    let mut y = 0.0f32;
    for (ri, row) in d.cards.chunks(per).enumerate() {
        // Same height for the cards of a row.
        let mut hmax = b.sp(84.0);
        let mut prepared = Vec::new();
        for c in row {
            let fill = b.tone_or(&c.tone, "blue");
            let size = b.fit_size(&c.value, 34.0, true, cw * 0.4);
            let nw = (b.width_of(&c.value, &big(size, fill)) + b.sp(12.0)).max(b.sp(34.0));
            let tw = cw - 2.0 * pad - nw;
            let mut ts_t = ts_title_base;
            ts_t.color = b.pal.on(fill);
            let mut ts_x = ts_text_base;
            ts_x.color = b.on_soft(fill);
            let tl = b.wrap(&c.title, &ts_t, tw);
            let xl = b.wrap(&c.text, &ts_x, tw);
            let h = 2.0 * pad + (size * LINE).max(b.block_h(&ts_t, tl.len()) + b.sp(4.0) + b.block_h(&ts_x, xl.len()));
            hmax = hmax.max(h);
            prepared.push((fill, size, nw, tw, ts_t, ts_x, tl, xl));
        }
        for (ci, c) in row.iter().enumerate() {
            let (fill, size, nw, tw, ts_t, ts_x, tl, xl) = prepared[ci].clone();
            let x = ci as f32 * (cw + gap);
            b.begin(&format!("Card {}", ri * per + ci + 1));
            b.rfill(x, y, cw, hmax, fill, b.sp(8.0));
            let on = b.pal.on(fill);
            b.text(x + pad, y + pad, nw, size * LINE, &c.value, &big(size, on));
            let tx = x + pad + nw;
            let used = b.text_lines(tx, y + pad, tw, hmax, &c.title, tl, &ts_t);
            b.text_lines(tx, y + pad + used + b.sp(4.0), tw, hmax, &c.text, xl, &ts_x);
            b.end();
            if ci + 1 < row.len() {
                b.arrow(x + cw + b.sp(6.0), y + hmax / 2.0 - b.sp(9.0), gap - b.sp(12.0), b.sp(18.0), arrow_c);
            }
        }
        y += hmax + b.sp(12.0);
    }
    y - b.sp(12.0)
}

pub(super) fn scenario_cards(b: &mut B, d: &ScenarioCards) -> f32 {
    let n = d.cards.len();
    if n == 0 {
        b.warn("empty", "scenario_cards");
        return b.sp(40.0);
    }
    if n > 4 {
        b.warn("too_many", "scenario_cards");
    }
    let per = n.min(4);
    let gap = b.sp(14.0);
    let cw = (b.w - gap * (per as f32 - 1.0)) / per as f32;
    let pad = b.sp(14.0);
    let inner = cw - 2.0 * pad;
    let rule = b.sp(4.0);
    let ts_title = b.ts(13.0, true, b.pal.ink).lines(2);
    let ts_assume = b.ts(9.0, false, b.pal.mute).lines(2);
    let ts_note = b.ts(10.0, false, b.pal.mute).lines(2);
    let big_size = b.f(30.0);
    let mut y = 0.0f32;
    for (ri, row) in d.cards.chunks(per).enumerate() {
        let mut hmax = 0.0f32;
        let mut prepared = Vec::new();
        for c in row {
            let tl = b.wrap(&c.title, &ts_title, inner);
            let al = b.wrap(&c.assumption, &ts_assume, inner);
            let mut nums = Vec::new();
            for nm in c.numbers.iter().take(3) {
                let vw = (b.width_of(&nm.value, &big(big_size, b.pal.ink)) + b.sp(10.0)).min(inner * 0.55);
                let nl = b.wrap(&nm.text, &ts_note, inner - vw);
                nums.push((vw, nl));
            }
            let h = rule
                + pad
                + b.block_h(&ts_title, tl.len())
                + b.sp(2.0)
                + b.block_h(&ts_assume, al.len())
                + b.sp(10.0)
                + nums.len() as f32 * (big_size * LINE + b.sp(6.0))
                + pad
                - b.sp(6.0);
            hmax = hmax.max(h);
            prepared.push((tl, al, nums));
        }
        for (ci, c) in row.iter().enumerate() {
            let (tl, al, nums) = prepared[ci].clone();
            let x = ci as f32 * (cw + gap);
            let tone = b.tone_or(&c.tone, "blue");
            b.begin(&format!("Card {}", ri * per + ci + 1));
            b.card(x, y, cw, hmax);
            b.fill(x, y, cw, rule, tone);
            let mut ty = y + rule + pad;
            ty += b.text_lines(x + pad, ty, inner, hmax, &c.title, tl, &ts_title) + b.sp(2.0);
            ty += b.text_lines(x + pad, ty, inner, hmax, &c.assumption, al, &ts_assume) + b.sp(10.0);
            for (k, nm) in c.numbers.iter().take(3).enumerate() {
                let (vw, nl) = nums[k].clone();
                let color = if k == 0 { tone } else { b.pal.ink };
                b.text(x + pad, ty, vw, big_size * LINE, &nm.value, &big(big_size, color));
                let tsm = ts_note.middle();
                b.text_lines(x + pad + vw, ty, inner - vw, big_size * LINE, &nm.text, nl, &tsm);
                ty += big_size * LINE + b.sp(6.0);
            }
            b.end();
        }
        y += hmax + gap;
    }
    y - gap
}

pub(super) fn quarter_tiles(b: &mut B, d: &QuarterTiles) -> f32 {
    let n = d.tiles.len();
    if n == 0 {
        b.warn("empty", "quarter_tiles");
        return b.sp(40.0);
    }
    if n > 4 {
        b.warn("too_many", "quarter_tiles");
    }
    let per = n.min(4);
    let gap = b.sp(12.0);
    let tw = (b.w - gap * (per as f32 - 1.0)) / per as f32;
    let pad = b.sp(12.0);
    let inner = tw - 2.0 * pad;
    let ts_bul = b.ts(10.0, false, b.pal.ink).lines(3);
    let mut y = 0.0f32;
    for (ri, row) in d.tiles.chunks(per).enumerate() {
        let head_size = b.fit_size(&row.iter().map(|t| t.headline.clone()).max_by_key(|s| s.chars().count()).unwrap_or_default(), 20.0, true, inner);
        let tile_h = pad + b.f(10.0) * LINE + b.sp(2.0) + head_size * LINE + b.sp(2.0) + b.f(11.0) * LINE + pad;
        // Bullets under each tile.
        let mut bullet_lines = Vec::new();
        let mut bmax = 0.0f32;
        for t in row {
            let mut v = Vec::new();
            let mut total = 0.0f32;
            for bl in t.bullets.iter().take(3) {
                let lines = b.wrap(bl, &ts_bul, inner - b.sp(12.0));
                total += b.block_h(&ts_bul, lines.len()) + b.sp(8.0);
                v.push(lines);
            }
            bmax = bmax.max(total);
            bullet_lines.push(v);
        }
        for (ci, t) in row.iter().enumerate() {
            let x = ci as f32 * (tw + gap);
            let fill = b.tone_or(&t.tone, "blue");
            let on = b.pal.on(fill);
            b.begin(&format!("Tile {}", ri * per + ci + 1));
            b.rfill(x, y, tw, tile_h, fill, b.sp(8.0));
            let ts_p = b.ts(10.0, false, b.on_soft(fill)).lines(1);
            let mut ty = y + pad;
            ty += b.text(x + pad, ty, inner, tile_h, &t.period, &ts_p) + b.sp(2.0);
            ty += b.text(x + pad, ty, inner, tile_h, &t.headline, &big(head_size, on)) + b.sp(2.0);
            let ts_v = b.ts(11.0, false, on).lines(1);
            b.text(x + pad, ty, inner, tile_h, &t.value, &ts_v);
            // Bullets.
            let mut by = y + tile_h + b.sp(10.0);
            let dot_c = fill;
            for (k, lines) in bullet_lines[ci].iter().enumerate() {
                let h = b.block_h(&ts_bul, lines.len());
                b.dot(x + b.sp(4.0), by + b.f(10.0) * LINE / 2.0, b.sp(6.0), Some(dot_c), None);
                b.text_lines(x + b.sp(12.0), by, inner - b.sp(12.0) + pad, h, &t.bullets[k], lines.clone(), &ts_bul);
                by += h + b.sp(8.0);
            }
            b.end();
        }
        y += tile_h + b.sp(10.0) + bmax + b.sp(4.0);
    }
    if !d.summary.trim().is_empty() {
        let ts = b.ts(11.0, true, b.pal.ink).lines(2);
        let w = b.w;
        y += b.text(0.0, y, w, b.sp(20.0), &d.summary, &ts);
    }
    y
}
