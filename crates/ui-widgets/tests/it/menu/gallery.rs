//! `MenuGallery`: one click on a thumbnail picks it in the same pass and closes the menu; a section's picks are
//! reported as (section, entry).

use egui::Rect;
use std::cell::RefCell;
use std::rc::Rc;
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Show as _, ShowContainer as _, Trigger};
use waraq_ui::list::ThumbAspect;
use waraq_ui::menu::{GalleryEntry, GallerySection, Menu, MenuGallery};
use waraq_ui::primitives::ContentPainterCx;
use waraq_ui::testing::{Fixture, trial};

/// Regression: a gallery's tiles reported a pick only on a double click or Enter, so a menu's thumbnail did nothing on
/// the click every menu row answers to, and a pick left the menu open.
#[trial]
fn one_click_on_a_thumbnail_picks_it_and_closes_the_menu() {
    let picks = Rc::new(RefCell::new(Vec::new()));
    let picked = picks.clone();
    let mut fixture = Fixture::new(move |ui| {
        let paint = |_: &ContentPainterCx, _: Rect| {};
        let recent = [GalleryEntry::new("Rectangle", &paint)];
        let styles = [GalleryEntry::new("Normal", &paint), GalleryEntry::new("Heading 1", &paint)];
        let sections = [GallerySection::new("Recent", &recent), GallerySection::new("Styles", &styles)];
        let opener = Button::new("Open").show(ui);
        Menu::new("Styles").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            picked.borrow_mut().extend(MenuGallery::new("Styles", &sections).aspect(ThumbAspect::new(1, 1)).show(ui).picked);
        });
    });
    fixture.settle();
    let opener = fixture.by_label("Open").expect("the opener");
    fixture.advance(1.0).click(&opener).settle();
    let tile = fixture.by_label("Heading 1").expect("the menu shows its thumbnails");
    fixture.click(&tile).settle();
    assert_eq!(*picks.borrow(), vec![(1, 1)], "one click picks the thumbnail by its section and place");
    assert!(fixture.by_label("Heading 1").is_none(), "the pick closes the menu");
}

/// The gallery draws the entry the app marks as current the way a selected tile looks, so a menu can show the chart
/// type or style in use: the marked tile changes how the gallery paints, and marking another entry changes it again.
#[trial]
fn the_current_entry_is_drawn_marked_and_follows_the_app() {
    let painted = |current: Option<(usize, usize)>| {
        let mut fixture = Fixture::new(move |ui| {
            let paint = |_: &ContentPainterCx, _: Rect| {};
            let styles = [GalleryEntry::new("Normal", &paint), GalleryEntry::new("Heading 1", &paint)];
            let sections = [GallerySection::new("Styles", &styles)];
            let opener = Button::new("Open").show(ui);
            Menu::new("Styles").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
                let _ = MenuGallery::new("Styles", &sections).aspect(ThumbAspect::new(1, 1)).current(current).show(ui);
            });
        });
        fixture.settle();
        let opener = fixture.by_label("Open").expect("the opener");
        fixture.advance(1.0).click(&opener).settle();
        assert!(fixture.by_label("Heading 1").is_some(), "the menu shows its thumbnails");
        format!("{:?}", fixture.frame_shapes())
    };
    let none = painted(None);
    let first = painted(Some((0, 0)));
    let second = painted(Some((0, 1)));
    assert_ne!(none, first, "the current entry is drawn marked");
    assert_ne!(first, second, "the mark follows the entry the app names");
}
