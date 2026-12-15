//! Matroska (MKV) and WebM demuxer and muxer: a re-export of [`waraq_media::matroska`] from
//! waraq-libs. Supported elements and limitations are in the waraq-media README.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable))]

pub use waraq_media::matroska::*;
