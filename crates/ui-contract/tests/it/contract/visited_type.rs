//! A package's stories of a type another package registers run that type's per-story cases in the package's suite;
//! the cases about the type as a whole (its required states) stay with the package that registers it. The type's own
//! stories list before the visitor's.

use waraq_ui::contract::{Common, Component, Cx, Edit as _, MeasureCx, Props as _, Role, Show as _};
use waraq_ui::style::StyleCx;
use waraq_ui::testing::{Required, Story, StoryData, StoryOutput, StoryRegistration, trial};
use waraq_ui_test_kit::contract::PlainStyle;
use egui::{Ui, Vec2};

/// The package that declares a story of [`Visited`] without registering it.
const VISITOR: &str = "waraq-ui-visitor";

/// A plain box, registered by this binary.
#[derive(waraq_ui::contract::Component)]
struct Visited {
    #[common]
    common: Common,
}

impl Component for Visited {
    const ROLE: Role = Role::GROUP;
    type Style = PlainStyle;
    type Output = egui::Response;

    fn style(_: &StyleCx<'_>, _: VisitedStyleKey) -> PlainStyle {
        PlainStyle::default()
    }

    fn measure(&mut self, _: &MeasureCx<'_, Self>) -> Vec2 {
        Vec2::new(80.0, 40.0)
    }

    fn finish(self, cx: Cx<'_, Self>) -> egui::Response {
        cx.response.clone()
    }
}

fn plain_box(ui: &mut Ui, _: &mut StoryData) -> StoryOutput {
    Visited { common: Common::new() }.label("Box").show(ui).into()
}

// The visitor's story covers no state: a Default story is the registering package's to have. Its file sorts before
// the home story's.
fn visitor_story() -> StoryRegistration {
    StoryRegistration::new(
        VISITOR,
        "waraq_ui_visitor",
        std::any::type_name::<Visited>,
        <Visited as waraq_ui::testing::Registered>::registration,
        Story::new("plain_box", plain_box),
    )
    .at("a.rs", 1)
}

fn home_story() -> StoryRegistration {
    StoryRegistration::new(
        env!("CARGO_PKG_NAME"),
        "waraq_ui_contract",
        std::any::type_name::<Visited>,
        <Visited as waraq_ui::testing::Registered>::registration,
        Story::new("home_box", plain_box).covers(&[Required::Default]),
    )
    .at("z.rs", 1)
}

pub(crate) fn register_fixture(registry: &mut waraq_ui::testing::Registry) {
    registry.add_story(visitor_story());
    registry.add_story(home_story());
}

fn fixture_registry() -> waraq_ui::testing::Registry {
    waraq_ui::testing::Registry::of(&[register_fixture])
}

#[trial]
fn a_types_own_stories_list_before_another_packages() {
    let visited = std::any::type_name::<Visited>();
    let registry = fixture_registry();
    let names: Vec<&str> = registry.stories().iter().filter(|entry| (entry.type_name)() == visited).map(|entry| entry.story.name).collect();
    assert_eq!(names, ["home_box", "plain_box"], "the registering package's story comes first");
}

#[trial]
fn stories_of_another_packages_type_run_its_cases_in_the_declaring_package() {
    let trials = waraq_ui::testing::suite::trials(VISITOR, &fixture_registry());
    let names: Vec<String> = trials.iter().map(|trial| trial.name().to_owned()).collect();
    let visited = std::any::type_name::<Visited>();
    assert!(names.contains(&format!("suite::{visited}::reads")), "the visitor runs the visited type's cases: {names:?}");
    assert!(!names.iter().any(|name| name.starts_with("suite::stories::")), "no story is reported unlinked: {names:?}");
    let arguments = libtest_mimic::Arguments { test_threads: Some(1), quiet: true, ..libtest_mimic::Arguments::default() };
    let conclusion = libtest_mimic::run(&arguments, trials);
    assert_eq!(conclusion.num_failed, 0, "the cases pass without the type's required states");
}

/// A handle whose value changes only when dragged vertically.
#[derive(waraq_ui::contract::Component)]
struct VerticalHandle<'a> {
    #[common]
    common: Common,
    value: waraq_ui::contract::Bind<'a, f32>,
}

const VERTICAL: waraq_behavior::PartKey = waraq_behavior::PartKey::new("vertical");

impl Component for VerticalHandle<'_> {
    const ROLE: Role = Role::GROUP;
    type Style = PlainStyle;
    type Output = waraq_ui::contract::EditResponse<f32>;

    fn style(_: &StyleCx<'_>, _: VerticalHandleStyleKey) -> PlainStyle {
        PlainStyle::default()
    }
    fn measure(&mut self, _: &MeasureCx<'_, Self>) -> Vec2 {
        Vec2::splat(80.0)
    }
    fn sense(&self) -> waraq_behavior::Sense {
        waraq_behavior::Sense::empty()
    }
    fn bind(&mut self) -> Option<waraq_ui::contract::BindMut<'_, f32>> {
        Some(self.value.reborrow())
    }
    fn parts(&mut self, rect: egui::Rect, cx: &mut waraq_ui::contract::PartsCx<'_, Self>) {
        cx.part(VERTICAL, rect).sense(waraq_behavior::Sense::DRAG).pointer_only("the vertical drive edits the value");
    }
    fn update(&mut self, cx: &mut Cx<'_, Self>) {
        use waraq_ui::contract::{Edit as _, Pointer as _};
        match cx.part(VERTICAL).press.phase {
            waraq_behavior::PressPhase::DragStart { start, pos, .. } => {
                cx.begin();
                cx.propose(pos.y - start.origin.y);
            }
            waraq_behavior::PressPhase::Drag { start, pos, .. } => cx.propose(pos.y - start.origin.y),
            waraq_behavior::PressPhase::Release { .. } if cx.gesture().is_some() => cx.commit(),
            _ => {}
        }
    }
    fn finish(self, cx: Cx<'_, Self>) -> Self::Output {
        cx.edit_response()
    }
}

fn vertical_story(ui: &mut Ui, data: &mut StoryData) -> StoryOutput {
    VerticalHandle { common: Common::new(), value: data.bind("vertical", 0.0) }.label("Vertical").show(ui).into()
}

fn register_vertical(registry: &mut waraq_ui::testing::Registry) {
    use waraq_ui::testing::{Drive, Grip};
    registry.add_story(StoryRegistration::new(
        VISITOR,
        "waraq_ui_visitor",
        std::any::type_name::<VerticalHandle<'static>>,
        <VerticalHandle<'static> as waraq_ui::testing::Registered>::registration,
        Story::new("vertical_story", vertical_story).drive(Drive::Drag(Grip::new(VERTICAL).toward(Vec2::Y))),
    ));
}

#[trial]
fn pointer_hit_area_probe_uses_the_vertical_handle_drive() {
    let registry = waraq_ui::testing::Registry::of(&[register_vertical]);
    let trials =
        waraq_ui::testing::suite::trials(VISITOR, &registry).into_iter().filter(|trial| trial.name().ends_with("::drives")).collect::<Vec<_>>();
    assert!(!trials.is_empty());
    let arguments = libtest_mimic::Arguments { test_threads: Some(1), quiet: true, ..libtest_mimic::Arguments::default() };
    let conclusion = libtest_mimic::run(&arguments, trials);
    assert_eq!(conclusion.num_failed, 0, "the suite drives the vertical-only handle along its declared direction");
}
