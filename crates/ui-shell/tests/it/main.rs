//! The integration binary of waraq-ui-shell: every test is a registered trial.

// The test files name the library as `waraq_ui`, as the crates that use it do.
extern crate waraq_ui_shell as waraq_ui;

pub(crate) mod body;
pub(crate) mod commands;
pub(crate) mod contract;
pub(crate) mod dialog;
pub(crate) mod measure;
pub(crate) mod notices;

pub(crate) mod shell;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(
        module_path!(),
        env!("CARGO_PKG_NAME"),
        &waraq_ui::testing::Registry::of(&[register, waraq_ui::testing::register, waraq_ui_test_kit::testing::register]),
    );
}
