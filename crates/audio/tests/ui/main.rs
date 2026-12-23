//! The trials of the waraq-audio widgets: every test is a registered trial.

mod controls;
mod meter;
mod mixer;
mod response;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_audio::testing::register, waraq_ui::testing::register]),
    );
}
