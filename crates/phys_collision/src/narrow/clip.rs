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

/// A corner that is outside a side by less than this, in metres, counts as inside. Points that are
/// nearer to each other than this are one.
pub(super) const SLACK: f64 = 1.0e-6;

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

    /// The line through a side: outwards, at length 1, and how far the face reaches that way. That is
    /// through the corner that is farthest out and not through the two of the side: two sides that are
    /// nearly in line can lean to each other the wrong way by rounding, and one would cut into the
    /// other. `None` for a side that has no length.
    fn side(&self, k: usize) -> Option<(V2, f64)> {
        let (p, q) = (self.corners[k], self.corners[self.next(k)]);
        let length = far2(p, q).sqrt();
        if length <= 0.0 {
            return None;
        }
        let out = [(q[1] - p[1]) / length, (p[0] - q[0]) / length];
        let mut reach = f64::NEG_INFINITY;
        for corner in self.corners() {
            let far = dot2(*corner, out);
            if far > reach {
                reach = far;
            }
        }
        Some((out, reach))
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

/// The line that a side of the polygon lies on.
#[derive(Clone, Copy, Debug)]
enum Line {
    Reference(u8),
    Incident(u8),
}

#[derive(Clone, Copy, Debug)]
struct Vertex {
    at: V2,
    /// `None` where two sides of the reference face meet that are not next to each other. A later cut
    /// takes such a corner away, unless the sides between the two are shorter than rounding.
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
    /// `N` is at least the number of corners of both faces together: each side of the reference face
    /// adds one corner at the most.
    pub(super) fn new(reference: &Outline<N>, incident: &Outline<N>) -> Polygon<N> {
        let mut polygon = Polygon {
            vertices: [Vertex {
                at: [0.0; 2],
                made: None,
                line: Line::Incident(0),
            }; N],
            count: incident.count,
        };
        for (k, corner) in incident.corners().iter().enumerate() {
            polygon.vertices[k] = Vertex {
                at: *corner,
                made: Some(Made::Incident(k as u8)),
                line: Line::Incident(k as u8),
            };
        }
        for k in 0..reference.count {
            polygon.cut(reference, incident, k);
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
    ) -> impl Iterator<Item = (V2, Made)> {
        let of_reference = move |at: V2| {
            let (k, far) = nearest_corner(reference, at);
            (far <= SLACK * SLACK).then_some((reference.corners[k], Made::Reference(k as u8)))
        };
        let of_incident = move |at: V2| {
            let (k, far) = nearest_corner(incident, at);
            (far <= SLACK * SLACK).then_some((incident.corners[k], Made::Incident(k as u8)))
        };
        self.vertices().iter().map(move |vertex| {
            let at = vertex.at;
            let corner = if reference_is_first {
                of_reference(at).or_else(|| of_incident(at))
            } else {
                of_incident(at).or_else(|| of_reference(at))
            };
            corner
                .or(vertex.made.map(|made| (at, made)))
                .unwrap_or_else(|| {
                    // The corner of the face that is nearest (`MATH.md` 6.7).
                    let (k, _) = nearest_corner(reference, at);
                    (reference.corners[k], Made::Reference(k as u8))
                })
        })
    }

    fn vertices(&self) -> &[Vertex] {
        &self.vertices[..self.count]
    }

    /// Takes away what is outside side `k` of the reference face.
    ///
    /// A convex polygon leaves a line once and comes back once. This one is convex to rounding only, so
    /// the piece that goes is the one around the corner that is farthest outside, from where the
    /// polygon leaves to where it comes back. What else is outside is so by rounding, and stays. So
    /// there is never more than one new corner, and the buffer is always large enough.
    fn cut(&mut self, reference: &Outline<N>, incident: &Outline<N>, k: usize) {
        let Some((out, reach)) = reference.side(k) else {
            return;
        };
        let count = self.count;
        let mut outside = [0.0; N];
        let (mut most, mut farthest) = (SLACK, None);
        for (far, vertex) in outside.iter_mut().zip(self.vertices()) {
            *far = dot2(vertex.at, out) - reach;
        }
        for (index, far) in outside.iter().enumerate().take(count) {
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
        while back != farthest && outside[back] > SLACK {
            back = after(back);
        }
        if back == farthest {
            self.count = 0;
            return;
        }
        let mut leaves = before(farthest);
        while outside[leaves] > SLACK {
            leaves = before(leaves);
        }

        // Where the side from the one corner to the other crosses the line.
        let crossing = |line: Line, from: &Vertex, to: &Vertex, far: [f64; 2]| match line {
            Line::Incident(side) => {
                // From the two corners of the whole side of the face, whatever was cut off already.
                let p = incident.corners[usize::from(side)];
                let q = incident.corners[incident.next(usize::from(side))];
                let (at_p, at_q) = (dot2(p, out) - reach, dot2(q, out) - reach);
                let t = at_p / (at_p - at_q);
                let at = if t > 0.0 && t < 1.0 {
                    between(p, q, t)
                } else {
                    // Only by rounding.
                    between(from.at, to.at, far[0] / (far[0] - far[1]))
                };
                Vertex {
                    at,
                    made: Some(Made::Crossing {
                        incident: side,
                        reference: k as u8,
                    }),
                    line,
                }
            }
            Line::Reference(other) => {
                let other = usize::from(other);
                let corner = if reference.next(other) == k {
                    Some(k)
                } else if reference.next(k) == other {
                    Some(other)
                } else {
                    None
                };
                let (at, made) = match corner {
                    Some(corner) => (
                        reference.corners[corner],
                        Some(Made::Reference(corner as u8)),
                    ),
                    None => {
                        let t = far[0] / (far[0] - far[1]);
                        (between(from.at, to.at, t), None)
                    }
                };
                Vertex { at, made, line }
            }
        };
        // A corner that is on the line is itself where the polygon leaves, or comes back.
        let exit = (outside[leaves] < 0.0).then(|| {
            let (from, to) = (&self.vertices[leaves], &self.vertices[after(leaves)]);
            let far = [outside[leaves], outside[after(leaves)]];
            Vertex {
                line: Line::Reference(k as u8),
                ..crossing(from.line, from, to, far)
            }
        });
        let entry = (outside[back] < 0.0).then(|| {
            let (from, to) = (&self.vertices[before(back)], &self.vertices[back]);
            let far = [outside[before(back)], outside[back]];
            crossing(from.line, from, to, far)
        });

        // From where it is inside again to where it leaves, then along the side of the reference.
        let old = self.vertices;
        let mut new = 0;
        let mut from = back;
        loop {
            self.vertices[new] = old[from];
            new += 1;
            if from == leaves {
                break;
            }
            from = after(from);
        }
        if exit.is_none() {
            self.vertices[new - 1].line = Line::Reference(k as u8);
        }
        for vertex in [exit, entry].into_iter().flatten() {
            self.vertices[new] = vertex;
            new += 1;
        }
        self.count = new;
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
            let points: Vec<(V2, Made)> = Polygon::new(&first, &second)
                .points(&first, &second, true)
                .collect();
            let at = || format!("case {case}: {a:?}\n{b:?}\n{points:?}");
            for (p, _) in &points {
                // A corner that is outside by up to the slack stays; two sides that lean to each
                // other by little can meet farther outside, and then the corner is as far.
                let off = larger(outside(&a, *p), outside(&b, *p));
                assert!(off <= 2.0 * SLACK, "{p:?} is {off} outside, {}", at());
            }
            let places: Vec<V2> = points.iter().map(|(p, _)| *p).collect();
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

    #[test]
    fn two_faces_with_the_most_corners_fit() {
        // Two regular polygons with 62 sides, turned by half a side: 124 crossings.
        let ring = |start: f64| {
            (0..MOST_CORNERS).map(move |k| turn((k as f64 + start) / 62.0 * core::f64::consts::TAU))
        };
        let [a, b] = [0.0, 0.5].map(|start| Outline::<ROOM>::new(ring(start)));
        let polygon = Polygon::new(&a, &b);
        let made: Vec<Made> = polygon.points(&a, &b, true).map(|(_, made)| made).collect();
        assert_eq!(made.len(), 2 * MOST_CORNERS);
        let crosses = |made: &Made| matches!(made, Made::Crossing { .. });
        assert!(made.iter().all(crosses), "{made:?}");
    }
}
