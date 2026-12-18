//! A list open in a dialog: a press on the dialog outside the list only closes the list.

use std::cell::Cell;
use std::rc::Rc;

use waraq_ui::choice::Checkbox;
use waraq_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use waraq_ui::dialog::Dialog;
use waraq_ui::pickers::Select;
use waraq_ui::sections::{DialogRole, FooterButton};
use waraq_ui::testing::{Fixture, trial};

/// A dialog with a list, a check box below it and Cancel.
fn setup(open: Rc<Cell<bool>>, checked: Rc<Cell<bool>>) -> Fixture {
    Fixture::new(move |ui| {
        let entries = [Entry::new(1u8, "Print"), Entry::new(2u8, "Web")];
        let mut shown = open.get();
        Dialog::new("Document Setup")
            .opened(Bind::bound(&mut shown))
            .buttons([FooterButton::new("Cancel", DialogRole::Cancel)])
            .show(ui, |ui, _| {
                Select::new("Intent", Bind::given(1u8), &entries).show(ui);
                // Room below, so the list does not cover the check box.
                ui.add_space(160.0);
                let mut now = checked.get();
                Checkbox::new(Bind::bound(&mut now)).label("Facing Pages").show(ui);
                checked.set(now);
            });
        open.set(shown);
    })
}

fn open_list(fixture: &mut Fixture) {
    fixture.settle();
    let at = fixture.by_label("Intent").expect("the dropdown has a node").center();
    fixture.click_at(at).settle();
    assert!(fixture.by_label("Web").is_some(), "the list is open");
}

#[trial]
fn a_press_on_a_check_box_under_an_open_list_only_closes_the_list() {
    let (open, checked) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(false)));
    let mut fixture = setup(open.clone(), checked.clone());
    open_list(&mut fixture);
    let at = fixture.by_label("Facing Pages").expect("the check box has a node").center();
    fixture.click_at(at).settle();
    assert!(fixture.by_label("Web").is_none(), "the list closed");
    assert!(!checked.get(), "the check box was not ticked");
    assert!(open.get(), "the dialog stays");
    fixture.click_at(at).settle();
    assert!(checked.get(), "the next press ticks it");
}

#[trial]
fn a_press_on_cancel_under_an_open_list_only_closes_the_list() {
    let (open, checked) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(false)));
    let mut fixture = setup(open.clone(), checked);
    open_list(&mut fixture);
    let at = fixture.by_label("Cancel").expect("Cancel has a node").center();
    fixture.click_at(at).settle();
    assert!(fixture.by_label("Web").is_none(), "the list closed");
    assert!(open.get(), "the dialog stays");
    fixture.click_at(at).settle();
    assert!(!open.get(), "the next press cancels");
}
