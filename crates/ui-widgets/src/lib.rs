#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

//! The components of the waraq UI library: buttons, choices, display, forms, lists, menus, notices, text fields, value
//! drags, pickers, tabs, tables, graphs, bars and level meters (layer 5).
//!
//! The root re-exports waraq-ui-contract's modules, so components name them as `crate::runtime::…` and derive output
//! as `waraq_ui::…`.
#![warn(missing_docs)]

// The derives' output names the crate as `waraq_ui`, here as in every other crate.
extern crate self as waraq_ui;

#[cfg(feature = "testing")]
pub use waraq_ui_contract::registry;
#[doc(hidden)]
pub use waraq_ui_contract::{__private, __register_command_set, __register_contract, __register_pattern};
pub use waraq_ui_contract::{InstallError, InstallSpec, contract, fonts, install, layout, primitives, runtime, style, text_layout, words};

pub mod bars;
pub mod buttons;
pub mod choice;
pub mod controls;
pub mod display;
pub mod edit;
pub mod form;
pub mod graph;
pub mod layout_components;
pub mod list;
pub mod menu;
pub mod meter;
pub mod notices;
pub mod pickers;
pub mod popover;
#[cfg(feature = "suite")]
#[doc(hidden)]
pub mod story_kit;
pub mod table;
pub mod tabs;
pub mod text;
pub mod tile_grid;
pub mod value_drag;

/// The fixture, the suite runner and the story helpers, with the helpers that show components: `props` and
/// `story_props`.
#[cfg(feature = "testing")]
pub mod testing {
    #[cfg(feature = "suite")]
    pub use crate::story_kit::{props, story_props};
    pub use waraq_ui_contract::testing::*;

    #[cfg(feature = "suite")]
    crate::registry!();
}
