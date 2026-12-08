//! The integration binary of waraq-table: every test is a registered trial.

pub(crate) mod conditions;
pub(crate) mod grid;
pub(crate) mod outline;
pub(crate) mod refpick;
pub(crate) mod slicer;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(module_path!(), env!("CARGO_PKG_NAME"), &waraq_ui::testing::Registry::of(&[register, waraq_table::ui::testing::register]));
}
