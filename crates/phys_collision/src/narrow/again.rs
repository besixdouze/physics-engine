//! The search for the closest points of two cores once more, with twice the digits
//! (`docs/spec/MATH.md` 6.3).
//!
//! `closest.rs` asks for it where its own search cannot go on and has no proof. In exact arithmetic that
//! never happens: a round that does not end with the proof has found a corner that is not in the simplex,
//! and the simplex with it is nearer to the origin. So where it happens, `f64` has too few digits for the
//! pair: the gap is small against the shapes, or one of them is a needle or a plate.
//!
//! It is the same search from the start, and everything in it has all the digits: the corners of
//! `A - B`, which of them is the farthest (all are asked), every sign, and the nearest point. The way the
//! shapes lie to each other is taken as exact, so it is the answer for the same pair.
//!
//! **How it ends:** with the proof, or because the cores touch, or at [`GJK_MAX_ITER`] rounds, and then it
//! says so. There is no other way out of it.

use super::GJK_MAX_ITER;
use super::closest::{Closest, Ended, GJK_REL_EPS};
use super::pair::{Core, Pair, TOUCH};
use crate::twofold::{Twofold, W3, along, cross, dot, dot_plain, product, sub, sum};
use crate::vector::{AXES, dot as plain_dot};

/// A triangle whose height is this short is a line: the square of the height, as a share of that of the
/// longest side. The numbers are good to some 1e-32 of that side.
const LINE: f64 = 1.0e-56;

/// A corner of `A - B`: a corner of each core, and the way from the one of B to the one of A.
#[derive(Clone, Copy, Debug)]
struct Corner {
    w: W3,
    a: u8,
    b: u8,
}

impl Corner {
    fn new(pair: &Pair, a: u8, b: u8) -> Corner {
        let (p, q) = (pair.a.core.corner(a), pair.b.core.corner(b));
        let (rows, shift) = (&pair.between.rows, &pair.between.shift);
        let w = [0, 1, 2].map(|i| {
            let [x, y, z] = [0, 1, 2].map(|k| product(rows[i][k], q[k]));
            sum(p[i], -shift[i]) - (x + y + z)
        });
        Corner { w, a, b }
    }

    /// The one that is least far along `v`.
    fn least(pair: &Pair, v: &W3) -> Corner {
        let rows = &pair.between.rows;
        // Of B it is the one that is farthest, and `v` is turned into its axes.
        let against = [0, 1, 2].map(|k| -dot_plain(v, [rows[0][k], rows[1][k], rows[2][k]]));
        Corner::new(
            pair,
            least_far(&pair.a.core, v),
            least_far(&pair.b.core, &against),
        )
    }
}

/// The corner of a core that is least far along `v`; of several the one with the lowest index
/// (`MATH.md` 6.2).
fn least_far(core: &Core, v: &W3) -> u8 {
    let mut least = 0;
    let mut far = dot_plain(v, core.corner(0));
    for k in 1..core.corner_count() {
        let next = dot_plain(v, core.corner(k));
        if next < far {
            (least, far) = (k, next);
        }
    }
    least
}

/// Some corners of a simplex by their places in it, how much of each makes the point nearest to the
/// origin, and that point.
#[derive(Clone, Copy, Debug)]
struct Part {
    places: [usize; 3],
    shares: [Twofold; 3],
    count: usize,
    nearest: W3,
}

impl Part {
    fn corner(place: usize, w: &W3) -> Part {
        Part {
            places: [place, 0, 0],
            shares: [Twofold::ONE, Twofold::ZERO, Twofold::ZERO],
            count: 1,
            nearest: *w,
        }
    }
}

/// The nearer one; of two that are as near, the first.
fn nearer(best: Option<Part>, other: Part) -> Option<Part> {
    let square = |part: &Part| dot(&part.nearest, &part.nearest);
    best.filter(|best| square(best) <= square(&other))
        .or(Some(other))
}

/// The part of the segment from `p` to `q` that is nearest to the origin.
fn on_segment([i, j]: [usize; 2], [p, q]: [&W3; 2]) -> Part {
    let edge = sub(q, p);
    let square = dot(&edge, &edge);
    let foot = |x: &W3| -dot(x, &edge) / square;
    // For two corners at one place there is no foot.
    let t = if square.is_above_zero() {
        foot(p)
    } else {
        Twofold::ZERO
    };
    if !t.is_above_zero() {
        return Part::corner(i, p);
    }
    if t >= Twofold::ONE {
        return Part::corner(j, q);
    }
    // Made square to the edge once more, as in `closest.rs`.
    let point = along(p, &edge, t);
    Part {
        places: [i, j, 0],
        shares: [Twofold::ONE - t, t, Twofold::ZERO],
        count: 2,
        nearest: along(&point, &edge, foot(&point)),
    }
}

/// The part of the triangle that is nearest to the origin.
///
/// Not from areas, as in `closest.rs`: those of a needle are small differences of large numbers. The
/// longest side and the height on it are square to each other in any triangle, and the foot of the origin
/// is found along each of them alone. **Everything is made square twice.** The first time leaves what
/// rounding did to the corners, which is much beside a small gap. The second time leaves as small a share
/// of what is left, so the point is as exact as the one on a segment. (Gram and Schmidt, with the second
/// round that is known to be enough.)
fn on_triangle(places: [usize; 3], w: [&W3; 3]) -> Part {
    let side = |k: usize| sub(w[(k + 2) % 3], w[(k + 1) % 3]);
    // The corner across from the longest side.
    let (mut top, mut edge) = (0, side(0));
    let mut square = dot(&edge, &edge);
    for k in 1..3 {
        let other = side(k);
        let long = dot(&other, &other);
        if long > square {
            (top, edge, square) = (k, other, long);
        }
    }
    let (i, j) = ((top + 1) % 3, (top + 2) % 3);
    let along_edge = |x: &W3| dot(x, &edge) / square;
    let slope = sub(w[top], w[i]);
    let mut shares = [Twofold::ZERO; 3];
    if square.is_above_zero() {
        let first = along_edge(&slope);
        let height = along(&slope, &edge, -first);
        let second = along_edge(&height);
        let height = along(&height, &edge, -second);
        let high = dot(&height, &height);
        if high > square.times(LINE) {
            let along_height = |x: &W3| dot(x, &height) / high;
            let foot = |x: &W3| {
                let (s, t) = (-along_edge(x), -along_height(x));
                (s, t, along(&along(x, &edge, s), &height, t))
            };
            let (s1, t1, point) = foot(w[i]);
            let (s2, t2, nearest) = foot(&point);
            // The height is the slope less `first + second` edges.
            shares[top] = t1 + t2;
            shares[j] = (s1 + s2) - shares[top] * (first + second);
            shares[i] = (Twofold::ONE - shares[j]) - shares[top];
            if shares.iter().all(|share| share.is_above_zero()) {
                return Part {
                    places,
                    shares,
                    count: 3,
                    nearest,
                };
            }
        }
    }
    // Beyond a side whose opposite corner has no share. In a line no corner has one.
    let mut best = None;
    for (k, share) in shares.iter().enumerate() {
        if !share.is_above_zero() {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            best = nearer(best, on_segment([places[i], places[j]], [w[i], w[j]]));
        }
    }
    best.unwrap_or(Part::corner(places[0], w[0]))
}

/// The part of the tetrahedron that is nearest to the origin, or `None` if the origin is inside. The
/// signs are those of `closest.rs`.
fn on_tetrahedron(w: [&W3; 4]) -> Option<Part> {
    let [e, f, g] = [1, 2, 3].map(|k| sub(w[k], w[0]));
    let whole = dot(&e, &cross(&f, &g));
    let mut best = None;
    // Each face with its corners so that the fourth corner is on the side that `whole` says.
    for places in [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]] {
        let corners = places.map(|k| w[k]);
        let [p, q, r] = corners;
        let below = dot(&cross(&sub(q, p), &sub(r, p)), p);
        let outside = if whole.is_above_zero() {
            below.is_above_zero()
        } else if (-whole).is_above_zero() {
            (-below).is_above_zero()
        } else {
            true
        };
        if outside {
            best = nearer(best, on_triangle(places, corners));
        }
    }
    best
}

/// The closest points of two cores for which the search in `f64` has no answer. A search that stops at
/// its limit is not counted here.
#[cold]
#[inline(never)]
pub(super) fn search_again(pair: &Pair) -> Closest {
    search_to(pair, TOUCH * pair.size)
}

/// Cores that are not farther apart than `touch` touch.
fn search_to(pair: &Pair, touch: f64) -> Closest {
    let shift = pair.between.shift;
    let first = if plain_dot(shift, shift) > 0.0 {
        shift
    } else {
        AXES[0]
    };
    // As in `closest.rs`: the farthest along the line between the two origins.
    let mut corners = [Corner::least(pair, &first.map(|x| Twofold::from(-x))); 4];
    let mut part = Part::corner(0, &corners[0].w);
    let mut rounds = 1;
    let ended = loop {
        let v = part.nearest;
        let square = dot(&v, &v);
        if square.rounded() <= touch * touch {
            break Ended::Touching;
        }
        if rounds == GJK_MAX_ITER {
            break Ended::AtTheLimit;
        }
        rounds += 1;
        let corner = Corner::least(pair, &v);
        if square - dot(&v, &corner.w) <= square.times(GJK_REL_EPS) {
            break Ended::Apart;
        }
        corners[part.count] = corner;
        let [p, q, r, s] = &corners;
        let next = match part.count {
            1 => Some(on_segment([0, 1], [&p.w, &q.w])),
            2 => Some(on_triangle([0, 1, 2], [&p.w, &q.w, &r.w])),
            _ => on_tetrahedron([&p.w, &q.w, &r.w, &s.w]),
        };
        let Some(next) = next else {
            break Ended::Touching;
        };
        // The corners that make the point go to the first places.
        let left = next.places.map(|place| corners[place]);
        corners[..3].copy_from_slice(&left);
        part = next;
    };
    let (mut on_a, mut on_b) = ([Twofold::ZERO; 3], [Twofold::ZERO; 3]);
    for (corner, share) in corners.iter().zip(part.shares).take(part.count) {
        let (p, q) = (pair.a.core.corner(corner.a), pair.b.core.corner(corner.b));
        for k in 0..3 {
            on_a[k] = on_a[k] + share.times(p[k]);
            on_b[k] = on_b[k] + share.times(q[k]);
        }
    }
    let [from_b, on_a, on_b] = [part.nearest, on_a, on_b].map(|v| v.map(Twofold::rounded));
    Closest {
        corners: corners.map(|c| [c.a, c.b]),
        corner_count: part.count as u8,
        ..Closest::new(ended, from_b, on_a, on_b, rounds)
    }
}

#[cfg(test)]
mod named;
#[cfg(test)]
mod tests;
