//! Each marker of the text ruler moves alone when dragged, as in Word and PowerPoint: the first-line triangle, the
//! hanging triangle, the left box, the right marker and a tab stop.

use egui::{Pos2, Rect, Vec2, pos2};
use std::cell::RefCell;
use std::rc::Rc;
use waraq_behavior::EditEvent;
use waraq_text::ui::ruler::{ParagraphModel, RulerValues, TabAlign, TabLeader, TabStop, TextRuler, TextRulerWords};
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Bind, Props as _, Role, Show as _, ShowContainer as _};
use waraq_ui::layout_components::Stack;
use waraq_ui::testing::{Fixture, access, trial};

const WIDTH: f32 = 300.0;
/// How far each drag goes, in the ruler's points, towards the paragraph's end.
const BY: f32 = 36.0;
const NAMES: [&str; 4] = ["First Line Indent", "Hanging Indent", "Left Indent", "Right Indent"];

/// The values after one drag, as `[first line from the column's start, left, right, stop]`.
fn places(values: &RulerValues) -> [f32; 4] {
    [values.left_indent + values.first_line_indent, values.left_indent, values.right_indent, values.stops[0].position]
}

/// Drags once on a fresh ruler and gives the places before and after. `from` picks the press point from the fixture, the
/// ruler's strip and the screen x of a distance from the start edge.
fn dragged(
    first_line_indent: f32,
    rtl: bool,
    scale: f32,
    towards_end: f32,
    from: &dyn Fn(&Fixture, egui::Rect, &dyn Fn(f32) -> f32) -> Pos2,
) -> ([f32; 4], [f32; 4]) {
    let start = RulerValues {
        stops: vec![TabStop::new(200.0, TabAlign::Left, TabLeader::None)],
        left_indent: 72.0,
        first_line_indent,
        right_indent: 36.0,
    };
    let before = places(&start);
    let values = Rc::new(RefCell::new(start));
    let shown = values.clone();
    let mut fixture = Fixture::new(move |ui| {
        Stack::new().show(ui, |ui, _| {
            Button::new("Before").show(ui);
            TextRuler::new("Ruler", Bind::bound(&mut *shown.borrow_mut()), WIDTH).right_to_left(rtl).show(ui);
        });
    });
    fixture.pixels_per_point(scale).idle(6);
    let strip = fixture.by_label("Ruler").expect("the ruler is named").rect;
    let per_point = strip.width() / WIDTH;
    let x = move |distance: f32| if rtl { strip.max.x - distance * per_point } else { strip.min.x + distance * per_point };
    let press = from(&fixture, strip, &x);
    let by = towards_end * per_point * if rtl { -1.0 } else { 1.0 };
    fixture.drag_at(press, Vec2::new(by, 0.0)).idle(4);
    let after = places(&values.borrow());
    (before, after)
}

/// What differs from the wanted change, or nothing.
fn check(case: &str, (before, after): ([f32; 4], [f32; 4]), moved: [f32; 4], failures: &mut Vec<String>) {
    let change: Vec<f32> = after.iter().zip(before).map(|(after, before)| after - before).collect();
    if change.iter().zip(moved).any(|(got, want)| (got - want).abs() > 7.0) {
        failures.push(format!("{case}: [first line, left, right, stop] moved {change:?}, not {moved:?}"));
    }
}

/// Pressed on the drawn shape: the marker pressed moves, and only it (the left box takes the first line along; the
/// hanging marker leaves the first line where it is).
#[trial]
fn each_ruler_marker_moves_alone_when_its_shape_is_dragged() {
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for rtl in [false, true] {
            for first in [36.0, 0.0] {
                let case = |marker: &str| format!("{marker} (first line {first:+}, rtl {rtl}, {scale}x)");
                let line = 72.0 + first;
                check(
                    &case("first line"),
                    dragged(first, rtl, scale, BY, &|_, strip, x| pos2(x(line), strip.min.y + 2.0)),
                    [BY, 0.0, 0.0, 0.0],
                    &mut failures,
                );
                check(
                    &case("hanging"),
                    dragged(first, rtl, scale, BY, &|_, strip, x| pos2(x(72.0), strip.max.y - 8.0)),
                    [0.0, BY, 0.0, 0.0],
                    &mut failures,
                );
                check(
                    &case("left box"),
                    dragged(first, rtl, scale, BY, &|_, strip, x| pos2(x(72.0), strip.max.y - 2.0)),
                    [BY, BY, 0.0, 0.0],
                    &mut failures,
                );
                check(
                    &case("right"),
                    dragged(first, rtl, scale, -BY, &|_, strip, x| pos2(x(WIDTH - 36.0), strip.max.y - 3.0)),
                    [0.0, 0.0, BY, 0.0],
                    &mut failures,
                );
                check(
                    &case("tab stop"),
                    dragged(first, rtl, scale, -BY, &|_, strip, x| pos2(x(200.0), strip.max.y - 3.0)),
                    [0.0, 0.0, 0.0, -BY],
                    &mut failures,
                );
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong drags:\n{}", failures.len(), failures.join("\n"));
}

/// Pressed at the centre of the marker's accessible rect, as a screen reader's click or a test does.
#[trial]
fn each_indent_marker_moves_alone_when_dragged_from_its_named_rect() {
    let mut failures = Vec::new();
    let moved = [[BY, 0.0, 0.0, 0.0], [0.0, BY, 0.0, 0.0], [BY, BY, 0.0, 0.0], [0.0, 0.0, BY, 0.0]];
    for scale in [1.0, 1.25, 1.5] {
        for rtl in [false, true] {
            for first in [36.0, 0.0] {
                for (name, moved) in NAMES.into_iter().zip(moved) {
                    let towards_end = if name == "Right Indent" { -BY } else { BY };
                    check(
                        &format!("{name} (first line {first:+}, rtl {rtl}, {scale}x)"),
                        dragged(first, rtl, scale, towards_end, &|fixture, _, _| fixture.by_label(name).expect("the marker is a part").rect.center()),
                        moved,
                        &mut failures,
                    );
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong drags:\n{}", failures.len(), failures.join("\n"));
}

/// Hosted as a slide editor does it: given values that change only by the events, a text box, a corner, a zoom, an
/// origin inside the strip, `show_at` over a canvas, and no indents to begin with.
#[trial]
fn a_hosted_text_box_ruler_drags_its_first_line_marker() {
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for zoom in [0.75_f32, 1.0, 1.33] {
            let model = Rc::new(RefCell::new(RulerValues::default()));
            let shown = model.clone();
            let seen = Rc::new(RefCell::new(Vec::<String>::new()));
            let log = seen.clone();
            let mut fixture = Fixture::new(move |ui| {
                let full = ui.available_rect_before_wrap();
                let top = egui::Rect::from_min_size(pos2(full.min.x + 18.0, full.min.y + 40.0), Vec2::new(600.0, 18.0));
                let corner = egui::Rect::from_min_size(pos2(full.min.x, full.min.y + 40.0), Vec2::new(18.0, 18.0));
                let values = shown.borrow().clone();
                let out = TextRuler::new("Ruler", Bind::given(values), WIDTH)
                    .model(ParagraphModel::TextBox)
                    .corner(corner)
                    .scale(zoom)
                    .origin(full.min.x + 120.0)
                    .show_at(ui, top.union(corner));
                for event in &out.edit.events {
                    log.borrow_mut().push(format!("{event:?}").chars().take(160).collect());
                    if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                        *shown.borrow_mut() = after.clone();
                    }
                }
            });
            fixture.pixels_per_point(scale).idle(6);
            let marker = fixture.by_label("First Line Indent").expect("the marker is a part").rect;
            fixture.drag_at(marker.center(), Vec2::new(36.0 * zoom, 0.0)).idle(4);
            let after = model.borrow().clone();
            if (after.first_line_indent - 36.0).abs() > 7.0 || after.left_indent.abs() > 0.5 {
                failures.push(format!(
                    "{scale}x zoom {zoom}: marker {marker:?}, first {} left {}, events {:?}",
                    after.first_line_indent,
                    after.left_indent,
                    seen.borrow()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}

/// A ruler at the top of its clip, as a slide editor shows it: the clip cuts off what the press areas reach above the
/// strip. Each indent marker, pressed at the centre of what shows of its named rect, moves as itself.
#[trial]
fn each_indent_marker_moves_as_itself_when_the_ruler_is_at_the_top_of_its_clip() {
    let mut failures = Vec::new();
    // The name pressed, then the left and first-line indents a 36 pt drag leaves.
    let wanted = [("First Line Indent", 0.0_f32, 36.0_f32), ("Hanging Indent", 36.0, -36.0), ("Left Indent", 36.0, 0.0)];
    for scale in [1.0, 1.25, 1.5] {
        for (name, left, first) in wanted {
            let model = Rc::new(RefCell::new(RulerValues::default()));
            let shown = model.clone();
            let top = Rc::new(std::cell::Cell::new(0.0_f32));
            let cut = top.clone();
            let mut fixture = Fixture::new(move |ui| {
                let full = ui.available_rect_before_wrap();
                let strip = egui::Rect::from_min_size(pos2(full.min.x + 18.0, full.min.y + 40.0), Vec2::new(600.0, 18.0));
                cut.set(strip.min.y);
                ui.set_clip_rect(egui::Rect::from_min_max(pos2(full.min.x, strip.min.y), full.max));
                let values = shown.borrow().clone();
                let out = TextRuler::new("Ruler", Bind::given(values), WIDTH)
                    .model(ParagraphModel::TextBox)
                    .scale(1.0)
                    .origin(full.min.x + 120.0)
                    .show_at(ui, strip);
                for event in &out.edit.events {
                    if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                        *shown.borrow_mut() = after.clone();
                    }
                }
            });
            fixture.pixels_per_point(scale).idle(6);
            // This harness reads the rect before the clip is taken from it, as the platform's tree has it.
            let mut marker = fixture.by_label(name).expect("the marker is a part").rect;
            marker.min.y = marker.min.y.max(top.get());
            fixture.drag_at(marker.center(), Vec2::new(36.0, 0.0)).idle(4);
            let after = model.borrow().clone();
            if (after.left_indent - left).abs() > 7.0 || (after.first_line_indent - first).abs() > 7.0 {
                failures.push(format!("{scale}x {name} at {marker:?}: left {} first {}", after.left_indent, after.first_line_indent));
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}

/// Table column markers close together, apart, and beside the indent markers: the one under the pointer is dragged, and
/// an indent marker drawn over the first border stays the indent's.
#[trial]
fn each_column_marker_and_each_indent_marker_over_one_moves_as_itself() {
    /// Borders at the column's start, two 12 pt apart, and one alone.
    const BORDERS: [f32; 4] = [0.0, 100.0, 112.0, 200.0];
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for rtl in [false, true] {
            // A border to press, or an indent marker by where its shape is drawn in the strip.
            for target in [Ok(0_usize), Ok(1), Ok(2), Ok(3), Err("first line"), Err("hanging"), Err("left box")] {
                let values = Rc::new(RefCell::new(RulerValues::default()));
                let reported = Rc::new(RefCell::new(Vec::<usize>::new()));
                let (shown, seen) = (values.clone(), reported.clone());
                let mut fixture = Fixture::new(move |ui| {
                    let out = TextRuler::new("Ruler", Bind::bound(&mut *shown.borrow_mut()), WIDTH)
                        .columns(&BORDERS)
                        .right_to_left(rtl)
                        .show(ui);
                    seen.borrow_mut().extend(out.column.map(|drag| drag.border.index));
                });
                fixture.pixels_per_point(scale).idle(6);
                let strip = fixture.by_label("Ruler").expect("the ruler is named").rect;
                let per_point = strip.width() / WIDTH;
                let x = |distance: f32| if rtl { strip.max.x - distance * per_point } else { strip.min.x + distance * per_point };
                let press = match target {
                    // The border under the indent markers is pressed beside their drawn shapes.
                    Ok(0) => pos2(x(9.0), strip.center().y),
                    Ok(border) => pos2(x(BORDERS[border]), strip.center().y),
                    Err("first line") => pos2(x(0.0), strip.min.y + 2.0),
                    Err("hanging") => pos2(x(0.0), strip.max.y - 8.0),
                    Err(_) => pos2(x(0.0), strip.max.y - 2.0),
                };
                let by = 36.0 * per_point * if rtl { -1.0 } else { 1.0 };
                fixture.drag_at(press, Vec2::new(by, 0.0)).idle(4);
                let mut got = reported.borrow().clone();
                got.dedup();
                let after = values.borrow().clone();
                let indented = after.left_indent != 0.0 || after.first_line_indent != 0.0;
                let right = match target {
                    Ok(border) => got == [border] && !indented,
                    Err(_) => got.is_empty() && indented,
                };
                if !right {
                    failures.push(format!(
                        "{target:?} rtl {rtl} {scale}x: borders {got:?}, left {} first {}",
                        after.left_indent, after.first_line_indent
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}

/// The press area of every marker ends inside the strip, so a press at the centre of its named rect starts its drag.
#[trial]
fn pressing_the_centre_of_every_named_marker_rect_drags_that_marker() {
    /// Borders clear of the markers: one lying under a marker leaves it the middle.
    const BORDERS: [f32; 2] = [130.0, 230.0];
    let words = TextRulerWords::default();
    let indents = [
        words.first_line_indent.as_str().to_owned(),
        words.hanging_indent.as_str().to_owned(),
        words.left_indent.as_str().to_owned(),
        words.right_indent.as_str().to_owned(),
    ];
    let column_name = words.table_column.as_str().to_owned();
    let start = || RulerValues {
        stops: vec![TabStop::new(80.0, TabAlign::Left, TabLeader::None), TabStop::new(180.0, TabAlign::Right, TabLeader::None)],
        right_indent: 36.0,
        ..RulerValues::default()
    };
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for rtl in [false, true] {
            // Four indents, two stops, two borders.
            for target in 0..8 {
                let values = Rc::new(RefCell::new(start()));
                let reported = Rc::new(RefCell::new(Vec::<usize>::new()));
                let (shown, seen) = (values.clone(), reported.clone());
                let mut fixture = Fixture::new(move |ui| {
                    let out = TextRuler::new("Ruler", Bind::bound(&mut *shown.borrow_mut()), WIDTH)
                        .columns(&BORDERS)
                        .right_to_left(rtl)
                        .show(ui);
                    seen.borrow_mut().extend(out.column.map(|drag| drag.border.index));
                });
                fixture.pixels_per_point(scale).idle(6);
                let strip = fixture.by_label("Ruler").expect("the ruler is named").rect;
                let mut named: Vec<(String, Rect)> = fixture
                    .by_role(Role::SLIDER)
                    .into_iter()
                    .chain(fixture.by_role(Role::SPLITTER))
                    .filter_map(|found| access::name(fixture.tree(), found.node).map(|name| (name.to_owned(), found.rect)))
                    .collect();
                named.sort_by(|a, b| {
                    let along = |rect: Rect| if rtl { -rect.center().x } else { rect.center().x };
                    along(a.1).total_cmp(&along(b.1))
                });
                let of = |wanted: &str| named.iter().find(|(name, _)| name == wanted).map(|(_, rect)| *rect);
                let stops: Vec<Rect> =
                    named.iter().filter(|(name, _)| *name != column_name && !indents.contains(name)).map(|(_, rect)| *rect).collect();
                let columns: Vec<Rect> = named.iter().filter(|(name, _)| *name == column_name).map(|(_, rect)| *rect).collect();
                assert_eq!((stops.len(), columns.len()), (2, 2), "{named:?}");
                let rect = match target {
                    0..=3 => of(&indents[target]).expect("the indent marker is named"),
                    4 | 5 => stops[target - 4],
                    _ => columns[target - 6],
                };
                assert!(rect.min.y >= strip.min.y - 0.01 && rect.max.y <= strip.max.y + 0.01, "{rect:?} leaves {strip:?}");
                // The right indent goes back toward the start, the others away from it.
                let sign = if rtl { -1.0 } else { 1.0 } * if target == 3 { -1.0 } else { 1.0 };
                fixture.drag_at(rect.center(), Vec2::new(18.0 * sign * strip.width() / WIDTH, 0.0)).idle(4);
                let (before, after) = (start(), values.borrow().clone());
                let mut got = reported.borrow().clone();
                got.dedup();
                let first = after.first_line_indent != before.first_line_indent;
                let left = after.left_indent != before.left_indent;
                let right = after.right_indent != before.right_indent;
                let moved: Vec<usize> = (0..2).filter(|&i| after.stops.get(i).map(|s| s.position) != Some(before.stops[i].position)).collect();
                let expected = match target {
                    0 => (true, false, false, vec![], vec![]),
                    1 => (true, true, false, vec![], vec![]),
                    2 => (false, true, false, vec![], vec![]),
                    3 => (false, false, true, vec![], vec![]),
                    4 | 5 => (false, false, false, vec![target - 4], vec![]),
                    _ => (false, false, false, vec![], vec![target - 6]),
                };
                let was = (first, left, right, moved, got);
                if was != expected {
                    failures.push(format!("target {target} rtl {rtl} {scale}x at {rect:?}: {was:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}
