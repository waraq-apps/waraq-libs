//! P4 of the Slides plan: what egui does with Arabic text, measured without a window.
//!
//! The painter of this crate hands text to egui as it is (egui lays text out left to right and
//! was not built to shape Arabic). Whether the fork the apps use shapes it is measured here, on
//! the CI machine, from the galleys egui itself builds. The numbers go to
//! `WARAQ_PROOF_DIR/p4_report.json`; the test only fails when egui cannot lay out text at all.
//!
//! Three measurements, each a yes or no with its numbers:
//!  * joined: a word is narrower than its letters laid out one by one (contextual forms),
//!  * rtl: the cursor at the start of the text is to the right of the cursor at its end,
//!  * lam_alef: the two letters of the lam-alef ligature are one glyph wide, not two.
#![cfg(feature = "egui")]

use std::sync::Arc;

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, LayerId, RawInput};

const ARABIC: &[u8] = include_bytes!("fonts/IBMPlexSansArabic-400.ttf");
const LATIN: &[u8] = include_bytes!("fonts/Inter-Regular.ttf");

fn fonts() -> FontDefinitions {
    let mut d = FontDefinitions::default();
    d.font_data.insert("latin".into(), Arc::new(FontData::from_static(LATIN)));
    d.font_data.insert("arabic".into(), Arc::new(FontData::from_static(ARABIC)));
    let list = d.families.entry(FontFamily::Proportional).or_default();
    list.insert(0, "latin".into());
    list.insert(1, "arabic".into());
    d
}

struct Measured {
    width: f32,
    start_x: f32,
    end_x: f32,
}

fn measure(ctx: &Context, text: &str) -> Measured {
    let painter = ctx.layer_painter(LayerId::background());
    let g = painter.layout_no_wrap(text.to_string(), FontId::proportional(40.0), Color32::BLACK);
    let n = text.chars().count();
    let start = g.pos_from_cursor(egui::text::CCursor::new(0));
    let end = g.pos_from_cursor(egui::text::CCursor::new(n));
    Measured { width: g.size().x, start_x: start.min.x, end_x: end.min.x }
}

#[test]
fn egui_arabic_measurements() {
    let ctx = Context::default();
    ctx.set_fonts(fonts());
    let words = ["الربع", "فعاليات", "مكتبة", "لا"];
    let mut json = String::from("{\n");
    let mut last: Vec<(String, f32, f32, f32, f32)> = Vec::new();
    // The fonts are applied at the start of the next pass: measure in the third.
    for pass in 0..3 {
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let ctx = ui.ctx().clone();
            let ctx = &ctx;
            if pass < 2 {
                return;
            }
            for w in words {
                let whole = measure(ctx, w);
                let letters: f32 = w.chars().map(|c| measure(ctx, &c.to_string()).width).sum();
                last.push((w.to_string(), whole.width, letters, whole.start_x, whole.end_x));
            }
        });
        output.textures_delta.clear();
    }
    assert_eq!(last.len(), words.len(), "egui laid nothing out");
    let mut joined_all = true;
    let mut rtl_all = true;
    for (w, whole, letters, sx, ex) in &last {
        let joined = *whole < letters - 0.5;
        let rtl = sx > ex;
        joined_all &= joined;
        // The ligature is one glyph: its two cursors sit on the same spot, which says nothing.
        if w.as_str() != "لا" {
            rtl_all &= rtl;
        }
        json.push_str(&format!("  \"{w}\": {{\"width\": {whole:.2}, \"letters_alone\": {letters:.2}, \"start_x\": {sx:.2}, \"end_x\": {ex:.2}, \"joined\": {joined}, \"rtl\": {rtl}}},\n"));
    }
    let lam_alef = last.iter().find(|r| r.0 == "لا").map(|r| r.1 < r.2 - 0.5).unwrap_or(false);
    json.push_str(&format!(
        "  \"verdict\": {{\"joined_forms\": {joined_all}, \"right_to_left\": {rtl_all}, \"lam_alef_ligature\": {lam_alef}}}\n}}\n"
    ));
    eprintln!("{json}");
    let dir = std::env::var("WARAQ_PROOF_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("proofs"));
    std::fs::create_dir_all(&dir).expect("proof dir");
    std::fs::write(dir.join("p4_report.json"), json).expect("write report");
}
