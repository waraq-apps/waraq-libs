//! PCX compatibility facade; implementation and header probing live in waraq-image-codecs.
use crate::{CodecError, Image, Limits, bridge};
use waraq_image_codecs::Format;

pub fn looks_like_pcx(bytes: &[u8]) -> bool {
    waraq_image_codecs::detect(bytes) == Some(Format::Pcx)
}
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    waraq_image_codecs::pcx_dimensions(bytes)
}
pub fn decode(bytes: &[u8], limits: &Limits) -> Result<Image, CodecError> {
    bridge::format(Format::Pcx, bytes, limits)
}
