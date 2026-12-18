//! One popup family at a time, as in an office program.

use std::cell::Cell;
use std::rc::Rc;

use egui::{Key, Modifiers, Pos2};
use waraq_ui::buttons::Button;
use waraq_ui::contract::{Bind, Props as _, Show as _, ShowContainer as _, Trigger};
use waraq_ui::menu::{Menu, MenuItem};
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
