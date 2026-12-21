//! The card in both languages and both themes at 100% and 150%, its keys and its cursor; pictures for review
//! (`WARAQ_SNAPSHOT_DIR`; CI uploads the PNGs).

use std::path::PathBuf;

use egui::{CursorIcon, Key, Modifiers, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use waraq_egui_kit::theme;
use waraq_save_prompt::{Answer, Lang, SavePrompt, question, words};

const NAME: &str = "مستند1";

struct App {
    prompt: Option<SavePrompt>,
    answer: Option<Answer>,
    cursor: CursorIcon,
    icon: Option<egui::TextureHandle>,
}

/// A small blue square standing for the program's icon.
fn icon(ctx: &egui::Context) -> egui::TextureHandle {
    let mut image = egui::ColorImage::filled([64, 64], egui::Color32::from_rgb(31, 107, 214));
    for y in 20..44 {
        for x in 20..44 {
            image.pixels[y * 64 + x] = egui::Color32::WHITE;
        }
    }
    ctx.load_texture("test-icon", image, egui::TextureOptions::LINEAR)
}

fn harness(dark: bool, lang: Lang, scale: f32) -> Harness<'static, App> {
    Harness::builder()
        .with_size(vec2(760.0, 460.0))
        .with_pixels_per_point(scale)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
        })
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut App| {
                // The window behind: a page with a title and a few lines.
                ui.vertical(|ui| {
                    ui.heading(lang.pick("Document1 - Waraq Write", "مستند1 - كتابة ورق"));
                    for _ in 0..6 {
                        ui.label(lang.pick("The text of the document goes here, line after line.", "نص المستند يكتب هنا، سطراً بعد سطر."));
                    }
                });
                let icon = app.icon.get_or_insert_with(|| icon(ui.ctx())).id();
                if let Some(prompt) = &mut app.prompt {
                    if let Some(answer) = prompt.show(ui.ctx(), lang) {
                        app.answer = Some(answer);
                        app.prompt = None;
                    }
                    app.cursor = ui.ctx().output(|o| o.cursor_icon);
                } else {
                    app.prompt = None;
                }
                let _ = icon;
            },
            App { prompt: None, answer: None, cursor: CursorIcon::Default, icon: None },
        )
}

fn open(h: &mut Harness<'static, App>) {
    h.run_steps(2);
    let id = h.state().icon.as_ref().expect("icon").id();
    h.state_mut().prompt = Some(SavePrompt::new(NAME).icon(id));
    h.run_steps(4);
}

fn save(h: &mut Harness<'static, App>, name: &str) {
    let dir = std::env::var_os("WARAQ_SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&dir).unwrap();
    h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn pictures_in_both_languages_and_themes_at_100_and_150_percent() {
    for (lang, tag) in [(Lang::Ar, "ar"), (Lang::En, "en")] {
        for dark in [false, true] {
            for (scale, percent) in [(1.0, "100"), (1.5, "150")] {
                let mut h = harness(dark, lang, scale);
                open(&mut h);
                let w = words(lang);
                h.get_by_label(w.save);
                h.get_by_label(w.dont_save);
                h.get_by_label(w.cancel);
                h.get_by_label(w.close);
                h.get_by_label(w.detail);
                let theme = if dark { "dark" } else { "light" };
                save(&mut h, &format!("save-prompt-{tag}-{theme}-{percent}"));
            }
        }
    }
}

#[test]
fn the_buttons_are_in_the_order_of_office() {
    for lang in [Lang::En, Lang::Ar] {
        let mut h = harness(false, lang, 1.0);
        open(&mut h);
        let w = words(lang);
        let (save, dont, cancel) =
            (h.get_by_label(w.save).rect().center().x, h.get_by_label(w.dont_save).rect().center().x, h.get_by_label(w.cancel).rect().center().x);
        if lang.is_rtl() {
            assert!(save > dont && dont > cancel, "Arabic reads right to left: {save} {dont} {cancel}");
        } else {
            assert!(save < dont && dont < cancel, "English reads left to right: {save} {dont} {cancel}");
        }
        // The group sits at the end of the card: the right in English, the left in Arabic.
        let close = h.get_by_label(w.close).rect().center().x;
        let mid = 380.0;
        assert_eq!(close > mid, !lang.is_rtl(), "the ✕ is at the end of the card");
    }
}

#[test]
fn each_answer_comes_out_once() {
    let w = words(Lang::En);
    let cases: [(&str, Answer); 3] = [(w.save, Answer::Save), (w.dont_save, Answer::DontSave), (w.cancel, Answer::Cancel)];
    for (label, expected) in cases {
        let mut h = harness(false, Lang::En, 1.0);
        open(&mut h);
        h.get_by_label(label).click();
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(expected), "{label}");
        assert!(h.state().prompt.is_none());
    }
    let mut h = harness(false, Lang::Ar, 1.0);
    open(&mut h);
    h.get_by_label(words(Lang::Ar).close).click();
    h.run_steps(3);
    assert_eq!(h.state().answer, Some(Answer::Cancel), "the ✕ cancels");
}

#[test]
fn enter_saves_and_escape_cancels() {
    let mut h = harness(false, Lang::En, 1.0);
    open(&mut h);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().answer, Some(Answer::Save));

    let mut h = harness(true, Lang::Ar, 1.0);
    open(&mut h);
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert_eq!(h.state().answer, Some(Answer::Cancel));
}

#[test]
fn the_alt_letters_pick_an_answer() {
    for (key, expected) in [(Key::S, Answer::Save), (Key::N, Answer::DontSave), (Key::C, Answer::Cancel)] {
        let mut h = harness(false, Lang::En, 1.0);
        open(&mut h);
        h.key_combination_modifiers(Modifiers::ALT, &[key]);
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(expected), "Alt+{key:?}");
    }
}

#[test]
fn every_button_shows_the_hand() {
    for lang in [Lang::En, Lang::Ar] {
        let w = words(lang);
        for label in [w.save, w.dont_save, w.cancel, w.close] {
            let mut h = harness(false, lang, 1.0);
            open(&mut h);
            h.get_by_label(label).hover();
            h.run_steps(3);
            assert_eq!(h.state().cursor, CursorIcon::PointingHand, "{label}");
        }
    }
}

#[test]
fn the_name_keeps_its_own_order() {
    let ar = question(Lang::Ar, "report.docx");
    let en = question(Lang::En, NAME);
    assert!(ar.starts_with("هل تريد حفظ التغييرات على \"\u{2068}report.docx\u{2069}\"؟"), "{ar}");
    assert!(en.ends_with("\"\u{2068}مستند1\u{2069}\"?"), "{en}");
    // A very long name keeps its start and its end.
    let long = question(Lang::En, &"a".repeat(30).chars().chain("-final.docx".chars()).collect::<String>());
    assert!(long.contains('…') && long.contains("final.docx"), "{long}");
}

/// A press and release of the primary button at `at`, with the pointer moved there first.
fn tap(h: &mut Harness<'static, App>, at: egui::Pos2) {
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(1);
    }
    h.run_steps(2);
}

#[test]
fn the_close_box_takes_a_click_at_its_centre_and_near_its_edges() {
    for lang in [Lang::En, Lang::Ar] {
        let w = words(lang);
        let probe = h_rect(lang, w.close);
        let inside = 2.0;
        for at in [
            probe.center(),
            probe.left_top() + vec2(inside, inside),
            probe.right_top() + vec2(-inside, inside),
            probe.left_bottom() + vec2(inside, -inside),
            probe.right_bottom() + vec2(-inside, -inside),
        ] {
            let mut h = harness(false, lang, 1.0);
            open(&mut h);
            tap(&mut h, at);
            assert_eq!(h.state().answer, Some(Answer::Cancel), "one click at {at:?} on the ✕ answers at once ({lang:?})");
            assert!(h.state().prompt.is_none(), "the prompt is gone after that one click");
        }
    }
}

fn h_rect(lang: Lang, label: &str) -> egui::Rect {
    let mut h = harness(false, lang, 1.0);
    open(&mut h);
    h.get_by_label(label).rect()
}

#[test]
fn the_card_is_centred_on_its_own_window_and_in_front_of_the_page() {
    for lang in [Lang::En, Lang::Ar] {
        let mut h = harness(false, lang, 1.0);
        open(&mut h);
        let w = words(lang);
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(760.0, 460.0));
        let buttons = [w.save, w.dont_save, w.cancel].map(|label| h.get_by_label(label).rect());
        let group = buttons.iter().fold(buttons[0], |all, rect| all.union(*rect));
        // The ✕ sits 12 points inside the card's end edge (right in English, left in Arabic), and the card is 460 wide.
        let close = h.get_by_label(w.close).rect();
        let edge = if lang.is_rtl() { close.left() - 12.0 } else { close.right() + 12.0 };
        let half = if lang.is_rtl() { -230.0 } else { 230.0 };
        assert!((edge - (window.center().x + half)).abs() < 2.0, "the card is centred across the window: edge {edge}");
        let question = h.get_by_label(w.detail).rect();
        assert!(question.center().y < group.center().y, "the text is above the buttons");
        assert!((((close.top() - 12.0 + group.bottom() + 24.0) / 2.0) - window.center().y).abs() < 12.0, "the card is centred down the window");
        // In front: a click on a button reaches the card, not the page behind it.
        tap(&mut h, buttons[0].center());
        assert_eq!(h.state().answer, Some(Answer::Save), "the click reached the prompt in front");
    }
}
