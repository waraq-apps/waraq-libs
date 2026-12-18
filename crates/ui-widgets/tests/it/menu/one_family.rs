//! One popup family at a time, as in an office program.

use std::cell::Cell;
use std::rc::Rc;

use egui::{Key, Modifiers, Pos2};
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _, Trigger};
use waraq_ui::menu::{Menu, MenuItem};
use waraq_ui::pickers::Select;
use waraq_ui::popover::Popover;
use waraq_ui::testing::{Fixture, pointer, trial};

/// Two menus bound to the app's own flags, beside a button that counts its clicks.
fn two_menus(flags: Rc<Cell<(bool, bool)>>, clicks: Rc<Cell<u32>>) -> Fixture {
    Fixture::new(move |ui| {
        if Button::new("Delete").show(ui).clicked() {
            clicks.set(clicks.get() + 1);
        }
        let (mut first, mut second) = flags.get();
        let _ = Menu::new("First").open(Bind::bound(&mut first)).id_salt("first").show(ui, |ui, _| {
            MenuItem::new("Alpha").show(ui);
        });
        let _ = Menu::new("Second").open(Bind::bound(&mut second)).id_salt("second").show(ui, |ui, _| {
            MenuItem::new("Beta").show(ui);
        });
        flags.set((first, second));
    })
}

/// Two buttons with a context menu each.
fn two_context_menus() -> Fixture {
    Fixture::new(|ui| {
        for (name, row) in [("Left", "Alpha"), ("Right", "Beta")] {
            let opener = Button::new(name).show(ui);
            // Room below, so the first menu does not cover the second button.
            ui.add_space(160.0);
            Menu::new(name).opened_by(&opener, Trigger::Context).id_salt(name).show(ui, |ui, _| {
                MenuItem::new(row).show(ui);
            });
        }
    })
}

fn right_click(fixture: &mut Fixture, label: &str) {
    let at = fixture.by_label(label).expect("the button has a node").center();
    fixture.frame(vec![pointer::moved(at)]);
    fixture.frame(vec![pointer::secondary(at, true)]);
    fixture.frame(vec![pointer::secondary(at, false)]);
    fixture.settle();
}

#[trial]
fn opening_a_second_menu_closes_the_first() {
    let flags = Rc::new(Cell::new((true, false)));
    let mut fixture = two_menus(flags.clone(), Rc::default());
    fixture.settle();
    assert!(fixture.by_label("Alpha").is_some());
    flags.set((true, true));
    fixture.settle();
    assert!(fixture.by_label("Beta").is_some(), "the second menu is open");
    assert!(fixture.by_label("Alpha").is_none(), "the first menu closed");
    assert_eq!(flags.get(), (false, true));
}

#[trial]
fn right_clicks_leave_one_menu() {
    let mut fixture = two_context_menus();
    fixture.settle();
    right_click(&mut fixture, "Left");
    assert!(fixture.by_label("Alpha").is_some());
    right_click(&mut fixture, "Right");
    assert!(fixture.by_label("Alpha").is_none() && fixture.by_label("Beta").is_some());
    right_click(&mut fixture, "Right");
    assert!(fixture.by_label("Alpha").is_none() && fixture.by_label("Beta").is_some());
}

#[trial]
fn a_click_outside_closes_the_menu_and_does_nothing_else() {
    let (flags, clicks) = (Rc::new(Cell::new((true, false))), Rc::new(Cell::new(0)));
    let mut fixture = two_menus(flags.clone(), clicks.clone());
    fixture.settle();
    let at = fixture.by_label("Delete").expect("the button has a node").center();
    fixture.click_at(at).settle();
    assert!(fixture.by_label("Alpha").is_none(), "the menu closed");
    assert_eq!(clicks.get(), 0, "the click did not reach the button");
}

#[trial]
fn escape_closes_the_menu() {
    let flags = Rc::new(Cell::new((true, false)));
    let mut fixture = two_menus(flags.clone(), Rc::default());
    fixture.settle();
    fixture.key(Key::Escape, Modifiers::NONE).settle();
    assert!(fixture.by_label("Alpha").is_none());
    assert!(!flags.get().0);
}

/// The colour picker's kind of popup: the press that closes it does nothing to what lies under it.
#[trial]
fn a_click_on_a_button_outside_a_picker_closes_it_and_does_not_press_the_button() {
    let (open, clicks) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let (shown, counted) = (open.clone(), clicks.clone());
    let mut fixture = Fixture::new(move |ui| {
        if Button::new("Bold").show(ui).clicked() {
            counted.set(counted.get() + 1);
        }
        ui.add_space(200.0);
        let mut now = shown.get();
        let _ = Popover::new("Colours", Bind::bound(&mut now)).at_point(Pos2::new(120.0, 120.0)).show(ui, |ui, _| {
            Button::new("Red").show(ui);
        });
        shown.set(now);
    });
    fixture.settle();
    assert!(fixture.by_label("Red").is_some(), "the picker is open");
    let at = fixture.by_label("Bold").expect("the button has a node").center();
    fixture.click_at(at).settle();
    assert!(!open.get() && fixture.by_label("Red").is_none(), "the picker closed");
    assert_eq!(clicks.get(), 0, "the click did not reach the button");
    fixture.click_at(at).settle();
    assert_eq!(clicks.get(), 1, "the next click does");
}

/// Size, then Columns: one click on the second opener closes the first dropdown and opens the second.
#[trial]
fn one_click_moves_from_one_dropdown_to_another() {
    let size = Rc::new(Cell::new(1u8));
    let shown = size.clone();
    let mut fixture = Fixture::new(move |ui| {
        let entries = [Entry::new(1u8, "Letter"), Entry::new(2u8, "Legal")];
        let mut now = shown.get();
        Select::new("Size", Bind::bound(&mut now), &entries).show(ui);
        shown.set(now);
        // Room below, so the first list does not cover the second opener.
        ui.add_space(160.0);
        let columns = Button::new("Columns").show(ui);
        Menu::new("Columns").opened_by(&columns, Trigger::Press).show(ui, |ui, _| {
            MenuItem::new("Two").show(ui);
        });
    });
    fixture.settle();
    let first = fixture.by_label("Size").expect("the dropdown has a node").center();
    fixture.click_at(first).settle();
    assert!(fixture.by_label("Legal").is_some(), "the first list is open");
    let second = fixture.by_label("Columns").expect("the menu button has a node").center();
    fixture.click_at(second).settle();
    assert!(fixture.by_label("Two").is_some(), "one click opened the second");
    assert!(fixture.by_label("Legal").is_none(), "and closed the first");
    fixture.click_at(first).settle();
    assert!(fixture.by_label("Legal").is_some() && fixture.by_label("Two").is_none(), "and back again");
}
