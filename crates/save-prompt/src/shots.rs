//! The standard screenshots of the design gate (tests only, `kit` feature): the same seven screens of every
//! program, each in Arabic and English, light and dark, at 100% and 150%, in one folder.
//!
//! ```ignore
//! // tests/design_gate.rs of a program
//! use waraq_save_prompt::{gate::Options, shots};
//!
//! #[test]
//! fn design_gate() {
//!     shots::run("write", &Options::default(), |screen, variant| {
//!         let mut h = shots::harness(egui::vec2(1100.0, 720.0), variant, State::new(screen), |ui, state| state.draw(ui, variant.lang));
//!         h
//!     });
//! }
//! ```
//!
//! The pictures are written to `$WARAQ_DESIGN_SHOTS` (default `design-shots`) as
//! `<program>-<screen>-<ar|en>-<light|dark>-<100|150>.png`, and the composite action `design-gate` uploads the folder as the
//! artifact `design-shots`.

use std::path::PathBuf;

use egui::{Ui, Vec2, vec2};
use egui_kittest::Harness;
use waraq_egui_kit::theme;

use crate::{
    Lang,
    gate::{self, Options},
};

/// The screens every program shows, by file-name slug.
pub const SCREENS: [&str; 7] = ["home", "settings", "account", "about", "save-prompt", "update", "tool-panel"];

/// One way of looking at a screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    pub lang: Lang,
    pub dark: bool,
    /// 1.0 or 1.5.
    pub scale: f32,
}

impl Variant {
    /// `ar-light-100`.
    #[must_use]
    pub fn tag(self) -> String {
        format!("{}-{}-{}", if self.lang.is_rtl() { "ar" } else { "en" }, if self.dark { "dark" } else { "light" }, (self.scale * 100.0).round())
    }
}

/// The eight variants: Arabic and English, light and dark, 100% and 150%.
#[must_use]
pub fn variants() -> Vec<Variant> {
    let mut all = Vec::new();
    for lang in [Lang::Ar, Lang::En] {
        for dark in [false, true] {
            for scale in [1.0, 1.5] {
                all.push(Variant { lang, dark, scale });
            }
        }
    }
    all
}

/// Where the pictures go.
#[must_use]
pub fn folder() -> PathBuf {
    std::env::var_os("WARAQ_DESIGN_SHOTS").map_or_else(|| PathBuf::from("design-shots"), PathBuf::from)
}

/// A test window for `variant`: the fonts, the theme, the reading direction and the hand cursor are set as in a
/// program.
pub fn harness<S: 'static>(size: Vec2, variant: Variant, state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    let Variant { lang, dark, scale } = variant;
    Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
            crate::hand::enable(ctx);
        })
        .wgpu()
        .build_ui_state(
            {
                let mut ui_fn = ui;
                move |ui: &mut Ui, state: &mut S| {
                    // The window's own background: a picture without it shows black where nothing is drawn.
                    let bg = waraq_egui_kit::Tokens::of(ui).color.bg;
                    ui.painter().rect_filled(ui.ctx().content_rect(), 0.0, bg);
                    ui_fn(ui, state);
                }
            },
            state,
        )
}

/// Writes the picture of the screen the harness shows now.
///
/// # Panics
/// When the folder or the file cannot be written.
pub fn save<S>(h: &mut Harness<'_, S>, program: &str, screen: &str, variant: Variant) {
    let dir = folder();
    std::fs::create_dir_all(&dir).expect("the design-shots folder");
    let image = h.render().expect("render");
    image.save(dir.join(format!("{program}-{screen}-{}.png", variant.tag()))).expect("write the picture");
}

/// Runs every screen in every variant: renders it, checks it with the gate, saves its picture. All the pictures
/// are written before the test fails, so the artifact always has them.
///
/// # Panics
/// When a check fails, with every violation and where it was seen.
pub fn run<S>(program: &str, options: &Options, make: impl Fn(&str, Variant) -> Harness<'static, S>) {
    let mut report = Vec::new();
    for screen in SCREENS {
        for variant in variants() {
            let mut h = make(screen, variant);
            h.run_steps(4);
            let mut options = options.clone();
            if options.region.is_none() && matches!(screen, "about" | "save-prompt") {
                // A dialog dims the window: the bar above it is covered, so its controls are not tried.
                let window = h.ctx.content_rect();
                options.region = Some(egui::Rect::from_min_max(window.min + vec2(0.0, 64.0), window.max));
            }
            for violation in gate::check(&mut h, variant.lang, &options) {
                report.push(format!("{program} / {screen} / {}: {violation}", variant.tag()));
            }
            save(&mut h, program, screen, variant);
        }
    }
    let dir = folder();
    let _ = std::fs::write(dir.join(format!("{program}-gate-report.txt")), if report.is_empty() { "clean\n".to_string() } else { report.join("\n") });
    assert!(report.is_empty(), "the design gate failed ({} problems):\n{}", report.len(), report.join("\n"));
}
