//! A drag on a table row grip or a margin edge moves the one under the pointer, also where they are close to another
//! grip or to the ruler's indent markers, in both directions and at 100, 125 and 150 per cent.

use egui::{Rangef, Rect, pos2, vec2};
use std::cell::RefCell;
use std::rc::Rc;
use waraq_pages::setup::Margins;
use waraq_pages::ui::fixtures::demo_placed;
use waraq_pages::ui::margins::MarginHandlesWords;
use waraq_pages::ui::page_rulers::PageRulersWords;
use waraq_pages::ui::{PageEdges, PageRulers, VerticalRuler};
use waraq_text::ui::DocUnit;
use waraq_text::ui::ruler::{RulerValues, TextRulerWords};
use waraq_ui::contract::{Bind, Role, Show as _};
use waraq_ui::runtime::env::{Direction, UnitKind};
use waraq_ui::testing::{Fixture, trial};

/// Where the page's top-left corner sits in the fixture, points.
const PAGE_AT: (f32, f32) = (80.0, 60.0);
/// The bottom borders of three table rows, two of them 12 pt apart.
const ROWS: [f32; 3] = [100.0, 112.0, 150.0];

#[trial]
fn each_table_row_grip_drags_its_own_border() {
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for (index, row) in ROWS.into_iter().enumerate() {
                let reported = Rc::new(RefCell::new(Vec::<usize>::new()));
                let border = Rc::new(std::cell::Cell::new(0.0_f32));
                let (seen, at) = (reported.clone(), border.clone());
                let mut fixture = Fixture::new(move |ui| {
                    let full = waraq_ui::testing::stage(ui);
                    let page = demo_placed(1, pos2(full.min.x + 80.0, full.min.y + 30.0)).remove(0);
                    at.set(page.rect.min.y + row * page.scale as f32);
                    let strip = Rect::from_min_size(full.min, vec2(40.0, full.height()));
                    let out = VerticalRuler::new("Vertical", &page)
                        .text(Rangef::new(72.0, 720.0))
                        .unit(DocUnit::new(UnitKind::Inches, 96.0))
                        .rows(&ROWS)
                        .show_at(ui, strip);
                    seen.borrow_mut().extend(out.row.map(|drag| drag.index));
                });
                fixture.direction(direction).pixels_per_point(scale).room(vec2(400.0, 600.0));
                fixture.settle();
                let name = PageRulersWords::default().row_border;
                let grip = fixture.by_role(Role::SPLITTER);
                let grip = grip
                    .iter()
                    .find(|target| waraq_ui::testing::access::name(fixture.tree(), target.node) == Some(name.as_str()))
                    .expect("a row grip");
                let press = pos2(grip.rect.center().x, border.get());
                fixture.drag_at(press, vec2(0.0, 30.0)).idle(4);
                let mut got = reported.borrow().clone();
                got.dedup();
                if got != [index] {
                    failures.push(format!("row {index} {direction:?} {scale}x: dragged {got:?}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}

/// With no indent the markers lie on a margin edge: a press on a marker moves the indent, a press on the edge beside
/// the markers moves the margin.
#[trial]
fn a_margin_edge_and_the_markers_lying_on_it_move_as_themselves() {
    let words = MarginHandlesWords::default();
    let ruler_words = TextRulerWords::default();
    // What to press: a marker, or a margin edge and the side of it that is in the margin.
    let targets = [
        Ok(ruler_words.first_line_indent.as_str().to_owned()),
        Ok(ruler_words.hanging_indent.as_str().to_owned()),
        Ok(ruler_words.left_indent.as_str().to_owned()),
        Err((words.left.as_str().to_owned(), -18.0_f32)),
        Err((words.right.as_str().to_owned(), 18.0)),
    ];
    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for target in &targets {
                let edges = Rc::new(RefCell::new(PageEdges::new(Margins::uniform(72.0))));
                let values = Rc::new(RefCell::new(RulerValues::default()));
                let (shown_edges, shown_values) = (edges.clone(), values.clone());
                let mut fixture = Fixture::new(move |ui| {
                    let full = waraq_ui::testing::stage(ui);
                    let page = demo_placed(1, pos2(full.min.x + PAGE_AT.0, full.min.y + PAGE_AT.1)).remove(0);
                    PageRulers::new("Rulers", &page, Bind::bound(&mut *shown_edges.borrow_mut()), Bind::bound(&mut *shown_values.borrow_mut()))
                        .show_at(ui, full);
                });
                fixture.direction(direction).pixels_per_point(scale).room(vec2(900.0, 600.0));
                fixture.settle();
                let press = match target {
                    Ok(name) => fixture.by_label(name).expect("the marker shows").rect.center(),
                    Err((name, out)) => {
                        let edge = fixture.by_label(name).expect("the margin edge shows").rect.center();
                        pos2(edge.x + out, edge.y)
                    }
                };
                // An indent marker goes into the text: rightwards, or leftwards in a right-to-left page.
                let by = if target.is_ok() && direction == Direction::Rtl { -24.0 } else { 24.0 };
                fixture.drag_at(press, vec2(by, 0.0)).idle(4);
                let margins = edges.borrow().margins;
                let margin_moved = margins.left != 72.0 || margins.right != 72.0;
                let indent = values.borrow().clone();
                let indented = indent.left_indent != 0.0 || indent.first_line_indent != 0.0;
                let right = match target {
                    Ok(_) => indented && !margin_moved,
                    Err(_) => margin_moved && !indented,
                };
                if !right {
                    failures.push(format!(
                        "{target:?} {direction:?} {scale}x: margins {} {}, left {} first {}",
                        margins.left, margins.right, indent.left_indent, indent.first_line_indent
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{} wrong:\n{}", failures.len(), failures.join("\n"));
}
