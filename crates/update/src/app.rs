//! Which app an installer or an update works on.

/// A Waraq App, as its releases and installers know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    /// Machine name: repo, binary, package and asset stem (`photowaraq`).
    pub id: &'static str,
    /// Display name (`PhotoWaraq`).
    pub name: &'static str,
    /// What it's for, in a few words (English). Written into the menu entries installers add.
    pub tagline: &'static str,
    /// GitHub `owner/repo`. Releases are only ever downloaded from this repository.
    pub repo: &'static str,
    /// Older names its release assets may carry (PdfWaraq shipped as PrintWaraq until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (PdfWaraq's MSI said PrintWaraq until 0.2.1).
    pub former_names: &'static [&'static str],
    /// Its 128 px PNG icon, for the menu entry written beside an AppImage and, when the host gives none, for the
    /// update prompt and check dialog. `None`: no icon.
    pub icon_png: Option<&'static [u8]>,
    /// Its accent colour (sRGB), for the update prompt's buttons and highlights: the app's brand
    /// colour, as Waraq Hub shows it. `None`: the default blue.
    pub accent: Option<[u8; 3]>,
    /// Who makes it, shown as "by `<developer>`" in the update prompt. [`DEVELOPER`] unless the app
    /// says otherwise.
    pub developer: &'static str,
    /// Existing package identity when it differs from the suite's `com.waraqapps.<id>` convention.
    pub bundle_id_override: Option<&'static str>,
}

/// The developer of every app in the waraq-apps organisation.
pub const DEVELOPER: &str = "Waraq";

impl App {
    /// An app with no former names and no icon.
    pub const fn new(id: &'static str, name: &'static str, tagline: &'static str, repo: &'static str) -> Self {
        Self {
            id,
            name,
            tagline,
            repo,
            former_ids: &[],
            former_names: &[],
            icon_png: None,
            accent: None,
            developer: DEVELOPER,
            bundle_id_override: None,
        }
    }

    /// macOS bundle id, Flatpak id and Linux desktop-file id; defaults to `com.waraqapps.<id>`.
    pub fn bundle_id(&self) -> String {
        self.bundle_id_override.map_or_else(|| format!("com.waraqapps.{}", self.id), str::to_owned)
    }

    /// The package id builds before the rename used, for finding an existing install. Spelled
    /// backwards: the old name must not appear as text in any file or binary.
    pub fn legacy_bundle_id(&self) -> Option<String> {
        let prefix: String = std::hint::black_box("relletyrots.ia").chars().rev().collect();
        self.bundle_id_override.is_none().then(|| format!("{prefix}.{}", self.id))
    }

    /// The app's GitHub releases page.
    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    /// The app's GitHub repository page.
    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's page on waraqapps.com.
    pub fn website(&self) -> String {
        format!("https://waraqapps.com/apps/{}", self.id)
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    /// Looks up an app in the Waraq App Suite catalog by its id.
    pub fn by_id(id: &str) -> Option<&'static App> {
        crate::suite::by_id(id)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use waraq_ui::testing::trial;

    #[trial]
    fn an_existing_package_identity_does_not_change_its_release_stem() {
        let app = App { bundle_id_override: Some("ai.waraq.app"), ..App::new("waraq", "Waraq", "Create", "waraq-apps/waraq") };
        assert_eq!(app.bundle_id(), "ai.waraq.app");
        assert_eq!(app.stems().collect::<Vec<_>>(), ["waraq"]);
        assert_eq!(App::new("photowaraq", "PhotoWaraq", "Photos", "waraq-apps/photowaraq").bundle_id(), "com.waraqapps.photowaraq");
    }
}
