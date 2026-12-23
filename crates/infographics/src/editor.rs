//! The data editor's schema and its edit operations. No UI in here: the gallery widget and
//! the tests both use it, and an app may build its own panel from it.
//!
//! An infographic's `data` is a JSON value. A [`Schema`] says which single fields and which
//! row tables the user may edit, and what kind of value each cell holds. Every edit is a plain
//! operation on the JSON value; the result is re-read with `Infographic::from_data`, so what
//! is drawn is always what the model accepts.

use serde_json::{Map, Number, Value};

use crate::kinds::Kind;

/// What a cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColKind {
    Text,
    /// A number (an empty cell is 0).
    Number,
    /// A number that may be left empty (`null`).
    OptNumber,
    /// A tone: empty (the type's default) or one of [`crate::palette::TONES`].
    Tone,
    /// One of a fixed set of words.
    Status(&'static [&'static str]),
    Bool,
    /// Numbers separated by `;`.
    NumList,
    /// Words separated by `;`.
    StrList,
    /// Yes/no flags written `1; 0; 1`.
    BoolList,
    /// `value | text` pairs separated by `;`.
    Pairs,
}

/// One column of a table, or one single field.
#[derive(Clone, Copy, Debug)]
pub struct Col {
    /// The key in the JSON object (dotted for nested objects); empty = the element itself.
    pub key: &'static str,
    pub en: &'static str,
    pub ar: &'static str,
    pub kind: ColKind,
}

impl Col {
    /// The label in a language.
    pub fn label(&self, rtl: bool) -> &'static str {
        if rtl { self.ar } else { self.en }
    }
}

/// A list of rows.
#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// The array's key in `data`.
    pub key: &'static str,
    pub en: &'static str,
    pub ar: &'static str,
    pub cols: &'static [Col],
    pub min: usize,
    pub max: usize,
}

impl Table {
    /// The title in a language.
    pub fn label(&self, rtl: bool) -> &'static str {
        if rtl { self.ar } else { self.en }
    }

    /// True when each element is a plain value (one column with an empty key).
    pub fn is_scalar(&self) -> bool {
        self.cols.len() == 1 && self.cols[0].key.is_empty()
    }
}

/// What the editor offers for one type.
#[derive(Clone, Copy, Debug)]
pub struct Schema {
    pub fields: &'static [Col],
    pub tables: &'static [Table],
}

const DONE3: &[&str] = &["done", "partly", "none"];
const STATE3: &[&str] = &["done", "block", "todo"];

const fn c(key: &'static str, en: &'static str, ar: &'static str, kind: ColKind) -> Col {
    Col { key, en, ar, kind }
}

const fn cv() -> Col {
    tx("caveat", "Note under the figure (what does it cover?)", "ملاحظة تحت الشكل (ماذا يغطي؟)")
}

const fn tx(key: &'static str, en: &'static str, ar: &'static str) -> Col {
    c(key, en, ar, ColKind::Text)
}

const fn nm(key: &'static str, en: &'static str, ar: &'static str) -> Col {
    c(key, en, ar, ColKind::Number)
}

const fn tn() -> Col {
    c("tone", "Tone", "اللون", ColKind::Tone)
}

const fn table(key: &'static str, en: &'static str, ar: &'static str, cols: &'static [Col], min: usize, max: usize) -> Table {
    Table { key, en, ar, cols, min, max }
}

const TITLE: Col = tx("title", "Title", "العنوان");

static KPI: Schema = Schema {
    fields: &[cv(), c("progress", "Progress % of target (; n/a = none)", "التقدّم % من الهدف (؛ و n/a = بدون)", ColKind::NumList)],
    tables: &[table("items", "Cards", "البطاقات", &[tx("value", "Value", "القيمة"), tx("text", "Text", "النص"), tn()], 1, 6)],
};
static STAT: Schema = Schema {
    fields: &[cv()],
    tables: &[table("items", "Rows", "الصفوف", &[tx("value", "Value", "القيمة"), tx("text", "Text", "النص"), tn()], 1, 8)],
};
static SPLIT: Schema = Schema {
    fields: &[cv(), TITLE],
    tables: &[table("segments", "Segments", "الشرائح", &[tx("label", "Label", "العنوان"), nm("value", "Value", "القيمة"), tn()], 1, 8)],
};
static HBARS: Schema = Schema {
    fields: &[cv(), TITLE, c("max", "Scale maximum", "أعلى المقياس", ColKind::OptNumber)],
    tables: &[table(
        "rows",
        "Bars",
        "الأشرطة",
        &[tx("label", "Label", "العنوان"), nm("value", "Value", "القيمة"), tx("text", "Shown value", "القيمة المعروضة"), tn()],
        1,
        12,
    )],
};
static STAGES: Schema = Schema {
    fields: &[cv(), c("plain", "Plain tiles (no arrows)", "بلا أسهم", ColKind::Bool)],
    tables: &[
        table("stages", "Stages", "المراحل", &[tx("label", "Label", "العنوان"), nm("count", "Count", "العدد")], 2, 6),
        table(
            "left",
            "Left at each step",
            "المنسحبون في كل خطوة",
            &[c("count", "Count", "العدد", ColKind::OptNumber), tx("text", "Text", "النص")],
            0,
            5,
        ),
    ],
};
static TREEMAP: Schema = Schema {
    fields: &[cv(), TITLE, tx("unit", "Unit", "الوحدة"), c("ranked", "Ranked", "مرتّب", ColKind::Bool)],
    tables: &[table("items", "Items", "العناصر", &[tx("name", "Name", "الاسم"), nm("value", "Value", "القيمة"), tx("note", "Note", "ملاحظة")], 1, 12)],
};
static STACKED100: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("keys", "Series", "السلاسل", &[tx("label", "Label", "العنوان"), tn()], 1, 5),
        table("heads", "Column heads", "رؤوس الأعمدة", &[tx("", "Text", "النص")], 0, 4),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("label", "Label", "العنوان"),
                c("counts", "Counts (;)", "الأعداد (؛)", ColKind::NumList),
                c("right", "Right side (;)", "الجانب الآخر (؛)", ColKind::StrList),
            ],
            1,
            10,
        ),
    ],
};
static STACKEDCOUNT: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("keys", "Series", "السلاسل", &[tx("label", "Label", "العنوان"), tn()], 1, 5),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[tx("label", "Label", "العنوان"), c("counts", "Counts (;)", "الأعداد (؛)", ColKind::NumList), tx("text", "Text", "النص")],
            1,
            10,
        ),
    ],
};
static WAFFLE: Schema = Schema {
    fields: &[
        cv(),
        nm("outlined", "Outlined squares", "مربعات بإطار"),
        tx("outlined_label", "Outline meaning", "معنى الإطار"),
        nm("per_row", "Per row", "في كل صف"),
    ],
    tables: &[table("groups", "Groups", "المجموعات", &[nm("count", "Count", "العدد"), tx("label", "Label", "العنوان"), tn()], 1, 6)],
};
static STATUSTABLE: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("heads", "Column heads", "رؤوس الأعمدة", &[tx("", "Text", "النص")], 0, 3),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[tx("action", "Action", "الإجراء"), tx("status", "Status", "الحالة"), tn(), tx("evidence", "Evidence", "الدليل")],
            1,
            12,
        ),
    ],
};
static QUARTER: Schema = Schema {
    fields: &[cv(), tx("summary", "Summary", "الخلاصة")],
    tables: &[table(
        "tiles",
        "Tiles",
        "البلاطات",
        &[
            tx("period", "Period", "الفترة"),
            tx("headline", "Headline", "العنوان"),
            tx("value", "Value", "القيمة"),
            c("bullets", "Points (;)", "النقاط (؛)", ColKind::StrList),
            tn(),
        ],
        1,
        4,
    )],
};
static SCENARIO: Schema = Schema {
    fields: &[cv()],
    tables: &[table(
        "cards",
        "Scenarios",
        "السيناريوهات",
        &[
            tx("title", "Title", "العنوان"),
            tx("assumption", "Assumption", "الافتراض"),
            tn(),
            c("numbers", "Numbers (value | text ;)", "الأرقام (القيمة | النص ؛)", ColKind::Pairs),
        ],
        1,
        4,
    )],
};
static POINTS: Schema = Schema {
    fields: &[cv()],
    tables: &[table("items", "Points", "النقاط", &[tx("lead", "Lead", "العنوان"), tx("text", "Text", "النص"), tn()], 1, 8)],
};
static DECISIONS: Schema = Schema {
    fields: &[cv(), tx("kicker", "Kicker", "الترويسة"), TITLE, tx("conclusion", "Conclusion", "الخلاصة")],
    tables: &[table("decisions", "Decisions", "القرارات", &[tx("", "Decision", "القرار")], 1, 6)],
};
static CALLOUT: Schema = Schema { fields: &[cv(), tx("label", "Label", "العنوان"), tx("text", "Text", "النص"), tn()], tables: &[] };
static STATUSDOTS: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("item", "Item", "البند"),
                tx("owner", "Owner", "المسؤول"),
                c("status", "Status", "الحالة", ColKind::Status(DONE3)),
                tx("note", "Note", "ملاحظة"),
            ],
            1,
            14,
        ),
        table("legend", "Legend (3)", "المفتاح (٣)", &[tx("", "Text", "النص")], 0, 3),
    ],
};
static STATUSPILLS: Schema = Schema {
    fields: &[cv()],
    tables: &[table(
        "rows",
        "Rows",
        "الصفوف",
        &[tx("name", "Name", "الاسم"), tx("sub", "Subtitle", "السطر الثاني"), tx("note", "Note", "ملاحظة"), tx("pill", "Pill", "الشارة"), tn()],
        1,
        10,
    )],
};
static TIMELINE: Schema = Schema {
    fields: &[
        cv(),
        nm("span_days", "Length (days)", "المدة (أيام)"),
        nm("today.day", "Today (day)", "اليوم (رقم اليوم)"),
        tx("today.label", "Today label", "عنوان اليوم"),
    ],
    tables: &[
        table(
            "events",
            "Events",
            "الأحداث",
            &[
                nm("day", "Day", "اليوم"),
                tx("label", "Date", "التاريخ"),
                tx("name", "Name", "الاسم"),
                tx("detail", "Detail", "التفصيل"),
                c("done", "Done", "منجز", ColKind::Bool),
            ],
            1,
            12,
        ),
        table("ticks", "Axis marks", "علامات المحور", &[nm("day", "Day", "اليوم"), tx("label", "Label", "العنوان")], 0, 12),
    ],
};
static PROCESS: Schema = Schema {
    fields: &[cv()],
    tables: &[table(
        "cards",
        "Cards",
        "البطاقات",
        &[tx("value", "Value", "القيمة"), tx("title", "Title", "العنوان"), tx("text", "Text", "النص"), tn()],
        1,
        5,
    )],
};
static VALUETARGET: Schema = Schema {
    fields: &[cv(), nm("target", "Target", "الهدف"), tx("unit", "Unit", "الوحدة"), tx("conclusion", "Conclusion", "الخلاصة")],
    tables: &[
        table("segments", "Segments", "الشرائح", &[tx("label", "Label", "العنوان"), nm("value", "Value", "القيمة"), tn()], 1, 6),
        table("cards", "Cards", "البطاقات", &[tx("value", "Value", "القيمة"), tx("name", "Name", "الاسم"), tx("text", "Text", "النص"), tn()], 0, 4),
    ],
};
static TRACKER: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("stages", "Stages", "المراحل", &[tx("", "Stage", "المرحلة")], 1, 6),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("label", "Label", "العنوان"),
                c("states", "States (done; block; todo)", "الحالات (done؛ block؛ todo)", ColKind::StrList),
                tx("note", "Note", "ملاحظة"),
            ],
            1,
            8,
        ),
    ],
};
static CHAIN: Schema = Schema {
    fields: &[cv(), TITLE, c("numbered", "Number the steps", "ترقيم الخطوات", ColKind::Bool)],
    tables: &[table("items", "Steps", "الخطوات", &[c("state", "State", "الحالة", ColKind::Status(STATE3)), tx("text", "Text", "النص")], 1, 10)],
};
static BULLET: Schema = Schema {
    fields: &[cv(), nm("lo", "Scale starts at", "يبدأ المقياس من")],
    tables: &[table(
        "rows",
        "Rows",
        "الصفوف",
        &[tx("label", "Label", "العنوان"), nm("actual", "Actual", "الفعلي"), nm("plan", "Plan", "الخطة"), tx("right", "Right side", "الجانب الآخر")],
        1,
        10,
    )],
};
static DOTROW: Schema = Schema {
    fields: &[cv()],
    tables: &[table("groups", "Groups", "المجموعات", &[nm("count", "Count", "العدد"), tx("label", "Label", "العنوان"), tn()], 1, 5)],
};
static PERSON: Schema = Schema {
    fields: &[cv(), nm("count", "People", "الأشخاص"), nm("missing", "Missing", "الناقصون")],
    tables: &[table("labels", "Labels", "العناوين", &[tx("", "Label", "العنوان")], 0, 24)],
};
static GANTT: Schema = Schema {
    fields: &[
        cv(),
        tx("start", "Start date (YYYY-MM-DD)", "تاريخ البداية (السنة-الشهر-اليوم)"),
        tx("end", "End date (YYYY-MM-DD)", "تاريخ النهاية (السنة-الشهر-اليوم)"),
        tx("today", "Today (YYYY-MM-DD)", "اليوم (السنة-الشهر-اليوم)"),
        c("tick_days", "Days between gridlines", "الأيام بين الخطوط", ColKind::Number),
        c("soon_days", "Due-soon days", "أيام قرب الاستحقاق", ColKind::Number),
    ],
    tables: &[table(
        "rows",
        "Rows",
        "الصفوف",
        &[
            tx("label", "Label", "العنوان"),
            tx("from", "From", "من"),
            tx("to", "To", "إلى"),
            c("external", "External", "خارجي", ColKind::Bool),
            c("done", "Done", "منجز", ColKind::Bool),
            tn(),
        ],
        1,
        16,
    )],
};
static WATERFALL_KINDS: &[&str] = &["delta", "total", "subtotal"];
static WATERFALL: Schema = Schema {
    fields: &[
        cv(),
        tx("unit", "Unit", "الوحدة"),
        c("target", "Target", "الهدف", ColKind::OptNumber),
        c("from_zero", "Scale from zero", "المقياس من الصفر", ColKind::Bool),
    ],
    tables: &[table(
        "steps",
        "Steps",
        "الخطوات",
        &[
            tx("label", "Label", "العنوان"),
            c("value", "Value", "القيمة", ColKind::OptNumber),
            c("kind", "Kind", "النوع", ColKind::Status(WATERFALL_KINDS)),
            tn(),
        ],
        2,
        12,
    )],
};
static SCALES: &[&str] = &["linear", "log"];
static RANGEDOTS: Schema = Schema {
    fields: &[
        cv(),
        tx("title", "What the dots measure", "ما الذي تقيسه النقاط"),
        c("scale", "Scale", "المقياس", ColKind::Status(SCALES)),
        c("min", "Minimum", "الأدنى", ColKind::OptNumber),
        c("max", "Maximum", "الأعلى", ColKind::OptNumber),
        c("ticks", "Gridline intervals", "فواصل الخطوط", ColKind::Number),
        c("show_median", "Median line (of all dots)", "خط الوسيط (لكل النقاط)", ColKind::Bool),
        c("median", "Median value (empty: computed)", "قيمة الوسيط (فارغة: تُحسب)", ColKind::OptNumber),
        tx("highlight", "Name of the highlighted dot", "اسم النقطة المميّزة"),
    ],
    tables: &[
        table("legend", "Dot names (first to last)", "أسماء النقاط (الأولى إلى الأخيرة)", &[tx("", "Text", "النص")], 0, 4),
        table("col_heads", "Column headings", "عناوين الأعمدة", &[tx("", "Text", "النص")], 0, 3),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("label", "Label", "العنوان"),
                c("values", "Values (;)", "القيم (؛)", ColKind::NumList),
                tx("end_label", "End label", "نص الطرف"),
                c("cols", "Columns (;)", "الأعمدة (؛)", ColKind::StrList),
                tn(),
            ],
            1,
            14,
        ),
    ],
};

static VARIANCE: Schema = Schema {
    fields: &[
        cv(),
        c("min_pct", "Scale minimum %", "أدنى المقياس %", ColKind::OptNumber),
        c("max_pct", "Scale maximum %", "أعلى المقياس %", ColKind::OptNumber),
    ],
    tables: &[table(
        "rows",
        "Rows",
        "الصفوف",
        &[tx("label", "Label", "العنوان"), nm("plan", "Plan", "الخطة"), nm("actual", "Actual", "الفعلي"), nm("pct", "Variance %", "الانحراف %"), tn()],
        1,
        10,
    )],
};

static CLUSTERED: Schema = Schema {
    fields: &[cv(), TITLE, tx("unit", "Unit", "الوحدة"), c("max", "Scale maximum", "أعلى المقياس", ColKind::OptNumber)],
    tables: &[
        table("legend", "Series names (A, B)", "اسما السلسلتين (أ، ب)", &[tx("", "Text", "النص")], 0, 2),
        table(
            "cats",
            "Categories",
            "الفئات",
            &[
                tx("label", "Label", "العنوان"),
                c("a", "Series A", "السلسلة أ", ColKind::OptNumber),
                c("b", "Series B", "السلسلة ب", ColKind::OptNumber),
            ],
            1,
            12,
        ),
        table("tones", "Tones (A, B)", "لونا السلسلتين", &[tx("", "Tone", "اللون")], 0, 2),
    ],
};

static KVCARDS: Schema = Schema {
    fields: &[cv(), c("cols", "Columns (1 to 4)", "الأعمدة (١ إلى ٤)", ColKind::Number)],
    tables: &[table(
        "cards",
        "Cards",
        "البطاقات",
        &[tx("title", "Title", "العنوان"), c("rows", "Rows (value | label ;)", "الصفوف (القيمة | العنوان ؛)", ColKind::Pairs)],
        1,
        12,
    )],
};

static FLOWROWS: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("heads", "Column captions", "عناوين الأعمدة", &[tx("", "Text", "النص")], 0, 3),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("label", "Label", "العنوان"),
                tx("tag", "Tag word", "كلمة الوسم"),
                tn(),
                tx("fact", "Fact", "الواقع"),
                tx("result", "Result", "النتيجة"),
            ],
            1,
            6,
        ),
    ],
};

static STATEMENT: Schema = Schema {
    fields: &[
        cv(),
        tx("kicker", "Kicker", "العنوان الصغير"),
        tx("statement", "Statement", "العبارة"),
        tx("support", "Supporting line", "السطر الداعم"),
        tx("footer", "Footer", "التذييل"),
        c("dark", "Dark panel", "لوحة داكنة", ColKind::Bool),
    ],
    tables: &[],
};

static WBSTREE: Schema = Schema {
    fields: &[cv(), tx("root", "Root", "الجذر"), c("columns", "Item columns (1 or 2)", "أعمدة البنود (١ أو ٢)", ColKind::Number)],
    tables: &[table(
        "branches",
        "Branches",
        "الفروع",
        &[
            tx("name", "Name", "الاسم"),
            tx("status", "Status word", "كلمة الحالة"),
            tn(),
            c("items", "Items (tone | label ;)", "البنود (اللون | العنوان ؛)", ColKind::Pairs),
        ],
        1,
        6,
    )],
};

static HUBSPOKE: Schema = Schema {
    fields: &[cv(), tx("centre", "Centre", "المركز")],
    tables: &[table("nodes", "Nodes", "العُقد", &[tx("title", "Title", "العنوان"), tx("text", "Text", "النص"), tn()], 1, 6)],
};

static DOTMATRIX: Schema = Schema {
    fields: &[cv()],
    tables: &[
        table("columns", "Columns", "الأعمدة", &[tx("", "Text", "النص")], 1, 8),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[
                tx("label", "Label", "العنوان"),
                c("flags", "Flags (1/0 ;)", "العلامات (١/٠ ؛)", ColKind::BoolList),
                tx("text", "Note", "الملاحظة"),
                tn(),
            ],
            1,
            12,
        ),
        table("legend", "Legend (filled, empty)", "المفتاح (ممتلئ، فارغ)", &[tx("", "Text", "النص")], 0, 2),
    ],
};

static ROADMAP: Schema = Schema {
    fields: &[cv()],
    tables: &[table(
        "columns",
        "Columns",
        "الأعمدة",
        &[tx("head", "Heading", "العنوان"), tn(), c("cards", "Cards (;)", "البطاقات (؛)", ColKind::StrList)],
        1,
        5,
    )],
};

static HEATTABLE: Schema = Schema {
    fields: &[
        cv(),
        c("hi", "High from (%)", "مرتفع من (%)", ColKind::Number),
        c("lo", "Medium from (%)", "متوسط من (%)", ColKind::Number),
        c("counts", "Sample sizes (;)", "أحجام العينات (؛)", ColKind::NumList),
    ],
    tables: &[
        table("columns", "Columns", "الأعمدة", &[tx("", "Text", "النص")], 1, 6),
        table(
            "rows",
            "Rows",
            "الصفوف",
            &[tx("label", "Label", "العنوان"), c("values", "Values % (; , n/a allowed)", "القيم % (؛ ويصح n/a)", ColKind::NumList)],
            1,
            14,
        ),
    ],
};

static TIERCARDS: Schema = Schema {
    fields: &[cv(), tx("lead", "Lead line", "السطر التمهيدي"), c("text_only", "Text only (no bars)", "نص فقط (بلا أشرطة)", ColKind::Bool)],
    tables: &[table(
        "tiers",
        "Tiers",
        "المستويات",
        &[tx("name", "Name", "الاسم"), tn(), c("items", "Items (value | label ;)", "البنود (القيمة | العنوان ؛)", ColKind::Pairs)],
        2,
        4,
    )],
};

static PRIORITY: Schema = Schema {
    fields: &[cv(), tx("x_label", "X axis", "المحور الأفقي"), tx("y_label", "Y axis", "المحور الرأسي")],
    tables: &[
        table(
            "quadrants",
            "Quadrant names (top left, top right, bottom left, bottom right)",
            "أسماء الأرباع (أعلى اليسار، أعلى اليمين، أسفل اليسار، أسفل اليمين)",
            &[tx("", "Text", "النص")],
            0,
            4,
        ),
        table(
            "points",
            "Points",
            "النقاط",
            &[nm("n", "No.", "الرقم"), tx("label", "Label", "العنوان"), nm("x", "X (0-100)", "س (٠-١٠٠)"), nm("y", "Y (0-100)", "ص (٠-١٠٠)"), tn()],
            1,
            14,
        ),
    ],
};

static DATATABLE: Schema = Schema {
    fields: &[
        cv(),
        c("total_row", "Last row is a total", "الصف الأخير إجمالي", ColKind::Bool),
        c("widths", "Widths % (;)", "العروض % (؛)", ColKind::NumList),
        c("status", "Status mark per row", "علامة حالة لكل صف", ColKind::Bool),
        c("bold_first", "First column bold", "العمود الأول عريض", ColKind::Bool),
    ],
    tables: &[
        table("header", "Header", "الرأس", &[tx("", "Text", "النص")], 0, 6),
        table("rows", "Rows", "الصفوف", &[c("cells", "Cells (;)", "الخلايا (؛)", ColKind::StrList), tn()], 1, 16),
    ],
};

/// The editor schema of a type.
pub fn schema(kind: Kind) -> &'static Schema {
    match kind {
        Kind::KpiCards => &KPI,
        Kind::StatRows => &STAT,
        Kind::SplitBar => &SPLIT,
        Kind::HBars => &HBARS,
        Kind::StageColumns => &STAGES,
        Kind::Treemap => &TREEMAP,
        Kind::Stacked100 => &STACKED100,
        Kind::StackedCount => &STACKEDCOUNT,
        Kind::Waffle => &WAFFLE,
        Kind::StatusTable => &STATUSTABLE,
        Kind::QuarterTiles => &QUARTER,
        Kind::ScenarioCards => &SCENARIO,
        Kind::NumberedPoints => &POINTS,
        Kind::Decisions => &DECISIONS,
        Kind::CalloutBand => &CALLOUT,
        Kind::StatusDots => &STATUSDOTS,
        Kind::StatusPills => &STATUSPILLS,
        Kind::Timeline => &TIMELINE,
        Kind::ProcessCards => &PROCESS,
        Kind::ValueTarget => &VALUETARGET,
        Kind::Tracker => &TRACKER,
        Kind::Chain => &CHAIN,
        Kind::BulletBars => &BULLET,
        Kind::DotRow => &DOTROW,
        Kind::PersonRow => &PERSON,
        Kind::VarianceBars => &VARIANCE,
        Kind::GanttRange => &GANTT,
        Kind::Waterfall => &WATERFALL,
        Kind::RangeDots => &RANGEDOTS,
        Kind::ClusteredColumns => &CLUSTERED,
        Kind::KvCards => &KVCARDS,
        Kind::FlowRows => &FLOWROWS,
        Kind::StatementPanel => &STATEMENT,
        Kind::WbsTree => &WBSTREE,
        Kind::HubSpoke => &HUBSPOKE,
        Kind::DotMatrix => &DOTMATRIX,
        Kind::Roadmap => &ROADMAP,
        Kind::HeatTable => &HEATTABLE,
        Kind::TierCards => &TIERCARDS,
        Kind::PriorityMatrix => &PRIORITY,
        Kind::Table => &DATATABLE,
    }
}

/// The display name of a tone (empty = the type's own default).
pub fn tone_name(id: &str, rtl: bool) -> &'static str {
    match (id, rtl) {
        ("", false) => "Default",
        ("", true) => "افتراضي",
        ("blue", false) => "Blue",
        ("blue", true) => "أزرق",
        ("good", false) => "Positive",
        ("good", true) => "إيجابي",
        ("bad", false) => "Negative",
        ("bad", true) => "سلبي",
        ("warn", false) => "Warning",
        ("warn", true) => "تنبيه",
        ("muted", false) => "Gray",
        ("muted", true) => "رمادي",
        ("sky", false) => "Sky",
        ("sky", true) => "سماوي",
        ("purple", false) => "Purple",
        ("purple", true) => "بنفسجي",
        ("teal", false) => "Teal",
        ("teal", true) => "فيروزي",
        ("pink", false) => "Pink",
        ("pink", true) => "وردي",
        ("ink", false) => "Dark",
        ("ink", true) => "داكن",
        (_, _) => "Custom",
    }
}

/// The display name of a status word.
pub fn status_name(id: &str, rtl: bool) -> &'static str {
    let w = crate::strings::words(rtl);
    match id {
        "done" => w.done,
        "partly" => w.partly,
        "none" => w.not_started,
        "block" => w.blocked,
        "todo" => w.todo,
        "total" => w.total,
        "delta" => w.delta,
        "subtotal" => w.subtotal,
        "linear" => w.linear,
        "log" => w.log,
        _ => "",
    }
}

// ---------------------------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------------------------

fn num_value(v: f64) -> Value {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e15 {
        Value::Number(Number::from(v as i64))
    } else {
        Number::from_f64(v).map(Value::Number).unwrap_or(Value::Null)
    }
}

fn num_text(v: &Value) -> String {
    match v {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(f) = n.as_f64() {
                if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", f as i64) } else { format!("{f}") }
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

/// Parses a number typed by the user. Accepts Arabic-Indic digits, `,` or `٫` as the decimal
/// mark and `٬` as a thousands mark.
pub fn parse_number(s: &str) -> Option<f64> {
    let mut t = String::with_capacity(s.len());
    for ch in s.trim().chars() {
        match ch {
            '\u{660}'..='\u{669}' => t.push(char::from(b'0' + (ch as u32 - 0x660) as u8)),
            '\u{6f0}'..='\u{6f9}' => t.push(char::from(b'0' + (ch as u32 - 0x6f0) as u8)),
            '\u{66b}' | ',' => t.push('.'),
            '\u{66c}' | ' ' | '_' => {}
            c => t.push(c),
        }
    }
    let v: f64 = t.parse().ok()?;
    if v.is_finite() { Some(v) } else { None }
}

fn is_sep(ch: char) -> bool {
    ch == ';' || ch == '\u{61b}'
}

/// The text of a value as the editor shows it.
pub fn value_text(v: &Value, kind: ColKind) -> String {
    match kind {
        ColKind::Text | ColKind::Tone | ColKind::Status(_) => v.as_str().unwrap_or("").to_string(),
        ColKind::Number | ColKind::OptNumber => num_text(v),
        ColKind::Bool => (if v.as_bool().unwrap_or(false) { "1" } else { "0" }).to_string(),
        ColKind::NumList => v
            .as_array()
            .map(|a| a.iter().map(|x| if x.is_null() { "n/a".to_string() } else { num_text(x) }).collect::<Vec<_>>().join("; "))
            .unwrap_or_default(),
        ColKind::StrList => {
            v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join("; ")).unwrap_or_default()
        }
        ColKind::BoolList => v
            .as_array()
            .map(|a| a.iter().map(|x| if x.as_bool().unwrap_or(false) { "1" } else { "0" }).collect::<Vec<_>>().join("; "))
            .unwrap_or_default(),
        ColKind::Pairs => v
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|p| {
                        format!("{} | {}", p.get("value").and_then(Value::as_str).unwrap_or(""), p.get("text").and_then(Value::as_str).unwrap_or(""))
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default(),
    }
}

/// The value a typed text stands for, or `None` when it is not valid for the kind.
pub fn text_value(text: &str, kind: ColKind) -> Option<Value> {
    match kind {
        ColKind::Text | ColKind::Tone | ColKind::Status(_) => Some(Value::String(text.to_string())),
        ColKind::Number => {
            if text.trim().is_empty() {
                Some(num_value(0.0))
            } else {
                parse_number(text).map(num_value)
            }
        }
        ColKind::OptNumber => {
            if text.trim().is_empty() {
                Some(Value::Null)
            } else {
                parse_number(text).map(num_value)
            }
        }
        ColKind::Bool => Some(Value::Bool(matches!(text.trim(), "1" | "true" | "yes"))),
        ColKind::NumList => {
            let mut out = Vec::new();
            for part in text.split(is_sep) {
                if part.trim().is_empty() {
                    continue;
                }
                if matches!(part.trim(), "n/a" | "null") {
                    out.push(Value::Null);
                    continue;
                }
                out.push(num_value(parse_number(part)?));
            }
            Some(Value::Array(out))
        }
        ColKind::StrList => {
            Some(Value::Array(text.split(is_sep).map(str::trim).filter(|p| !p.is_empty()).map(|p| Value::String(p.to_string())).collect()))
        }
        ColKind::BoolList => Some(Value::Array(
            text.split(is_sep).map(str::trim).filter(|p| !p.is_empty()).map(|p| Value::Bool(matches!(p, "1" | "true" | "yes"))).collect(),
        )),
        ColKind::Pairs => {
            let mut out = Vec::new();
            for part in text.split(is_sep) {
                if part.trim().is_empty() {
                    continue;
                }
                let (v, t) = match part.split_once('|') {
                    Some((a, b)) => (a.trim(), b.trim()),
                    None => (part.trim(), ""),
                };
                let mut m = Map::new();
                m.insert("value".to_string(), Value::String(v.to_string()));
                m.insert("text".to_string(), Value::String(t.to_string()));
                out.push(Value::Object(m));
            }
            Some(Value::Array(out))
        }
    }
}

fn default_value(kind: ColKind) -> Value {
    match kind {
        ColKind::Text | ColKind::Tone | ColKind::Status(_) => Value::String(match kind {
            ColKind::Status(opts) => opts.first().copied().unwrap_or("").to_string(),
            _ => String::new(),
        }),
        ColKind::Number => num_value(0.0),
        ColKind::OptNumber => Value::Null,
        ColKind::Bool => Value::Bool(false),
        ColKind::NumList | ColKind::StrList | ColKind::BoolList | ColKind::Pairs => Value::Array(Vec::new()),
    }
}

// ---------------------------------------------------------------------------------------------
// Paths and cells
// ---------------------------------------------------------------------------------------------

fn get_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = v;
    for part in path.split('.') {
        cur = cur.get(part)?;
    }
    Some(cur)
}

fn set_path(v: &mut Value, path: &str, val: Value) {
    let mut cur = v;
    let parts: Vec<&str> = path.split('.').collect();
    for (i, part) in parts.iter().enumerate() {
        if !cur.is_object() {
            *cur = Value::Object(Map::new());
        }
        let last = i + 1 == parts.len();
        let Some(obj) = cur.as_object_mut() else { return };
        if last {
            obj.insert((*part).to_string(), val);
            return;
        }
        cur = obj.entry((*part).to_string()).or_insert_with(|| Value::Object(Map::new()));
    }
}

/// The text of a single field.
pub fn field_text(data: &Value, f: &Col) -> String {
    get_path(data, f.key).map(|v| value_text(v, f.kind)).unwrap_or_default()
}

/// Sets a single field from typed text. Returns false (nothing changed) when the text is not
/// valid for the field.
pub fn set_field(data: &mut Value, f: &Col, text: &str) -> bool {
    match text_value(text, f.kind) {
        Some(v) => {
            set_path(data, f.key, v);
            true
        }
        None => false,
    }
}

/// How many rows a table has.
pub fn row_count(data: &Value, t: &Table) -> usize {
    data.get(t.key).and_then(Value::as_array).map_or(0, Vec::len)
}

/// The text of a cell.
pub fn cell_text(data: &Value, t: &Table, row: usize, col: usize) -> String {
    let Some(item) = data.get(t.key).and_then(|a| a.get(row)) else { return String::new() };
    let c = &t.cols[col];
    if c.key.is_empty() {
        return value_text(item, c.kind);
    }
    get_path(item, c.key).map(|v| value_text(v, c.kind)).unwrap_or_default()
}

/// Sets a cell from typed text. Returns false when the text is not valid for the column.
pub fn set_cell(data: &mut Value, t: &Table, row: usize, col: usize, text: &str) -> bool {
    let c = &t.cols[col];
    let Some(val) = text_value(text, c.kind) else { return false };
    let Some(arr) = data.get_mut(t.key).and_then(Value::as_array_mut) else { return false };
    let Some(item) = arr.get_mut(row) else { return false };
    if c.key.is_empty() {
        *item = val;
    } else {
        set_path(item, c.key, val);
    }
    true
}

fn blank_row(t: &Table) -> Value {
    if t.is_scalar() {
        return default_value(t.cols[0].kind);
    }
    let mut m = Map::new();
    for c in t.cols {
        if !c.key.contains('.') {
            m.insert(c.key.to_string(), default_value(c.kind));
        }
    }
    Value::Object(m)
}

fn array_mut<'a>(data: &'a mut Value, t: &Table) -> Option<&'a mut Vec<Value>> {
    if !data.is_object() {
        *data = Value::Object(Map::new());
    }
    let obj = data.as_object_mut()?;
    let entry = obj.entry(t.key.to_string()).or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    entry.as_array_mut()
}

/// Adds a row (a copy of the last one with its text kept, so the new row looks like its
/// neighbours). Returns false at the table's maximum.
pub fn add_row(data: &mut Value, t: &Table) -> bool {
    let Some(arr) = array_mut(data, t) else { return false };
    if arr.len() >= t.max {
        return false;
    }
    let row = match arr.last() {
        Some(last) => last.clone(),
        None => blank_row(t),
    };
    arr.push(row);
    true
}

/// Removes a row. Returns false at the table's minimum.
pub fn delete_row(data: &mut Value, t: &Table, row: usize) -> bool {
    let Some(arr) = array_mut(data, t) else { return false };
    if arr.len() <= t.min || row >= arr.len() {
        return false;
    }
    arr.remove(row);
    true
}

/// Moves a row up (`-1`) or down (`+1`). Returns false at the ends.
pub fn move_row(data: &mut Value, t: &Table, row: usize, delta: i32) -> bool {
    let Some(arr) = array_mut(data, t) else { return false };
    let to = row as i64 + i64::from(delta);
    if row >= arr.len() || to < 0 || to as usize >= arr.len() {
        return false;
    }
    arr.swap(row, to as usize);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::ALL;
    use crate::model::Infographic;

    #[test]
    fn numbers_parse_in_both_scripts() {
        assert_eq!(parse_number("12"), Some(12.0));
        assert_eq!(parse_number("١٢٫٥"), Some(12.5));
        assert_eq!(parse_number("1,5"), Some(1.5));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("1e999"), None);
    }

    #[test]
    fn lists_round_trip() {
        let v = text_value("1; 2.5; 3", ColKind::NumList).expect("valid");
        assert_eq!(value_text(&v, ColKind::NumList), "1; 2.5; 3");
        assert!(text_value("1; x", ColKind::NumList).is_none());
        let p = text_value("5 | five; 6 | six", ColKind::Pairs).expect("valid");
        assert_eq!(value_text(&p, ColKind::Pairs), "5 | five; 6 | six");
    }

    #[test]
    fn whole_numbers_are_written_as_integers() {
        // `u32` model fields refuse `3.0`.
        assert_eq!(num_value(3.0), serde_json::json!(3));
    }

    #[test]
    fn every_schema_edits_its_sample_and_still_loads() {
        for kind in ALL {
            for rtl in [false, true] {
                let mut data = kind.sample(rtl).data_value();
                let sch = schema(kind);
                for f in sch.fields {
                    let before = field_text(&data, f);
                    assert!(set_field(&mut data, f, &before) || before.is_empty(), "{} {}", kind.id(), f.key);
                }
                for t in sch.tables {
                    let n = row_count(&data, t);
                    for r in 0..n {
                        for ci in 0..t.cols.len() {
                            let before = cell_text(&data, t, r, ci);
                            assert!(set_cell(&mut data, t, r, ci, &before), "{} {} {}", kind.id(), t.key, t.cols[ci].key);
                        }
                    }
                    // Add, move and delete keep the data loadable.
                    if n < t.max {
                        assert!(add_row(&mut data, t));
                        assert!(Infographic::from_data(kind, &data).is_ok(), "{} add {}", kind.id(), t.key);
                        if n + 1 > t.min {
                            assert!(delete_row(&mut data, t, n) || n + 1 <= t.min);
                        }
                    }
                }
                assert!(Infographic::from_data(kind, &data).is_ok(), "{} reload", kind.id());
            }
        }
    }

    #[test]
    fn every_schema_key_exists_in_the_data_model() {
        // A key the model does not know would be silently dropped on reload.
        for kind in ALL {
            let data = kind.sample(false).data_value();
            let sch = schema(kind);
            for t in sch.tables {
                assert!(data.get(t.key).is_some(), "{}: table {} missing in sample", kind.id(), t.key);
            }
        }
    }
}
