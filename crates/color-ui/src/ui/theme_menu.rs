//! A colour menu over a DrawingML scheme.

#[cfg(feature = "suite")]
pub(crate) mod stories;

use egui::{Response, Ui};
use waraq_behavior::Selection;
use waraq_drawingml::color::{ColorScheme, ColorTransform, Rgba, STANDARD_COLORS, SchemeSlot, VARIANT_ROWS, variants_of};
use waraq_theme::Srgba;
use waraq_ui::choice::{SwatchSpacing, SwatchTable};
use waraq_ui::contract::{Bind, BodyCx, Gap, LeastWidth, NoValue, Outcome, Pattern, Props as _, Show as _, ShowContainer as _};
use waraq_ui::display::{Divider, Text};
use waraq_ui::layout_components::{Row, Stack};
use waraq_ui::menu::MenuItem;
use waraq_ui::runtime::env::Label;
use waraq_ui::runtime::requests::{EyedropperRequest, HostAnswer};
use waraq_ui::style::TypeRole;
use waraq_ui::text::HexField;

waraq_ui::words! {
    /// Words for the theme colour menu, English by default.
    #[non_exhaustive]
    pub struct ThemeColorMenuWords {
        /// The heading above scheme colours.
        theme: "themeColorMenu.theme" = "Theme Colors";
        /// The heading above the standard palette.
        standard: "themeColorMenu.standard" = "Standard Colors";
        /// The hex entry's visible label and accessible name.
        more: "themeColorMenu.more" = "More Colors…";
        /// The row that requests sampling from the document.
        eyedropper: "themeColorMenu.eyedropper" = "Eyedropper";
        /// How to take a sample after choosing the eyedropper.
        eyedropper_tip: "themeColorMenu.eyedropperTip" = "Click the slide to take the colour under the pointer";
        /// `{label}` names the colour menu.
        theme_table: template "themeColorMenu.themeTable" = "{label} theme colours";
        /// `{label}` names the colour menu.
        standard_table: template "themeColorMenu.standardTable" = "{label} standard colours";
        /// `{slot}` names the base colour and `{variant}` its tint or shade.
        variant: template "themeColorMenu.variant" = "{slot}, {variant}";
        /// The first dark scheme colour.
        dark1: "themeColorMenu.dark1" = "Text/Background - Dark 1";
        /// The first light scheme colour.
        light1: "themeColorMenu.light1" = "Text/Background - Light 1";
        /// The second dark scheme colour.
        dark2: "themeColorMenu.dark2" = "Text/Background - Dark 2";
        /// The second light scheme colour.
        light2: "themeColorMenu.light2" = "Text/Background - Light 2";
        /// `{n}` is the accent's number, 1 to 6.
        accent: template "themeColorMenu.accent" = "Accent {n}";
        /// `{percent}` is how much lighter the tint is than its colour.
        lighter: template "themeColorMenu.lighter" = "Lighter {percent}%";
        /// `{percent}` is how much darker the shade is than its colour.
        darker: template "themeColorMenu.darker" = "Darker {percent}%";
        /// The standard colour.
        dark_red: "themeColorMenu.darkRed" = "Dark Red";
        /// The standard colour.
        red: "themeColorMenu.red" = "Red";
        /// The standard colour.
        orange: "themeColorMenu.orange" = "Orange";
        /// The standard colour.
        yellow: "themeColorMenu.yellow" = "Yellow";
        /// The standard colour.
        light_green: "themeColorMenu.lightGreen" = "Light Green";
        /// The standard colour.
        green: "themeColorMenu.green" = "Green";
        /// The standard colour.
        light_blue: "themeColorMenu.lightBlue" = "Light Blue";
        /// The standard colour.
        blue: "themeColorMenu.blue" = "Blue";
        /// The standard colour.
        dark_blue: "themeColorMenu.darkBlue" = "Dark Blue";
        /// The standard colour.
        purple: "themeColorMenu.purple" = "Purple";
    }
}

impl ThemeColorMenuWords {
    /// The name of a scheme colour in the menu's language.
    fn slot(&self, slot: SchemeSlot) -> String {
        let accent = |n: &str| self.accent.fill(&[("n", n)]);
        match slot {
            SchemeSlot::Dk1 | SchemeSlot::Tx1 => self.dark1.as_str().to_owned(),
            SchemeSlot::Lt1 | SchemeSlot::Bg1 => self.light1.as_str().to_owned(),
            SchemeSlot::Dk2 | SchemeSlot::Tx2 => self.dark2.as_str().to_owned(),
            SchemeSlot::Lt2 | SchemeSlot::Bg2 => self.light2.as_str().to_owned(),
            SchemeSlot::Accent1 => accent("1"),
            SchemeSlot::Accent2 => accent("2"),
            SchemeSlot::Accent3 => accent("3"),
            SchemeSlot::Accent4 => accent("4"),
            SchemeSlot::Accent5 => accent("5"),
            SchemeSlot::Accent6 => accent("6"),
            other => other.label().to_owned(),
        }
    }

    /// A tint or shade's name, from the drawing library's "Lighter 80%" or "Darker 25%".
    fn tint(&self, label: &str) -> String {
        for (prefix, template) in [("Lighter ", &self.lighter), ("Darker ", &self.darker)] {
            if let Some(percent) = label.strip_prefix(prefix).and_then(|rest| rest.strip_suffix('%')) {
                return template.fill(&[("percent", percent)]);
            }
        }
        label.to_owned()
    }

    /// A standard colour's name, from the drawing library's English one.
    fn standard_name(&self, name: &str) -> String {
        let word = match name {
            "Dark Red" => &self.dark_red,
            "Red" => &self.red,
            "Orange" => &self.orange,
            "Yellow" => &self.yellow,
            "Light Green" => &self.light_green,
            "Green" => &self.green,
            "Light Blue" => &self.light_blue,
            "Blue" => &self.blue,
            "Dark Blue" => &self.dark_blue,
            "Purple" => &self.purple,
            other => return other.to_owned(),
        };
        word.as_str().to_owned()
    }
}

/// The byte representation keeps conversion between DrawingML, fields and swatches in one place.
struct MenuColor(waraq_theme::Rgba);

impl From<Rgba> for MenuColor {
    fn from(color: Rgba) -> Self {
        Self(waraq_theme::Rgba([color.r, color.g, color.b, color.a]))
    }
}

impl From<waraq_theme::Rgba> for MenuColor {
    fn from(color: waraq_theme::Rgba) -> Self {
        Self(color)
    }
}

impl From<Srgba> for MenuColor {
    fn from(color: Srgba) -> Self {
        Self(color.to_rgba())
    }
}

impl MenuColor {
    fn swatch(self) -> Srgba {
        self.0.into()
    }

    fn pick(self) -> ColorPick {
        let waraq_theme::Rgba([r, g, b, a]) = self.0;
        ColorPick::Rgb(Rgba { r, g, b, a })
    }
}

fn style_slot(slot: SchemeSlot) -> SchemeSlot {
    match slot {
        SchemeSlot::Lt1 => SchemeSlot::Bg1,
        SchemeSlot::Dk1 => SchemeSlot::Tx1,
        SchemeSlot::Lt2 => SchemeSlot::Bg2,
        SchemeSlot::Dk2 => SchemeSlot::Tx2,
        other => other,
    }
}

/// A menu body of scheme and standard colours, an optional none row, hex entry and an eyedropper.
#[derive(Pattern)]
pub struct ThemeColorMenu<'a> {
    label: Label,
    scheme: &'a ColorScheme,
    none: Option<Label>,
    key: String,
}

impl<'a> ThemeColorMenu<'a> {
    /// A colour menu over the scheme, named by the label.
    pub fn new(label: impl Into<Label>, scheme: &'a ColorScheme) -> Self {
        let label = label.into();
        let key = label.as_str().to_owned();
        Self { label, scheme, none: None, key }
    }

    /// Adds a row for choosing no colour.
    pub fn none(mut self, label: impl Into<Label>) -> Self {
        self.none = Some(label.into());
        self
    }

    /// Names the eyedropper request; the label's text is the default key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Shows the menu body and requests closing after a pick or an eyedropper request.
    pub fn show(self, ui: &mut Ui, cx: &mut BodyCx<'_>) -> ThemeColorMenuOutput {
        let words = cx.env.words::<ThemeColorMenuWords>();
        let label = cx.env.resolve(&self.label);
        let slots = [
            SchemeSlot::Lt1,
            SchemeSlot::Dk1,
            SchemeSlot::Lt2,
            SchemeSlot::Dk2,
            SchemeSlot::Accent1,
            SchemeSlot::Accent2,
            SchemeSlot::Accent3,
            SchemeSlot::Accent4,
            SchemeSlot::Accent5,
            SchemeSlot::Accent6,
        ];
        // Computed rows have the same length under every slot, so a row-major table preserves the columns.
        let variants: Vec<_> = slots.iter().map(|slot| variants_of(self.scheme.get(*slot), None, true)).collect();
        let mut theme = Vec::new();
        let mut picks = Vec::new();
        for row in 0..=VARIANT_ROWS {
            for (slot, variants) in slots.iter().zip(&variants) {
                let (name, color, mods) = if row == 0 {
                    (Label::from(words.slot(*slot)), self.scheme.get(*slot), Vec::new())
                } else {
                    let Some(variant) = variants.get(row - 1) else { continue };
                    let name = words.variant.fill(&[("slot", &words.slot(*slot)), ("variant", &words.tint(&variant.label))]);
                    (Label::from(name), variant.color, variant.mods.clone().unwrap_or_default())
                };
                theme.push((name, MenuColor::from(color).swatch()));
                picks.push(ColorPick::Scheme { slot: style_slot(*slot), mods });
            }
        }
        let standard: Vec<_> = STANDARD_COLORS.iter().map(|(color, name)| (Label::from(words.standard_name(name)), MenuColor::from(*color).swatch())).collect();
        let stack = Stack::new().id(cx.id.with("theme-color-menu")).gap(Gap::None).least_width(LeastWidth::Popup);
        let mut shown = stack.show(ui, |ui, _| {
            let mut eyedropper = None;
            // The two swatch sections stand a tight gap apart; each heading sits on its table.
            let tables = Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
                let themed = Stack::new().gap(Gap::None).show(ui, |ui, _| {
                    Text::new(words.theme.clone()).role(TypeRole::BodyStrong).show(ui);
                    let table = SwatchTable::new(words.theme_table.fill(&[("label", label.as_str())]), &theme)
                        .per_row(slots.len())
                        .selection(Bind::given(Selection::default()))
                        .tips(true)
                        .spacing(SwatchSpacing::Spaced)
                        .show_all(ui);
                    table.selected.and_then(|at| picks.get(at).cloned())
                });
                let standard = Stack::new().gap(Gap::None).show(ui, |ui, _| {
                    Text::new(words.standard.clone()).role(TypeRole::BodyStrong).show(ui);
                    let table = SwatchTable::new(words.standard_table.fill(&[("label", label.as_str())]), &standard)
                        .per_row(STANDARD_COLORS.len())
                        .selection(Bind::given(Selection::default()))
                        .tips(true)
                        .spacing(SwatchSpacing::Spaced)
                        .show_all(ui);
                    table.selected.and_then(|at| STANDARD_COLORS.get(at)).map(|(color, _)| MenuColor::from(*color).pick())
                });
                standard.inner.flatten().or(themed.inner.flatten())
            });
            let mut pick = tables.inner.flatten();
            Divider::horizontal().show(ui);
            if let Some(none) = &self.none
                && MenuItem::new(none.clone()).show(ui).ran
            {
                pick = Some(ColorPick::None);
            }
            let hex = Row::new().gap(Gap::Tight).show(ui, |ui, body| {
                Text::new(words.more.clone()).show(ui);
                body.labelled(
                    ui,
                    "hex",
                    words.more.clone(),
                    HexField::hash_label(),
                    HexField::hex(words.more.clone(), Bind::kept()).placeholder("RRGGBB"),
                )
            });
            // Text submission is emitted by contract/text.rs for End::Submit; blur and Tab are separate signals.
            if let Some(hex) = hex.inner
                && hex.submitted
                && !hex.unparsed
                && let Some(color) = hex.shown.as_ref().and_then(|value| value.same())
            {
                pick = Some(MenuColor::from(**color).pick());
            }
            if MenuItem::new(words.eyedropper.clone()).tooltip(words.eyedropper_tip.clone()).show(ui).ran {
                eyedropper = Some(EyedropperRequest::new(self.key.clone()));
            }
            (pick, eyedropper)
        });
        // Only the real run reports. A rerun pass receives no earlier pass's input and carries no pick forward.
        let (pick, eyedropper) = shown.settle(|_, result| std::mem::take(result)).unwrap_or_default();
        if pick.is_some() || eyedropper.is_some() {
            cx.request_close();
        }
        ThemeColorMenuOutput { response: shown.output, pick, eyedropper }
    }

    /// Removes the first eyedropper answer for the key and returns its colour as a pick.
    pub fn take_answer(answers: &mut Vec<HostAnswer>, key: &str) -> Option<ColorPick> {
        let at = answers.iter().position(|answer| matches!(answer, HostAnswer::Eyedropper { key: answer_key, .. } if answer_key == key))?;
        match answers.remove(at) {
            HostAnswer::Eyedropper { color, .. } => Some(MenuColor::from(color).pick()),
            _ => None,
        }
    }
}

/// The menu's one pick or eyedropper request of this pass.
#[non_exhaustive]
pub struct ThemeColorMenuOutput {
    /// The menu's response.
    pub response: Response,
    /// The colour chosen in this pass.
    pub pick: Option<ColorPick>,
    /// The eyedropper request made in this pass.
    pub eyedropper: Option<EyedropperRequest>,
}

impl Outcome for ThemeColorMenuOutput {
    type Value = NoValue;

    fn response(&self) -> &Response {
        &self.response
    }
}

/// A scheme colour with transforms, an explicit colour, or no colour.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ColorPick {
    /// A style-alias scheme slot and the chosen tint or shade transforms; [`ColorPick::scheme`] builds one.
    #[non_exhaustive]
    Scheme {
        /// The scheme slot's style alias.
        slot: SchemeSlot,
        /// The selected variant's transforms; empty for the base colour.
        mods: Vec<ColorTransform>,
    },
    /// A standard, hex or eyedropper colour.
    Rgb(Rgba),
    /// No colour.
    None,
}

impl ColorPick {
    /// A scheme slot with the chosen variant's transforms; empty `mods` is the base colour.
    pub fn scheme(slot: SchemeSlot, mods: Vec<ColorTransform>) -> Self {
        Self::Scheme { slot, mods }
    }
}
