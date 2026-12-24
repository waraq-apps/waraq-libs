//! The data an editable infographic carries inside a file: its type, settings and rows.
//!
//! DOCX and PPTX keep it in an extension of the group's `cNvPr` / `docPr`, a Note keeps it in
//! the object, a PDF as an associated file. Opening the object again reads it back, so the
//! user edits rows, not shapes.

use serde::{Deserialize, Serialize};

use crate::kinds::Kind;
use crate::layout::Options;
use crate::model::Infographic;
use crate::palette::Theme;

/// The current payload version.
pub const VERSION: u32 = 1;

/// The XML extension uri DrawingML hosts use for the payload.
pub const EXT_URI: &str = "urn:waraq:infographic:1";
/// The namespace of the payload element.
pub const NS: &str = "urn:waraq:infographic";

/// Everything needed to rebuild an infographic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payload {
    pub v: u32,
    pub kind: String,
    /// `light` or `dark`.
    pub theme: String,
    /// `ar` or `en`.
    pub lang: String,
    pub width: f32,
    #[serde(default)]
    pub background: bool,
    #[serde(default)]
    pub arabic_digits: bool,
    pub data: serde_json::Value,
}

impl Payload {
    /// The payload of an infographic laid out with `opts`.
    pub fn new(info: &Infographic, opts: &Options) -> Payload {
        Payload {
            v: VERSION,
            kind: info.kind().id().to_string(),
            theme: opts.theme.id().to_string(),
            lang: if opts.rtl { "ar" } else { "en" }.to_string(),
            width: opts.width,
            background: opts.background,
            arabic_digits: opts.arabic_digits,
            data: info.data_value(),
        }
    }

    /// Compact JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads a payload; a newer version than this library knows is refused.
    pub fn from_json(s: &str) -> Result<Payload, String> {
        let p: Payload = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if p.v == 0 || p.v > VERSION {
            return Err(format!("unsupported payload version {}", p.v));
        }
        Ok(p)
    }

    /// The infographic inside.
    pub fn infographic(&self) -> Result<Infographic, String> {
        let kind = Kind::from_id(&self.kind).ok_or_else(|| format!("unknown type {}", self.kind))?;
        Infographic::from_data(kind, &self.data).map_err(|e| e.to_string())
    }

    /// The layout options.
    pub fn options(&self) -> Options {
        Options {
            width: self.width,
            theme: if self.theme == "dark" { Theme::Dark } else { Theme::Light },
            rtl: self.lang == "ar",
            background: self.background,
            arabic_digits: self.arabic_digits,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let info = Kind::KpiCards.sample(false);
        let opts = Options { width: 500.0, theme: Theme::Dark, rtl: true, background: true, arabic_digits: true };
        let p = Payload::new(&info, &opts);
        let back = Payload::from_json(&p.to_json()).expect("parse");
        assert_eq!(back.options(), opts);
        assert_eq!(back.infographic().expect("data"), info);
    }

    #[test]
    fn newer_version_is_refused() {
        let info = Kind::CalloutBand.sample(false);
        let mut p = Payload::new(&info, &Options::default());
        p.v = VERSION + 1;
        assert!(Payload::from_json(&p.to_json()).is_err());
    }
}
