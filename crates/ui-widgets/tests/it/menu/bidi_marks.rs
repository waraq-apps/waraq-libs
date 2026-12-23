//! A menu row's label is set by the Unicode bidirectional algorithm: LRM, RLM and the isolates (LRI, RLI, FSI, PDI) in
//! the text decide where its neutral characters go, in a right-to-left row as in a left-to-right one.

use waraq_i18n::Direction;
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Show as _, ShowContainer as _, Trigger};
use waraq_ui::menu::{Menu, MenuItem};
use waraq_ui::testing::{Fixture, trial};

/// Opens a menu in `direction` whose one row is labelled `label`.
fn open_row(direction: Direction, label: &'static str) -> Fixture {
    let mut fixture = Fixture::new(move |ui| {
        let opener = Button::new("Open").show(ui);
        Menu::new("Row").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            let _ = MenuItem::new(label).show(ui);
        });
    });
    fixture.room(egui::vec2(600.0, 300.0));
    fixture.direction(direction).settle();
    let opener = fixture.by_label("Open").expect("the opener");
    fixture.advance(1.0).click(&opener).settle();
    fixture
}

/// The x of each of the characters of `want`, in the order they are painted left to right, from the text run whose text
/// holds `want`'s first character run.
fn xs_of(fixture: &mut Fixture, marker: &str, want: &str) -> Vec<f32> {
    fn find(shapes: &[egui::Shape], marker: &str, want: &str, out: &mut Vec<f32>) {
        for shape in shapes {
            match shape {
                egui::Shape::Vec(inner) => find(inner, marker, want, out),
                egui::Shape::Text(text) if text.galley.job.text.contains(marker) && out.is_empty() => {
                    for row in &text.galley.rows {
                        // The glyphs of `want`, searched from the end of the run's last "(" in the row.
                        let chars: Vec<(char, f32)> = row.glyphs.iter().map(|glyph| (glyph.chr, glyph.pos.x)).collect();
                        for wanted in want.chars() {
                            if let Some((_, x)) = chars.iter().rev().find(|(chr, _)| *chr == wanted) {
                                out.push(*x);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let shapes = fixture.frame_shapes();
    let mut out = Vec::new();
    find(&shapes, marker, want, &mut out);
    out
}

/// In a right-to-left row «مصنّف (‎.xlsx)» shows ".xlsx" left to right inside the parentheses, whether the text holds a
/// left-to-right mark before the dot or isolates the file type: the dot is at the left of the x, and the letters follow
/// one another to the right.
#[trial]
fn a_file_type_stays_left_to_right_inside_parentheses_in_a_right_to_left_row() {
    let labels: [&'static str; 3] = ["مصنّف (\u{200E}.xlsx)", "مصنّف (\u{2066}.xlsx\u{2069})", "مصنّف \u{200E}(.xlsx)\u{200E}"];
    for label in labels {
        let mut fixture = open_row(Direction::Rtl, label);
        // `x` appears twice in "xlsx": take the characters by position with their own first match from the end, so the
        // last "x" is checked, and the first by searching the dot, "l" and "s" only.
        let xs = xs_of(&mut fixture, "xlsx", ".ls");
        assert_eq!(xs.len(), 3, "{label:?}: the dot, the l and the s are painted: {xs:?}");
        assert!(xs[0] < xs[1] && xs[1] < xs[2], "{label:?}: .xlsx reads left to right (dot, l, s): {xs:?}");
    }
}

/// A custom painter that lays its text out through `text_layout::layout` gets what a menu row gets: «مصنّف (‎.xlsx)» in
/// a right-to-left paragraph shows ".xlsx" left to right, with the dot at the left of the letters.
#[trial]
fn text_laid_out_by_the_public_function_keeps_a_file_type_left_to_right() {
    use waraq_ui::style::TypeRole;
    for label in ["مصنّف (\u{200E}.xlsx)", "مصنّف (\u{2066}.xlsx\u{2069})"] {
        let mut fixture = Fixture::new(move |ui| {
            let laid = waraq_ui::text_layout::layout(ui, label, TypeRole::Body, Direction::Rtl, f32::INFINITY);
            ui.painter().galley(egui::pos2(20.0, 20.0), laid.galley.clone(), egui::Color32::WHITE);
        });
        fixture.room(egui::vec2(400.0, 100.0));
        fixture.settle();
        let xs = xs_of(&mut fixture, "xlsx", ".ls");
        assert_eq!(xs.len(), 3, "{label:?}: the dot, the l and the s are painted: {xs:?}");
        assert!(xs[0] < xs[1] && xs[1] < xs[2], "{label:?}: .xlsx reads left to right (dot, l, s): {xs:?}");
    }
}

/// A small menu is as wide as its rows, in a right-to-left window as in a left-to-right one, wherever its opener is: here
/// at the left edge of a wide window, as the Share button of a title bar is in Arabic.
#[trial]
fn a_small_menu_is_as_wide_as_its_rows_in_both_directions() {
    let width = |direction: Direction, at_left: bool| {
        let mut fixture = Fixture::new(move |ui| {
            let room = ui.max_rect();
            let spot = if at_left { room.left_top() + egui::vec2(10.0, 10.0) } else { room.right_top() + egui::vec2(-90.0, 10.0) };
            let opener = ui
                .scope_builder(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(spot, egui::vec2(80.0, 30.0))), |ui| {
                    Button::new("Share").show(ui)
                })
                .inner;
            Menu::new("Share").opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
                for label in ["Export a PDF…", "حفظ نسخة كمصنّف (\u{200E}.xlsx)…", "تصدير بصيغة CSV…", "تصدير كصفحة ويب (\u{200E}.html)…"]
                {
                    let _ = MenuItem::new(label).show(ui);
                }
            });
        });
        fixture.room(egui::vec2(1400.0, 500.0));
        fixture.direction(direction).settle();
        let opener = fixture.by_label("Share").expect("the opener");
        fixture.advance(1.0).click(&opener).settle();
        fixture.by_label("Export a PDF…").expect("the first row").rect.width()
    };
    for direction in [Direction::Ltr, Direction::Rtl] {
        for at_left in [true, false] {
            let wide = width(direction, at_left);
            assert!(wide < 420.0, "{direction:?}, opener at the {}: the menu is {wide} points wide", if at_left { "left" } else { "right" });
        }
    }
}

/// A gallery menu opened from a menu bar title is as wide as its tiles in a wide window, left to right and right to left,
/// at 150 % in the dark theme as the apps show it: the tiles do not leave an empty area beside them.
#[trial]
fn a_gallery_in_a_menu_bar_title_is_as_wide_as_its_tiles_in_a_wide_window() {
    use egui::Rect;
    use waraq_theme::{Contrast, Mode};
    use waraq_ui::list::ThumbAspect;
    use waraq_ui::menu::bar::{MenuBar, MenuTitle};
    use waraq_ui::menu::{GalleryEntry, GallerySection, MenuGallery};
    use waraq_ui::primitives::ContentPainterCx;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut fixture = Fixture::new(move |ui| {
            let titles = vec![MenuTitle::new("Insert", |ui| {
                let paint = |_: &ContentPainterCx, _: Rect| {};
                let entries = [GalleryEntry::new("First", &paint), GalleryEntry::new("Second", &paint), GalleryEntry::new("Third", &paint)];
                let sections = [GallerySection::new("Column", &entries)];
                let _ = MenuGallery::new("Column", &sections).columns(3).aspect(ThumbAspect::new(1, 1)).more("More Charts…").show(ui);
                let _ = MenuItem::new("Chart").show(ui);
            })];
            MenuBar::new("Main menu", titles).show(ui);
        });
        fixture.os(waraq_host::target::Os::Linux);
        fixture.pixels_per_point(1.5);
        fixture.room(egui::vec2(1400.0, 500.0));
        fixture.theme(Mode::Dark, Contrast::Standard).direction(direction).settle();
        let title = fixture.by_label("Insert").expect("the title");
        fixture.advance(1.0).click(&title).settle();
        let (first, third) = (fixture.by_label("First").expect("a tile").rect, fixture.by_label("Third").expect("a tile").rect);
        let more = fixture.by_label("More Charts…").expect("the More row").rect;
        let tiles = first.union(third);
        assert!(more.width() <= tiles.width() + 48.0, "{direction:?}: the menu is as wide as its tiles: {more:?} against {tiles:?}");
    }
}
