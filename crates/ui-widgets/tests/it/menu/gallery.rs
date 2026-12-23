//! `MenuGallery`: one click on a thumbnail picks it in the same pass and closes the menu; a section's picks are
//! reported as (section, entry).

use egui::Rect;
use std::cell::RefCell;
use std::rc::Rc;
use waraq_i18n::Direction;
use waraq_theme::{Contrast, Mode, Rgba, contrast_ratio};
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Show as _, ShowContainer as _, Trigger};
use waraq_ui::list::ThumbAspect;
use waraq_ui::menu::{GalleryEntry, GallerySection, Menu, MenuGallery, MenuItem};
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

/// Opens a menu holding a gallery of three entries under the heading "Styles" and a "More Styles…" row, in `mode` and
/// `direction`, with the options `configure` sets.
fn open_gallery(mode: Mode, direction: Direction, configure: fn(MenuGallery<'_>) -> MenuGallery<'_>) -> Fixture {
    let mut fixture = Fixture::new(move |ui| {
        let paint = |_: &ContentPainterCx, _: Rect| {};
        let styles = [GalleryEntry::new("First", &paint), GalleryEntry::new("Second", &paint), GalleryEntry::new("Third", &paint)];
        let sections = [GallerySection::new("Styles", &styles)];
        let opener = Button::new("Open").show(ui);
        Menu::new("Styles").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            let _ = configure(MenuGallery::new("Styles", &sections).columns(3).more("More Styles…")).show(ui);
        });
    });
    fixture.room(egui::vec2(600.0, 500.0));
    fixture.theme(mode, Contrast::Standard).direction(direction).settle();
    let opener = fixture.by_label("Open").expect("the opener");
    fixture.advance(1.0).click(&opener).settle();
    fixture
}

fn rect_fills(shapes: &[egui::Shape], out: &mut Vec<(Rect, egui::Color32)>) {
    for shape in shapes {
        match shape {
            egui::Shape::Vec(inner) => rect_fills(inner, out),
            egui::Shape::Rect(rect) if rect.fill.a() == 255 => out.push((rect.rect, rect.fill)),
            _ => {}
        }
    }
}

/// The colour the first vertex of the text run `label` is painted in.
fn text_color(shapes: &[egui::Shape], label: &str) -> Option<egui::Color32> {
    shapes.iter().find_map(|shape| match shape {
        egui::Shape::Vec(inner) => text_color(inner, label),
        egui::Shape::Text(text) if text.galley.job.text == label => {
            text.galley.rows.iter().flat_map(|row| row.row.visuals.mesh.vertices.iter()).map(|vertex| vertex.color).next()
        }
        _ => None,
    })
}

/// In the dark theme the gallery's heading is muted but still reads at the 4.5:1 text minimum on the menu's surface, and
/// the "More…" row uses the normal text colour, no fainter than the heading.
#[trial]
fn the_heading_and_the_more_row_read_on_a_dark_menu() {
    for contrast in [Contrast::Standard, Contrast::High] {
        let mut fixture = open_gallery(Mode::Dark, Direction::Ltr, |gallery| gallery);
        fixture.theme(Mode::Dark, contrast).settle();
        let shapes = fixture.frame_shapes();
        let mut fills = Vec::new();
        rect_fills(&shapes, &mut fills);
        let on_surface = |label: &str| {
            let text = fixture.texts().iter().find(|run| run.text == label).unwrap_or_else(|| panic!("{label} is painted")).rect;
            let surface = fills
                .iter()
                .filter(|(rect, _)| rect.contains_rect(text))
                .min_by(|a, b| a.0.area().total_cmp(&b.0.area()))
                .unwrap_or_else(|| panic!("a surface under {label}"))
                .1;
            let ink = text_color(&shapes, label).unwrap_or_else(|| panic!("{label} has a text colour"));
            (Rgba::from(ink), Rgba::from(surface))
        };
        let (heading, surface) = on_surface("Styles");
        let heading_ratio = contrast_ratio(heading, surface);
        assert!(heading_ratio >= 4.5, "{contrast:?}: the heading reads at {heading_ratio:.2}:1 ({heading:?} on {surface:?})");
        let (more, surface) = on_surface("More Styles…");
        let more_ratio = contrast_ratio(more, surface);
        assert!(
            more_ratio >= 4.5 && more_ratio >= heading_ratio,
            "{contrast:?}: the More row reads at {more_ratio:.2}:1, the heading at {heading_ratio:.2}:1"
        );
    }
}

/// Right to left the first thumbnail is the rightmost, the rest follow to its left, and the heading and the "More…" row
/// start at the right edge; left to right it is the mirror image.
#[trial]
fn the_gallery_mirrors_in_right_to_left() {
    let place = |direction| {
        let fixture = open_gallery(Mode::Light, direction, |gallery| gallery);
        let tile = |name: &str| fixture.by_label(name).unwrap_or_else(|| panic!("the tile {name}")).rect;
        let text = |label: &str| fixture.texts().iter().find(|run| run.text == label).unwrap_or_else(|| panic!("{label} is painted")).rect;
        (tile("First"), tile("Second"), tile("Third"), text("Styles"), text("More Styles…"))
    };
    let (first, second, third, heading, more) = place(Direction::Ltr);
    assert!(first.center().x < second.center().x && second.center().x < third.center().x, "left to right the first is leftmost");
    assert!((heading.min.x - first.min.x).abs() < 24.0, "the heading starts near the first thumbnail on the left: {heading:?} {first:?}");
    assert!(more.min.x - first.min.x < 48.0, "the More row starts at the left: {more:?}");

    let (first, second, third, heading, more) = place(Direction::Rtl);
    assert!(first.center().x > second.center().x && second.center().x > third.center().x, "right to left the first is rightmost");
    assert!((heading.max.x - first.max.x).abs() < 24.0, "the heading ends near the first thumbnail on the right: {heading:?} {first:?}");
    assert!(first.max.x - more.max.x < 48.0, "the More row is aligned right: {more:?} against {first:?}");
}

/// `thumb_side` sets the picture's side: a 56 point gallery has smaller tiles than the default, and `captions_as_tooltips`
/// leaves the names unpainted while the tiles keep them as their accessible names.
#[trial]
fn a_small_gallery_shows_names_as_tooltips_and_keeps_them_accessible() {
    let default = open_gallery(Mode::Light, Direction::Ltr, |gallery| gallery);
    let small = open_gallery(Mode::Light, Direction::Ltr, |gallery| gallery.thumb_side(56.0).captions_as_tooltips());
    let default_tile = default.by_label("First").expect("the default tile").rect;
    let small_tile = small.by_label("First").expect("the tile keeps its accessible name").rect;
    assert!(small_tile.width() < default_tile.width() && small_tile.height() < default_tile.height(), "{small_tile:?} against {default_tile:?}");
    assert!(small_tile.width() >= 56.0 && small_tile.width() <= 72.0, "a 56 point picture gives a tile about 56 wide: {small_tile:?}");
    assert!(default.texts().iter().any(|run| run.text == "First"), "by default the name is painted under the picture");
    assert!(!small.texts().iter().any(|run| run.text == "First"), "with tooltips the name is not painted under the picture");
}

/// A menu with a long row beside a small gallery of `columns` columns: the menu is much wider than the tiles need.
fn open_wide_menu(columns: usize) -> Fixture {
    let mut fixture = Fixture::new(move |ui| {
        let paint = |_: &ContentPainterCx, _: Rect| {};
        let styles = [GalleryEntry::new("First", &paint), GalleryEntry::new("Second", &paint), GalleryEntry::new("Third", &paint)];
        let sections = [GallerySection::new("Styles", &styles)];
        let opener = Button::new("Open").show(ui);
        Menu::new("Styles").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            let _ = MenuItem::new("A long row that makes this menu far wider than any gallery of small tiles needs").show(ui);
            let _ = MenuGallery::new("Styles", &sections).columns(columns).thumb_side(56.0).captions_as_tooltips().show(ui);
        });
    });
    fixture.room(egui::vec2(900.0, 500.0));
    fixture.settle();
    let opener = fixture.by_label("Open").expect("the opener");
    fixture.advance(1.0).click(&opener).settle();
    fixture
}

/// A gallery caps its own width at its columns of tiles: in a menu a longer row made wider, a 56 point tile stays about
/// 56 points wide (a picture and its padding), with three or four columns, and not the menu's width over the columns.
#[trial]
fn a_wide_menu_does_not_spread_the_tiles_of_a_small_gallery() {
    for columns in [3, 4] {
        let fixture = open_wide_menu(columns);
        let row = fixture.by_label("A long row that makes this menu far wider than any gallery of small tiles needs").expect("the row").rect;
        let tile = fixture.by_label("First").expect("the tile").rect;
        assert!(row.width() > columns as f32 * 90.0, "{columns} columns: the menu is wide ({row:?})");
        assert!(tile.width() <= 56.0 + 16.0, "{columns} columns: the tile stays small, not spread over the menu: {tile:?}");
        assert!(tile.height() <= 56.0 + 16.0 + 8.0, "{columns} columns: {tile:?}");
    }
}

/// The whole gallery menu is as wide as its columns of tiles (a heading and the "More…" row take no more), and the tiles
/// start at the reading side: the left edge left to right, the right edge right to left.
#[trial]
fn the_gallery_menu_is_as_wide_as_its_tiles_and_starts_at_the_reading_side() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let fixture = open_gallery(Mode::Light, direction, |gallery| gallery);
        let tile = |name: &str| fixture.by_label(name).unwrap_or_else(|| panic!("the tile {name}")).rect;
        let (first, third) = (tile("First"), tile("Third"));
        let tiles = first.union(third);
        let more = fixture.by_label("More Styles…").expect("the More row").rect;
        assert!(more.width() <= tiles.width() + 48.0, "{direction:?}: the menu is as wide as its tiles, not the room: {more:?} against {tiles:?}");
        let (tiles_edge, row_edge) = if direction == Direction::Rtl { (tiles.max.x, more.max.x) } else { (tiles.min.x, more.min.x) };
        assert!((tiles_edge - row_edge).abs() <= 24.0, "{direction:?}: the tiles start at the reading side: {tiles:?} against {more:?}");
    }
}
