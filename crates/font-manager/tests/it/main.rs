//! The integration binary of waraq-font-manager: every test is a registered trial.

pub(crate) mod axes;
pub(crate) mod glyphs;
pub(crate) mod missing;
pub(crate) mod panel;
pub(crate) mod picker;
pub(crate) mod properties;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_font_manager::testing::register]),
    );
}
