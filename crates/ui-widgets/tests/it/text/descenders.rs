//! Letters that go below the line, Arabic and Latin, stay inside their line and inside what they are cut to, at every
//! interface scale, whichever face leads.

use egui::Vec2;
use waraq_ui::buttons::Button;
use waraq_ui::contract::Show as _;
use waraq_ui::display::Text;
use waraq_ui::fonts::{FontRef, I18nScripts, SystemFonts, UiFonts, deflated_default_definitions};
use waraq_ui::menu::MenuItem;
use waraq_ui::runtime::env::Direction;
use waraq_ui::testing::{Fixture, trial};

const ARABIC: &[u8] = include_bytes!("../../../../ui-contract/tests/fonts/NotoSansArabic-test.ttf");

/// How many of the texts below the fixture paints.
const TEXTS: usize = 4;

#[trial]
fn tails_and_dots_stay_inside_the_line_and_the_clip() {
    for arabic_leads in [false, true] {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let mut fixture = Fixture::new(move |ui| {
                let _ = Text::new("خطوط مستطيلات gjpqy").show(ui);
                let _ = MenuItem::heading("أشكال أساسية gjpqy").show(ui);
                let _ = MenuItem::new("شريحة جديدة gjpqy").show(ui);
                let _ = Button::new("مربع نص gjpqy").show(ui);
            });
            let egui_face = |name: &str| (**deflated_default_definitions().font_data.get(name).expect("an egui default face")).clone();
            let mut faces = vec![("ui", egui_face("Ubuntu-Light")), ("arabic", egui::FontData::from_static(ARABIC))];
            if arabic_leads {
                faces.reverse();
            }
            let mut fonts = UiFonts::new(&I18nScripts);
            for (name, data) in faces {
                fonts = fonts.app_face(name, data, &[FontRef::proportional()]);
            }
            fonts.system_fonts(SystemFonts::Off).install(fixture.ctx());
            fixture.pixels_per_point(scale);
            fixture.direction(Direction::Rtl).room(Vec2::new(360.0, 300.0));
            fixture.settle();

            let mut seen = 0;
            for (clip, shape) in fixture.frame_clipped_shapes() {
                let egui::Shape::Text(shown) = shape else { continue };
                if !shown.galley.text().contains("gjpqy") {
                    continue;
                }
                seen += 1;
                let ink = shown.galley.mesh_bounds.translate(shown.pos.to_vec2());
                let line = shown.galley.rect.translate(shown.pos.to_vec2());
                let at = format!("{:?}, scale {scale}, Arabic leading {arabic_leads}", shown.galley.text());
                assert!(ink.bottom() <= line.bottom() + 0.5, "the tails stay inside the line: {at}: {ink:?} {line:?}");
                assert!(ink.bottom() <= clip.bottom() + 0.5, "the tails are not cut off: {at}: {ink:?} {clip:?}");
                assert!(ink.top() >= clip.top() - 0.5, "the tops are not cut off: {at}: {ink:?} {clip:?}");
            }
            assert_eq!(seen, TEXTS, "every text paints, scale {scale}, Arabic leading {arabic_leads}");
        }
    }
}
