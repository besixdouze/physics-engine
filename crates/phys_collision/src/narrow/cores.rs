//! How two cores lie to each other: apart, with their closest points, or in each other, with the
//! shortest way out. Here is the table of `docs/spec/MATH.md` 6.1 that says which method answers for
//! which pair.

use super::LimitHits;
use super::axes::{Axes, Axis, boxes, polytopes, round_core};
use super::closest::{Closest, Ended, closest_within};
use super::expand::expand;
use super::pair::{Core, Pair, TOUCH};
use crate::vector::{AXES, cross, dot, negated, square_to, unit};

/// Two axes of capsules whose angle has a smaller sine than this have no direction of their own that
/// is square to both. (`PARALLEL_EPS` of `MATH.md` 1 is the square of it.)
const PARALLEL_SINE: f64 = 1.0e-6;

#[derive(Clone, Copy, Debug)]
pub(super) enum Cores {
    /// Also where the search stopped at its limit: then the points are not the closest. And also where it
    /// left early: then there is only a distance, and that is more than was asked for.
    Apart(Closest),
    /// They touch or overlap. Of the axes the least one is the depth of the cores; it is below zero
    /// by no more than rounding.
    Meet(Axes),
}

/// A search that stops at its limit and a depth from the fall back are counted.
pub(super) fn cores(pair: &Pair, hits: &mut LimitHits) -> Cores {
    cores_within(pair, f64::INFINITY, hits)
}

/// The same, for a caller that needs no points of cores that are farther apart than `enough`.
pub(super) fn cores_within(pair: &Pair, enough: f64, hits: &mut LimitHits) -> Cores {
    let one = |axis: Axis| {
        Cores::Meet(Axes {
            face: axis,
            edges: None,
        })
    };
    match (&pair.a.core, &pair.b.core) {
        (Core::Box(a), Core::Box(b)) => {
            let axes = boxes(&pair.between, *a, *b, enough);
            let least = axes.least().depth;
            if least >= -TOUCH * pair.size {
                Cores::Meet(axes)
            } else if least < -enough {
                Cores::Apart(Closest::beyond(-least, 0))
            } else {
                Cores::Apart(closest_within(pair, enough, hits))
            }
        }
        (Core::Box(_) | Core::Hull(_), Core::Box(_) | Core::Hull(_)) => {
            let found = closest_within(pair, enough, hits);
            match found.ended {
                Ended::Apart | Ended::Beyond => Cores::Apart(found),
                Ended::Touching => one(polytope_depth(pair, hits)),
                // The search does not know. If they are in each other, this does.
                Ended::AtTheLimit => {
                    let axis = polytope_depth(pair, hits);
                    if axis.depth >= -TOUCH * pair.size {
                        one(axis)
                    } else {
                        Cores::Apart(found)
                    }
                }
            }
        }
        _ => {
            let found = closest_within(pair, enough, hits);
            if found.ended == Ended::Touching {
                one(round_core(pair).unwrap_or_else(|| crossing(pair)))
            } else {
                Cores::Apart(found)
            }
        }
    }
}

/// The least depth of two polytopes that overlap: from the expanding polytope, and from every
/// separating axis where that fails (`MATH.md` 6.8).
fn polytope_depth(pair: &Pair, hits: &mut LimitHits) -> Axis {
    if let Ok(axis) = expand(pair) {
        return axis;
    }
    hits.fallback += 1;
    match (pair.a.core.faces(), pair.b.core.faces()) {
        (Some(a), Some(b)) => polytopes(pair, a, b).least(),
        // Not for two polytopes.
        _ => crossing(pair),
    }
}

/// Two points at one place, or two axes that cross: the way out is square to both. Their cores have
/// no thickness, so the depth is 0.
pub(super) fn crossing(pair: &Pair) -> Axis {
    let theirs = pair.between.turn(AXES[1]);
    let normal = match (&pair.a.core, &pair.b.core) {
        (Core::Segment(_), Core::Segment(_)) => {
            let across = cross(AXES[1], theirs);
            if dot(across, across) > PARALLEL_SINE * PARALLEL_SINE {
                unit(across).unwrap_or(AXES[0])
            } else {
                AXES[0]
            }
        }
        (Core::Point, Core::Segment(_)) => square_to(theirs).unwrap_or(AXES[0]),
        _ => AXES[0],
    };
    // To the side where B's middle is, so that the other order of the two gives the other way.
    let normal = if dot(normal, pair.between.shift) < 0.0 {
        negated(normal)
    } else {
        normal
    };
    Axis { normal, depth: 0.0 }
}
