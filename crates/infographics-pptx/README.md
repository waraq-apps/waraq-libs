# waraq-infographics-pptx

The bridge between [`waraq-infographics`](../infographics) and [`waraq-pptx`](../pptx): an
infographic becomes **one native, editable group** in a slide (real rectangles, ellipses, lines,
freeform polygons and text boxes), and a group made here can be turned back into its data.

```rust
use waraq_infographics::{Kind, Options};
use waraq_infographics_pptx::{insert, payload_of};

let info = Kind::KpiCards.sample(false);
let opts = Options::default();
// `first_id`: the first free shape id of the slide; the second value is the next free one.
let (group, next_free_id) = insert(&info, &opts, (36.0, 72.0), 100)?;
assert!(payload_of(&group).is_some());
# Ok::<(), waraq_infographics_pptx::Error>(())
```

* The shapes are exactly what the DrawingML exporter writes (one source of truth, checked by
  the schema validator and a second renderer in CI); this crate reads that output with
  `waraq-pptx`.
* The data rides in the shape tag `waraq.infographic.v1` (`p:custDataLst`), which PowerPoint and
  `waraq-pptx` keep on open and save. It holds only the chart's own data: type, theme, language,
  width and rows.
* A missing, damaged or newer tag leaves an ordinary group: [`payload_of`] answers `None` and
  nothing fails.
* [`rebuild`] replaces the content of an existing group in place (same id, position, rotation,
  name), for "Edit data".
