//! The integration binary of waraq-ui-canvas: every test is a registered trial.

// The test files name the library as `waraq_ui`, as the crates that use it do.
extern crate waraq_ui_canvas as waraq_ui;

pub(crate) mod canvas;
pub(crate) mod canvas_controls;
pub(crate) mod contract;
// full-window parts
pub(crate) mod full_window_parts;
// end of full-window parts

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_ui::testing::register, waraq_ui_test_kit::testing::register]),
    );
}
