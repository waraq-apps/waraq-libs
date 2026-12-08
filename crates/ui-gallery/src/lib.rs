//! The waraq-ui story viewer: the registered stories of the linked crates, shown under a chosen appearance.
#![warn(missing_docs)]

pub mod chrome;
pub mod viewer;

// The Foundations cards.
pub mod foundations;

// The mock editor window.
pub mod mock;

/// The gallery window's default size, in points.
pub const WINDOW: [f32; 2] = [1280.0, 800.0];

/// The registrations of every crate whose stories the viewer shows, by crate.
///
/// Each entry is a function of its crate that is passed by pointer, so the linker keeps that crate's object files and
/// the story registrations in them, which a release build for the web would otherwise drop.
type Registered = fn(&mut waraq_ui::testing::Registry);

#[allow(unused_mut, clippy::vec_init_then_push)]
fn crates() -> Vec<(&'static str, Registered)> {
    let mut crates: Vec<(&'static str, Registered)> = Vec::new();
    #[cfg(feature = "automation")]
    crates.push(("waraq-automation", waraq_automation::testing::register));
    #[cfg(feature = "browse")]
    crates.push(("waraq-browse", waraq_browse::ui::testing::register));
    #[cfg(feature = "color-ui")]
    crates.push(("waraq-color-ui", waraq_color_ui::ui::testing::register));
    #[cfg(feature = "draw")]
    crates.push(("waraq-draw", waraq_draw::testing::register));
    #[cfg(feature = "imaging")]
    crates.push(("waraq-imaging", waraq_imaging::testing::register));
    #[cfg(feature = "layers")]
    crates.push(("waraq-layers", waraq_layers::testing::register));
    #[cfg(feature = "menu")]
    crates.push(("waraq-menu", waraq_menu::testing::register));
    #[cfg(feature = "pages")]
    crates.push(("waraq-pages", waraq_pages::testing::register));
    #[cfg(feature = "print")]
    crates.push(("waraq-print", waraq_print::testing::register));
    #[cfg(feature = "review")]
    crates.push(("waraq-review", waraq_review::testing::register));
    #[cfg(feature = "table")]
    crates.push(("waraq-table", waraq_table::ui::testing::register));
    #[cfg(feature = "text")]
    crates.push(("waraq-text", waraq_text::testing::register));
    #[cfg(feature = "theme-editor")]
    crates.push(("waraq-theme-editor", waraq_theme_editor::testing::register));
    #[cfg(feature = "theme-store")]
    crates.push(("waraq-theme-store", waraq_theme_store::ui::register));
    #[cfg(feature = "timeline")]
    crates.push(("waraq-timeline", waraq_timeline::testing::register));
    #[cfg(feature = "audio")]
    crates.push(("waraq-audio", waraq_audio::testing::register));
    // These do not build for the web, so their stories are in the native gallery only.
    #[cfg(all(feature = "dialogs", not(target_arch = "wasm32")))]
    crates.push(("waraq-dialogs", waraq_dialogs::testing::register));
    #[cfg(all(feature = "font-manager", not(target_arch = "wasm32")))]
    crates.push(("waraq-font-manager", waraq_font_manager::testing::register));
    #[cfg(all(feature = "update", not(target_arch = "wasm32")))]
    crates.push(("waraq-update", waraq_update::testing::register));
    crates
}

/// Adds the viewer and each selected dependency to a registry.
pub fn register_all(registry: &mut waraq_ui::testing::Registry) {
    waraq_ui::testing::register_library(registry);
    testing::register(registry);
    for (_, register) in crates() {
        register(registry);
    }
}

/// The registry of the viewer and the crates whose stories it shows.
pub fn registry() -> waraq_ui::testing::Registry {
    waraq_ui::testing::Registry::of(&[register_all])
}

/// How many registrations each selected crate contributes, and how many stories there are in all.
pub fn linked_counts() -> (Vec<(&'static str, usize)>, usize) {
    let registry = registry();
    let mut counts: Vec<_> =
        crates().into_iter().map(|(name, _)| (name, registry.registrations().iter().filter(|entry| entry.crate_name() == name).count())).collect();
    counts.push((env!("CARGO_PKG_NAME"), registry.registrations().iter().filter(|entry| entry.crate_name() == env!("CARGO_PKG_NAME")).count()));
    (counts, registry.stories().len())
}

/// The test registry of this package's stories.
pub mod testing {
    waraq_ui::registry!();
}
