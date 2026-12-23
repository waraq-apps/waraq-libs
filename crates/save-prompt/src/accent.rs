//! The accent of the program: the colour of the main button, the update badge, the spinner and the avatar.
//!
//! The kit's blue is the default. A program that has its own accent (the menus line's `accent.solid`) gives it once per
//! frame, from its theme, with [`set_accent`]; the shared dialogs and controls then match the rest of the program. The
//! text on the accent is chosen for contrast: [`Accent::new`] takes white or near-black, whichever reads better.

use egui::{Color32, Context, Id};

/// The least contrast ratio of text on its ground (WCAG AA for normal text).
pub const LEAST_CONTRAST: f32 = 4.5;

/// An accent: the fill of the main button, its colour under the pointer and the ink on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    /// The fill of the main button, the badge, the spinner and the avatar.
    pub solid: Color32,
    /// The fill under the pointer.
    pub hover: Color32,
    /// The text on `solid` and on `hover`.
    pub ink: Color32,
}

impl Accent {
    /// An accent over `solid` and `hover` with the ink that reads best on `solid` (and on `hover`).
    #[must_use]
    pub fn new(solid: Color32, hover: Color32) -> Self {
        let white = Color32::WHITE;
        let dark = Color32::from_rgb(0x14, 0x17, 0x1c);
        let worst = |ink: Color32| contrast(ink, solid).min(contrast(ink, hover));
        let ink = if worst(white) >= worst(dark) { white } else { dark };
        Accent { solid, hover, ink }
    }

    /// Whether the ink reads on both fills at the AA ratio.
    #[must_use]
    pub fn reads(&self) -> bool {
        contrast(self.ink, self.solid).min(contrast(self.ink, self.hover)) >= LEAST_CONTRAST
    }
}

/// The relative luminance of `c` (WCAG).
fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// The contrast ratio of two colours, 1 to 21.
#[must_use]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The context-data key the accent is kept under, as `[solid, hover, ink]` (`[Color32; 3]`). Another shared crate that
/// cannot depend on this one (the About dialog) reads the same key and type.
pub const DATA_KEY: &str = "waraq-accent";

fn key() -> Id {
    Id::new(DATA_KEY)
}

/// Sets the program's accent for the dialogs and controls drawn from now on. Call it every frame (or when the theme
/// changes) before drawing them.
pub fn set_accent(ctx: &Context, accent: Accent) {
    ctx.data_mut(|d| d.insert_temp(key(), [accent.solid, accent.hover, accent.ink]));
}

/// Forgets the accent: the kit's blue again.
pub fn clear_accent(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<[Color32; 3]>(key()));
}

/// The accent set by [`set_accent`], if any.
#[must_use]
pub fn accent(ctx: &Context) -> Option<Accent> {
    ctx.data(|d| d.get_temp::<[Color32; 3]>(key())).map(|[solid, hover, ink]| Accent { solid, hover, ink })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ink_reads_on_light_and_dark_accents_alike() {
        for (solid, hover) in [
            (Color32::from_rgb(0xF2, 0x8C, 0x28), Color32::from_rgb(0xE0, 0x7A, 0x14)),
            (Color32::from_rgb(0x2F, 0x6F, 0xDB), Color32::from_rgb(0x25, 0x5C, 0xBF)),
            (Color32::from_rgb(0x1E, 0x7B, 0x4A), Color32::from_rgb(0x17, 0x66, 0x3D)),
            (Color32::from_rgb(0xF5, 0xC5, 0x18), Color32::from_rgb(0xE6, 0xB6, 0x0A)),
            (Color32::from_rgb(0xFF, 0xA3, 0x4D), Color32::from_rgb(0xFF, 0xB5, 0x70)),
        ] {
            let accent = Accent::new(solid, hover);
            assert!(accent.reads(), "{solid:?}/{hover:?} with ink {:?}: {}", accent.ink, contrast(accent.ink, solid));
        }
    }

    #[test]
    fn black_on_white_is_the_top_ratio() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
    }
}
