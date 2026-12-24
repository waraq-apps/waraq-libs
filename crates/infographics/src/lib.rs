//! # waraq-infographics
//!
//! A shared, data-driven infographic library for the Waraq apps: 41 designs (KPI cards, bars,
//! timelines, status lists, …) that become an *Insert ▸ Infographic* gallery in Write, Slides,
//! PDF, Note and the other apps.
//!
//! The crate has three layers, each usable alone:
//!
//! 1. **Layout** ([`layout`]): pure code. Data in ([`Infographic`]), a [`Scene`] of vector
//!    shapes out. No fonts, no drawing, no I/O. Everything is laid out left-to-right and then
//!    mirrored once for Arabic, so every type has a true right-to-left version.
//! 2. **Exporters**: [`export_svg`] (SVG, used by the golden tests and for cached pictures) and
//!    [`export_drawingml`] (one grouped, editable drawing for PPTX and DOCX). [`payload`] is the
//!    data a file carries so the object can be edited again.
//! 3. **egui** (feature `egui`): `painter` draws a scene, `gallery` is the tile gallery with its
//!    live data editor. [`editor`] (the schema the editor is built from) has no egui in it.
//!
//! Colours come from the Waraq design tokens (light and dark), see [`palette`].
//!
//! ```
//! use waraq_infographics::{layout, Kind, Options};
//!
//! let info = Kind::KpiCards.sample(false);
//! let scene = layout(&info, &Options::default());
//! assert!(scene.height > 0.0);
//! let svg = waraq_infographics::export_svg::to_svg(&scene, 1.0);
//! assert!(svg.starts_with("<svg"));
//! ```

#![allow(clippy::cognitive_complexity, clippy::too_many_arguments)]

pub mod editor;
pub mod export_drawingml;
pub mod export_svg;
pub mod geometry;
pub mod kinds;
pub mod layout;
pub mod model;
pub mod palette;
pub mod payload;
pub mod samples;
pub mod scene;
pub mod strings;
pub mod text;

#[cfg(feature = "egui")]
pub mod gallery;
#[cfg(feature = "egui")]
pub mod painter;

pub use kinds::{ALL, Group, Kind};
pub use layout::{Options, layout};
pub use model::Infographic;
pub use palette::{Palette, Rgb, Theme};
pub use payload::Payload;
pub use scene::Scene;
