//! The general dialog: both languages, both themes, 100% and 150%; its button order, keys, cursor and mirrored form rows.
//! Pictures for review go to `WARAQ_DESIGN_SHOTS` (CI uploads them with the other design shots).

use std::path::PathBuf;

use egui::{CursorIcon, Key, Pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use waraq_egui_kit::theme;
use waraq_save_prompt::{Btn, Dialog, Lang, Outcome, form_row};

struct App {
    dialog: Option<Dialog>,
    outcome: Option<Outcome>,
    name: String,
    keep: bool,
    cursor: CursorIcon,
}

fn words(lang: Lang) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    (
        lang.pick("Export", "تصدير"),
        lang.pick("Cancel", "إلغاء"),
        lang.pick("Name", "الاسم"),
        lang.pick("Keep the layers", "الاحتفاظ بالطبقات"),
        lang.pick("Export the graph", "تصدير الرسم"),
    )
}

fn harness(dark: bool, lang: Lang, scale: f32) -> Harness<'static, App> {
    let (export, cancel, name, keep, title) = words(lang);
    Harness::builder()
        .with_size(vec2(760.0, 460.0))
        .with_pixels_per_point(scale)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
            waraq_save_prompt::hand::enable(ctx);
        })
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut App| {
                ui.heading(lang.pick("Graph1 - Waraq Material", "رسم1 - مواد ورق"));
                ui.label(lang.pick("The graph stays here.", "الرسم يبقى هنا."));
                if app.dialog.is_none() && app.outcome.is_none() {
                    app.dialog = Some(
                        Dialog::new("export", title)
                            .button(Btn::primary(export).mnemonic(0, Key::E))
                            .button(Btn::plain(cancel).mnemonic(0, Key::C).cancel()),
                    );
                }
                if let Some(dialog) = &mut app.dialog {
                    let (n, k) = (&mut app.name, &mut app.keep);
                    let outcome = dialog.show(ui.ctx(), lang, |ui| {
                        form_row(ui, lang, name, |ui| {
                            ui.add(egui::TextEdit::singleline(n).desired_width(f32::INFINITY));
                        });
                        form_row(ui, lang, "", |ui| {
                            ui.checkbox(k, keep);
                        });
                    });
                    app.cursor = ui.ctx().output(|o| o.cursor_icon);
                    if outcome.is_some() {
                        app.outcome = outcome;
                        app.dialog = None;
                    }
                }
            },
            App { dialog: None, outcome: None, name: lang.pick("graph1", "رسم1").to_string(), keep: true, cursor: CursorIcon::Default },
        )
}

fn save(h: &mut Harness<'static, App>, name: &str) {
    let dir = std::env::var_os("WARAQ_DESIGN_SHOTS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&dir).unwrap();
    h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn pictures_in_both_languages_and_themes_at_100_and_150_percent() {
    for (lang, tag) in [(Lang::Ar, "ar"), (Lang::En, "en")] {
        for dark in [false, true] {
            for (scale, percent) in [(1.0, "100"), (1.5, "150")] {
                let mut h = harness(dark, lang, scale);
                h.run_steps(5);
                let (export, cancel, name, keep, title) = words(lang);
                for label in [export, cancel, name, keep, title] {
                    h.get_by_label(label);
                }
                let theme = if dark { "dark" } else { "light" };
                save(&mut h, &format!("dialog-{tag}-{theme}-{percent}"));
            }
        }
    }
}

#[test]
fn the_primary_button_is_at_the_start_edge_and_the_form_is_mirrored() {
    for lang in [Lang::En, Lang::Ar] {
        let mut h = harness(false, lang, 1.0);
        h.run_steps(5);
        let (export, cancel, name, _, _) = words(lang);
        let (primary, other) = (h.get_by_label(export).rect().center().x, h.get_by_label(cancel).rect().center().x);
        let label = h.get_by_label(name).rect().center().x;
        let field = h.get_by_role(egui::accesskit::Role::TextInput).rect().center().x;
        if lang.is_rtl() {
            assert!(primary > other, "Arabic: the primary button is at the right: {primary} {other}");
            assert!(label > field, "Arabic: the label is right of its field: {label} {field}");
        } else {
            assert!(primary < other, "English: the primary button is at the left: {primary} {other}");
            assert!(label < field, "English: the label is left of its field: {label} {field}");
        }
    }
}

#[test]
fn enter_presses_the_primary_button_and_escape_the_cancel_button() {
    for (key, want) in [(Key::Enter, Outcome::Button(0)), (Key::Escape, Outcome::Button(1))] {
        let mut h = harness(false, Lang::En, 1.0);
        h.run_steps(4);
        h.key_press(key);
        h.run_steps(3);
        assert_eq!(h.state().outcome, Some(want), "{key:?}");
        assert!(h.state().dialog.is_none());
    }
}

#[test]
fn the_buttons_and_the_close_cross_answer_once_and_alt_letters_work() {
    let (export, cancel, ..) = words(Lang::En);
    for (label, want) in [(export, Outcome::Button(0)), (cancel, Outcome::Button(1)), ("Close", Outcome::Button(1))] {
        let mut h = harness(false, Lang::En, 1.0);
        h.run_steps(4);
        h.get_by_label(label).click();
        h.run_steps(3);
        assert_eq!(h.state().outcome, Some(want), "{label}");
    }
    let mut h = harness(false, Lang::En, 1.0);
    h.run_steps(4);
    h.key_combination_modifiers(egui::Modifiers::ALT, &[Key::E]);
    h.run_steps(3);
    assert_eq!(h.state().outcome, Some(Outcome::Button(0)));
}

#[test]
fn every_button_shows_the_hand_cursor() {
    for lang in [Lang::En, Lang::Ar] {
        let (export, cancel, ..) = words(lang);
        for label in [export, cancel] {
            let mut h = harness(false, lang, 1.0);
            h.run_steps(4);
            let center = h.get_by_label(label).rect().center();
            h.hover_at(Pos2::new(center.x, center.y));
            h.run_steps(3);
            assert_eq!(h.state().cursor, CursorIcon::PointingHand, "{label}");
        }
    }
}
