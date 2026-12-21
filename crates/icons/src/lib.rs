//! The shared Waraq icon set.
//!
//! One icon per command, the same drawing in every Waraq app. Each icon has hand-drawn
//! versions at 16, 20 and 24 px; the large ribbon buttons also have a 32 px version.
//! Any other size uses the nearest drawn size (see [`native_size`]).
//!
//! ```
//! use waraq_icons::{svg, Theme};
//! let s = svg("save", 24, Theme::Light, false).unwrap();
//! assert!(s.starts_with("<svg"));
//! // Arabic layout: direction-sensitive icons such as `undo` are mirrored.
//! let mirrored = svg("undo", 24, Theme::Dark, true).unwrap();
//! assert!(mirrored.contains("scale(-1 1)"));
//! ```
//!
//! Gradient ids inside an SVG are made from the icon id. Inlining two themes of the same icon
//! into one document would give both the same ids; load them as separate images instead.

/// Light or dark appearance. Colours are already resolved to fixed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

/// What the set knows about one icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconInfo {
    /// Stable id such as `save` or `align_start`.
    pub id: &'static str,
    /// Arabic command name.
    pub ar: &'static str,
    /// English command name.
    pub en: &'static str,
    /// True if the icon points in a direction and must be mirrored in right-to-left layouts.
    pub directional: bool,
}

pub(crate) struct Entry {
    pub id: &'static str,
    pub ar: &'static str,
    pub en: &'static str,
    pub directional: bool,
    pub svgs: &'static [(u16, Theme, &'static str)],
    /// Right-to-left drawings for icons with digits or letters, which must not be flipped.
    pub rtl: &'static [(u16, Theme, &'static str)],
}

include!("table.rs");

fn entry(id: &str) -> Option<&'static Entry> {
    ICONS.iter().find(|e| e.id == id)
}

/// All icons, in a stable order.
pub fn all() -> impl Iterator<Item = IconInfo> {
    ICONS.iter().map(|e| IconInfo { id: e.id, ar: e.ar, en: e.en, directional: e.directional })
}

/// Looks up one icon by id.
pub fn info(id: &str) -> Option<IconInfo> {
    entry(id).map(|e| IconInfo { id: e.id, ar: e.ar, en: e.en, directional: e.directional })
}

/// The drawn size an icon uses for `size` px: that size if it has one, else the nearest.
pub fn native_size(id: &str, size: u16) -> Option<u16> {
    let e = entry(id)?;
    // The nearest drawing, the smaller one on a tie: a ribbon's 17 px button gets the 16 px
    // drawing, not the 24 px master shrunk to thin, grey lines.
    e.svgs.iter().map(|(s, _, _)| *s).min_by_key(|s| (s.abs_diff(size), *s))
}

/// The SVG text of an icon at `size` px (square), in `theme`.
///
/// When `rtl` is true and the icon is direction-sensitive, it is mirrored left to right.
/// Icons with digits or letters have their own drawing instead, so the text still reads.
/// Returns `None` for an unknown id or a size of 0.
pub fn svg(id: &str, size: u16, theme: Theme, rtl: bool) -> Option<String> {
    if size == 0 {
        return None;
    }
    let e = entry(id)?;
    let native = native_size(id, size)?;
    let pick = |set: &'static [(u16, Theme, &'static str)]| {
        set.iter().find(|(s, t, _)| *s == native && *t == theme).map(|(_, _, text)| *text)
    };
    let flip = rtl && e.directional;
    let drawn = if flip { pick(e.rtl) } else { None };
    let text = match drawn {
        Some(text) => text,
        None => pick(e.svgs)?,
    };
    let out = set_size(text.trim_end(), native, size);
    Some(if flip && drawn.is_none() { mirror(&out) } else { out })
}

/// Rewrites the width and height of the root element; the view box keeps the drawing scaled.
fn set_size(svg: &str, native: u16, size: u16) -> String {
    if native == size {
        return svg.to_string();
    }
    let from = format!("width=\"{native}\" height=\"{native}\"");
    let to = format!("width=\"{size}\" height=\"{size}\"");
    svg.replacen(&from, &to, 1)
}

/// Mirrors a whole icon left to right by wrapping its content in a flipped group.
fn mirror(svg: &str) -> String {
    let Some(open_end) = svg.find('>') else { return svg.to_string() };
    let Some(close) = svg.rfind("</svg>") else { return svg.to_string() };
    let view = view_box_width(&svg[..open_end]).unwrap_or(24);
    format!(
        "{}><g transform=\"translate({view} 0) scale(-1 1)\">{}</g></svg>",
        &svg[..open_end],
        &svg[open_end + 1..close]
    )
}

fn view_box_width(tag: &str) -> Option<u32> {
    let i = tag.find("viewBox=\"")? + 9;
    let rest = &tag[i..];
    let j = rest.find('"')?;
    rest[..j].split_whitespace().nth(2)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_all_themes_at_24_and_16() {
        assert!(all().count() >= 688);
        for i in all() {
            for t in [Theme::Light, Theme::Dark] {
                for s in [16u16, 20, 24, 32, 48] {
                    let x = svg(i.id, s, t, false).unwrap_or_else(|| panic!("{} {s}", i.id));
                    assert!(x.starts_with("<svg"), "{}", i.id);
                    assert!(x.ends_with("</svg>"), "{}", i.id);
                    assert!(!x.contains("var("), "{} has an unresolved colour", i.id);
                    assert!(x.contains(&format!("width=\"{s}\"")), "{} {s}", i.id);
                }
            }
            assert!(!i.ar.is_empty() && !i.en.is_empty());
        }
    }

    #[test]
    fn rtl_mirrors_only_direction_icons() {
        let plain = svg("undo", 24, Theme::Light, false).unwrap();
        let flipped = svg("undo", 24, Theme::Light, true).unwrap();
        assert!(!plain.contains("scale(-1 1)"));
        assert!(flipped.contains("scale(-1 1)"));
        let s = svg("save", 24, Theme::Light, true).unwrap();
        assert_eq!(s, svg("save", 24, Theme::Light, false).unwrap());
        assert!(info("undo").unwrap().directional);
        assert!(!info("save").unwrap().directional);
    }

    #[test]
    fn rtl_never_flips_digits_or_letters() {
        for id in ["numbering", "sort", "line_numbers"] {
            for size in [16u16, 20, 24, 32] {
                let plain = svg(id, size, Theme::Light, false).unwrap();
                let arabic = svg(id, size, Theme::Light, true).unwrap();
                assert_ne!(plain, arabic, "{id} {size}");
                let entry = entry(id).unwrap();
                assert!(entry.rtl.iter().any(|(s, _, _)| Some(*s) == native_size(id, size)), "{id} {size}");
            }
        }
    }

    #[test]
    fn unknown_and_zero_are_none() {
        assert!(svg("nope", 24, Theme::Light, false).is_none());
        assert!(svg("save", 0, Theme::Light, false).is_none());
        assert!(info("nope").is_none());
    }

    #[test]
    fn ids_are_unique_and_clean() {
        let mut seen = std::collections::HashSet::new();
        for i in all() {
            assert!(seen.insert(i.id), "duplicate {}", i.id);
            assert!(i.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_' || b.is_ascii_digit()));
        }
    }

    #[test]
    fn large_buttons_have_their_own_32() {
        assert_eq!(native_size("paste", 32), Some(32));
        assert_eq!(native_size("save", 32), Some(24));
        assert_eq!(native_size("save", 48), Some(24));
        assert_eq!(native_size("save", 20), Some(20));
        assert_eq!(native_size("bold", 17), Some(16));
        assert_eq!(native_size("bold", 18), Some(16));
        assert_eq!(native_size("bold", 21), Some(20));
        assert_eq!(native_size("bold", 22), Some(20));
        assert_eq!(native_size("bold", 23), Some(24));
        assert_eq!(native_size("paste", 36), Some(32));
        assert_eq!(native_size("paste", 48), Some(32));
    }
}
