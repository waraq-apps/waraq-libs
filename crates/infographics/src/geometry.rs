//! Small geometry helpers for painters that can only fill convex shapes.

use crate::scene::Pt;

fn cross(o: Pt, a: Pt, b: Pt) -> f32 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Twice the signed area (positive when the points run counter-clockwise on a y-up plane).
pub fn signed_area2(pts: &[Pt]) -> f32 {
    let mut s = 0.0f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        s += a.0 * b.1 - b.0 * a.1;
    }
    s
}

/// True when the polygon is convex (collinear points allowed).
pub fn is_convex(pts: &[Pt]) -> bool {
    if pts.len() < 4 {
        return true;
    }
    let mut sign = 0.0f32;
    for i in 0..pts.len() {
        let c = cross(pts[i], pts[(i + 1) % pts.len()], pts[(i + 2) % pts.len()]);
        if c.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = c.signum();
        } else if c.signum() != sign {
            return false;
        }
    }
    true
}

fn inside(p: Pt, a: Pt, b: Pt, c: Pt) -> bool {
    let d1 = cross(a, b, p);
    let d2 = cross(b, c, p);
    let d3 = cross(c, a, p);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Splits a simple polygon into triangles by ear clipping. Convex input is returned as a fan.
/// Degenerate input yields fewer triangles, never a panic.
pub fn triangulate(pts: &[Pt]) -> Vec<[Pt; 3]> {
    let n = pts.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if signed_area2(pts) < 0.0 {
        idx.reverse();
    }
    let mut guard = 0usize;
    while idx.len() > 3 && guard < n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for k in 0..m {
            let (ia, ib, ic) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if cross(a, b, c) <= 1e-6 {
                continue;
            }
            let blocked = idx.iter().any(|&j| j != ia && j != ib && j != ic && inside(pts[j], a, b, c));
            if blocked {
                continue;
            }
            out.push([a, b, c]);
            idx.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([pts[idx[0]], pts[idx[1]], pts[idx[2]]]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(t: &[[Pt; 3]]) -> f32 {
        t.iter().map(|x| signed_area2(x).abs() / 2.0).sum()
    }

    #[test]
    fn square_is_convex_and_has_two_triangles() {
        let sq = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        assert!(is_convex(&sq));
        let t = triangulate(&sq);
        assert_eq!(t.len(), 2);
        assert!((area(&t) - 100.0).abs() < 1e-3);
    }

    #[test]
    fn arrow_keeps_its_area() {
        // The block arrow the layouts use: a bar and a head, 7 points, not convex.
        let arrow = [(0.0, 3.0), (6.0, 3.0), (6.0, 0.0), (10.0, 5.0), (6.0, 10.0), (6.0, 7.0), (0.0, 7.0)];
        assert!(!is_convex(&arrow));
        let t = triangulate(&arrow);
        assert_eq!(t.len(), 5);
        let expect = 6.0 * 4.0 + 0.5 * 10.0 * 4.0;
        assert!((area(&t) - expect).abs() < 1e-3, "area {} vs {}", area(&t), expect);
    }

    #[test]
    fn mirrored_arrow_works_too() {
        let arrow = [(10.0, 3.0), (4.0, 3.0), (4.0, 0.0), (0.0, 5.0), (4.0, 10.0), (4.0, 7.0), (10.0, 7.0)];
        let t = triangulate(&arrow);
        assert_eq!(t.len(), 5);
    }

    #[test]
    fn degenerate_input_does_not_panic() {
        assert!(triangulate(&[]).is_empty());
        assert!(triangulate(&[(0.0, 0.0), (1.0, 1.0)]).is_empty());
        let _ = triangulate(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
    }
}
