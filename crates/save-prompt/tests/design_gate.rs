//! The gate on the shared pieces themselves, and the sample set of the standard screenshots: the seven screens built
//! from the shared controls, in every variant. A program's own `tests/design_gate.rs` looks the same with its own
//! screens.

use egui::{Align, Context, Frame, Margin, Ui, vec2};
use egui_kittest::Harness;
use waraq_egui_kit::{
    Tokens,
    about::About,
    fonts::{Weight, rich},
    lang,
};
use waraq_save_prompt::{
    Lang, SavePrompt,
    controls::{Account, UpdateState, account_card, gear_button, theme_toggle, update_icon},
    gate::{self, Options},
    shots::{self, Variant},
};

struct Demo {
    screen: &'static str,
    prompt: Option<SavePrompt>,
    dark: bool,
}

fn header(ui: &mut Ui, lang: Lang, state: &mut Demo, update: UpdateState) {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, 36.0), lang.row_layout(Align::Center), |ui| {
        ui.label(rich(lang.pick("Waraq Write", "كتابة ورق"), 17.0, Weight::Bold, Tokens::of(ui).color.ink));
        // The controls sit at the end of the bar.
        let end = if lang.is_rtl() { egui::Layout::left_to_right(Align::Center) } else { egui::Layout::right_to_left(Align::Center) };
        ui.with_layout(end, |ui| {
            let _ = gear_button(ui, lang);
            if let Some(dark) = theme_toggle(ui, lang, state.dark) {
                state.dark = dark;
            }
            let _ = update_icon(ui, lang, update);
        });
    });
}

fn card(ui: &mut Ui, title: &str, line: &str) {
    let t = Tokens::of(ui);
    Frame::new()
        .fill(t.color.panel)
        .stroke(egui::Stroke::new(1.0, t.color.line))
        .corner_radius(t.corner("r-lg"))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(rich(title, 14.5, Weight::SemiBold, t.color.ink));
            ui.label(rich(line, 12.5, Weight::Regular, t.color.mute));
        });
    ui.add_space(8.0);
}

fn draw(ctx: &Context, ui: &mut Ui, lang: Lang, state: &mut Demo) {
    lang::root(ui, lang, |ui| match state.screen {
        "home" => {
            header(ui, lang, state, UpdateState::Available(2));
            ui.add_space(12.0);
            card(ui, lang.pick("Letter to the municipality", "خطاب إلى البلدية"), lang.pick("Edited today", "عُدّل اليوم"));
            card(ui, lang.pick("Quarterly report", "التقرير الربعي"), lang.pick("Edited yesterday", "عُدّل أمس"));
        }
        "settings" => {
            header(ui, lang, state, UpdateState::None);
            ui.add_space(12.0);
            card(ui, lang.pick("Language", "اللغة"), lang.pick("English", "العربية"));
            card(ui, lang.pick("Appearance", "المظهر"), lang.pick("Follows the system", "يتبع النظام"));
        }
        "account" => {
            header(ui, lang, state, UpdateState::None);
            ui.add_space(12.0);
            let action = lang.pick("Sign out", "تسجيل الخروج");
            // A narrow column: the long name and e-mail are cut off with an ellipsis, the button stays in place.
            ui.scope(|ui| {
                ui.set_max_width(330.0);
                account_card(
                    ui,
                    lang,
                    &Account {
                        name: lang.pick("Khaled Ibrahim Abdulaziz Al-Mansour", "خالد إبراهيم عبدالعزيز المنصور"),
                        email: "khaled.almansour.long.address@example-company.com",
                    },
                    action,
                );
            });
            ui.add_space(8.0);
            account_card(ui, lang, &Account { name: lang.pick("Sara", "سارة"), email: "sara@example.com" }, action);
        }
        "about" => {
            header(ui, lang, state, UpdateState::None);
            let about = About {
                lang,
                name_en: "Waraq Write",
                name_ar: "كتابة ورق",
                version: "0.21.0-waraq.1",
                description: lang.pick("Write documents, in Arabic and English.", "اكتب مستنداتك بالعربية والإنجليزية."),
                mark: None,
            };
            let _ = about.show_modal(ctx);
        }
        "save-prompt" => {
            header(ui, lang, state, UpdateState::None);
            ui.add_space(12.0);
            card(ui, lang.pick("Letter to the municipality", "خطاب إلى البلدية"), lang.pick("Edited today", "عُدّل اليوم"));
            if let Some(prompt) = &mut state.prompt {
                let _ = prompt.show(ctx, lang);
            }
        }
        "update" => {
            header(ui, lang, state, UpdateState::Checking);
            ui.add_space(16.0);
            for (name, s) in [
                (lang.pick("Up to date", "محدّث"), UpdateState::None),
                (lang.pick("Update available", "يتوفر تحديث"), UpdateState::Available(3)),
                (lang.pick("Checking", "جارٍ التحقق"), UpdateState::Checking),
            ] {
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 36.0), lang.row_layout(Align::Center), |ui| {
                    let _ = update_icon(ui, lang, s);
                    ui.label(name);
                });
            }
        }
        _ => {
            header(ui, lang, state, UpdateState::None);
            ui.add_space(12.0);
            card(ui, lang.pick("Text", "النص"), lang.pick("Font, size and colour", "الخط والحجم واللون"));
            card(ui, lang.pick("Paragraph", "الفقرة"), lang.pick("Alignment and spacing", "المحاذاة والتباعد"));
        }
    });
}

fn make(screen: &str, variant: Variant) -> Harness<'static, Demo> {
    let screens = shots::SCREENS;
    let screen = screens.iter().copied().find(|s| *s == screen).expect("a standard screen");
    let lang = variant.lang;
    let prompt = (screen == "save-prompt").then(|| SavePrompt::new("مستند1"));
    shots::harness(vec2(760.0, 460.0), variant, Demo { screen, prompt, dark: variant.dark }, move |ui, state| {
        let ctx = ui.ctx().clone();
        draw(&ctx, ui, lang, state);
    })
}

#[test]
fn the_shared_pieces_pass_their_own_gate() {
    shots::run("waraq-design-sample", &Options::default(), make);
}

#[test]
fn there_is_no_native_message_box_in_the_shared_crates() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let found = gate::native_dialogs(root);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_gate_catches_what_it_should() {
    // A screen that breaks the rules: a Latin word in the Arabic UI, a forbidden word, a control outside the window.
    let variant = Variant { lang: Lang::Ar, dark: false, scale: 1.0 };
    let mut h = shots::harness(vec2(300.0, 200.0), variant, (), |ui, ()| {
        ui.label("Hello");
        ui.label("مجاني تماماً");
        ui.label(["cr", "aft"].concat());
        ui.add_space(300.0);
        let _ = ui.button("خارج");
    });
    h.run_steps(4);
    let found = gate::check(&mut h, Lang::Ar, &Options::default());
    let rules: Vec<&str> = found.iter().map(|v| v.rule).collect();
    assert!(rules.contains(&"language"), "{found:?}");
    assert!(rules.contains(&"forbidden-word"), "{found:?}");
}
