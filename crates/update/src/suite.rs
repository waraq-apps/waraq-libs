//! The Waraq App Suite as releases know it: each app's id, name and repository.
//!
//! An app that updates itself takes its own entry (`suite::PHOTOWARAQ`); the launcher takes all
//! of them. Installers use the list to tell a Waraq App's package from anyone else's.

use crate::app::App;

/// PhotoWaraq, the image editor.
pub const PHOTOWARAQ: App = App::new("photowaraq", "PhotoWaraq", "Image editing", "waraq-apps/photowaraq");
/// VectorWaraq, the vector illustration app.
pub const VECTORWARAQ: App = App::new("vectorwaraq", "VectorWaraq", "Vector illustration", "waraq-apps/vectorwaraq");
/// FilmWaraq, the video editor.
pub const FILMWARAQ: App = App::new("filmwaraq", "FilmWaraq", "Video editing, color and sound", "waraq-apps/filmwaraq");
/// LightWaraq, the photo library and raw developer.
pub const LIGHTWARAQ: App = App::new("lightwaraq", "LightWaraq", "Photo library and raw development", "waraq-apps/lightwaraq");
/// PdfWaraq, the PDF reader and organizer (formerly PrintWaraq).
pub const PDFWARAQ: App = App {
    former_ids: &["printwaraq"],
    former_names: &["PrintWaraq"],
    ..App::new("pdfwaraq", "PdfWaraq", "Reading, organizing and protecting PDFs", "waraq-apps/pdfwaraq")
};
/// EffectWaraq, the motion graphics app.
pub const EFFECTWARAQ: App = App::new("effectwaraq", "EffectWaraq", "Motion graphics and visual effects", "waraq-apps/effectwaraq");
/// DesignWaraq, the page layout app.
pub const DESIGNWARAQ: App = App::new("designwaraq", "DesignWaraq", "Page layout and publishing", "waraq-apps/designwaraq");
/// FigWaraq, the interface design app.
pub const FIGWARAQ: App = App::new("figwaraq", "FigWaraq", "Interface design and prototyping", "waraq-apps/figwaraq");
/// WriteWaraq, the writing and document design app.
pub const WRITEWARAQ: App = App::new("writewaraq", "WriteWaraq", "Writing and document design", "waraq-apps/writewaraq");
/// SoundWaraq, the audio app.
pub const SOUNDWARAQ: App = App::new("soundwaraq", "SoundWaraq", "Recording, editing and mixing audio", "waraq-apps/soundwaraq");
/// SlidesWaraq, the presentation app.
pub const SLIDESWARAQ: App = App::new("slideswaraq", "SlidesWaraq", "Presentations and slide shows", "waraq-apps/slideswaraq");
/// CADWaraq, the computer-aided design app.
pub const CADWARAQ: App = App::new("cadwaraq", "CADWaraq", "Computer-aided design and drafting", "waraq-apps/cadwaraq");
/// SheetsWaraq, the spreadsheet app.
pub const SHEETSWARAQ: App = App::new("sheetswaraq", "SheetsWaraq", "Spreadsheets and data", "waraq-apps/sheetswaraq");

/// Waraq Hub, described like a Waraq App so it updates itself with the same machinery
/// (asset names `waraq-launcher-<ver>-…`, bundle id `ai.storyteller.waraq-launcher`,
/// `Waraq Hub.app`). Not part of [`SUITE`].
pub const LAUNCHER: App = App::new("waraq-launcher", "Waraq Hub", "Installs and updates the Waraq App Suite", "waraq-apps/waraq-launcher");

/// The Waraq App Suite, in waraqapps.com's display order.
pub const SUITE: [App; 13] = [
    PHOTOWARAQ,
    VECTORWARAQ,
    FILMWARAQ,
    LIGHTWARAQ,
    PDFWARAQ,
    EFFECTWARAQ,
    DESIGNWARAQ,
    FIGWARAQ,
    WRITEWARAQ,
    SOUNDWARAQ,
    SLIDESWARAQ,
    CADWARAQ,
    SHEETSWARAQ,
];

/// The suite's app with this id.
pub fn by_id(id: &str) -> Option<&'static App> {
    SUITE.iter().find(|a| a.id == id)
}
