#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

//! The fixture faces as an app's crate sees them; read by `waraq-fonts-build`'s tests.

use waraq_fonts_build::{EmbeddedFace, ServedFace};

/// The faces the build script embedded.
pub static WARAQ_FONTS: &[EmbeddedFace] = include!(concat!(env!("OUT_DIR"), "/waraq_fonts.rs"));

/// The faces the build script wrote for serving.
pub static WARAQ_FONTS_SERVED: &[ServedFace] = include!(concat!(env!("OUT_DIR"), "/waraq_fonts_served.rs"));
