//! The data model: one small struct per type. Everything is `serde`, with defaults, so a
//! partly filled document still loads. A `tone` is a tone name or `#rrggbb`; an empty tone
//! means the type's own default.

use serde::{Deserialize, Serialize};

/// A big value with a caption (KPI cards, stat rows).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub value: String,
    pub text: String,
    pub tone: String,
}

/// One segment of a bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seg {
    pub value: f64,
    pub label: String,
    pub tone: String,
}

/// A series key (legend entry).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Key {
    pub label: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KpiCards {
    /// Per card: progress against a target, in percent (a bar and "% of target"); `null` = none.
    pub progress: Vec<Option<f64>>,
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatRows {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SplitBar {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub title: String,
    pub segments: Vec<Seg>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HRow {
    pub label: String,
    pub value: f64,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HBars {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub title: String,
    pub rows: Vec<HRow>,
    pub max: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stage {
    pub label: String,
    pub count: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Left {
    pub count: Option<f64>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StageColumns {
    /// Plain tiles: no arrows and no conversion rates between the stages.
    pub plain: bool,
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub stages: Vec<Stage>,
    pub left: Vec<Left>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TmItem {
    pub name: String,
    pub value: f64,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Treemap {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub title: String,
    pub unit: String,
    pub items: Vec<TmItem>,
    pub ranked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SRow {
    pub label: String,
    pub counts: Vec<f64>,
    pub right: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stacked100 {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub keys: Vec<Key>,
    pub heads: Vec<String>,
    pub rows: Vec<SRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CRow {
    pub label: String,
    pub counts: Vec<f64>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StackedCount {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub keys: Vec<Key>,
    pub rows: Vec<CRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WGroup {
    pub count: u32,
    pub tone: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Waffle {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub groups: Vec<WGroup>,
    pub outlined: u32,
    /// What the outlined squares mean (legend text); empty = the library's own word.
    pub outlined_label: String,
    pub per_row: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TRow {
    pub action: String,
    pub status: String,
    pub tone: String,
    pub evidence: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusTable {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub heads: Vec<String>,
    pub rows: Vec<TRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tile {
    pub period: String,
    pub headline: String,
    pub value: String,
    pub bullets: Vec<String>,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuarterTiles {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub tiles: Vec<Tile>,
    pub summary: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Num {
    pub value: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scn {
    pub title: String,
    pub assumption: String,
    pub tone: String,
    pub numbers: Vec<Num>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScenarioCards {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub cards: Vec<Scn>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Point {
    pub lead: String,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NumberedPoints {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub items: Vec<Point>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Decisions {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub kicker: String,
    pub title: String,
    pub decisions: Vec<String>,
    pub conclusion: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalloutBand {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub label: String,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DRow {
    pub item: String,
    pub owner: String,
    /// `done`, `partly` or `none`.
    pub status: String,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusDots {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub rows: Vec<DRow>,
    pub legend: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PRow {
    pub name: String,
    pub sub: String,
    pub note: String,
    pub pill: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusPills {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub rows: Vec<PRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tick {
    pub day: f64,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ev {
    pub day: f64,
    pub label: String,
    pub name: String,
    pub detail: String,
    pub done: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub span_days: f64,
    pub ticks: Vec<Tick>,
    pub events: Vec<Ev>,
    pub today: Option<Tick>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PCard {
    pub value: String,
    pub title: String,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProcessCards {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub cards: Vec<PCard>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VCard {
    pub value: String,
    pub name: String,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ValueTarget {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub target: f64,
    pub unit: String,
    pub segments: Vec<Seg>,
    pub cards: Vec<VCard>,
    pub conclusion: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrRow {
    pub label: String,
    /// `done`, `block` or `todo`, one per stage.
    pub states: Vec<String>,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tracker {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub stages: Vec<String>,
    pub rows: Vec<TrRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChItem {
    /// `done`, `block` or `todo`.
    pub state: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chain {
    /// Number the steps.
    pub numbered: bool,
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub title: String,
    pub items: Vec<ChItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BRow {
    pub label: String,
    pub actual: f64,
    pub plan: f64,
    pub right: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BulletBars {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub lo: f64,
    pub rows: Vec<BRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DGroup {
    pub count: u32,
    pub tone: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DotRow {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub groups: Vec<DGroup>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersonRow {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub count: u32,
    pub missing: u32,
    pub labels: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VRow {
    pub label: String,
    pub plan: f64,
    pub actual: f64,
    pub pct: f64,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VarianceBars {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub rows: Vec<VRow>,
    pub min_pct: Option<f64>,
    pub max_pct: Option<f64>,
}

/// One bar of a range chart. Dates are ISO strings (`2026-01-12`); an empty one is "not recorded".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GRow {
    pub label: String,
    pub from: Option<String>,
    pub to: Option<String>,
    pub external: bool,
    pub done: bool,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GanttRange {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub start: String,
    pub end: String,
    pub today: Option<String>,
    /// Days between gridlines; 0 = chosen from the span.
    pub tick_days: f64,
    /// A bar ending within this many days after today is "due soon"; 0 = 7.
    pub soon_days: f64,
    pub rows: Vec<GRow>,
}

/// One column of a waterfall: `kind` is `total`, `delta` (default) or `subtotal`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WStep {
    pub label: String,
    pub value: Option<f64>,
    pub kind: String,
    pub tone: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Waterfall {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub unit: String,
    pub target: Option<f64>,
    /// False: the scale starts at the lowest level and says so under the chart.
    pub from_zero: bool,
    pub steps: Vec<WStep>,
}

impl Default for Waterfall {
    fn default() -> Waterfall {
        Waterfall { caveat: String::new(), unit: String::new(), target: None, from_zero: true, steps: Vec::new() }
    }
}

/// One row of a range-dots chart: a dot at every value, joined by a line.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RRow {
    pub label: String,
    pub values: Vec<f64>,
    pub end_label: String,
    /// Texts of the aligned number columns at the right (at most three).
    pub cols: Vec<String>,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RangeDots {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    /// What the dots measure (a heading above the figure).
    pub title: String,
    /// `linear` (default) or `log`.
    pub scale: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Gridline intervals (1 to 8); 0 = 4.
    pub ticks: f64,
    /// Names of the first and last dot (and any between).
    pub legend: Vec<String>,
    /// A median line at this value. Empty with `show_median`: the median of every plotted dot.
    pub median: Option<f64>,
    /// Draw a median line, computed from the plotted dots when `median` is empty.
    pub show_median: bool,
    /// Headings of the aligned number columns at the right (at most three).
    pub col_heads: Vec<String>,
    /// Legend name of a dot drawn in a row's own tone (empty: not listed).
    pub highlight: String,
    pub rows: Vec<RRow>,
}

/// One category of clustered columns: two values, either may be missing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CCat {
    pub label: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClusteredColumns {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    /// What the columns show (a heading above the figure).
    pub title: String,
    pub unit: String,
    /// Names of series A and B.
    pub legend: Vec<String>,
    pub cats: Vec<CCat>,
    pub max: Option<f64>,
    /// Tones of series A and B (default muted and blue).
    pub tones: Vec<String>,
}

/// One fact card: a title and rows (`text` is the label, `value` the figure).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KvCard {
    pub title: String,
    pub rows: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KvCards {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    /// Columns of the grid, 1 to 4 (0 = 3).
    pub cols: usize,
    pub cards: Vec<KvCard>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FlowRow {
    pub label: String,
    pub tag: String,
    pub tone: String,
    pub fact: String,
    pub result: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FlowRows {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    /// Column captions (up to three).
    pub heads: Vec<String>,
    pub rows: Vec<FlowRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatementPanel {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub kicker: String,
    pub statement: String,
    pub support: String,
    pub footer: String,
    /// Inverse panel (true) or soft panel (false).
    pub dark: bool,
}

/// One branch of a tree. Items are `Item`s: `text` is the label and `value` the tone name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TreeBranch {
    pub name: String,
    pub status: String,
    pub tone: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WbsTree {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub root: String,
    /// Item columns inside a branch: 1 or 2.
    pub columns: usize,
    pub branches: Vec<TreeBranch>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HubNode {
    pub title: String,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HubSpoke {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub centre: String,
    pub nodes: Vec<HubNode>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DmRow {
    pub label: String,
    pub flags: Vec<bool>,
    pub text: String,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DotMatrix {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub columns: Vec<String>,
    pub rows: Vec<DmRow>,
    /// The words for a filled dot and for an empty cell.
    pub legend: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoadCol {
    pub head: String,
    pub tone: String,
    pub cards: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Roadmap {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub columns: Vec<RoadCol>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeatRow {
    pub label: String,
    /// Percentages 0 to 100; `null` is not available.
    pub values: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeatTable {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub columns: Vec<String>,
    /// Sample size of each column (optional).
    pub counts: Vec<f64>,
    pub hi: f64,
    pub lo: f64,
    pub rows: Vec<HeatRow>,
}

impl Default for HeatTable {
    fn default() -> HeatTable {
        HeatTable { caveat: String::new(), columns: Vec::new(), counts: Vec::new(), hi: 60.0, lo: 30.0, rows: Vec::new() }
    }
}

/// A tier of tier cards. Items are `Item`s: `text` is the label, `value` the percentage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tier {
    pub name: String,
    pub tone: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TierCards {
    /// Headed text columns: the figure beside each label, no bars.
    pub text_only: bool,
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub lead: String,
    pub tiers: Vec<Tier>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PmPoint {
    /// The number in the circle (0 = its position in the list).
    pub n: u32,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PriorityMatrix {
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub x_label: String,
    pub y_label: String,
    /// Names of the four quadrants: top left, top right, bottom left, bottom right.
    pub quadrants: Vec<String>,
    pub points: Vec<PmPoint>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataRow {
    pub cells: Vec<String>,
    pub tone: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataTable {
    /// The last row is a total: shaded, with a rule above it.
    pub total_row: bool,
    /// A note under the figure: what it covers (population, period, rule). Empty is flagged `no_caveat`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caveat: String,
    pub header: Vec<String>,
    /// Column widths in percent (normalised); empty = equal.
    pub widths: Vec<f64>,
    /// A status mark at the start of each row (from the row's tone).
    pub status: bool,
    pub bold_first: bool,
    pub rows: Vec<DataRow>,
}

/// An infographic: its type and its data. Serialises as `{"kind": "<id>", "data": {...}}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum Infographic {
    KpiCards(KpiCards),
    StatRows(StatRows),
    SplitBar(SplitBar),
    HBars(HBars),
    StageColumns(StageColumns),
    Treemap(Treemap),
    #[serde(rename = "stacked_100")]
    Stacked100(Stacked100),
    StackedCount(StackedCount),
    Waffle(Waffle),
    StatusTable(StatusTable),
    QuarterTiles(QuarterTiles),
    ScenarioCards(ScenarioCards),
    NumberedPoints(NumberedPoints),
    Decisions(Decisions),
    CalloutBand(CalloutBand),
    StatusDots(StatusDots),
    StatusPills(StatusPills),
    Timeline(Timeline),
    ProcessCards(ProcessCards),
    ValueTarget(ValueTarget),
    Tracker(Tracker),
    Chain(Chain),
    BulletBars(BulletBars),
    DotRow(DotRow),
    PersonRow(PersonRow),
    VarianceBars(VarianceBars),
    GanttRange(GanttRange),
    Waterfall(Waterfall),
    RangeDots(RangeDots),
    ClusteredColumns(ClusteredColumns),
    KvCards(KvCards),
    FlowRows(FlowRows),
    StatementPanel(StatementPanel),
    WbsTree(WbsTree),
    HubSpoke(HubSpoke),
    DotMatrix(DotMatrix),
    Roadmap(Roadmap),
    HeatTable(HeatTable),
    TierCards(TierCards),
    PriorityMatrix(PriorityMatrix),
    Table(DataTable),
}

impl Infographic {
    /// The note under the figure.
    pub fn caveat(&self) -> &str {
        match self {
            Infographic::KpiCards(d) => &d.caveat,
            Infographic::StatRows(d) => &d.caveat,
            Infographic::SplitBar(d) => &d.caveat,
            Infographic::HBars(d) => &d.caveat,
            Infographic::StageColumns(d) => &d.caveat,
            Infographic::Treemap(d) => &d.caveat,
            Infographic::Stacked100(d) => &d.caveat,
            Infographic::StackedCount(d) => &d.caveat,
            Infographic::Waffle(d) => &d.caveat,
            Infographic::StatusTable(d) => &d.caveat,
            Infographic::QuarterTiles(d) => &d.caveat,
            Infographic::ScenarioCards(d) => &d.caveat,
            Infographic::NumberedPoints(d) => &d.caveat,
            Infographic::Decisions(d) => &d.caveat,
            Infographic::CalloutBand(d) => &d.caveat,
            Infographic::StatusDots(d) => &d.caveat,
            Infographic::StatusPills(d) => &d.caveat,
            Infographic::Timeline(d) => &d.caveat,
            Infographic::ProcessCards(d) => &d.caveat,
            Infographic::ValueTarget(d) => &d.caveat,
            Infographic::Tracker(d) => &d.caveat,
            Infographic::Chain(d) => &d.caveat,
            Infographic::BulletBars(d) => &d.caveat,
            Infographic::DotRow(d) => &d.caveat,
            Infographic::PersonRow(d) => &d.caveat,
            Infographic::VarianceBars(d) => &d.caveat,
            Infographic::GanttRange(d) => &d.caveat,
            Infographic::Waterfall(d) => &d.caveat,
            Infographic::RangeDots(d) => &d.caveat,
            Infographic::ClusteredColumns(d) => &d.caveat,
            Infographic::KvCards(d) => &d.caveat,
            Infographic::FlowRows(d) => &d.caveat,
            Infographic::StatementPanel(d) => &d.caveat,
            Infographic::WbsTree(d) => &d.caveat,
            Infographic::HubSpoke(d) => &d.caveat,
            Infographic::DotMatrix(d) => &d.caveat,
            Infographic::Roadmap(d) => &d.caveat,
            Infographic::HeatTable(d) => &d.caveat,
            Infographic::TierCards(d) => &d.caveat,
            Infographic::PriorityMatrix(d) => &d.caveat,
            Infographic::Table(d) => &d.caveat,
        }
    }
}
