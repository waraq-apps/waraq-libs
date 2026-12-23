//! The bridge, behaviour by behaviour: every design becomes a tagged group, the tag survives
//! saving, a damaged tag leaves an ordinary group, and "Edit data" replaces content in place.

use std::collections::HashSet;
use std::sync::Arc;

use waraq_infographics::{ALL, Infographic, Kind, Options, Payload, Theme, layout};
use waraq_infographics_pptx::{TAG_NAME, current, insert, max_id, payload_of, rebuild};
use waraq_pptx::{Defaults, Plain, Presentation, Shape, ShapeKind, Slide, SlideId};

fn cases() -> Vec<(String, Infographic, Options)> {
    let mut v = Vec::new();
    for kind in ALL {
        for rtl in [false, true] {
            for theme in [Theme::Light, Theme::Dark] {
                let opts = Options { width: kind.default_width(), theme, rtl, background: false, arabic_digits: false };
                v.push((format!("{}_{}_{}", kind.id(), if rtl { "ar" } else { "en" }, theme.id()), kind.sample(rtl), opts));
            }
        }
    }
    v
}

fn ids(shape: &Shape, out: &mut Vec<u32>) {
    out.push(shape.id.0);
    if let ShapeKind::Group { children, .. } = &shape.kind {
        for c in children {
            ids(c, out);
        }
    }
}

fn children(shape: &Shape) -> &[Shape] {
    match &shape.kind {
        ShapeKind::Group { children, .. } => children,
        _ => &[],
    }
}

fn all_text(shape: &Shape, out: &mut String) {
    if let Some(t) = &shape.text {
        out.push_str(&t.text());
        out.push('\n');
    }
    for c in children(shape) {
        all_text(c, out);
    }
}

fn deck_with(shapes: Vec<Shape>) -> Presentation {
    let mut p = Presentation::default();
    let (m, last) = Plain.master(p.slide_size, 0);
    let layout = m.layouts[0].id;
    p.masters.push(Arc::new(m));
    p.next_id = last;
    let id = SlideId(p.alloc_id().unwrap());
    p.slides.push(Arc::new(Slide { id, layout, shapes, ..Default::default() }));
    p
}

fn save_and_open(p: &Presentation) -> Presentation {
    let bytes = waraq_pptx::export(p, &Plain).expect("export");
    waraq_pptx::import(&bytes, &Plain).expect("import")
}

#[test]
fn every_design_becomes_a_tagged_group_with_its_own_ids_and_frame() {
    let mut problems = Vec::new();
    for (name, info, opts) in cases() {
        let (g, next) = insert(&info, &opts, (36.0, 72.0), 500).expect("insert");
        let scene = layout(&info, &opts);
        if children(&g).is_empty() {
            problems.push(format!("{name}: no children"));
        }
        match g.xfrm {
            Some(x)
                if (x.x - 36.0).abs() < 0.1
                    && (x.y - 72.0).abs() < 0.1
                    && (x.w - f64::from(scene.width)).abs() < 0.1
                    && (x.h - f64::from(scene.height)).abs() < 0.1 => {}
            other => problems.push(format!("{name}: frame {other:?}")),
        }
        let mut all = Vec::new();
        ids(&g, &mut all);
        let unique: HashSet<_> = all.iter().collect();
        if unique.len() != all.len() {
            problems.push(format!("{name}: ids repeat"));
        }
        if all.iter().any(|i| *i < 500) || next != max_id(&g) + 1 || next <= *all.iter().max().unwrap_or(&0) {
            problems.push(format!("{name}: ids not from 500 / next free wrong ({next})"));
        }
        match payload_of(&g) {
            Some(p) if p.kind == info.kind().id() && p.infographic().ok().as_ref() == Some(&info) && p.options() == opts => {}
            other => problems.push(format!("{name}: payload {:?}", other.map(|p| p.kind))),
        }
        if g.tags.len() != 1 || g.tags[0].0 != TAG_NAME {
            problems.push(format!("{name}: tags {:?}", g.tags.iter().map(|t| &t.0).collect::<Vec<_>>()));
        }
    }
    assert!(problems.is_empty(), "{} problems, first: {:#?}", problems.len(), &problems[..problems.len().min(10)]);
}

#[test]
fn the_text_follows_the_language() {
    let kind = Kind::KpiCards;
    let (en, ar) = (kind.sample(false), kind.sample(true));
    let opts = |rtl| Options { width: kind.default_width(), theme: Theme::Light, rtl, background: false, arabic_digits: false };
    let (ge, _) = insert(&en, &opts(false), (0.0, 0.0), 10).unwrap();
    let (ga, _) = insert(&ar, &opts(true), (0.0, 0.0), 10).unwrap();
    let (mut te, mut ta) = (String::new(), String::new());
    all_text(&ge, &mut te);
    all_text(&ga, &mut ta);
    let arabic = |s: &str| s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
    assert!(!arabic(&te), "English group holds Arabic text");
    assert!(arabic(&ta), "Arabic group holds no Arabic text");
}

#[test]
fn the_tag_survives_saving_and_opening_twice_beside_other_shapes() {
    let (info, opts) = (
        Kind::HBars.sample(true),
        Options { width: Kind::HBars.default_width(), theme: Theme::Dark, rtl: true, background: false, arabic_digits: false },
    );
    let (first, next) = insert(&info, &opts, (30.0, 40.0), 10).unwrap();
    let (second, after) = insert(&Kind::KpiCards.sample(false), &Options::default(), (30.0, 300.0), next).unwrap();
    let side = Shape { id: waraq_pptx::ShapeId(after), name: "Title".into(), ..Default::default() };
    let mut deck = deck_with(vec![first, second, side]);
    for round in 1..=2 {
        deck = save_and_open(&deck);
        let shapes = &deck.slides[0].shapes;
        assert_eq!(shapes.len(), 3, "round {round}: shapes");
        let (a, b) = (payload_of(&shapes[0]).expect("first payload"), payload_of(&shapes[1]).expect("second payload"));
        assert_eq!((a.kind.as_str(), b.kind.as_str()), (Kind::HBars.id(), Kind::KpiCards.id()), "round {round}");
        assert_eq!(a.infographic().unwrap(), info, "round {round}: the data changed");
        assert!(payload_of(&shapes[2]).is_none(), "an ordinary shape is not an infographic");
        let mut all = Vec::new();
        for s in shapes {
            ids(s, &mut all);
        }
        assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len(), "round {round}: ids repeat on the slide");
    }
}

#[test]
fn a_missing_damaged_or_foreign_tag_leaves_an_ordinary_group() {
    let (info, opts) = (Kind::KpiCards.sample(false), Options::default());
    let (good, _) = insert(&info, &opts, (0.0, 0.0), 10).unwrap();
    assert!(payload_of(&good).is_some());
    let good_json = good.tags[0].1.clone();

    let with_tag = |value: String| {
        let mut g = good.clone();
        g.tags = vec![(TAG_NAME.to_string(), value)];
        g
    };
    let mut no_tag = good.clone();
    no_tag.tags.clear();
    let mut other_name = good.clone();
    other_name.tags = vec![("someone.else".to_string(), good_json.clone())];
    let newer = {
        let mut p = Payload::from_json(&good_json).unwrap();
        p.v += 1;
        p.to_json()
    };
    let unknown_kind = {
        let mut p = Payload::from_json(&good_json).unwrap();
        p.kind = "no_such_design".into();
        p.to_json()
    };
    let wrong_rows = {
        let mut p = Payload::from_json(&good_json).unwrap();
        p.data = serde_json::json!("nonsense");
        p.to_json()
    };
    let mut not_a_group = good.clone();
    not_a_group.kind = ShapeKind::Shape;

    let damaged: Vec<(&str, Shape)> = vec![
        ("no tag", no_tag),
        ("another add-in's tag", other_name),
        ("not json", with_tag("\u{0}\u{ff} <<< not json".into())),
        ("empty", with_tag(String::new())),
        ("truncated", with_tag(good_json[..good_json.len() / 2].to_string())),
        ("newer version", with_tag(newer)),
        ("unknown design", with_tag(unknown_kind)),
        ("rows of the wrong shape", with_tag(wrong_rows)),
        ("far too big", with_tag("x".repeat(5 << 20))),
        ("not a group", not_a_group),
    ];
    for (what, g) in damaged {
        assert!(payload_of(&g).is_none(), "{what}: still read as an infographic");
        assert!(current(&g).is_none(), "{what}: still editable");
    }
}

#[test]
fn edit_data_replaces_the_content_and_keeps_the_object() {
    let (info, opts) = (Kind::KpiCards.sample(false), Options::default());
    let (mut g, next) = insert(&info, &opts, (120.0, 80.0), 40).unwrap();
    g.id = waraq_pptx::ShapeId(7);
    g.name = "My figures".into();
    g.locked = true;
    if let Some(x) = g.xfrm.as_mut() {
        x.rot = 15.0;
        x.flip_h = true;
    }
    let mut before_text = String::new();
    all_text(&g, &mut before_text);

    let other = Kind::HBars.sample(false);
    let other_opts = Options { width: Kind::HBars.default_width(), ..Options::default() };
    let after = rebuild(&mut g, &other, &other_opts, next + 100).expect("rebuild");

    assert_eq!(g.id.0, 7, "the id changed, animations and links would be lost");
    assert_eq!(g.name, "My figures");
    assert!(g.locked);
    let x = g.xfrm.expect("frame");
    assert!((x.x - 120.0).abs() < 0.1 && (x.y - 80.0).abs() < 0.1, "moved: {x:?}");
    assert!(x.rot == 15.0 && x.flip_h, "rotation or flip lost");
    assert_eq!(payload_of(&g).expect("payload").kind, Kind::HBars.id());
    assert_eq!(g.tags.len(), 1);
    let mut text = String::new();
    all_text(&g, &mut text);
    assert_ne!(text, before_text, "the content was not replaced");
    let mut all = Vec::new();
    ids(&g, &mut all);
    assert!(all.iter().filter(|i| **i != 7).all(|i| *i >= next + 100), "children ids must come from the free range");
    assert!(after > *all.iter().max().unwrap());
}

#[test]
fn a_resized_group_is_laid_out_again_at_its_new_width() {
    let (info, opts) = (Kind::HBars.sample(false), Options { width: 500.0, ..Options::default() });
    let (mut g, _) = insert(&info, &opts, (0.0, 0.0), 10).unwrap();
    let (_, same) = current(&g).expect("current");
    assert!((same.width - 500.0).abs() < 0.1);
    if let Some(x) = g.xfrm.as_mut() {
        x.w = 640.0;
    }
    let (_, wider) = current(&g).expect("current");
    assert!((wider.width - 640.0).abs() < 0.1, "the group's own width is the layout width");
    if let Some(x) = g.xfrm.as_mut() {
        x.w = 3.0;
    }
    let (_, tiny) = current(&g).expect("current");
    assert!((tiny.width - 500.0).abs() < 0.1, "a nonsense width falls back to the payload's");
}
