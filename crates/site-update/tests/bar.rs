//! The update bar takes one row at the top and leaves the window to the program.

use egui::{Pos2, RawInput, Rect, vec2};
use waraq_site_update::{
    Config,
    ui::{Lang, Status, Updater},
};

#[test]
fn the_bar_is_one_thin_row() {
    for lang in [Lang::Ar, Lang::En] {
        let ctx = egui::Context::default();
        let status = Status::Ready { version: "1.1.0".to_string(), package: None };
        let mut updates = Updater::with_status(Config::new("photo", "1.0.0"), &ctx, status);
        let mut left = 0.0;
        for _ in 0..4 {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))), ..RawInput::default() };
            let mut out = ctx.run_ui(input, |ui| {
                updates.show(ui, lang);
                left = ui.available_height();
            });
            out.textures_delta.clear();
        }
        assert!(left > 500.0 && left < 600.0, "the program keeps {left} of 600");
    }
}
