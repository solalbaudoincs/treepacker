use geo::{Coord, Polygon};

const EPS: f64 = 1e-12;

fn orient(a: Coord<f64>, b: Coord<f64>, c: Coord<f64>) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn within(v: f64, a: f64, b: f64) -> bool {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    v + EPS >= lo && v - EPS <= hi
}

fn point_on_segment(a: Coord<f64>, p: Coord<f64>, b: Coord<f64>) -> bool {
    orient(a, b, p).abs() <= EPS && within(p.x, a.x, b.x) && within(p.y, a.y, b.y)
}

fn segments_intersect(a1: Coord<f64>, a2: Coord<f64>, b1: Coord<f64>, b2: Coord<f64>) -> bool {
    let o1 = orient(a1, a2, b1);
    let o2 = orient(a1, a2, b2);
    let o3 = orient(b1, b2, a1);
    let o4 = orient(b1, b2, a2);

    // Proper intersection.
    if (o1 > EPS && o2 < -EPS || o1 < -EPS && o2 > EPS) && (o3 > EPS && o4 < -EPS || o3 < -EPS && o4 > EPS) {
        return true;
    }

    // Colinear / touching cases.
    if o1.abs() <= EPS && point_on_segment(a1, b1, a2) {
        return true;
    }
    if o2.abs() <= EPS && point_on_segment(a1, b2, a2) {
        return true;
    }
    if o3.abs() <= EPS && point_on_segment(b1, a1, b2) {
        return true;
    }
    if o4.abs() <= EPS && point_on_segment(b1, a2, b2) {
        return true;
    }
    false
}

pub fn point_in_polygon(p: Coord<f64>, poly: &Polygon<f64>) -> bool {
    let ring = poly.exterior();
    let coords = &ring.0;
    if coords.len() < 3 {
        return false;
    }

    // Boundary check first.
    for i in 0..coords.len().saturating_sub(1) {
        let a = coords[i];
        let b = coords[i + 1];
        if point_on_segment(a, p, b) {
            return true;
        }
    }

    // Ray casting to the right.
    let mut inside = false;
    for i in 0..coords.len().saturating_sub(1) {
        let a = coords[i];
        let b = coords[i + 1];

        let ay = a.y;
        let by = b.y;
        let ax = a.x;
        let bx = b.x;

        // Does the segment straddle the horizontal ray at p.y?
        let intersects = (ay > p.y) != (by > p.y);
        if intersects {
            let denom = by - ay;
            if denom.abs() <= EPS {
                continue;
            }
            let x_at_y = (bx - ax) * (p.y - ay) / denom + ax;
            if p.x < x_at_y + EPS {
                inside = !inside;
            }
        }
    }
    inside
}

/// Robust-ish intersection for simple polygons (no holes).
///
/// This avoids some translation-dependent floating robustness issues observed with `geo::Intersects`.
pub fn polygons_intersect(a: &Polygon<f64>, b: &Polygon<f64>) -> bool {
    let ar = a.exterior();
    let br = b.exterior();
    let ac = &ar.0;
    let bc = &br.0;

    // 1) Any edge-edge intersection?
    for i in 0..ac.len().saturating_sub(1) {
        let a1 = ac[i];
        let a2 = ac[i + 1];
        for j in 0..bc.len().saturating_sub(1) {
            let b1 = bc[j];
            let b2 = bc[j + 1];
            if segments_intersect(a1, a2, b1, b2) {
                return true;
            }
        }
    }

    // 2) Containment: one polygon completely inside the other.
    if let Some(p) = ac.first().copied() {
        if point_in_polygon(p, b) {
            return true;
        }
    }
    if let Some(p) = bc.first().copied() {
        if point_in_polygon(p, a) {
            return true;
        }
    }

    false
}