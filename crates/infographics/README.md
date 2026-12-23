# waraq-infographics

Data-driven infographics for the Waraq apps: 41 designs (KPI cards, bars, timelines, status
lists, treemap, waffle, …) behind one *Insert ▸ Infographic* gallery. The design spec is
`_Studies/infographics-spec.md` in the Waraq Family workspace.

```text
data (JSON)  ──layout──▶  Scene (vector shapes, points)  ──▶  SVG        (golden tests, cached picture)
                                                         ──▶  DrawingML  (PPTX group, DOCX inline group)
                                                         ──▶  egui       (painter, gallery)
```

* **Pure layout.** `layout(&Infographic, &Options) -> Scene`. No fonts, no I/O. Frame width is
  given (design width 720 pt, everything scales with it), height follows the content.
* **Arabic first.** Every type is laid out left-to-right and mirrored once, so the Arabic
  picture is the exact mirror of the English one (text alignment swapped, tick marks moved but
  not flipped, text marked right-to-left). `Options::arabic_digits` shows ٠–٩.
* **Design tokens.** Light and dark palettes come from the Waraq tokens; data colours are tone
  names (`blue good bad warn muted sky purple teal pink ink`) or `#rrggbb`.
* **Editable in files.** `export_drawingml` writes one grouped drawing of real shapes and real
  text boxes; `payload::Payload` (type, settings, rows) rides in an extension so the object
  opens in the gallery editor again.
* **Gallery** (feature `egui`): `gallery::show(ui, &mut state, &env)` returns a `Payload` when
  the user presses *Insert*. `editor` (no egui) holds the schema the data editor is built from.

```rust
use waraq_infographics::{layout, Kind, Options, Theme};

let info = Kind::KpiCards.sample(true);                       // Arabic sample data
let scene = layout(&info, &Options { rtl: true, theme: Theme::Dark, ..Options::default() });
let svg = waraq_infographics::export_svg::to_svg(&scene, 1.0);
```

## Tests

`cargo test -p waraq-infographics` runs, with nothing opened on screen:

* `tests/golden.rs`: every type × {ar, en} × {light, dark} as SVG text (exact) and as pictures
  at 100 % and 150 % (size exact, ink within 0.5 %). `WARAQ_UPDATE_GOLDEN=1` rewrites
  `tests/golden/`; `WARAQ_RENDER_DIR=<dir>` also writes every picture as PNG.
* `tests/rules.rs`: stays in frame, text fits, Arabic is the mirror of English, contrast, odd
  data never panics, XML is well-formed, the payload rebuilds the picture.
* unit tests in the modules (text wrapping, squarified treemap, ear clipping, editor schema).

The pictures are drawn with the shared SVG engine (`waraq-svg`, feature `tree-render`) and the
bundled test fonts in `tests/fonts/` (Inter, IBM Plex Sans Arabic; both OFL-1.1, see
`NOTICE-ATTRIBUTION.md`).

## Not verified here

Word and PowerPoint rendering of the DrawingML (the left/right swap Word applies inside a
right-to-left paragraph is written as documented but not seen), Arabic shaping in the egui
painter (depends on the app's font setup), the PDF writer (apps wire `Scene` into their own
content-stream writer).
