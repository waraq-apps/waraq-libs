//! `MenuGallery`: thumbnails the app draws, inside a menu, under section headings, with an optional "More…" row.
//! Names wrap onto a second line under their picture.

use egui::{Rect, Ui, pos2, vec2};
use waraq_behavior::{DisplayOrder, IconId, ItemSource, Selection};

use super::MenuItem;
use super::item::close_on_pick;
use crate::contract::{ActivateOn, Bind, CollectionEvent, Props as _, SelectMode, Show as _, ShowCollection as _, TooltipAt, TooltipSpec};
use crate::display::{Divider, Picture};
use crate::list::{ThumbAspect, ThumbPoints, ThumbSize};
use crate::primitives::ContentPainterCx;
use crate::runtime::env::{Env, Label};
use crate::style::{StyleCx, TypeRole};
use crate::tile_grid::{CaptionPlace, ColumnRule, Tile, TileGrid};

/// What a row of text needs beside its text: the menu's padding on both sides and the slot of its mark or icon.
const ROW_SLACK: f32 = 56.0;

/// Shows `add` in a column `width` wide at the start of the room the menu gives: the left edge, or the right edge in a
/// right-to-left interface, where the reading side is.
fn at_start<R>(ui: &mut Ui, width: f32, rtl: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = ui.available_rect_before_wrap();
    let width = width.min(room.width());
    let rect = if rtl && room.width().is_finite() {
        Rect::from_min_max(pos2(room.max.x - width, room.min.y), room.max)
    } else {
        Rect::from_min_size(room.min, vec2(width, room.height()))
    };
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add).inner
}

/// The default side of a picture: wide enough under it for a two-word name on two lines.
const PICTURE_SIDE: u16 = 64;

/// One thumbnail: its name and what paints its picture.
pub struct GalleryEntry<'a> {
    label: Label,
    paint: &'a dyn Fn(&ContentPainterCx, Rect),
}

impl<'a> GalleryEntry<'a> {
    /// A thumbnail named `label`, painted by `paint` from the real content (a shape, a page, a style).
    pub fn new(label: impl Into<Label>, paint: &'a dyn Fn(&ContentPainterCx, Rect)) -> Self {
        GalleryEntry { label: label.into(), paint }
    }
}

/// A heading and the thumbnails under it; an empty heading shows none.
pub struct GallerySection<'a> {
    heading: Label,
    entries: &'a [GalleryEntry<'a>],
}

impl<'a> GallerySection<'a> {
    /// The thumbnails `entries` under `heading`.
    pub fn new(heading: impl Into<Label>, entries: &'a [GalleryEntry<'a>]) -> Self {
        GallerySection { heading: heading.into(), entries }
    }
}

/// What a `MenuGallery` reports in a pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuGalleryOutput {
    /// The picked thumbnail, as (section, entry).
    pub picked: Option<(usize, usize)>,
    /// The "More…" row ran.
    pub more: bool,
}

/// A grid of thumbnails for a menu body.
#[must_use = "show the gallery with `show`"]
pub struct MenuGallery<'a> {
    label: Label,
    sections: &'a [GallerySection<'a>],
    columns: usize,
    aspect: ThumbAspect,
    more: Option<Label>,
    more_icon: Option<IconId>,
    current: Option<(usize, usize)>,
    side: u16,
    captions_as_tooltips: bool,
}

/// The entries of a section, keyed by position.
struct Positions(usize);

impl DisplayOrder<usize> for Positions {
    fn len(&self) -> usize {
        self.0
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.0).then_some(*key)
    }
}

impl ItemSource<usize> for Positions {}

impl<'a> MenuGallery<'a> {
    /// A gallery named `label`, four square thumbnails a row.
    pub fn new(label: impl Into<Label>, sections: &'a [GallerySection<'a>]) -> Self {
        MenuGallery {
            label: label.into(),
            sections,
            columns: 4,
            aspect: ThumbAspect::SQUARE,
            more: None,
            more_icon: None,
            current: None,
            side: PICTURE_SIDE,
            captions_as_tooltips: false,
        }
    }

    /// Thumbnails in a row, at least 1.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The width of each picture as a multiple of its height.
    pub fn aspect(mut self, aspect: ThumbAspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// A row under the thumbnails, such as "More Shapes…".
    pub fn more(mut self, label: impl Into<Label>) -> Self {
        self.more = Some(label.into());
        self
    }

    /// The icon of the "More…" row.
    pub fn more_icon(mut self, icon: IconId) -> Self {
        self.more_icon = Some(icon);
        self
    }

    /// Marks the current entry, as (section, entry), drawn the way a selected tile is. A click still picks; the app
    /// passes the new current entry on the next pass.
    pub fn current(mut self, current: Option<(usize, usize)>) -> Self {
        self.current = current;
        self
    }

    /// The side of each picture in points, 12 to 100; the default fits a two-word name on two lines under it. A gallery
    /// of small tiles (56 to 64) with `captions_as_tooltips` is the compact kind.
    pub fn thumb_side(mut self, side: f32) -> Self {
        self.side = if side.is_finite() { side.round().clamp(f32::from(ThumbPoints::MIN), f32::from(ThumbPoints::MAX)) as u16 } else { PICTURE_SIDE };
        self
    }

    /// Shows each name in a tooltip on its tile instead of under the picture; the name stays the tile's accessible name.
    pub fn captions_as_tooltips(mut self) -> Self {
        self.captions_as_tooltips = true;
        self
    }

    /// Shows the headings, thumbnails and footer row in the menu body. The whole gallery is as wide as its columns of
    /// tiles, or as its widest heading or "More…" row when that is wider, and starts at the reading side of the menu.
    pub fn show(self, ui: &mut Ui) -> MenuGalleryOutput {
        let (rtl, width) = {
            let env = Env::of(ui);
            let cx = StyleCx::of_env(ui.ctx(), &env);
            let widest = self
                .sections
                .iter()
                .map(|part| part.heading.as_str())
                .chain(self.more.iter().map(|more| more.as_str()))
                .map(|text| cx.text_width(TypeRole::BodyStrong, text) + ROW_SLACK)
                .fold(0.0_f32, f32::max);
            (env.direction == waraq_i18n::Direction::Rtl, widest)
        };
        let cards = self.grid(0).cards_width(ui);
        at_start(ui, cards.max(width), rtl, |ui| self.show_in(ui, cards, rtl))
    }

    /// The tile grid of section `section`.
    fn grid(&self, section: usize) -> TileGrid<usize> {
        let tips = self.captions_as_tooltips;
        let caption = if tips { CaptionPlace::None } else { CaptionPlace::BelowWrapped };
        TileGrid::<usize>::new(self.label.clone())
            .column_rule(ColumnRule::Exactly(self.columns))
            // The grid asks for this many cards, so a menu is as wide as its gallery, not as its rows.
            .card_columns(self.columns)
            // The grid, not the tile, places every caption: two lines, so names are not cut.
            .caption(caption)
            // A menu body scrolls as a whole; the grid must not own a scroll area of its own (16.3).
            .natural_height(true)
            // One click picks, as it does on any menu row.
            .activate(ActivateOn::Click)
            .thumb_size(ThumbSize::Custom(ThumbPoints::new(self.side)))
            .select(SelectMode::Single)
            .selection(Bind::given(match self.current {
                Some((at, entry)) if at == section => Selection::single(entry),
                _ => Selection::new(Vec::new(), None, None),
            }))
    }

    fn show_in(self, ui: &mut Ui, cards: f32, rtl: bool) -> MenuGalleryOutput {
        let mut out = MenuGalleryOutput::default();
        for (section, part) in self.sections.iter().enumerate() {
            if !matches!(part.heading, Label::Empty) {
                let _ = MenuItem::heading(part.heading.clone()).show(ui);
            }
            let aspect = self.aspect;
            let tips = self.captions_as_tooltips;
            let grid = self.grid(section);
            let shown = ui.push_id(section, |ui| {
                // A wider menu (a longer heading or row) must not spread the tiles: the grid is as wide as its columns of
                // tiles, and sits at the start of the menu, the reading side.
                at_start(ui, cards, rtl, |ui| {
                    grid.show_items(ui, &Positions(part.entries.len()), &mut |key, _| match part.entries.get(*key) {
                        Some(entry) => {
                            let paint = entry.paint;
                            let picture = Picture::painter(Label::default(), aspect, move |cx: &ContentPainterCx<'_>, rect: Rect| paint(cx, rect));
                            let tile = Tile::new(entry.label.clone()).picture(aspect, picture);
                            if tips { tile.tooltip(TooltipSpec::new(entry.label.clone()).at(TooltipAt::Beside)) } else { tile }
                        }
                        None => Tile::new(Label::default()),
                    })
                })
            });
            for event in shown.inner.response.events {
                if let CollectionEvent::Activate(key) = event {
                    out.picked = Some((section, key));
                    close_on_pick(ui.ctx());
                }
            }
        }
        if let Some(more) = self.more {
            Divider::horizontal().show(ui);
            let mut item = MenuItem::new(more);
            if let Some(icon) = self.more_icon {
                item = item.icon(icon);
            }
            out.more = item.show(ui).ran;
        }
        out
    }
}
