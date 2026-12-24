#![doc = include_str!("../README.md")]

use std::fmt;
use std::sync::{Arc, OnceLock};

use waraq_infographics::export_drawingml::{DmlOptions, Flavor, FontPolicy, to_drawingml};
use waraq_infographics::{Infographic, Options, Payload, Scene, layout};
use waraq_pptx::{Defaults, Plain, Presentation, Shape, ShapeKind, Slide, SlideId};
use waraq_zip::{Archive, Compression, Limits, Writer};

/// The shape tag that carries the payload (`p:custDataLst`).
pub const TAG_NAME: &str = "waraq.infographic.v1";

/// A tag longer than this is not read as a payload.
const MAX_TAG_BYTES: usize = 4 << 20;

/// What went wrong while making a group.
#[derive(Debug)]
pub enum Error {
    /// The in-memory package used to read the drawing could not be made or read.
    Package(String),
    /// The drawing did not come back as one group.
    NotAGroup,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Package(e) => write!(f, "infographic: {e}"),
            Error::NotAGroup => f.write_str("infographic: the drawing is not a group"),
        }
    }
}

impl std::error::Error for Error {}

fn pkg<E: fmt::Display>(e: E) -> Error {
    Error::Package(e.to_string())
}

const LIMITS: Limits = Limits { max_entries: 2_000, max_total_bytes: 64 << 20 };
const MAX_PART: u64 = 16 << 20;

type Parts = Vec<(String, Vec<u8>)>;

/// An empty one-slide package, made once: the carrier the drawing is read through.
fn blank_parts() -> Result<&'static [(String, Vec<u8>)], Error> {
    static BLANK: OnceLock<Result<Parts, String>> = OnceLock::new();
    BLANK.get_or_init(build_blank).as_deref().map_err(|e| Error::Package(e.clone()))
}

fn build_blank() -> Result<Parts, String> {
    let mut p = Presentation::default();
    let (master, last) = Plain.master(p.slide_size, 0);
    let layout = master.layouts.first().ok_or("the plain master has no layout")?.id;
    p.masters.push(Arc::new(master));
    p.slides.push(Arc::new(Slide { id: SlideId(last + 1), layout, ..Default::default() }));
    p.next_id = last + 2;
    let bytes = waraq_pptx::export(&p, &Plain).map_err(|e| e.to_string())?;
    let mut zip = Archive::open(&bytes, LIMITS).map_err(|e| e.to_string())?;
    let names: Vec<String> = zip.names().map(|n| n.to_string()).collect();
    let mut out = Vec::with_capacity(names.len());
    for n in names {
        let data = zip.read(&n, MAX_PART).map_err(|e| e.to_string())?.ok_or_else(|| format!("missing part {n}"))?;
        out.push((n, data));
    }
    Ok(out)
}

/// The largest shape id in `shape` and everything inside it.
pub fn max_id(shape: &Shape) -> u32 {
    let inner = match &shape.kind {
        ShapeKind::Group { children, .. } => children.iter().map(max_id).max().unwrap_or(0),
        _ => 0,
    };
    shape.id.0.max(inner)
}

/// An infographic as a group, from a finished layout.
///
/// `at` is the top-left corner on the slide in points. `first_id` is the first free shape id of
/// the slide; the group and its children take consecutive ids from it. Returns the group and
/// the next free id.
///
/// The group carries `payload` in the tag [`TAG_NAME`].
pub fn scene_to_group(scene: &Scene, payload: &Payload, at: (f64, f64), first_id: u32) -> Result<(Shape, u32), Error> {
    let json = payload.to_json();
    let xml = to_drawingml(
        scene,
        &DmlOptions {
            flavor: Flavor::Pptx,
            fonts: FontPolicy::Compatible,
            x: at.0 as f32,
            y: at.1 as f32,
            id_start: first_id.max(2),
            payload: Some(json.clone()),
        },
    );
    let mut parts: Parts = blank_parts()?.to_vec();
    let mut injected = false;
    for (name, data) in parts.iter_mut() {
        if name != "ppt/slides/slide1.xml" {
            continue;
        }
        let text = String::from_utf8(std::mem::take(data)).map_err(pkg)?;
        let end = text.find("</p:spTree>").ok_or_else(|| Error::Package("the blank slide has no shape tree".into()))?;
        let mut out = String::with_capacity(text.len() + xml.len());
        out.push_str(&text[..end]);
        out.push_str(&xml);
        out.push_str(&text[end..]);
        *data = out.into_bytes();
        injected = true;
    }
    if !injected {
        return Err(Error::Package("the blank package has no first slide".into()));
    }
    let mut w = Writer::new();
    for (n, d) in &parts {
        w.add(n, d, Compression::Deflated).map_err(pkg)?;
    }
    let bytes = w.finish().map_err(pkg)?;
    let deck = waraq_pptx::import(&bytes, &Plain).map_err(pkg)?;
    let mut shape = deck.slides.first().and_then(|s| s.shapes.first()).cloned().ok_or(Error::NotAGroup)?;
    if !matches!(shape.kind, ShapeKind::Group { .. }) {
        return Err(Error::NotAGroup);
    }
    shape.tags = vec![(TAG_NAME.to_string(), json)];
    shape.raw_ext = None;
    let next = max_id(&shape) + 1;
    Ok((shape, next))
}

/// Lays `info` out with `opts` and makes the group (see [`scene_to_group`]).
pub fn insert(info: &Infographic, opts: &Options, at: (f64, f64), first_id: u32) -> Result<(Shape, u32), Error> {
    let scene = layout(info, opts);
    scene_to_group(&scene, &Payload::new(info, opts), at, first_id)
}

/// The data of a group made by this crate: `None` for any other shape, and for a group whose tag
/// is missing, damaged, too big, from a newer version, or names data that cannot be rebuilt.
/// Such a group stays an ordinary group.
pub fn payload_of(shape: &Shape) -> Option<Payload> {
    if !matches!(shape.kind, ShapeKind::Group { .. }) {
        return None;
    }
    let (_, value) = shape.tags.iter().find(|t| t.0 == TAG_NAME)?;
    if value.len() > MAX_TAG_BYTES {
        return None;
    }
    let payload = Payload::from_json(value).ok()?;
    payload.infographic().ok()?;
    Some(payload)
}

/// The infographic and layout options of a group, for editing: the payload's own, but with the
/// width of the group as it is now, so a group the user resized is laid out again at that width
/// (text keeps its size).
pub fn current(shape: &Shape) -> Option<(Infographic, Options)> {
    let payload = payload_of(shape)?;
    let info = payload.infographic().ok()?;
    let mut opts = payload.options();
    if let Some(x) = shape.xfrm {
        let w = x.w as f32;
        if w.is_finite() && w >= 120.0 {
            opts.width = w;
        }
    }
    Some((info, opts))
}

/// Replaces the content of `group` with `info` laid out with `opts`, in place: the group keeps
/// its id (so animations and links keep pointing at it), position, rotation and flips, name and
/// lock. The children get new ids from `first_id`; returns the next free id.
pub fn rebuild(group: &mut Shape, info: &Infographic, opts: &Options, first_id: u32) -> Result<u32, Error> {
    let old = group.xfrm;
    let at = old.map(|x| (x.x, x.y)).unwrap_or((0.0, 0.0));
    let (mut fresh, next) = insert(info, opts, at, first_id)?;
    fresh.id = group.id;
    if let (Some(n), Some(o)) = (fresh.xfrm.as_mut(), old) {
        n.rot = o.rot;
        n.flip_h = o.flip_h;
        n.flip_v = o.flip_v;
    }
    if !group.name.is_empty() {
        fresh.name = group.name.clone();
    }
    fresh.locked = group.locked;
    fresh.hidden = group.hidden;
    *group = fresh;
    Ok(next)
}
