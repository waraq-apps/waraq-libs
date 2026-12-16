//! What the panel shows, in both languages, and pictures of it for review
//! (`WARAQ_SNAPSHOT_DIR`; CI uploads the PNGs).

use std::path::PathBuf;

use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use waraq_egui_kit::theme;
use waraq_reports::{Config, Kind, Lang, Mine, Release, Report, Reports, Status, Tab, words};

fn mine() -> Mine {
    let report = |id, kind, status, text: &str, fixed_in: &str, reply: &str| Report {
        id,
        date: "2026-12-16".into(),
        kind,
        text: text.into(),
        version: "0.21.0-waraq.1".into(),
        status,
        fixed_in: fixed_in.into(),
        reply: reply.into(),
        from: String::new(),
    };
    Mine {
        all: false,
        items: vec![
            report(41, Kind::Bug, Status::New, "لا يُحفظ الملف على القرص D:", "", ""),
            report(38, Kind::Idea, Status::Planned, "أريد اختصاراً لإدراج جدول", "", "سنضيفه."),
            report(12, Kind::Bug, Status::Done, "رقم الإصدار 0.20.0 معكوس", "0.21.0-waraq.1", "أُصلح."),
            report(7, Kind::Liked, Status::WontFix, "Dark mode is great", "", ""),
        ],
    }
}

fn releases() -> Vec<Release> {
    vec![Release {
        version: "0.21.0-waraq.1".into(),
        date: "2026-12-16".into(),
        notes: "تحسينات في الحفظ والطباعة.".into(),
        fixed: 2,
        fixes: vec![(Kind::Bug, "رقم الإصدار يظهر بترتيبه الصحيح.".into())],
    }]
}

struct App {
    panel: Option<Reports>,
}

fn harness(dark: bool, lang: Lang, offline: bool) -> Harness<'static, App> {
    Harness::builder()
        .with_size(vec2(900.0, 640.0))
        .with_pixels_per_point(1.0)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
        })
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut App| {
                let panel = app.panel.get_or_insert_with(|| {
                    let mut cfg = Config::new("write", "0.21.0-waraq.1");
                    cfg.data_dir = std::env::temp_dir().join("waraq-reports-pictures");
                    Reports::with_lists(cfg, ui.ctx(), mine(), releases(), offline)
                });
                panel.button(ui, lang);
                panel.show(ui.ctx(), lang);
            },
            App { panel: None },
        )
}

fn save(h: &mut Harness<'static, App>, name: &str) {
    let dir = std::env::var_os("WARAQ_SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&dir).unwrap();
    h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn the_button_opens_three_tabs() {
    for (lang, tag) in [(Lang::Ar, "ar"), (Lang::En, "en")] {
        for dark in [false, true] {
            let theme = if dark { "dark" } else { "light" };
            let w = words(lang);
            let mut h = harness(dark, lang, false);
            h.run_steps(4);
            h.get_by_label(w.entry).click();
            h.run_steps(4);
            assert!(h.state().panel.as_ref().unwrap().is_open());
            // Everything is on the screen: rows are as tall as their content.
            let close = h.get_by_label(w.close).rect();
            let title = h.get_by_label(w.tabs[0]).rect();
            assert!(title.top() > 0.0 && close.bottom() < 640.0 && title.height() < 60.0, "{title:?} {close:?}");
            h.get_by_label(w.send);
            save(&mut h, &format!("reports-{tag}-{theme}-send"));
            h.get_by_label(w.tabs[1]).click();
            h.run_steps(4);
            h.get_by_label_contains("لا يُحفظ الملف");
            save(&mut h, &format!("reports-{tag}-{theme}-mine"));
            h.get_by_label(w.tabs[2]).click();
            h.run_steps(4);
            h.get_by_label_contains("تحسينات");
            save(&mut h, &format!("reports-{tag}-{theme}-fixes"));
            h.get_by_label(w.close).click();
            h.run_steps(4);
            assert!(!h.state().panel.as_ref().unwrap().is_open());
        }
    }
}

#[test]
fn the_number_is_shown_after_sending_and_close_clears_it() {
    let mut h = harness(false, Lang::Ar, false);
    h.run_steps(4);
    let panel = h.state_mut().panel.as_mut().unwrap();
    panel.open_at(Tab::Send);
    panel.show_sent(41);
    h.run_steps(4);
    h.get_by_label_contains("وصل بلاغك رقم");
    assert!(h.query_by_label(words(Lang::Ar).send).is_none(), "nothing left to send twice");
    save(&mut h, "reports-ar-light-sent");
    h.get_by_label(words(Lang::Ar).close).click();
    h.run_steps(4);
    h.get_by_label(words(Lang::Ar).entry).click();
    h.run_steps(4);
    assert!(h.state().panel.as_ref().unwrap().is_open());
    h.get_by_label(words(Lang::Ar).send);
}

#[test]
fn offline_lists_say_so() {
    let mut h = harness(false, Lang::Ar, true);
    h.run_steps(4);
    h.state_mut().panel.as_mut().unwrap().open_at(Tab::Mine);
    h.run_steps(4);
    h.get_by_label(words(Lang::Ar).offline_copy);
    save(&mut h, "reports-ar-light-offline");
}

#[test]
fn a_picture_is_attached_and_can_be_removed() {
    let mut h = harness(false, Lang::Ar, false);
    h.run_steps(4);
    let ctx = h.ctx.clone();
    let panel = h.state_mut().panel.as_mut().unwrap();
    panel.open_at(Tab::Send);
    panel.attach(&ctx, &egui::ColorImage::filled([160, 100], egui::Color32::from_rgb(30, 90, 160)));
    h.run_steps(4);
    save(&mut h, "reports-ar-light-picture");
    h.get_by_label(words(Lang::Ar).remove).click();
    h.run_steps(4);
    h.get_by_label(words(Lang::Ar).attach);
}
