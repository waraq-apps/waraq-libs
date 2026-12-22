//! The integration binary of waraq-layers: every test is a registered trial.

pub(crate) mod blend_rows;
pub(crate) mod comps;
pub(crate) mod inherited_lock;
#[path = "../../src/ui/filter/kind_button_look_tests.rs"]
mod kind_button_look_tests;
pub(crate) mod options;
pub(crate) mod panel_badges;
pub(crate) mod panel_drag_menu;
pub(crate) mod panel_eye;
pub(crate) mod panel_eye_menu;
pub(crate) mod panel_filter;
pub(crate) mod panel_frame_cells;
pub(crate) mod panel_input;
pub(crate) mod panel_lock;
pub(crate) mod panel_memo;
pub(crate) mod panel_no_thumbnails;
pub(crate) mod panel_order;
pub(crate) mod panel_reveal;
pub(crate) mod panel_rows;

waraq_ui::registry!();

fn main() {
    waraq_ui::testing::run(module_path!(), env!("CARGO_PKG_NAME"), &waraq_ui::testing::Registry::of(&[register, waraq_layers::testing::register]));
}
