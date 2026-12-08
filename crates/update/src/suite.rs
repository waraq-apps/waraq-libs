//! The Waraq App Suite as releases know it: each app's id, name and repository.
//!
//! An app that updates itself takes its own entry (`suite::PHOTOWARAQ`); the launcher takes all
//! of them. Installers use the list to tell a Waraq App's package from anyone else's.

use crate::app::App;

pub const PHOTOWARAQ: App = App::new("photowaraq", "PhotoWaraq", "Image editing", "waraq-apps/photowaraq");
pub const VECTORWARAQ: App = App::new("vectorwaraq", "VectorWaraq", "Vector illustration", "waraq-apps/vectorwaraq");
pub const FILMWARAQ: App = App::new("filmwaraq", "FilmWaraq", "Video editing, color and sound", "waraq-apps/filmwaraq");
pub const LIGHTWARAQ: App = App::new("lightwaraq", "LightWaraq", "Photo library and raw development", "waraq-apps/lightwaraq");
pub const PDFWARAQ: App = App {
    former_ids: &["printwaraq"],
    former_names: &["PrintWaraq"],
    ..App::new("pdfwaraq", "PdfWaraq", "Reading, organizing and protecting PDFs", "waraq-apps/pdfwaraq")
};
pub const EFFECTWARAQ: App = App::new("effectwaraq", "EffectWaraq", "Motion graphics and visual effects", "waraq-apps/effectwaraq");
pub const DESIGNWARAQ: App = App::new("designwaraq", "DesignWaraq", "Page layout and publishing", "waraq-apps/designwaraq");
pub const FIGWARAQ: App = App::new("figwaraq", "FigWaraq", "Interface design and prototyping", "waraq-apps/figwaraq");
pub const WORDWARAQ: App = App::new("wordwaraq", "WordWaraq", "Writing and document design", "waraq-apps/wordwaraq");
pub const SOUNDWARAQ: App = App::new("soundwaraq", "SoundWaraq", "Recording, editing and mixing audio", "waraq-apps/soundwaraq");
pub const DECKWARAQ: App = App::new("deckwaraq", "DeckWaraq", "Presentations and slide shows", "waraq-apps/deckwaraq");
pub const CADWARAQ: App = App::new("cadwaraq", "CADWaraq", "Computer-aided design and drafting", "waraq-apps/cadwaraq");
pub const GRIDWARAQ: App = App::new("gridwaraq", "GridWaraq", "Spreadsheets and data", "waraq-apps/gridwaraq");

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
    WORDWARAQ,
    SOUNDWARAQ,
    DECKWARAQ,
    CADWARAQ,
    GRIDWARAQ,
];

/// The suite's app with this id.
pub fn by_id(id: &str) -> Option<&'static App> {
    SUITE.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirteen_apps_with_unique_ids_in_their_own_repos() {
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.repo, format!("waraq-apps/{}", a.id));
            assert_eq!(a.name.to_lowercase(), a.id);
        }
        assert!(by_id(LAUNCHER.id).is_none());
        assert_eq!(by_id("pdfwaraq").map(|a| a.former_ids), Some(&["printwaraq"][..]));
    }
}
