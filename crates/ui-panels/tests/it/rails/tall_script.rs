//! A rail grows with its buttons under a face whose line is taller than the label's.

use egui::Vec2;
use waraq_ui::contract::{Show as _, Tracked};
use waraq_ui::docking::DockSizes;
use waraq_ui::fonts::{FontRef, I18nScripts, SystemFonts, UiFonts, deflated_default_definitions};
use waraq_ui::rails::{LastUsed, ToolRail, ToolSlot};
use waraq_ui::testing::{Fixture, trial};

const ARABIC: &[u8] = include_bytes!("../../../../ui-contract/tests/fonts/NotoSansArabic-test.ttf");

/// Installs the fonts with the Arabic face leading, as the Arabic interface has them, or egui's Latin face.
fn lead_with(fixture: &mut Fixture, arabic: bool) {
    let latin = (**deflated_default_definitions().font_data.get("Ubuntu-Light").expect("an egui default face")).clone();
    let mut faces = vec![("ui", latin), ("arabic", egui::FontData::from_static(ARABIC))];
    if arabic {
        faces.reverse();
    }
    let mut fonts = UiFonts::new(&I18nScripts);
    for (name, data) in faces {
        fonts = fonts.app_face(name, data, &[FontRef::proportional()]);
    }
    fonts.system_fonts(SystemFonts::Off).install(fixture.ctx());
}

#[trial]
fn a_rails_column_holds_its_button_whole_under_a_tall_scripts_face() {
    for arabic in [false, true] {
        let slots = Tracked::new(vec![ToolSlot::new(0, super::tools(&[super::CUT]))]);
        let last = Tracked::new(LastUsed::default());
        let width = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let held = width.clone();
        let mut fixture = Fixture::new(move |ui| {
            held.set(ui.available_width());
            ToolRail::new("Tools", &slots, &super::CUT, &last).show_rail(ui, |_, _| {});
        });
        lead_with(&mut fixture, arabic);
        let column = DockSizes::of(fixture.ctx()).rail_first;
        fixture.room(Vec2::new(column, 400.0)).settle();
        let button = fixture.by_label("Cut").expect("the tool").rect;
        // A node's rect is what is visible of it, so a button its column cut shows narrower than it is high.
        assert!((button.width() - button.height()).abs() <= 0.5, "Arabic {arabic}: the square button is whole: {button:?}");
        assert!(button.left() >= -0.5 && button.right() <= width.get() + 0.5, "Arabic {arabic}: {button:?} in {}", width.get());
    }
}
