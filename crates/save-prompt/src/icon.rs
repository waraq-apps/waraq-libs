//! The program's icon for the prompt, from the PNG the program already ships.

use std::io::Cursor;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};

/// Decodes a PNG (any colour type, 8 or 16 bits) into a texture the prompt can show: keep the handle alive
/// and pass `handle.id()` to [`crate::SavePrompt::icon`].
#[must_use]
pub fn load_icon(ctx: &Context, png_bytes: &[u8]) -> Option<TextureHandle> {
    let mut decoder = png::Decoder::new(Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    let data = &buffer[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => data.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    if rgba.len() != width * height * 4 {
        return None;
    }
    let image = ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    Some(ctx.load_texture("waraq-save-prompt-icon", image, TextureOptions::LINEAR))
}
