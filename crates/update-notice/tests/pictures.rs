//! Pictures of the bar for review: Arabic light and dark, English light, over a plain window body.
//! Ignored by default: `cargo test -p waraq-update-notice --test pictures -- --ignored` with
//! `WARAQ_SNAPSHOT_DIR` set; CI uploads the PNGs.
#![cfg(feature = "ui")]

use std::path::PathBuf;

use egui::{RichText, vec2};
use egui_kittest::Harness;
use waraq_egui_kit::theme;
use waraq_update_notice::{
    Config, Notice,
    ui::{CheckStatus, Lang, UpdateBar},
};

fn render(name: &str, dark: bool, lang: Lang, hub: bool) {
    render_with(name, dark, lang, hub, CheckStatus::Idle);
}

fn render_with(name: &str, dark: bool, lang: Lang, hub: bool, status: CheckStatus) {
    let dir = std::env::var_os("WARAQ_SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut cfg = Config::new("write", "0.20.3");
    cfg.data_dir = std::env::temp_dir().join("waraq-update-notice-pictures");
    let notice = (status == CheckStatus::Idle).then(|| Notice { version: "0.20.4".into() });
    let mut bar = UpdateBar::with_notice(cfg, notice).with_hub(hub);
    bar.set_status(status);
    let mut h = Harness::builder()
        .with_size(vec2(960.0, 220.0))
        .with_pixels_per_point(1.0)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
        })
        .wgpu()
        .build_ui(move |ui| {
            let _ = bar.show(ui, lang);
            egui::CentralPanel::default().show(ui, |ui| {
                waraq_egui_kit::lang::root(ui, lang, |ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new(lang.pick("WriteWaraq — the document stays here", "مستندات ورق — المستند يبقى هنا")).size(18.0));
                });
            });
        });
    h.run_steps(4);
    let img = h.render().expect("render");
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
#[ignore = "writes pictures for review"]
fn bar_pictures() {
    render("update-bar-ar-light", false, Lang::Ar, false);
    render("update-bar-ar-dark", true, Lang::Ar, false);
    render("update-bar-en-light", false, Lang::En, false);
    render("update-bar-hub-ar-light", false, Lang::Ar, true);
    render("update-bar-hub-ar-dark", true, Lang::Ar, true);
    render("update-bar-hub-en-light", false, Lang::En, true);
    render_with("update-bar-checking-ar-light", false, Lang::Ar, true, CheckStatus::Checking);
    render_with("update-bar-latest-ar-light", false, Lang::Ar, true, CheckStatus::UpToDate);
    render_with("update-bar-latest-ar-dark", true, Lang::Ar, true, CheckStatus::UpToDate);
}
