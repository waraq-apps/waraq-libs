//! Office Math (OMML, ECMA-376 Part 1 §22.1) read with `waraq_math::omml`.

use waraq_wordmodel::math::{Math, MathJc, MathProps};
use waraq_wordmodel::props::Rgb;

use crate::xml::{El, Node};

/// This reader's tree as `waraq-xml`'s, which `waraq_math::omml` reads. Both use the canonical
/// prefixes (`m:`, `w:`, `mc:`).
// shortcut: copies the equation's subtree; goes when the reader reads waraq_xml::El directly.
fn to_waraq(e: &El) -> waraq_xml::El {
    let mut out = waraq_xml::El { name: e.name.clone(), attrs: e.attrs.clone(), children: Vec::with_capacity(e.kids.len()) };
    for k in &e.kids {
        out.children.push(match k {
            Node::El(c) => waraq_xml::Node::El(to_waraq(c)),
            Node::Text(t) => waraq_xml::Node::Text(t.clone()),
        });
    }
    out
}

/// An `m:oMath` element as an equation (structure plus its source XML).
pub fn read_omath(e: &El, jc: MathJc) -> Math {
    waraq_math::omml::read_omath(&to_waraq(e), jc)
}

/// The colour every run of `math` shares, taken off the runs (the run around the equation
/// carries it).
pub fn lift_color(math: &mut Math) -> Option<Rgb> {
    waraq_math::omml::lift_color(math)
}

/// The justification an `m:oMathPara` gives its equations.
pub fn para_jc(para: &El) -> MathJc {
    waraq_math::omml::para_jc(&to_waraq(para))
}

/// `m:mathPr` in the settings part.
pub fn read_math_pr(e: &El) -> MathProps {
    waraq_math::omml::read_math_pr(&to_waraq(e))
}
