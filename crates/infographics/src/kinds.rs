//! The 41 types: ids, names in both languages, gallery groups, default widths.

use crate::model::Infographic;
use crate::samples;

/// Gallery group of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Numbers,
    Comparison,
    Flow,
    Lists,
}

/// An infographic type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    KpiCards,
    StatRows,
    SplitBar,
    HBars,
    StageColumns,
    Treemap,
    Stacked100,
    StackedCount,
    Waffle,
    StatusTable,
    QuarterTiles,
    ScenarioCards,
    NumberedPoints,
    Decisions,
    CalloutBand,
    StatusDots,
    StatusPills,
    Timeline,
    ProcessCards,
    ValueTarget,
    Tracker,
    Chain,
    BulletBars,
    DotRow,
    PersonRow,
    VarianceBars,
    GanttRange,
    Waterfall,
    RangeDots,
    ClusteredColumns,
    KvCards,
    FlowRows,
    StatementPanel,
    WbsTree,
    HubSpoke,
    DotMatrix,
    Roadmap,
    HeatTable,
    TierCards,
    PriorityMatrix,
    Table,
}

/// Every type, in gallery order.
pub const ALL: [Kind; 41] = [
    Kind::KpiCards,
    Kind::StatRows,
    Kind::ProcessCards,
    Kind::ScenarioCards,
    Kind::QuarterTiles,
    Kind::SplitBar,
    Kind::HBars,
    Kind::Stacked100,
    Kind::StackedCount,
    Kind::VarianceBars,
    Kind::Waterfall,
    Kind::ClusteredColumns,
    Kind::RangeDots,
    Kind::BulletBars,
    Kind::ValueTarget,
    Kind::Waffle,
    Kind::Treemap,
    Kind::HeatTable,
    Kind::TierCards,
    Kind::PriorityMatrix,
    Kind::StageColumns,
    Kind::Timeline,
    Kind::Roadmap,
    Kind::GanttRange,
    Kind::Tracker,
    Kind::Chain,
    Kind::FlowRows,
    Kind::WbsTree,
    Kind::HubSpoke,
    Kind::DotRow,
    Kind::PersonRow,
    Kind::StatusTable,
    Kind::Table,
    Kind::StatusDots,
    Kind::StatusPills,
    Kind::KvCards,
    Kind::DotMatrix,
    Kind::NumberedPoints,
    Kind::Decisions,
    Kind::CalloutBand,
    Kind::StatementPanel,
];

impl Kind {
    /// The stable id used in files (`kpi_cards`).
    pub fn id(self) -> &'static str {
        match self {
            Kind::KpiCards => "kpi_cards",
            Kind::StatRows => "stat_rows",
            Kind::SplitBar => "split_bar",
            Kind::HBars => "h_bars",
            Kind::StageColumns => "stage_columns",
            Kind::Treemap => "treemap",
            Kind::Stacked100 => "stacked_100",
            Kind::StackedCount => "stacked_count",
            Kind::Waffle => "waffle",
            Kind::StatusTable => "status_table",
            Kind::QuarterTiles => "quarter_tiles",
            Kind::ScenarioCards => "scenario_cards",
            Kind::NumberedPoints => "numbered_points",
            Kind::Decisions => "decisions",
            Kind::CalloutBand => "callout_band",
            Kind::StatusDots => "status_dots",
            Kind::StatusPills => "status_pills",
            Kind::Timeline => "timeline",
            Kind::ProcessCards => "process_cards",
            Kind::ValueTarget => "value_target",
            Kind::Tracker => "tracker",
            Kind::Chain => "chain",
            Kind::BulletBars => "bullet_bars",
            Kind::DotRow => "dot_row",
            Kind::PersonRow => "person_row",
            Kind::VarianceBars => "variance_bars",
            Kind::GanttRange => "gantt_range",
            Kind::Waterfall => "waterfall",
            Kind::RangeDots => "range_dots",
            Kind::ClusteredColumns => "clustered_columns",
            Kind::KvCards => "kv_cards",
            Kind::FlowRows => "flow_rows",
            Kind::StatementPanel => "statement_panel",
            Kind::WbsTree => "wbs_tree",
            Kind::HubSpoke => "hub_spoke",
            Kind::DotMatrix => "dot_matrix",
            Kind::Roadmap => "roadmap",
            Kind::HeatTable => "heat_table",
            Kind::TierCards => "tier_cards",
            Kind::PriorityMatrix => "priority_matrix",
            Kind::Table => "table",
        }
    }

    /// The type with this id.
    pub fn from_id(id: &str) -> Option<Kind> {
        ALL.iter().copied().find(|k| k.id() == id)
    }

    /// English name.
    pub fn name_en(self) -> &'static str {
        match self {
            Kind::KpiCards => "KPI Cards",
            Kind::StatRows => "Stat Rows",
            Kind::SplitBar => "Split Bar (100%)",
            Kind::HBars => "Horizontal Bars",
            Kind::StageColumns => "Stages with Conversion",
            Kind::Treemap => "Treemap",
            Kind::Stacked100 => "100% Stacked Bars",
            Kind::StackedCount => "Count Bars",
            Kind::Waffle => "Waffle Grid",
            Kind::StatusTable => "Status Table",
            Kind::QuarterTiles => "Quarter Tiles",
            Kind::ScenarioCards => "Scenario Cards",
            Kind::NumberedPoints => "Numbered Points",
            Kind::Decisions => "Decisions Panel",
            Kind::CalloutBand => "Callout Band",
            Kind::StatusDots => "Status Dots List",
            Kind::StatusPills => "Status Pills List",
            Kind::Timeline => "Timeline",
            Kind::ProcessCards => "Process Cards",
            Kind::ValueTarget => "Value vs Target",
            Kind::Tracker => "Stage Tracker",
            Kind::Chain => "Step Chain",
            Kind::BulletBars => "Bullet Bars",
            Kind::DotRow => "Dot Row",
            Kind::PersonRow => "Team Row",
            Kind::VarianceBars => "Variance Bars",
            Kind::GanttRange => "Range Chart",
            Kind::Waterfall => "Waterfall",
            Kind::RangeDots => "Range Dots",
            Kind::ClusteredColumns => "Clustered Columns",
            Kind::KvCards => "Fact Cards",
            Kind::FlowRows => "Flow Rows",
            Kind::StatementPanel => "Statement Panel",
            Kind::WbsTree => "Tree",
            Kind::HubSpoke => "Hub and Spokes",
            Kind::DotMatrix => "Dot Matrix",
            Kind::Roadmap => "Roadmap",
            Kind::HeatTable => "Heat Table",
            Kind::TierCards => "Tier Cards",
            Kind::PriorityMatrix => "Priority Matrix",
            Kind::Table => "Table",
        }
    }

    /// Arabic name.
    pub fn name_ar(self) -> &'static str {
        match self {
            Kind::KpiCards => "بطاقات المؤشرات",
            Kind::StatRows => "صفوف الأرقام",
            Kind::SplitBar => "شريط التوزيع",
            Kind::HBars => "أشرطة أفقية",
            Kind::StageColumns => "مراحل ونِسَب التحويل",
            Kind::Treemap => "خريطة شجرية",
            Kind::Stacked100 => "أشرطة مكدّسة ١٠٠٪",
            Kind::StackedCount => "أشرطة العدّ",
            Kind::Waffle => "شبكة المربعات",
            Kind::StatusTable => "جدول الحالة",
            Kind::QuarterTiles => "بلاطات الفترات",
            Kind::ScenarioCards => "بطاقات السيناريوهات",
            Kind::NumberedPoints => "نقاط مرقّمة",
            Kind::Decisions => "لوحة القرارات",
            Kind::CalloutBand => "شريط الملاحظة",
            Kind::StatusDots => "قائمة نقاط الحالة",
            Kind::StatusPills => "قائمة شارات الحالة",
            Kind::Timeline => "خط زمني",
            Kind::ProcessCards => "بطاقات العملية",
            Kind::ValueTarget => "القيمة مقابل الهدف",
            Kind::Tracker => "متتبّع المراحل",
            Kind::Chain => "سلسلة الخطوات",
            Kind::BulletBars => "أشرطة الفعلي والخطة",
            Kind::DotRow => "صف النقاط",
            Kind::PersonRow => "صف الفريق",
            Kind::VarianceBars => "أشرطة الانحراف",
            Kind::GanttRange => "مخطط المدد",
            Kind::Waterfall => "الجسر التراكمي",
            Kind::RangeDots => "نقاط المدى",
            Kind::ClusteredColumns => "أعمدة مجمّعة",
            Kind::KvCards => "بطاقات الحقائق",
            Kind::FlowRows => "صفوف التدفق",
            Kind::StatementPanel => "لوحة العبارة",
            Kind::WbsTree => "شجرة التفرّع",
            Kind::HubSpoke => "المحور والفروع",
            Kind::DotMatrix => "مصفوفة النقاط",
            Kind::Roadmap => "خارطة الطريق",
            Kind::HeatTable => "جدول حراري",
            Kind::TierCards => "بطاقات المستويات",
            Kind::PriorityMatrix => "مصفوفة الأولويات",
            Kind::Table => "جدول",
        }
    }

    /// The name in the UI language.
    pub fn name(self, rtl: bool) -> &'static str {
        if rtl { self.name_ar() } else { self.name_en() }
    }

    /// The gallery group.
    pub fn group(self) -> Group {
        match self {
            Kind::KpiCards | Kind::StatRows | Kind::ProcessCards | Kind::ScenarioCards | Kind::QuarterTiles => Group::Numbers,
            Kind::SplitBar
            | Kind::HBars
            | Kind::Stacked100
            | Kind::StackedCount
            | Kind::VarianceBars
            | Kind::BulletBars
            | Kind::ValueTarget
            | Kind::Waterfall
            | Kind::RangeDots
            | Kind::Waffle
            | Kind::Treemap
            | Kind::ClusteredColumns
            | Kind::HeatTable
            | Kind::TierCards
            | Kind::PriorityMatrix => Group::Comparison,
            Kind::StageColumns
            | Kind::Timeline
            | Kind::GanttRange
            | Kind::Tracker
            | Kind::Chain
            | Kind::DotRow
            | Kind::PersonRow
            | Kind::FlowRows
            | Kind::WbsTree
            | Kind::HubSpoke
            | Kind::Roadmap => Group::Flow,
            Kind::StatusTable
            | Kind::StatusDots
            | Kind::StatusPills
            | Kind::NumberedPoints
            | Kind::Decisions
            | Kind::CalloutBand
            | Kind::KvCards
            | Kind::StatementPanel
            | Kind::DotMatrix
            | Kind::Table => Group::Lists,
        }
    }

    /// The width a new object gets, in points.
    pub fn default_width(self) -> f32 {
        match self {
            Kind::StatRows => 380.0,
            Kind::Chain => 380.0,
            Kind::DotRow | Kind::PersonRow => 560.0,
            _ => 720.0,
        }
    }

    /// Generic sample data in the given language.
    pub fn sample(self, rtl: bool) -> Infographic {
        match serde_json::from_str::<Infographic>(samples::json(self.id(), rtl)) {
            Ok(v) => v,
            Err(_) => self.empty(),
        }
    }

    /// An infographic of this type with no rows.
    pub fn empty(self) -> Infographic {
        let v = format!("{{\"kind\":\"{}\",\"data\":{{}}}}", self.id());
        serde_json::from_str::<Infographic>(&v).unwrap_or_else(|_| Infographic::CalloutBand(Default::default()))
    }
}

impl Infographic {
    /// The type of this infographic.
    pub fn kind(&self) -> Kind {
        match self {
            Infographic::KpiCards(_) => Kind::KpiCards,
            Infographic::StatRows(_) => Kind::StatRows,
            Infographic::SplitBar(_) => Kind::SplitBar,
            Infographic::HBars(_) => Kind::HBars,
            Infographic::StageColumns(_) => Kind::StageColumns,
            Infographic::Treemap(_) => Kind::Treemap,
            Infographic::Stacked100(_) => Kind::Stacked100,
            Infographic::StackedCount(_) => Kind::StackedCount,
            Infographic::Waffle(_) => Kind::Waffle,
            Infographic::StatusTable(_) => Kind::StatusTable,
            Infographic::QuarterTiles(_) => Kind::QuarterTiles,
            Infographic::ScenarioCards(_) => Kind::ScenarioCards,
            Infographic::NumberedPoints(_) => Kind::NumberedPoints,
            Infographic::Decisions(_) => Kind::Decisions,
            Infographic::CalloutBand(_) => Kind::CalloutBand,
            Infographic::StatusDots(_) => Kind::StatusDots,
            Infographic::StatusPills(_) => Kind::StatusPills,
            Infographic::Timeline(_) => Kind::Timeline,
            Infographic::ProcessCards(_) => Kind::ProcessCards,
            Infographic::ValueTarget(_) => Kind::ValueTarget,
            Infographic::Tracker(_) => Kind::Tracker,
            Infographic::Chain(_) => Kind::Chain,
            Infographic::BulletBars(_) => Kind::BulletBars,
            Infographic::DotRow(_) => Kind::DotRow,
            Infographic::PersonRow(_) => Kind::PersonRow,
            Infographic::VarianceBars(_) => Kind::VarianceBars,
            Infographic::GanttRange(_) => Kind::GanttRange,
            Infographic::Waterfall(_) => Kind::Waterfall,
            Infographic::RangeDots(_) => Kind::RangeDots,
            Infographic::ClusteredColumns(_) => Kind::ClusteredColumns,
            Infographic::KvCards(_) => Kind::KvCards,
            Infographic::FlowRows(_) => Kind::FlowRows,
            Infographic::StatementPanel(_) => Kind::StatementPanel,
            Infographic::WbsTree(_) => Kind::WbsTree,
            Infographic::HubSpoke(_) => Kind::HubSpoke,
            Infographic::DotMatrix(_) => Kind::DotMatrix,
            Infographic::Roadmap(_) => Kind::Roadmap,
            Infographic::HeatTable(_) => Kind::HeatTable,
            Infographic::TierCards(_) => Kind::TierCards,
            Infographic::PriorityMatrix(_) => Kind::PriorityMatrix,
            Infographic::Table(_) => Kind::Table,
        }
    }

    /// The `data` object as JSON.
    pub fn data_value(&self) -> serde_json::Value {
        match serde_json::to_value(self) {
            Ok(serde_json::Value::Object(mut m)) => m.remove("data").unwrap_or(serde_json::Value::Null),
            _ => serde_json::Value::Null,
        }
    }

    /// Builds an infographic from a type and a `data` JSON value.
    pub fn from_data(kind: Kind, data: &serde_json::Value) -> Result<Infographic, serde_json::Error> {
        let v = serde_json::json!({ "kind": kind.id(), "data": data });
        serde_json::from_value(v)
    }
}
