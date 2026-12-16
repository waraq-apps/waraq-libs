//! The one About dialog of the Waraq programs: app mark, name in the language of the interface,
//! version, one line saying what the program does, the waraqapps.com link, a «التراخيص والإشعارات»
//! button, the copyright line and Close. The legal texts have their own page behind the button.
//!
//! ```ignore
//! // kept in the app's state:
//! about: waraq_about::AboutDialog,
//! // the menu entry:
//! self.about.open();
//! // every frame:
//! self.about.show(ctx, &waraq_about::AboutInfo {
//!     name_ar: "مستندات ورق",
//!     name_en: "WriteWaraq",
//!     version: env!("CARGO_PKG_VERSION"),
//!     line_ar: "معالج النصوص",
//!     line_en: "Word processor",
//!     mark: Some(mark_texture),
//!     licences: include_str!("../NOTICE"),
//! }, lang);
//! ```
//!
//! The host installs the kit's fonts and theme ([`waraq_egui_kit::theme::install_all`]) or its own.

use egui::{
    Align, Align2, Area, Context, Frame, Id, Layout, Margin, Order, Rect, ScrollArea, Sense, Ui, Vec2, load::SizedTexture,
};
pub use waraq_egui_kit::Lang;
use waraq_egui_kit::{
    SITE_URL, Tokens,
    fonts::{Weight, rich},
    widgets,
};

/// What one program says about itself.
#[derive(Clone, Copy, Debug)]
pub struct AboutInfo<'a> {
    pub name_ar: &'a str,
    pub name_en: &'a str,
    pub version: &'a str,
    /// One short line saying what the program does.
    pub line_ar: &'a str,
    pub line_en: &'a str,
    /// The program's own icon, drawn 96 x 96. `None` draws a neutral square.
    pub mark: Option<SizedTexture>,
    /// The licence texts and notices the program ships, shown unchanged on their own page.
    pub licences: &'a str,
}

/// The fixed words of the dialog, for menus and tests.
pub fn words(lang: Lang) -> Words {
    Words {
        licences: lang.pick("Licences and notices", "التراخيص والإشعارات"),
        close: lang.pick("Close", "إغلاق"),
        back: lang.pick("Back", "رجوع"),
        version: lang.pick("Version", "الإصدار"),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Words {
    pub licences: &'static str,
    pub close: &'static str,
    pub back: &'static str,
    pub version: &'static str,
}

/// The dialog's state.
#[derive(Clone, Copy, Debug, Default)]
pub struct AboutDialog {
    open: bool,
    licences_page: bool,
}

#[derive(Clone, Copy)]
enum Action {
    None,
    Close,
    Licences,
    Back,
}

impl AboutDialog {
    pub fn open(&mut self) {
        self.open = true;
        self.licences_page = false;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Draws the dialog over the window while it is open. Escape goes back from the licences page,
    /// then closes.
    pub fn show(&mut self, ctx: &Context, info: &AboutInfo<'_>, lang: Lang) {
        if !self.open {
            return;
        }
        let dark = ctx.global_style().visuals.dark_mode;
        let t = Tokens::get(dark);
        let screen: Rect = ctx.content_rect();
        Area::new(Id::new("waraq-about-scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, t.color.scrim);
            ui.allocate_rect(screen, Sense::click());
        });
        let mut action = Action::None;
        Area::new(Id::new("waraq-about")).order(Order::Tooltip).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            Frame::new()
                .fill(t.color.panel)
                .stroke(egui::Stroke::new(1.0, t.color.line))
                .corner_radius(t.corner("r-lg"))
                .inner_margin(Margin::same(t.data.about.padding as i8))
                .shadow(ui.style().visuals.window_shadow)
                .show(ui, |ui| {
                    // Fixed before the direction is set: the right-to-left column would otherwise take
                    // all the room there is and push its centred content to one side.
                    let wide = if self.licences_page { 560.0 } else { t.data.about.width - 2.0 * t.data.about.padding };
                    ui.set_width(f32::min(wide, screen.width() - 80.0));
                    waraq_egui_kit::lang::root(ui, lang, |ui| {
                        action = if self.licences_page { licences_page(ui, info, lang) } else { front_page(ui, info, lang) };
                    });
                });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            action = if self.licences_page { Action::Back } else { Action::Close };
        }
        match action {
            Action::None => {}
            Action::Close => self.open = false,
            Action::Licences => self.licences_page = true,
            Action::Back => self.licences_page = false,
        }
    }
}

fn front_page(ui: &mut Ui, info: &AboutInfo<'_>, lang: Lang) -> Action {
    let t = Tokens::of(ui);
    let a = &t.data.about;
    let w = words(lang);
    let mut action = Action::None;
    ui.spacing_mut().item_spacing.y = a.gap;
    // One thing per line, so Arabic and Latin text never run into each other.
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        let size = Vec2::splat(96.0);
        match info.mark {
            Some(mark) => {
                ui.add(egui::Image::new(SizedTexture::new(mark.id, size)));
            }
            None => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                ui.painter().rect_filled(rect, t.corner("r-lg"), t.color.hover);
            }
        }
        let name = lang.pick(info.name_en, info.name_ar);
        ui.label(rich(name, t.data.text_style["Heading"].size, Weight::SemiBold, t.color.ink));
        ui.label(rich(version_line(w.version, info.version), 12.0, Weight::Regular, t.color.mute));
        ui.label(rich(lang.pick(info.line_en, info.line_ar), 14.0, Weight::Regular, t.color.ink));
        ui.hyperlink_to(rich("waraqapps.com", 13.0, Weight::Regular, t.color.blue), SITE_URL);
        if widgets::quiet_button(ui, w.licences).clicked() {
            action = Action::Licences;
        }
        ui.label(rich(lang.pick(&a.copyright.en, &a.copyright.ar), 12.0, Weight::Regular, t.color.mute));
        if widgets::primary_button(ui, w.close).clicked() {
            action = Action::Close;
        }
    });
    action
}

fn licences_page(ui: &mut Ui, info: &AboutInfo<'_>, lang: Lang) -> Action {
    let t = Tokens::of(ui);
    let w = words(lang);
    let mut action = Action::None;
    let height = (ui.ctx().content_rect().height() - 220.0).clamp(160.0, 420.0);
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.label(rich(w.licences, 16.0, Weight::SemiBold, t.color.ink));
    });
    ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
        // The legal texts are English: laid out left to right, word for word as they ship.
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.add(egui::Label::new(rich(info.licences, 12.0, Weight::Regular, t.color.ink)).halign(Align::Min).wrap());
        });
    });
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        if widgets::primary_button(ui, w.back).clicked() {
            action = Action::Back;
        }
    });
    action
}

/// «الإصدار 0.20.5»: the version goes in as its own left-to-right isolate, so one such as
/// `0.19.0-waraq.7` stays in one piece after an Arabic word.
fn version_line(word: &str, version: &str) -> String {
    format!("{word} \u{2066}{version}\u{2069}")
}

#[cfg(test)]
mod version_line_tests {
    /// The characters of `text` as they stand on screen, left to right.
    fn on_screen(text: &str) -> String {
        let ctx = egui::Context::default();
        let mut shown = String::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), egui::Color32::WHITE);
            let mut glyphs: Vec<_> = galley.rows.iter().flat_map(|row| row.glyphs.iter()).collect();
            glyphs.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
            shown = glyphs.iter().map(|g| g.chr).filter(|c| !matches!(c, '\u{2066}' | '\u{2069}')).collect();
        });
        out.textures_delta.clear();
        shown
    }

    #[test]
    fn a_waraq_version_stays_whole_after_the_arabic_word() {
        for version in ["0.20.5", "0.19.0-waraq.7", "0.25.4 (a1b2c3d)"] {
            let shown = on_screen(&super::version_line("الإصدار", version));
            // Read right to left: the word first (rightmost), then the version, itself left to right.
            assert!(shown.starts_with(version), "{version}: {shown:?}");
            assert!(on_screen(&super::version_line("Version", version)).starts_with("Version "), "{version}");
        }
    }
}
