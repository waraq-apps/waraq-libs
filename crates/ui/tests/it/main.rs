//! The integration binary of waraq-ui: every test is a registered trial.

pub(crate) mod api_map;
pub(crate) mod canvas;
pub(crate) mod components_index;
pub(crate) mod form_dialogs;

pub(crate) mod shell;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_ui::testing::register_library]),
    );
}
