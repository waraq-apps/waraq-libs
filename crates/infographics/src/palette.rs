//! Colours: the Waraq design tokens, resolved for one theme.
//!
//! Values come from `Waraq Design System/tokens.json` (neutral and status colours) and the
//! `--wq-chart-*` / `--wq-h-*` data colours of `shared/waraq-tokens.css`. A data colour is a
//! tone name; the theme decides the value.

/// An opaque sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// From `0xRRGGBB`.
    pub const fn hex(v: u32) -> Rgb {
        Rgb(((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8)
    }

    /// `"rrggbb"` in lower case, no `#`.
    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// Parses `#rrggbb`, `rrggbb`, `#rgb`.
    pub fn parse(s: &str) -> Option<Rgb> {
        let t = s.trim().trim_start_matches('#');
        if !t.is_ascii() {
            return None;
        }
        match t.len() {
            6 => u32::from_str_radix(t, 16).ok().map(Rgb::hex),
            3 => {
                let v = u32::from_str_radix(t, 16).ok()?;
                let (r, g, b) = ((v >> 8) & 0xf, (v >> 4) & 0xf, v & 0xf);
                Some(Rgb((r * 17) as u8, (g * 17) as u8, (b * 17) as u8))
            }
            _ => None,
        }
    }

    /// `self` blended towards `other`: `t` = 0 gives `self`, 1 gives `other`.
    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let f = |a: u8, b: u8| -> u8 { (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round().clamp(0.0, 255.0) as u8 };
        Rgb(f(self.0, other.0), f(self.1, other.1), f(self.2, other.2))
    }

    /// WCAG relative luminance.
    pub fn luminance(self) -> f32 {
        let lin = |c: u8| -> f32 {
            let v = f32::from(c) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(self.0) + 0.7152 * lin(self.1) + 0.0722 * lin(self.2)
    }

    /// WCAG contrast ratio between two colours (1 to 21).
    pub fn contrast(self, other: Rgb) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Light or dark appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// `"light"` or `"dark"`.
    pub fn id(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// The tone names a data colour may use.
pub const TONES: [&str; 10] = ["blue", "good", "bad", "warn", "muted", "sky", "purple", "teal", "pink", "ink"];

/// Every colour an infographic uses, for one theme.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub theme: Theme,
    pub paper: Rgb,
    pub ink: Rgb,
    pub mute: Rgb,
    pub line: Rgb,
    pub line_strong: Rgb,
    pub track: Rgb,
    pub inv_bg: Rgb,
    pub inv_ink: Rgb,
    pub inv_accent: Rgb,
    pub blue: Rgb,
    pub good: Rgb,
    pub bad: Rgb,
    pub warn: Rgb,
    pub muted: Rgb,
    pub sky: Rgb,
    pub purple: Rgb,
    pub teal: Rgb,
    pub pink: Rgb,
    pub white: Rgb,
    pub dark_ink: Rgb,
}

impl Palette {
    /// The palette of a theme.
    pub fn of(theme: Theme) -> Palette {
        match theme {
            Theme::Light => Palette {
                theme,
                paper: Rgb::hex(0xffffff),
                ink: Rgb::hex(0x2c2c2c),
                mute: Rgb::hex(0x5e5e5e),
                line: Rgb::hex(0xe1e1e1),
                line_strong: Rgb::hex(0x8f8f8f),
                track: Rgb::hex(0xebebeb),
                inv_bg: Rgb::hex(0x2c2c2c),
                inv_ink: Rgb::hex(0xffffff),
                inv_accent: Rgb::hex(0x5aa9fa),
                blue: Rgb::hex(0x1473e6),
                good: Rgb::hex(0x1b7f4a),
                bad: Rgb::hex(0xb3191f),
                warn: Rgb::hex(0xd97706),
                muted: Rgb::hex(0x57606a),
                sky: Rgb::hex(0x4fb3e8),
                purple: Rgb::hex(0x7c3aed),
                teal: Rgb::hex(0x0f766e),
                pink: Rgb::hex(0xc2467f),
                white: Rgb::hex(0xffffff),
                dark_ink: Rgb::hex(0x0f1219),
            },
            Theme::Dark => Palette {
                theme,
                paper: Rgb::hex(0x171b26),
                ink: Rgb::hex(0xe6e9f2),
                mute: Rgb::hex(0xa3abc0),
                line: Rgb::hex(0x39425a),
                line_strong: Rgb::hex(0x76809a),
                track: Rgb::hex(0x2e364b),
                // A raised surface (paper lifted toward ink), never white.
                inv_bg: Rgb::hex(0x171b26).mix(Rgb::hex(0xe6e9f2), 0.14),
                inv_ink: Rgb::hex(0xe6e9f2),
                inv_accent: Rgb::hex(0x5aa9fa),
                blue: Rgb::hex(0x5aa9fa),
                good: Rgb::hex(0x4cc38a),
                bad: Rgb::hex(0xff7b72),
                warn: Rgb::hex(0xf5b14a),
                muted: Rgb::hex(0xa3abc0),
                sky: Rgb::hex(0x7cc8f2),
                purple: Rgb::hex(0xb79cff),
                teal: Rgb::hex(0x5eead4),
                pink: Rgb::hex(0xf06aa5),
                white: Rgb::hex(0xffffff),
                dark_ink: Rgb::hex(0x0f1219),
            },
        }
    }

    /// A tone name (`blue good bad warn muted sky purple teal pink ink`) or `#rrggbb`.
    /// Anything else falls back to blue.
    pub fn tone(&self, name: &str) -> Rgb {
        match name {
            "blue" | "" => self.blue,
            "good" => self.good,
            "bad" => self.bad,
            "warn" => self.warn,
            "muted" => self.muted,
            "sky" => self.sky,
            "purple" => self.purple,
            "teal" => self.teal,
            "pink" => self.pink,
            "ink" => self.ink,
            other => Rgb::parse(other).unwrap_or(self.blue),
        }
    }

    /// The text colour for use on `fill`: white or the dark ink, whichever contrasts more.
    pub fn on(&self, fill: Rgb) -> Rgb {
        if fill.contrast(self.white) >= fill.contrast(self.dark_ink) { self.white } else { self.dark_ink }
    }

    /// Step `i` of `n` on the sequential ramp: the blue mixed with paper, 0% to 60%.
    pub fn ramp(&self, i: usize, n: usize) -> Rgb {
        let t = if n <= 1 { 0.0 } else { 0.6 * (i as f32) / ((n - 1) as f32) };
        self.blue.mix(self.paper, t)
    }

    /// A soft background for a tone (callout band, tiles): the tone at 12% over paper.
    pub fn soft(&self, tone: Rgb) -> Rgb {
        tone.mix(self.paper, 0.88)
    }
}
