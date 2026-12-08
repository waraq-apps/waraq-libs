//! The test kits the waraq-ui crates' integration binaries share: components written with the derives, and a
//! frame driver for child viewports. Their registrations are this package's, so no library's suite runs them.
#![warn(missing_docs)]

// The kits name the library as `waraq_ui`, as the test files do.
extern crate waraq_ui_contract as waraq_ui;

pub mod body;
pub mod contract;
pub mod windows;

/// Registrations of the shared test components.
#[cfg(feature = "suite")]
pub mod testing {
    waraq_ui::registry!();
}
