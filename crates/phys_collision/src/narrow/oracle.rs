//! What the unit tests of the narrow-phase compare with: slow, and simple enough to be seen to be
//! right. Only there under `cfg(test)`.

use super::pair::{Convex, Core, Pair};
use super::{Contact, LimitHits};
use crate::testing::Two;
use crate::vector::{
    V3, ZERO, cross, dot, larger, length, negated, scaled, smaller, sub, unit, wide, within,
};

pub(super) fn pair(two: &Two) -> Pair<'_> {
    Pair::new(&two.a, &two.b, 0.0, &two.hulls, &mut LimitHits::default()).expect("a pair")
}

/// How far a point is from the surface of a shape, in the frame of the shape.
pub(super) fn off_the_surface(shape: &Convex, p: V3) -> f64 {
    match &shape.core {
        Core::Point => (length(p) - shape.radius).abs(),
        Core::Segment(half) => {
            let foot = [0.0, within(p[1], -half, *half), 0.0];
            (length(sub(p, foot)) - shape.radius).abs()
        }
        core => {
            // Of a polytope the farthest plane says it, for a point that is on it to rounding.
            let normals = core.faces().expect("a polytope").normals().iter();
            let highest = normals.enumerate().fold(f64::NEG_INFINITY, |most, (f, n)| {
                larger(most, dot(*n, p) - core.face_reach(f))
            });
            highest.abs()
        }
    }
}

/// What every contact has to be, whatever the shapes. `gap` is that of the pair, or minus its depth;
/// `room` is how much less deep the deepest point may be, and `flat` what the faces of a hull may be
/// off by.
pub(super) fn contact_is_right(
    two: &Two,
    margin: f64,
    gap: f64,
    contact: &Contact,
    (room, flat): (f64, f64),
) -> Result<(), String> {
    let pair = pair(two);
    let normal = two.a.frame.turn_back(wide(contact.normal));
    let points = &contact.points[..contact.count as usize];
    // `f32` in the answer: a share of the size, and near zero steps of 1.4e-45.
    let small = 4e-7 * pair.size + 6e-45;
    if points.is_empty() != (gap > margin) && (gap - margin).abs() > small {
        return Err(format!("{} points at a gap of {gap}", points.len()));
    }
    // A contact without points has no direction (`MATH.md` 6.3).
    if points.is_empty() {
        return if normal == ZERO {
            Ok(())
        } else {
            Err("a normal without a point".into())
        };
    }
    if (length(normal) - 1.0).abs() > 2e-7 {
        return Err("the normal has not length 1".into());
    }
    let mut deepest = f64::INFINITY;
    for (k, point) in points.iter().enumerate() {
        let (on_a, on_b) = (wide(point.on_a), wide(point.on_b));
        let separation = f64::from(point.separation);
        for (shape, on) in [(&pair.a, on_a), (&pair.b, on_b)] {
            let off = off_the_surface(shape, on);
            if off > small + flat {
                return Err(format!("{point:?} is {off} from a surface"));
            }
        }
        let way = sub(pair.between.place(on_b), on_a);
        let beside = length(sub(way, scaled(normal, separation)));
        if beside > small {
            return Err(format!(
                "{point:?} has its places {beside} beside each other"
            ));
        }
        if separation > margin + small {
            return Err(format!("{point:?} is beyond the margin"));
        }
        if points[..k].iter().any(|p| p.feature == point.feature) {
            return Err(format!("two points are called {}", point.feature));
        }
        deepest = smaller(deepest, separation);
    }
    if (deepest - gap).abs() > small + flat + room {
        return Err(format!(
            "the deepest point is at {deepest}, the pair at {gap}"
        ));
    }
    Ok(())
}

/// The edges of a core, as vectors in the axes of A.
fn edges(core: &Core, turned: impl Fn(V3) -> V3) -> Vec<V3> {
    match core {
        Core::Point => Vec::new(),
        Core::Segment(half) => vec![turned([0.0, *half, 0.0])],
        _ => {
            let ends = core.faces().expect("a polytope").edges().iter();
            ends.map(|e| turned(sub(core.corner(e.ends[1]), core.corner(e.ends[0]))))
                .collect()
        }
    }
}

/// The least overlap of the cores over every axis there is: the normals of all faces and both ways of
/// all cross products of two edges. Nothing is pruned, and each is asked of every corner of both.
pub(super) fn least_overlap(pair: &Pair) -> f64 {
    let mut least = f64::INFINITY;
    let mut try_one = |n: V3| least = smaller(least, pair.overlap(n));
    if let Some(faces) = pair.a.core.faces() {
        faces.normals().iter().for_each(|n| try_one(*n));
    }
    if let Some(faces) = pair.b.core.faces() {
        let turned = |n: &V3| negated(pair.between.turn(*n));
        faces.normals().iter().for_each(|n| try_one(turned(n)));
    }
    let of_b = edges(&pair.b.core, |v| pair.between.turn(v));
    for e in edges(&pair.a.core, |v| v) {
        for f in &of_b {
            let across = cross(e, *f);
            if length(across) > 1e-6 * length(e) * length(*f) {
                let n = unit(across).expect("a direction");
                try_one(n);
                try_one(negated(n));
            }
        }
    }
    least
}
