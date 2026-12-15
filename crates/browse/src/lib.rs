//! Browsing for Waraq apps: folders and volumes, linked files, file thumbnails and the widgets
//! that show them.
//!
//! - [`places`]: the roots of a folder tree and lazy, cached folder listings.
//! - [`links`]: link statuses kept current as files change.
//! - [`thumbs`]: file thumbnails decoded by the app, as jobs.
//! - `ui` (feature `ui`): the tile grid, media bin, places tree, compare tile and relink.
//!
//! Every listing, status check, search and decode runs as a job on the host's queue; nothing
//! here spawns a thread.
#![warn(missing_docs)]

pub mod links;
pub mod places;
pub mod thumbs;
#[cfg(feature = "ui")]
pub mod ui;

#[cfg(all(test, feature = "screen-testing"))]
extern crate self as waraq_browse;
#[cfg(all(test, feature = "screen-testing"))]
#[path = "../tests/it/main.rs"]
pub(crate) mod integration;

#[cfg(test)]
fn main() {
    waraq_ui::registry!();
    waraq_ui::testing::run(module_path!(), env!("CARGO_PKG_NAME"), &waraq_ui::testing::Registry::of(&[register]));
}
