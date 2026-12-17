//! What the dialog shows, in both languages, and pictures of it for review
//! (`WARAQ_SNAPSHOT_DIR`; CI uploads the PNGs).

use std::path::PathBuf;

use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use waraq_about::{AboutDialog, AboutInfo, Lang, words};
use waraq_egui_kit::theme;

const INFO: AboutInfo<'static> = AboutInfo {
    name_ar: "مستندات ورق",
    name_en: "WriteWaraq",
    version: "0.19.0-waraq.7",
    line_ar: "معالج النصوص",
    line_en: "Word processor",
    mark: None,
    licences: "MIT License\n\nCopyright (c) 2026 Example\n\nThe legal text stays here, unchanged.",
};

fn harness(dark: bool, lang: Lang) -> Harness<'static, AboutDialog> {
    let mut dialog = AboutDialog::default();
    dialog.open();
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
        .build_ui_state(move |ui, dialog: &mut AboutDialog| dialog.show(ui.ctx(), &INFO, lang), dialog)
}

fn save(h: &mut Harness<'static, AboutDialog>, name: &str) {
    let dir = std::env::var_os("WARAQ_SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&dir).unwrap();
    h.render().expect("render").save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn front_page_and_licences_page() {
    for (lang, tag) in [(Lang::Ar, "ar"), (Lang::En, "en")] {
        for dark in [false, true] {
            let theme = if dark { "dark" } else { "light" };
            let mut h = harness(dark, lang);
            h.run_steps(4);
            let shown = lang.pick(INFO.name_en, INFO.name_ar);
            let other = lang.pick(INFO.name_ar, INFO.name_en);
            h.get_by_label(shown);
            assert!(h.query_by_label(other).is_none(), "the name of the other language is shown");
            h.get_by_label("waraqapps.com");
            // The company line: Waraq Software / ورق للبرمجيات (not the old name).
            h.get_by_label_contains(lang.pick("Waraq Software", "ورق للبرمجيات"));
            assert!(h.query_by_label_contains("Smart Solutions").is_none() && h.query_by_label_contains("للحلول الذكية").is_none());
            save(&mut h, &format!("about-{tag}-{theme}"));
            h.get_by_label(words(lang).licences).click();
            h.run_steps(4);
            h.get_by_label_contains("The legal text stays here");
            save(&mut h, &format!("about-{tag}-{theme}-licences"));
            h.get_by_label(words(lang).back).click();
            h.run_steps(4);
            h.get_by_label(words(lang).close).click();
            h.run_steps(4);
            assert!(!h.state().is_open());
        }
    }
}
