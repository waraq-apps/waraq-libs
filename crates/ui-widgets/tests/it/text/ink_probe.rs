use egui::Vec2;
use waraq_ui::contract::Show as _;
use waraq_ui::display::Text;
use waraq_ui::fonts::{FontRef, I18nScripts, SystemFonts, UiFonts, deflated_default_definitions};
use waraq_ui::menu::MenuItem;
use waraq_ui::runtime::env::Direction;
use waraq_ui::testing::{Fixture, trial};

const ARABIC: &[u8] = include_bytes!("../../../../ui-contract/tests/fonts/NotoSansArabic-test.ttf");

#[trial]
fn ink_probe() {
    for arabic_leads in [false, true] {
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            let mut fixture = Fixture::new(move |ui| {
                let _ = Text::new("خطوط مستطيلات gjpqy").show(ui);
                let _ = MenuItem::heading("أشكال أساسية gjpqy").show(ui);
                let _ = MenuItem::new("شريحة جديدة gjpqy").show(ui);
                let _ = waraq_ui::buttons::Button::new("مربع نص gjpqy").show(ui);
            });
            let egui_face = |name: &str| (**deflated_default_definitions().font_data.get(name).expect("an egui default face")).clone();
            let fonts = UiFonts::new(&I18nScripts);
            let both = [("ui", egui_face("Ubuntu-Light")), ("arabic", egui::FontData::from_static(ARABIC))];
            let mut ordered = both.to_vec();
            if arabic_leads {
                ordered.reverse();
            }
            let mut fonts = fonts;
            for (name, data) in ordered {
                fonts = fonts.app_face(name, data, &[FontRef::proportional()]);
            }
            fonts.system_fonts(SystemFonts::Off).install(fixture.ctx());
            fixture.pixels_per_point(ppp);
            fixture.direction(Direction::Rtl).room(Vec2::new(360.0, 300.0));
            fixture.settle();
            for (clip, shape) in fixture.frame_clipped_shapes() {
                let egui::Shape::Text(t) = shape else { continue };
                if !t.galley.text().contains("gjpqy") {
                    continue;
                }
                let ink = t.galley.mesh_bounds.translate(t.pos.to_vec2());
                let line = t.galley.rect.translate(t.pos.to_vec2());
                let format = &t.galley.job.sections[0].format;
                eprintln!(
                    "PROBE lead={arabic_leads} ppp={ppp} {:?} size={} set_line={:?} row={:.1} ink_below_row={:.2} ink_above_row={:.2} below_clip={:.2} above_clip={:.2}",
                    t.galley.text().chars().take(6).collect::<String>(),
                    format.font_id.size,
                    format.line_height,
                    line.height(),
                    ink.bottom() - line.bottom(),
                    line.top() - ink.top(),
                    ink.bottom() - clip.bottom(),
                    clip.top() - ink.top(),
                );
            }
        }
    }
}
