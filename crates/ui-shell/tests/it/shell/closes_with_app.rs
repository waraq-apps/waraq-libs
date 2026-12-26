//! A close of the app while app-modal windows are open: a window that closes with the app goes and lets the close on
//! into the app's own decision; any other holds it back.

use egui::{Pos2, Rect, Vec2, ViewportCommand, ViewportId, ViewportInfo};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};
use waraq_host::target::ShellInfo;
use waraq_ui::runtime::InstallSpec;
use waraq_ui::runtime::overlay::Backdrop;
use waraq_ui::shell::ViewportWindow;
use waraq_ui::shell::embed::{self, CloseDecision};
use waraq_ui::testing::trial;
use waraq_ui::testing::windows::FakeSystem;
use waraq_window::restore::{FILE_NAME, MAIN, Store};
use waraq_ui_test_kit::windows::{Out, Windows};

/// One app: whether its document has unsaved changes, the windows it has open and what was asked of them.
#[derive(Default)]
struct App {
    unsaved: Cell<bool>,
    /// The app-modal windows open: their titles and whether each closes with the app.
    open: RefCell<Vec<(&'static str, bool)>>,
    /// The app's close decisions, each with whether it held the close to ask about unsaved changes.
    decisions: RefCell<Vec<bool>>,
}

impl App {
    fn with(unsaved: bool, open: &[(&'static str, bool)]) -> App {
        let app = App::default();
        app.unsaved.set(unsaved);
        app.open.borrow_mut().extend_from_slice(open);
        app
    }

    /// One frame: the close path, then each open window, which the app drops when it asks to close.
    fn frame(&self, windows: &Windows) -> Out {
        windows.frame(vec![], vec![], |ui| {
            embed::logic(ui.ctx(), || {
                let held = self.unsaved.get();
                self.decisions.borrow_mut().push(held);
                if held { CloseDecision::Hold } else { CloseDecision::Close }
            });
            let open = self.open.borrow().clone();
            for (title, with_app) in open {
                let shown = ViewportWindow::new(title).app_modal(Backdrop::None).closes_with_app(with_app).show(ui, |_, _| {});
                if shown.close_requested.is_some() {
                    self.open.borrow_mut().retain(|(at, _)| *at != title);
                }
            }
        })
    }

    fn titles(&self) -> Vec<&'static str> {
        self.open.borrow().iter().map(|(title, _)| *title).collect()
    }

    /// Opens the windows, asks the root to close once, as the OS does, and returns what the frames after it sent.
    fn close(&self, windows: &Windows) -> Vec<Out> {
        for _ in 0..4 {
            self.frame(windows);
        }
        windows.root_info(ViewportInfo { events: vec![egui::ViewportEvent::Close], ..ViewportInfo::default() });
        let mut outs = vec![self.frame(windows)];
        windows.root_info(ViewportInfo::default());
        for _ in 0..4 {
            outs.push(self.frame(windows));
        }
        outs
    }
}

fn windows() -> Windows {
    Windows::with(InstallSpec::new(ShellInfo::default(), Arc::new(FakeSystem::new())))
}

/// Whether the close the OS asked for was cancelled: the root stays open.
fn cancelled(outs: &[Out]) -> bool {
    outs.iter().any(|out| out.commands.iter().any(|(id, command)| *id == ViewportId::ROOT && matches!(command, ViewportCommand::CancelClose)))
}

/// The most important one: a changed document is still asked about. The window that only informs goes, the app decides,
/// its hold keeps the root open, and nothing closes it afterwards.
#[trial]
fn a_changed_document_is_still_asked_about_when_a_window_closes_with_the_app() {
    let windows = windows();
    let app = App::with(true, &[("About", true)]);
    let outs = app.close(&windows);
    assert_eq!(*app.decisions.borrow(), vec![true], "the app decided once, on a changed document");
    assert!(cancelled(&outs), "its hold keeps the root open");
    assert!(app.titles().is_empty(), "the window that only informs is gone, so the save question can be seen");
    assert!(!outs.iter().any(|out| out.commands.iter().any(|(id, command)| *id == ViewportId::ROOT && matches!(command, ViewportCommand::Close))));
}

#[trial]
fn windows_that_close_with_the_app_all_close_and_let_the_close_go_on() {
    let windows = windows();
    let app = App::with(false, &[("About", true), ("Notice", true)]);
    let outs = app.close(&windows);
    assert_eq!(*app.decisions.borrow(), vec![false]);
    assert!(!cancelled(&outs), "the close goes on");
    assert!(app.titles().is_empty(), "both closed: {:?}", app.titles());
}

#[trial]
fn an_unmarked_window_holds_the_close_and_stays() {
    let windows = windows();
    let app = App::with(false, &[("Settings", false)]);
    let outs = app.close(&windows);
    assert!(cancelled(&outs), "the close is refused");
    assert!(app.decisions.borrow().is_empty(), "the app is not asked to decide");
    assert_eq!(app.titles(), ["Settings"]);
}

#[trial]
fn an_unmarked_window_holds_the_close_beside_a_marked_one() {
    let windows = windows();
    let app = App::with(false, &[("Settings", false), ("About", true)]);
    let outs = app.close(&windows);
    assert!(cancelled(&outs), "the close is refused");
    assert!(app.decisions.borrow().is_empty());
    assert_eq!(app.titles(), ["Settings", "About"], "nothing closes on a refused close");
}

/// A close the app lets go writes where the window was, with no exit hook of the app's: the process may end before the
/// write interval does.
#[trial]
fn a_close_let_go_writes_the_windows_place() {
    let dir = std::env::temp_dir().join(format!("waraq-placement-close-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join(FILE_NAME);
    let store = Arc::new(Mutex::new(Store::at(&path)));
    let windows = Windows::with(InstallSpec::new(ShellInfo::default(), Arc::new(FakeSystem::new())).placement(store));
    let rect = Rect::from_min_size(Pos2::new(120.0, 80.0), Vec2::new(900.0, 700.0));
    let placed = ViewportInfo { inner_rect: Some(rect), outer_rect: Some(rect), native_pixels_per_point: Some(1.0), ..ViewportInfo::default() };
    windows.root_info(placed.clone());
    let app = App::default();
    for _ in 0..30 {
        app.frame(&windows);
    }
    windows.root_info(ViewportInfo { events: vec![egui::ViewportEvent::Close], ..placed });
    app.frame(&windows);
    assert_eq!(*app.decisions.borrow(), [false], "the app let the window close");
    assert_eq!(Store::at(&path).get(MAIN).map(|placement| placement.normal.size[0]), Some(900.0));
    let _ = std::fs::remove_dir_all(&dir);
}
