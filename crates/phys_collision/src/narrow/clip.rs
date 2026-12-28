//! Two faces seen along the contact normal, and the polygon that they have in common
//! (`docs/spec/MATH.md` 6.5 and 6.7).
//!
//! **Source:** the clipping of a polygon by the sides of another one after the other is that of
//! I. Sutherland and G. Hodgman, "Reentrant Polygon Clipping", 1974; that contact points are made so,
//! and the names of the points, D. Gregorius, "Robust Contact Creation for Physics Simulations", GDC
//! 2015 (VERIFIED in Phase 0; no code taken).
//!
//! **Flat.** All of it happens in the plane square to the contact normal. What is left of the third
//! direction are the heights of the two faces, and the gap at a point is the difference of these. So it
//! does not matter which of the two is cut by the other, but for a millionth of a metre.
//!
//! **Every point knows what made it:** a corner of the one face, a corner of the other, or a side of the
//! one across a side of the other. The place of a point is worked out from that and not from the points
//! of the round before, so it does not depend on the order of the cuts.
//!
//! **A corner that is outside by next to nothing is inside** ([`SLACK`]). It is taken in to the edge of the
//! face, and then everything is cut at one line for each side. It would not do to let a side keep what is
//! outside it by that much: two lines that are parted by a millionth of a metre meet metres away if they
//! are nearly parallel, and there would be points at the tip of a thin face where neither shape is.

use crate::vector::{larger, smaller, within};

/// A corner that is outside a side by less than this, in metres, counts as inside. Points that are
/// nearer to each other than this are one.
pub(super) const SLACK: f64 = 1.0e-6;

/// How far rounding puts a place beside its line, in metres and as a share of the way to the line: at the
/// most a thousandth of this.
const ROUNDING: f64 = 1.0e-12;
const ROUNDING_SHARE: f64 = 1.0e-13;

/// The direction of a side shorter than this, in metres, can be nothing but rounding. As many of them as
/// a face can have are together shorter than [`SLACK`].
const SHORT: f64 = 1.0e-9;

/// The most corners of a face that can be tips.
pub(super) const TIPS: usize = 3;

/// The most corners two faces can have together: each at most 62 of 64, and so both at most
/// `2 * 62`, and [`TIPS`] more.
pub(super) const MANY: usize = 128;

/// A line that bounds a face: outwards, at length 1, and how far the face reaches that way.
#[derive(Clone, Copy, Debug)]
struct Bound {
    out: V2,
    reach: f64,
    of: Of,
}

impl Bound {
    /// How far a place is outside; below zero inside.
    #[inline]
    fn beyond(&self, at: V2) -> f64 {
        dot2(at, self.out) - self.reach
    }

    /// The same, but a place on the line that rounding has put outside is inside.
    #[inline]
    fn outside(&self, at: V2) -> f64 {
        self.beyond(at) - (ROUNDING + ROUNDING_SHARE * self.reach.abs())
    }
}

/// What a bound belongs to: a side, or a corner that is a tip.
#[derive(Clone, Copy, Debug)]
enum Of {
    Side(u8),
    Tip(u8),
}

pub(super) type V2 = [f64; 2];

#[inline]
fn dot2(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

#[inline]
pub(super) fn between(a: V2, b: V2, t: f64) -> V2 {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
}

#[inline]
pub(super) fn far2(a: V2, b: V2) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    dot2(way, way)
}

/// The corners of a face as seen along the normal, counter-clockwise. Side `k` goes from corner `k` to
/// the next one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Outline<const N: usize> {
    corners: [V2; N],
    count: usize,
}

impl<const N: usize> Outline<N> {
    /// Whoever calls this gives at most `N` corners.
    pub(super) fn new(corners: impl Iterator<Item = V2>) -> Outline<N> {
        let mut outline = Outline {
            corners: [[0.0; 2]; N],
            count: 0,
        };
        for corner in corners {
            outline.corners[outline.count] = corner;
            outline.count += 1;
        }
        outline
    }

    pub(super) fn corners(&self) -> &[V2] {
        &self.corners[..self.count]
    }

    #[inline]
    pub(super) fn next(&self, k: usize) -> usize {
        if k + 1 == self.count { 0 } else { k + 1 }
    }

    /// Whether the whole face is one place. Such a face has no polygon with another one.
    pub(super) fn is_one_place(&self) -> bool {
        let first = self.corners[0];
        self.corners()
            .iter()
            .all(|corner| far2(first, *corner) <= SLACK * SLACK)
    }

    /// The lines that bound the face: first those of the sides, then those at sharp corners. For a face
    /// that is not one place these leave nothing open.
    fn bounds(&self) -> impl Iterator<Item = Bound> {
        let sides = (0..self.count).filter_map(|k| self.side(k));
        let tips = (0..self.count).filter_map(|k| self.tip(k));
        sides.chain(tips)
    }

    /// The way along side `k` and the square of its length, or `None` for a side too short to have one.
    fn way(&self, k: usize) -> Option<(V2, f64)> {
        let (p, q) = (self.corners[k], self.corners[self.next(k)]);
        let way = [q[0] - p[0], q[1] - p[1]];
        let long2 = dot2(way, way);
        (long2 > SHORT * SHORT).then_some((way, long2))
    }

    fn side(&self, k: usize) -> Option<Bound> {
        let (way, long2) = self.way(k)?;
        let long = long2.sqrt();
        Some(self.bound([way[1] / long, -way[0] / long], Of::Side(k as u8)))
    }

    /// Where two sides meet at less than 60 degrees, a place that rounding leaves inside both can be far
    /// from the face: the thinner the tip, the farther; and a face can be thin enough to be a line. So a
    /// tip has a line of its own, square to its middle direction. `k` is the corner at which the second of
    /// the two sides starts. The turns of a face add up to a full one, so it has at most three tips.
    fn tip(&self, k: usize) -> Option<Bound> {
        let (from_here, long2) = self.way(k)?;
        let mut before = k;
        let (to_here, other2) = loop {
            before = if before == 0 { self.count } else { before } - 1;
            // At the latest, this is side `k` again.
            if let Some(way) = self.way(before) {
                break way;
            }
        };
        let turn = dot2(to_here, from_here);
        if turn >= 0.0 || turn * turn < 0.25 * long2 * other2 {
            return None;
        }
        let (long, other) = (long2.sqrt(), other2.sqrt());
        let out = [0, 1].map(|i| to_here[i] / other - from_here[i] / long);
        let length = dot2(out, out).sqrt();
        Some(self.bound([out[0] / length, out[1] / length], Of::Tip(k as u8)))
    }

    /// Through the corner that is farthest out, not through the two of a side: two sides that are nearly
    /// in line can lean to each other the wrong way by rounding, and one would cut into the other.
    fn bound(&self, out: V2, of: Of) -> Bound {
        let mut reach = f64::NEG_INFINITY;
        for corner in self.corners() {
            let far = dot2(*corner, out);
            if far > reach {
                reach = far;
            }
        }
        Bound { out, reach, of }
    }

    /// Where a segment crosses a side of the face, as a part of the way from its first end to its second.
    /// `None` if it crosses the line of the side somewhere else, or if the bound is that of a tip.
    fn crossed_at(&self, bound: &Bound, [p, q]: [V2; 2]) -> Option<f64> {
        let Of::Side(k) = bound.of else {
            return None;
        };
        let (at_p, at_q) = (bound.beyond(p), bound.beyond(q));
        if at_p * at_q > 0.0 || at_p == at_q {
            return None;
        }
        let part = at_p / (at_p - at_q);
        let k = usize::from(k);
        let (start, end) = (self.corners[k], self.corners[self.next(k)]);
        // Along the side: from its start to its end.
        let along = [-bound.out[1], bound.out[0]];
        let place = dot2(between(p, q, part), along);
        let room = SLACK;
        (place >= dot2(start, along) - room && place <= dot2(end, along) + room).then_some(part)
    }

    /// Moves the places that are outside the face by less than [`SLACK`] to the nearest place on its
    /// edge. `bounds` are those of the face, and there are at most `N` places.
    fn take_in(&self, bounds: impl Iterator<Item = Bound>, places: &mut [V2]) {
        let mut most = [f64::NEG_INFINITY; N];
        for bound in bounds {
            for (most, place) in most.iter_mut().zip(places.iter()) {
                *most = larger(*most, bound.beyond(*place));
            }
        }
        for (place, most) in places.iter_mut().zip(most) {
            if most > 0.0 && most <= SLACK {
                *place = self.nearest_on_the_edge(*place);
            }
        }
    }

    fn nearest_on_the_edge(&self, at: V2) -> V2 {
        let (mut best, mut least) = (at, f64::INFINITY);
        for k in 0..self.count {
            let Some((way, long2)) = self.way(k) else {
                continue;
            };
            let start = self.corners[k];
            let part = dot2([at[0] - start[0], at[1] - start[1]], way) / long2;
            let place = between(start, self.corners[self.next(k)], within(part, 0.0, 1.0));
            let far = far2(place, at);
            if far < least {
                (best, least) = (place, far);
            }
        }
        best
    }

    /// The part of a segment that is over the face: from where to where, as parts of the way from its
    /// first end to its second. `None` if no part is.
    pub(super) fn part_over(&self, segment: [V2; 2]) -> Option<(f64, f64)> {
        if self.is_one_place() {
            return None;
        }
        let mut taken_in = segment;
        self.take_in(self.bounds(), &mut taken_in);
        let (mut from, mut to) = (0.0, 1.0);
        for bound in self.bounds() {
            let [at_p, at_q] = taken_in.map(|end| bound.outside(end));
            if at_p > 0.0 && at_q > 0.0 {
                return None;
            }
            if at_p <= 0.0 && at_q <= 0.0 {
                continue;
            }
            let part = self
                .crossed_at(&bound, segment)
                .unwrap_or(at_p / (at_p - at_q));
            if at_q > 0.0 {
                to = smaller(to, part);
            } else {
                from = larger(from, part);
            }
        }
        (from <= to).then_some((from, to))
    }
}

/// What made a point: corners and sides by their number in the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Made {
    /// A corner of the reference face.
    Reference(u8),
    /// A corner of the incident face, the one that is cut.
    Incident(u8),
    /// A side of the incident face across a side of the reference face.
    Crossing { incident: u8, reference: u8 },
}

/// A corner of the polygon as others see it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Point {
    pub(super) at: V2,
    pub(super) made: Made,
    /// The same place, or one within [`SLACK`] of it that is on the incident face. That face can be
    /// steep, and a millionth of a metre beside it its plane is somewhere else.
    pub(super) on_incident: V2,
}

/// The line that a side of the polygon lies on.
#[derive(Clone, Copy, Debug)]
enum Line {
    /// Of a side of the reference face, or across a tip of it.
    Reference,
    /// Of this side of the incident face.
    Incident(u8),
}

#[derive(Clone, Copy, Debug)]
struct Vertex {
    /// In the polygon that is cut, which has the corners next to an edge of the reference face on it.
    at: V2,
    /// Where the point is: the corner itself, or the crossing of the two sides themselves.
    place: V2,
    /// `None` where two sides of the reference face meet and there is no corner of it. A later cut takes
    /// such a place away; or the two are in one line, to rounding, and nothing is lost without it.
    made: Option<Made>,
    /// The side that starts here.
    line: Line,
}

/// The part of the incident face that is over the reference face, counter-clockwise.
#[derive(Clone, Copy, Debug)]
pub(super) struct Polygon<const N: usize> {
    vertices: [Vertex; N],
    count: usize,
}

impl<const N: usize> Polygon<N> {
    /// `N` is at least the number of corners of both faces together, and [`TIPS`] more: each side and
    /// each tip of the reference face adds one corner at the most. Neither face is one place.
    pub(super) fn new(reference: &Outline<N>, incident: &Outline<N>) -> Polygon<N> {
        let mut polygon = Polygon {
            vertices: [Vertex {
                at: [0.0; 2],
                place: [0.0; 2],
                made: None,
                line: Line::Incident(0),
            }; N],
            count: incident.count,
        };
        // They are needed twice.
        let mut bounds = [Bound {
            out: [0.0; 2],
            reach: 0.0,
            of: Of::Side(0),
        }; N];
        let mut count = 0;
        for bound in reference.bounds() {
            bounds[count] = bound;
            count += 1;
        }
        let bounds = &bounds[..count];
        let mut taken_in = incident.corners;
        reference.take_in(bounds.iter().copied(), &mut taken_in[..incident.count]);
        for (k, corner) in incident.corners().iter().enumerate() {
            polygon.vertices[k] = Vertex {
                at: taken_in[k],
                place: *corner,
                made: Some(Made::Incident(k as u8)),
                line: Line::Incident(k as u8),
            };
        }
        for bound in bounds {
            polygon.cut(reference, incident, bound);
        }
        polygon
    }

    /// The corners of the polygon, and what made them. `reference` and `incident` are the faces it was
    /// made of.
    ///
    /// A point where there is a corner of the first shape is that corner, and else, where there is one
    /// of the second, that one. Without this the four points of two equal boxes, one flush on the
    /// other, would have the names of the one or of the other, by which of the two faces is the
    /// reference: and that can change from tick to tick while nothing moves (`MATH.md` 6.7).
    pub(super) fn points(
        &self,
        reference: &Outline<N>,
        incident: &Outline<N>,
        reference_is_first: bool,
    ) -> impl Iterator<Item = Point> {
        let of_reference = move |at: V2| {
            let (k, far) = nearest_corner(reference, at);
            (far <= SLACK * SLACK).then_some((reference.corners[k], Made::Reference(k as u8)))
        };
        let of_incident = move |at: V2| {
            let (k, far) = nearest_corner(incident, at);
            (far <= SLACK * SLACK).then_some((incident.corners[k], Made::Incident(k as u8)))
        };
        self.vertices().iter().filter_map(move |vertex| {
            let at = vertex.place;
            let corner = if reference_is_first {
                of_reference(at).or_else(|| of_incident(at))
            } else {
                of_incident(at).or_else(|| of_reference(at))
            };
            let (at, made) = corner.or(vertex.made.map(|made| (at, made)))?;
            // A corner of the reference face is not always over the incident one, but what stood here is.
            let on_incident = match vertex.made {
                Some(Made::Incident(_) | Made::Crossing { .. }) => vertex.place,
                _ => vertex.at,
            };
            Some(Point {
                at,
                made,
                on_incident,
            })
        })
    }

    fn vertices(&self) -> &[Vertex] {
        &self.vertices[..self.count]
    }

    /// Takes away what is outside one bound of the reference face.
    ///
    /// A convex polygon leaves a line once and comes back once. This one is convex to rounding only, so
    /// the piece that goes is the one around the corner that is farthest outside, from where the
    /// polygon leaves to where it comes back. What else is outside is so by rounding, and stays. So
    /// there is never more than one new corner, and the buffer is always large enough.
    fn cut(&mut self, reference: &Outline<N>, incident: &Outline<N>, bound: &Bound) {
        let count = self.count;
        let mut outside = [0.0; N];
        let (mut most, mut farthest) = (0.0, None);
        for (index, (far, vertex)) in outside.iter_mut().zip(self.vertices()).enumerate() {
            *far = bound.outside(vertex.at);
            if *far > most {
                most = *far;
                farthest = Some(index);
            }
        }
        let Some(farthest) = farthest else {
            return;
        };
        let after = |v: usize| if v + 1 == count { 0 } else { v + 1 };
        let before = |v: usize| if v == 0 { count - 1 } else { v - 1 };
        // The first corner inside behind it, and the last one before it.
        let mut back = after(farthest);
        while back != farthest && outside[back] > 0.0 {
            back = after(back);
        }
        if back == farthest {
            self.count = 0;
            return;
        }
        let mut leaves = before(farthest);
        while outside[leaves] > 0.0 {
            leaves = before(leaves);
        }

        // Where the side of the polygon that starts at `v` crosses the line.
        let crossing = |v: usize| {
            let (from, to) = (&self.vertices[v], &self.vertices[after(v)]);
            let part = outside[v] / (outside[v] - outside[after(v)]);
            let at = between(from.at, to.at, part);
            let corner = |k: usize| (reference.corners[k], Some(Made::Reference(k as u8)));
            let (place, made) = match (from.line, bound.of) {
                // What gets as far as a tip is there hardly wider than the slack.
                (_, Of::Tip(k)) => corner(usize::from(k)),
                (Line::Incident(side), Of::Side(k)) => {
                    // From the two corners of the whole side of the face, whatever was cut off already.
                    let p = incident.corners[usize::from(side)];
                    let q = incident.corners[incident.next(usize::from(side))];
                    let place = match reference.crossed_at(bound, [p, q]) {
                        Some(part) => between(p, q, part),
                        None => at,
                    };
                    let made = Made::Crossing {
                        incident: side,
                        reference: k,
                    };
                    (place, Some(made))
                }
                (Line::Reference, Of::Side(_)) => {
                    let (k, far) = nearest_corner(reference, at);
                    if far <= SLACK * SLACK {
                        corner(k)
                    } else {
                        (at, None)
                    }
                }
            };
            let line = from.line;
            Vertex {
                at,
                place,
                made,
                line,
            }
        };
        let exit = Vertex {
            line: Line::Reference,
            ..crossing(leaves)
        };
        let entry = crossing(before(back));

        // From where it is inside again to where it leaves, then along the side of the reference.
        let stay = if back <= leaves {
            self.vertices.copy_within(back..=leaves, 0);
            leaves - back + 1
        } else {
            self.vertices[..count].rotate_left(back);
            count - back + leaves + 1
        };
        self.vertices[stay] = exit;
        self.vertices[stay + 1] = entry;
        self.count = stay + 2;
    }
}

/// And the square of how far it is.
fn nearest_corner<const N: usize>(outline: &Outline<N>, at: V2) -> (usize, f64) {
    let (mut best, mut least) = (0, f64::INFINITY);
    for (k, corner) in outline.corners().iter().enumerate() {
        let far = far2(*corner, at);
        if far < least {
            (best, least) = (k, far);
        }
    }
    (best, least)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Rng;
    use crate::vector::{larger, smaller};

    const ROOM: usize = 128;

    /// The largest a face of a hull can be, twice.
    const MOST_CORNERS: usize = 62;

    fn turn(angle: f64) -> V2 {
        let (sin, cos) = phys_math::det::sin_cos(angle as f32);
        [f64::from(cos), f64::from(sin)]
    }

    /// A convex polygon, counter-clockwise: places on a circle, or on an ellipse, about `middle`.
    fn polygon(rng: &mut Rng, count: usize, middle: V2, sizes: V2, regular: bool) -> Vec<V2> {
        let mut angles: Vec<f64> = (0..count)
            .map(|k| {
                let part = if regular {
                    k as f64 / count as f64
                } else {
                    rng.range(0.0, 1.0)
                };
                part * core::f64::consts::TAU
            })
            .collect();
        angles.sort_by(f64::total_cmp);
        let place = |angle: &f64| {
            let [x, y] = turn(*angle);
            [middle[0] + sizes[0] * x, middle[1] + sizes[1] * y]
        };
        angles.iter().map(place).collect()
    }

    fn area(corners: &[V2]) -> f64 {
        let next = corners.iter().cycle().skip(1);
        let twice: f64 = corners
            .iter()
            .zip(next)
            .map(|(p, q)| {
                (p[0] - corners[0][0]) * (q[1] - corners[0][1])
                    - (p[1] - corners[0][1]) * (q[0] - corners[0][0])
            })
            .sum();
        twice / 2.0
    }

    /// How far a place is outside a polygon; below zero inside.
    fn outside(corners: &[V2], at: V2) -> f64 {
        let next = corners.iter().cycle().skip(1);
        corners
            .iter()
            .zip(next)
            .fold(f64::NEG_INFINITY, |most, (p, q)| {
                let long = far2(*p, *q).sqrt();
                if long < 1e-9 {
                    return most;
                }
                let out = ((q[1] - p[1]) * (at[0] - p[0]) - (q[0] - p[0]) * (at[1] - p[1])) / long;
                larger(most, out)
            })
    }

    /// The area two polygons share, from slices along X: exact between two neighbouring corners or
    /// crossings but for the crossings, and there are 4,000 slices.
    fn shared_area(a: &[V2], b: &[V2]) -> f64 {
        let span = |corners: &[V2], x: f64| {
            let next = corners.iter().cycle().skip(1);
            let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
            for (p, q) in corners.iter().zip(next) {
                if (p[0] <= x) != (q[0] <= x) {
                    let y = between(*p, *q, (x - p[0]) / (q[0] - p[0]))[1];
                    low = smaller(low, y);
                    high = larger(high, y);
                }
            }
            (low, high)
        };
        let ends = |c: &[V2]| {
            c.iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| {
                    (smaller(l, p[0]), larger(h, p[0]))
                })
        };
        let (ea, eb) = (ends(a), ends(b));
        let (from, to) = (larger(ea.0, eb.0), smaller(ea.1, eb.1));
        if from >= to {
            return 0.0;
        }
        let step = (to - from) / 4_000.0;
        (0..4_000)
            .map(|k| {
                let x = from + (f64::from(k) + 0.5) * step;
                let (ya, yb) = (span(a, x), span(b, x));
                larger(smaller(ya.1, yb.1) - larger(ya.0, yb.0), 0.0) * step
            })
            .sum()
    }

    #[test]
    fn the_polygon_is_what_the_two_share() {
        let mut rng = Rng(671);
        let (mut with_area, mut most_corners) = (0, 0);
        for case in 0..3_000 {
            let most = if case % 4 == 0 { MOST_CORNERS } else { 8 };
            let counts = [0, 1].map(|_| 3 + rng.below(most - 2));
            let size = rng.size(0.02, 5.0);
            let sizes = [size, size * rng.size(0.05, 1.0)];
            let regular = case % 3 == 0;
            let a = polygon(&mut rng, counts[0], [0.0; 2], sizes, regular);
            // The same one again, moved by nothing, by rounding or by a lot; or another one.
            let away = [0.0, 1e-9, 1e-6, 1e-3, 1.0][rng.below(5)];
            let middle = [0, 1].map(|_| size * away * rng.range(-1.0, 1.0));
            let b: Vec<V2> = if rng.below(2) == 0 {
                let moved = a.iter().map(|p| [p[0] + middle[0], p[1] + middle[1]]);
                moved.collect()
            } else {
                let sizes = sizes.map(|s| s * rng.range(0.5, 1.5));
                polygon(&mut rng, counts[1], middle, sizes, regular)
            };
            let [first, second] = [&a, &b].map(|c| Outline::<ROOM>::new(c.iter().copied()));
            let points: Vec<Point> = Polygon::new(&first, &second)
                .points(&first, &second, true)
                .collect();
            let at = || format!("case {case}: {a:?}\n{b:?}\n{points:?}");
            for Point { at: p, .. } in &points {
                // A corner that is outside by up to the slack stays; two sides that lean to each
                // other by little can meet farther outside, and then the corner is as far.
                let off = larger(outside(&a, *p), outside(&b, *p));
                assert!(off <= 2.0 * SLACK, "{p:?} is {off} outside, {}", at());
            }
            let places: Vec<V2> = points.iter().map(|p| p.at).collect();
            let (got, want) = (area(&places), shared_area(&a, &b));
            let small = size * (1e-3 * size + 8.0 * SLACK);
            assert!((got - want).abs() < small, "{got}, not {want}: {}", at());
            with_area += usize::from(want > 0.0);
            most_corners = most_corners.max(points.len());
        }
        println!("{with_area} share an area; at most {most_corners} corners");
        assert!(
            with_area > 2_500 && most_corners > 60,
            "{with_area}, {most_corners}"
        );
    }

    /// How far a place is from a face, not from the lines of its sides.
    fn from_face(corners: &[V2], at: V2) -> f64 {
        // Inside only if it is so for every side; for a face without a width no place is.
        if outside(corners, at) <= 0.0 {
            return 0.0;
        }
        let next = corners.iter().cycle().skip(1);
        let far = corners
            .iter()
            .zip(next)
            .fold(f64::INFINITY, |least, (p, q)| {
                let long2 = far2(*p, *q);
                let way = [q[0] - p[0], q[1] - p[1]];
                let on = if long2 > 0.0 {
                    dot2([at[0] - p[0], at[1] - p[1]], way) / long2
                } else {
                    0.0
                };
                let foot = between(*p, *q, smaller(larger(on, 0.0), 1.0));
                smaller(least, far2(foot, at))
            });
        far.sqrt()
    }

    #[test]
    fn nothing_is_beyond_the_tip_of_a_thin_face() {
        let mut rng = Rng(672);
        let (mut of_two, mut of_segment) = (0, 0);
        for case in 0..40_000 {
            let size = rng.size(0.02, 5.0);
            // From a face to a line, and to a line with nothing at all beside it.
            let thin = [rng.size(1e-9, 1e-2), rng.size(1e-30, 1e-9)][rng.below(2)];
            let count = 3 + rng.below(6);
            let a = polygon(
                &mut rng,
                count,
                [0.0; 2],
                [size, size * thin],
                case % 2 == 0,
            );
            // Turned, or the sides are along the axes and round nothing.
            let [cos, sin] = turn(rng.range(0.0, core::f64::consts::TAU));
            let turned = |p: &V2| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1]];
            let a: Vec<V2> = if case % 4 < 2 {
                a
            } else {
                a.iter().map(turned).collect()
            };
            let middle = [0, 1].map(|_| size * rng.range(-1.0, 1.0));
            let count = 3 + rng.below(6);
            let b = polygon(&mut rng, count, middle, [size; 2], false);

            let [thin, other] = [&a, &b].map(|c| Outline::<ROOM>::new(c.iter().copied()));
            if thin.is_one_place() || other.is_one_place() {
                continue;
            }
            for (reference, incident) in [(&thin, &other), (&other, &thin)] {
                let polygon = Polygon::new(reference, incident);
                for point in polygon.points(reference, incident, true) {
                    of_two += 1;
                    let off = larger(from_face(&a, point.at), from_face(&b, point.at));
                    let at = || format!("case {case}: {point:?}, {off}\n{a:?}\n{b:?}\n{polygon:?}");
                    assert!(off <= 4.0 * SLACK, "{}", at());
                    let beside = far2(point.at, point.on_incident).sqrt();
                    assert!(beside <= 4.0 * SLACK, "{beside}, {}", at());
                }
            }
            let segment = [b[0], b[1]];
            if let Some((from, to)) = thin.part_over(segment) {
                of_segment += 1;
                for part in [from, to] {
                    let p = between(segment[0], segment[1], part);
                    let off = from_face(&a, p);
                    assert!(off <= 4.0 * SLACK, "case {case}: {off}\n{a:?}\n{segment:?}");
                }
            }
        }
        println!("{of_two} points of two faces, {of_segment} segments over a face");
        assert!(of_two > 20_000 && of_segment > 2_000);
    }

    #[test]
    fn two_faces_with_the_most_corners_fit() {
        // Two regular polygons with 62 sides, turned by half a side: 124 crossings.
        let ring = |start: f64| {
            (0..MOST_CORNERS).map(move |k| turn((k as f64 + start) / 62.0 * core::f64::consts::TAU))
        };
        let [a, b] = [0.0, 0.5].map(|start| Outline::<ROOM>::new(ring(start)));
        let polygon = Polygon::new(&a, &b);
        let made: Vec<Made> = polygon.points(&a, &b, true).map(|p| p.made).collect();
        assert_eq!(made.len(), 2 * MOST_CORNERS);
        let crosses = |made: &Made| matches!(made, Made::Crossing { .. });
        assert!(made.iter().all(crosses), "{made:?}");
    }
}
