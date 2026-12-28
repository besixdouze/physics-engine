//! What the unit tests of the narrow-phase compare with: slow, and simple enough to be seen to be
//! right. Only there under `cfg(test)`.

use super::LimitHits;
use super::pair::{Core, Pair};
use crate::testing::Two;
use crate::vector::{V3, cross, length, negated, smaller, sub, unit};

pub(super) fn pair(two: &Two) -> Pair<'_> {
    Pair::new(&two.a, &two.b, 0.0, &two.hulls, &mut LimitHits::default()).expect("a pair")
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
