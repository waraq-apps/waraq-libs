//! The viewer's integration tests: one binary, run by `libtest-mimic` over the registered trials.

pub(crate) mod mock;
pub(crate) mod overview;
pub(crate) mod panels;
pub(crate) mod registry;
pub(crate) mod viewer;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(module_path!(), env!("CARGO_PKG_NAME"), &waraq_ui::testing::Registry::of(&[register, waraq_ui_gallery::register_all]));
}
