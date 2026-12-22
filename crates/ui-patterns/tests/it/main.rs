//! The integration binary of waraq-ui-patterns: every test is a registered trial.

// The test files name the library as `waraq_ui`, as the crates that use it do.
extern crate waraq_ui_patterns as waraq_ui;

pub(crate) mod blend_keys;
pub(crate) mod docking;
pub(crate) mod form_dialogs;
pub(crate) mod language_packs;

// Panels family.
pub(crate) mod panels;

pub(crate) mod preferences;
pub(crate) mod presets;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_ui::testing::register, waraq_ui_test_kit::testing::register]),
    );
}
