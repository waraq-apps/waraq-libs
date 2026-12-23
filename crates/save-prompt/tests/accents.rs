//! A program's accent reaches the shared controls and the unsaved-changes prompt: the main button, the update badge and
//! the avatar take it, and the ink on it reads (AA) in light and dark. Pictures of each accent, and of the kit's blue
//! before any accent is set, go to the design-shots folder as `accent-<name>-<controls|prompt>-en-<light|dark>-100.png`.

use egui::{Align, Color32, vec2};
use waraq_save_prompt::{
    Accent, Lang, SavePrompt,
    controls::{Account, UpdateState, account_card, theme_toggle, update_icon},
    set_accent,
    shots::{self, Variant},
};

/// The accents of the programs' own themes (their `theme.rs`, default branches of 22 Dec): a name, then (light solid, light
/// hover) and (dark solid, dark hover). A program with no hover colour of its own repeats its solid.
const ACCENTS: [(&str, [u8; 3], [u8; 3], [u8; 3], [u8; 3]); 4] = [
    ("write", [0x3B, 0x5B, 0xDB], [0x3B, 0x5B, 0xDB], [0x7A, 0x93, 0xF0], [0x7A, 0x93, 0xF0]),
    ("sheets", [0x10, 0x7C, 0x41], [0x0B, 0x5E, 0x31], [0x5C, 0xC5, 0x87], [0x3F, 0xA8, 0x6C]),
    ("slides", [0xD9, 0x5A, 0x1A], [0xD9, 0x5A, 0x1A], [0xF2, 0x6B, 0x1D], [0xF2, 0x6B, 0x1D]),
    ("pdf", [0x1B, 0x63, 0xE0], [0x1B, 0x63, 0xE0], [0x4B, 0x8B, 0xF5], [0x4B, 0x8B, 0xF5]),
];

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn make(screen: &'static str, variant: Variant, accent: Option<Accent>) -> egui_kittest::Harness<'static, Option<SavePrompt>> {
    let lang = variant.lang;
    let prompt = (screen == "prompt").then(|| SavePrompt::new("Report"));
    shots::harness(vec2(520.0, 300.0), variant, prompt, move |ui, prompt| {
        let ctx = ui.ctx().clone();
        match accent {
            Some(accent) => set_accent(&ctx, accent),
            None => waraq_save_prompt::clear_accent(&ctx),
        }
        waraq_egui_kit::lang::root(ui, lang, |ui| {
            let width = ui.available_width();
            ui.allocate_ui_with_layout(vec2(width, 36.0), lang.row_layout(Align::Center), |ui| {
                let _ = theme_toggle(ui, lang, variant.dark);
                let _ = update_icon(ui, lang, UpdateState::Available(3));
                let _ = update_icon(ui, lang, UpdateState::Checking);
            });
            ui.add_space(8.0);
            let _ = account_card(ui, lang, &Account { name: "Sara", email: "sara@example.com" }, "Sign out");
            if let Some(prompt) = prompt {
                let _ = prompt.show(&ctx, lang);
            }
        });
    })
}

#[test]
fn every_accent_reads_and_its_pictures_are_saved() {
    let variants = [Variant { lang: Lang::En, dark: false, scale: 1.0 }, Variant { lang: Lang::En, dark: true, scale: 1.0 }];
    for variant in variants {
        for screen in ["controls", "prompt"] {
            let mut h = make(screen, variant, None);
            h.run_steps(4);
            shots::save(&mut h, "accent-kit-blue", screen, variant);
        }
    }
    for (name, light, light_hover, dark, dark_hover) in ACCENTS {
        for variant in variants {
            let accent = if variant.dark { Accent::new(rgb(dark), rgb(dark_hover)) } else { Accent::new(rgb(light), rgb(light_hover)) };
            assert!(accent.reads(), "{name} {}: the ink does not read on the accent", variant.tag());
            for screen in ["controls", "prompt"] {
                let mut h = make(screen, variant, Some(accent));
                h.run_steps(4);
                shots::save(&mut h, &format!("accent-{name}"), screen, variant);
            }
        }
    }
}
