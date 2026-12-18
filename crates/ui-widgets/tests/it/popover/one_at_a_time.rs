//! One popover at a time. The press that closes a popover does nothing else, so the next press opens another.

use std::cell::Cell;
use std::rc::Rc;
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Bind, Show as _, ShowContainer as _, clicked};
use waraq_ui::layout_components::Row;
use waraq_ui::popover::Popover;
use waraq_ui::testing::{Fixture, trial};

#[trial]
fn a_press_on_another_opener_closes_the_popover_and_the_next_opens_its_own() {
    let open = Rc::new([Cell::new(false), Cell::new(false)]);
    let shown = open.clone();
    let mut fixture = Fixture::new(move |ui| {
        Row::new().show(ui, |ui, _| {
            for (at, name) in ["Grid", "Guides"].into_iter().enumerate() {
                let opener = Button::new(name).show(ui);
                let mut now = shown[at].get() || clicked(&opener);
                Popover::new(format!("{name} options"), Bind::bound(&mut now)).opened_by(&opener).show(ui, |ui, _| {
                    Button::new(format!("{name} snap")).show(ui);
                });
                shown[at].set(now);
            }
        });
    });
    fixture.idle(30);
    let grid = fixture.by_label("Grid").expect("the first opener is shown");
    fixture.click(&grid).idle(6);
    assert!(open[0].get(), "the first popover opened");
    assert!(fixture.by_label("Grid snap").is_some(), "the open popover's body is in the access tree");
    let guides = fixture.by_label("Guides").expect("the second opener is shown");
    fixture.click(&guides).idle(6);
    assert!(!open[0].get() && !open[1].get(), "the first popover closed and the press did nothing else");
    let guides = fixture.by_label("Guides").expect("the second opener is shown");
    fixture.click(&guides).idle(6);
    assert!(open[1].get() && !open[0].get(), "the second popover opened");
}
