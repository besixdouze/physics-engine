//! Four of many contact points (`docs/spec/MATH.md` 6.6): those that cover the largest area seen along
//! the normal, of all choices that keep a deepest point and, where the shape stands on an edge, both
//! ends of it. That the area is what to keep is from D. Gregorius, "Robust Contact Creation for Physics
//! Simulations", GDC 2015 (VERIFIED in Phase 0; no code taken); the rules are the project's own (D-057,
//! D-058).
//!
//! **Every choice is asked.** The points are the corners of a convex polygon, in their order. Four of
//! them are a diagonal and one corner on each side of it, and the area is that of the two triangles. So
//! for each diagonal the best corner on each side is looked for on its own, and that is all choices.

use super::MAX_CONTACT_POINTS;
use super::clip::{MANY, Made, V2, far2};
use crate::vector::larger;

/// A point is as deep as any if the deepest is not deeper by more than this, in metres.
const AS_DEEP: f64 = 1.0e-4;

/// A point is level with the deepest if it is higher by at most this, in metres, and
/// [`LEVEL_SLOPE`] times its distance from it.
const LEVEL: f64 = 2.0e-5;

/// A tenth of a degree.
const LEVEL_SLOPE: f64 = 1.745_33e-3;

/// Points nearer to each other than this, in metres, are one place and no edge; points nearer to a line
/// than this are on it.
const ONE_PLACE: f64 = 1.0e-4;

/// The tangent of 1 degree: what leans less is a face that lies, as for the reference face
/// ([`super::features`]).
const LIES: f64 = 1.745_5e-2;

/// Areas that differ by less than this share of the largest are equal.
const EQUAL: f64 = 1.0e-9;

/// A contact point before it is chosen: where it is seen along the normal, its gap, and its name.
#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    pub(super) at: V2,
    pub(super) gap: f64,
    pub(super) id: u32,
    pub(super) made: Made,
}

/// The chosen ones, by their places in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Chosen {
    places: [usize; MAX_CONTACT_POINTS],
    count: usize,
}

impl Chosen {
    fn of(places: &[usize]) -> Chosen {
        let mut chosen = Chosen {
            places: [0; MAX_CONTACT_POINTS],
            count: 0,
        };
        for &place in places {
            if !chosen.places().contains(&place) {
                chosen.places[chosen.count] = place;
                chosen.count += 1;
            }
        }
        chosen
    }

    pub(super) fn places(&self) -> &[usize] {
        &self.places[..self.count]
    }
}

/// The points to keep; all of them if there are no more than a contact holds. The points are the corners
/// of a convex polygon, in order, and at most [`MANY`].
pub(super) fn reduce(points: &[Candidate]) -> Chosen {
    let count = points.len();
    if count <= MAX_CONTACT_POINTS {
        return Chosen::of(&[0, 1, 2, 3][..count]);
    }
    let mut deepest = 0;
    for (k, p) in points.iter().enumerate() {
        let best = &points[deepest];
        if p.gap < best.gap || p.gap == best.gap && p.id < best.id {
            deepest = k;
        }
    }
    let best = match edge_that_lies(points, deepest) {
        Some(ends) => with_both(points, ends),
        None => with_a_deep_one(points, points[deepest].gap + AS_DEEP),
    };
    best.unwrap_or_else(|| on_a_line(points, deepest))
}

/// The two ends of the edge that the shape stands on, if the points that are level with the deepest are
/// on one line: the two farthest from each other of those as deep as any, or, if there are no two such,
/// the deepest and the farthest of the level ones.
fn edge_that_lies(points: &[Candidate], deepest: usize) -> Option<[usize; 2]> {
    let low = &points[deepest];
    let level = |p: &Candidate| p.gap - low.gap <= LEVEL + LEVEL_SLOPE * far2(p.at, low.at).sqrt();
    let mut farthest = (0.0, deepest);
    for (k, p) in points.iter().enumerate() {
        let far = far2(p.at, low.at);
        if far > farthest.0 && level(p) {
            farthest = (far, k);
        }
    }
    let far = farthest.0.sqrt();
    if far < ONE_PLACE {
        return None;
    }
    let end = &points[farthest.1];
    let way = [(end.at[0] - low.at[0]) / far, (end.at[1] - low.at[1]) / far];
    let slope = (end.gap - low.gap) / far;
    // Of the points as deep as any, the first and the last along the line.
    let (mut first, mut last) = ((0.0, deepest), (0.0, deepest));
    for (k, p) in points.iter().enumerate() {
        if !level(p) {
            continue;
        }
        let from = [p.at[0] - low.at[0], p.at[1] - low.at[1]];
        let beside = (from[0] * way[1] - from[1] * way[0]).abs();
        let along = from[0] * way[0] + from[1] * way[1];
        // A level point beside the line can be a corner that was cut off next to the end of an edge:
        // far from the deepest point a level one may be so high that it is a millimetre up the side of
        // the shape. If it is higher or lower than the line by what a face may not lean, it is no part
        // of one that lies.
        let off = (p.gap - low.gap - slope * along).abs();
        if beside > ONE_PLACE && off < LIES * beside {
            return None;
        }
        if p.gap <= low.gap + AS_DEEP {
            if along < first.0 {
                first = (along, k);
            }
            if along > last.0 {
                last = (along, k);
            }
        }
    }
    if last.0 - first.0 >= ONE_PLACE {
        Some([first.1, last.1])
    } else {
        Some([deepest, farthest.1])
    }
}

/// Twice the area of the triangle over the diagonal from `p` to `q`, with its corner at `r`. The sign
/// does not count: a corner that is on the wrong side is there by rounding.
#[inline]
fn triangle(p: V2, q: V2, r: V2) -> f64 {
    ((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])).abs()
}

/// The choice with the largest area so far; of equal ones that with the lowest names.
struct Best<'a> {
    points: &'a [Candidate],
    /// Areas from here on count as the largest.
    enough: f64,
    chosen: Option<([u32; 4], [usize; 4])>,
}

impl Best<'_> {
    fn take(&mut self, area: f64, four: [usize; 4]) {
        if area < self.enough {
            return;
        }
        let mut names = four.map(|k| self.points[k].id);
        names.sort_unstable();
        if self.chosen.is_none_or(|(lowest, _)| names < lowest) {
            self.chosen = Some((names, four));
        }
    }
}

/// The least twice an area may be to be one, for points this far from each other.
fn no_area(points: &[Candidate]) -> f64 {
    let first = points[0].at;
    let reach = points
        .iter()
        .fold(0.0, |most, p| larger(most, far2(p.at, first)));
    1.0e-9 * reach
}

/// With both of these. `None` if there is no area.
fn with_both(points: &[Candidate], [u, v]: [usize; 2]) -> Option<Chosen> {
    let at = |k: usize| points[k].at;
    let area = |i: usize, j: usize| {
        let mut four = [u, v, i, j];
        four.sort_unstable();
        let [p, q, r, s] = four;
        let area = triangle(at(p), at(r), at(q)) + triangle(at(p), at(r), at(s));
        (area, four)
    };
    let others = || (0..points.len()).filter(|k| *k != u && *k != v);
    let mut most = 0.0;
    for i in others() {
        for j in others().filter(|j| *j > i) {
            most = larger(most, area(i, j).0);
        }
    }
    if most <= no_area(points) {
        return None;
    }
    let mut best = Best {
        points,
        enough: most * (1.0 - EQUAL),
        chosen: None,
    };
    for i in others() {
        for j in others().filter(|j| *j > i) {
            let (area, four) = area(i, j);
            best.take(area, four);
        }
    }
    best.chosen.map(|(_, four)| Chosen::of(&four))
}

/// The largest triangles over one side of a diagonal: of all corners, and of those that are deep.
#[derive(Clone, Copy)]
struct Side {
    any: f64,
    deep: f64,
}

impl Side {
    const NONE: Side = Side {
        any: f64::NEG_INFINITY,
        deep: f64::NEG_INFINITY,
    };

    #[inline]
    fn take(&mut self, [p, q]: [V2; 2], corners: &[Candidate], deep: f64) {
        for corner in corners {
            let area = triangle(p, q, corner.at);
            self.any = larger(self.any, area);
            if corner.gap <= deep {
                self.deep = larger(self.deep, area);
            }
        }
    }
}

/// With at least one whose gap is not above `deep`. `None` if there is no area.
fn with_a_deep_one(points: &[Candidate], deep: f64) -> Option<Chosen> {
    let count = points.len();
    let is_deep = |k: usize| points[k].gap <= deep;
    let sides = |i: usize, k: usize| {
        let ends = [points[i].at, points[k].at];
        let (mut one, mut other) = (Side::NONE, Side::NONE);
        one.take(ends, &points[i + 1..k], deep);
        other.take(ends, &points[k + 1..], deep);
        other.take(ends, &points[..i], deep);
        (one, other)
    };
    let area = |i: usize, k: usize, (one, other): (Side, Side)| {
        if is_deep(i) || is_deep(k) {
            one.any + other.any
        } else {
            larger(one.deep + other.any, one.any + other.deep)
        }
    };
    // The largest area over the diagonals from each corner, so that only few are looked at twice.
    let mut most_from = [0.0; MANY];
    for (i, most) in most_from.iter_mut().enumerate().take(count) {
        for k in i + 2..count {
            *most = larger(*most, area(i, k, sides(i, k)));
        }
    }
    let most = most_from.iter().fold(0.0, |most, area| larger(most, *area));
    if most <= no_area(points) {
        return None;
    }
    let mut best = Best {
        points,
        enough: most * (1.0 - EQUAL),
        chosen: None,
    };
    let from = (0..count).filter(|i| most_from[*i] >= most * (1.0 - EQUAL));
    for (i, k) in from.flat_map(|i| (i + 2..count).map(move |k| (i, k))) {
        let both = sides(i, k);
        if area(i, k, both) < best.enough {
            continue;
        }
        let (p, q) = (points[i].at, points[k].at);
        for j in i + 1..k {
            let one = triangle(p, q, points[j].at);
            if one + both.1.any < best.enough {
                continue;
            }
            for l in (k + 1..count).chain(0..i) {
                if [i, j, k, l].iter().any(|k| is_deep(*k)) {
                    best.take(one + triangle(p, q, points[l].at), [i, j, k, l]);
                }
            }
        }
    }
    best.chosen.map(|(_, four)| Chosen::of(&four))
}

/// Points that are all on one line: the deepest one, and the two ends.
fn on_a_line(points: &[Candidate], deepest: usize) -> Chosen {
    let farthest = |from: usize| {
        let mut best = (0.0, from);
        for (k, p) in points.iter().enumerate() {
            let far = far2(p.at, points[from].at);
            if far > best.0 {
                best = (far, k);
            }
        }
        best.1
    };
    let end = farthest(deepest);
    Chosen::of(&[deepest, end, farthest(end)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Rng;

    fn candidate(at: V2, gap: f64, id: u32) -> Candidate {
        Candidate {
            at,
            gap,
            id,
            made: Made::Incident(0),
        }
    }

    /// Of points given as places with gaps, those that stay, by their places in the list.
    fn kept(points: &[(f64, f64, f64)]) -> Vec<usize> {
        let all: Vec<Candidate> = points
            .iter()
            .enumerate()
            .map(|(k, (x, y, gap))| candidate([*x, *y], *gap, k as u32))
            .collect();
        let mut kept = reduce(&all).places().to_vec();
        kept.sort_unstable();
        kept
    }

    /// Every choice of four by the rule, the slow way: twice its area and its names.
    fn by_the_rule(points: &[Candidate]) -> [u32; 4] {
        let least = points.iter().map(|p| p.gap).fold(f64::INFINITY, f64_least);
        let deepest = (0..points.len())
            .filter(|k| points[*k].gap == least)
            .min_by_key(|k| points[*k].id)
            .expect("points");
        let ends = edge_that_lies(points, deepest);
        let mut all = Vec::new();
        for i in 0..points.len() {
            for j in i + 1..points.len() {
                for k in j + 1..points.len() {
                    for l in k + 1..points.len() {
                        let four = [i, j, k, l];
                        let fine = match ends {
                            Some(ends) => ends.iter().all(|end| four.contains(end)),
                            None => four.iter().any(|m| points[*m].gap <= least + AS_DEEP),
                        };
                        if fine {
                            let [p, q, r, s] = four.map(|m| points[m].at);
                            // The shoelace formula.
                            let area = [(p, q), (q, r), (r, s), (s, p)]
                                .map(|(u, v)| u[0] * v[1] - u[1] * v[0]);
                            let mut names = four.map(|m| points[m].id);
                            names.sort_unstable();
                            all.push((area.iter().sum::<f64>().abs(), names));
                        }
                    }
                }
            }
        }
        let most = all.iter().map(|(area, _)| *area).fold(0.0, larger);
        let best = all.iter().filter(|(area, _)| *area >= most * (1.0 - EQUAL));
        best.map(|(_, names)| *names).min().expect("a choice")
    }

    fn f64_least(a: f64, b: f64) -> f64 {
        if b < a { b } else { a }
    }

    #[test]
    fn the_choice_is_the_best_of_all_choices() {
        let mut rng = Rng(661);
        let (mut on_edges, mut ties) = (0, 0);
        for case in 0..6_000 {
            let count = 5 + rng.below(if case % 10 == 0 { 26 } else { 8 });
            // A convex polygon: places on an ellipse in the order of their angles. Regular ones have
            // choices that are equal.
            let regular = case % 3 == 0;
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
            let size = rng.size(0.01, 5.0);
            let wide = if regular {
                size
            } else {
                size * rng.size(0.05, 1.0)
            };
            let lean = [0.0, rng.size(1e-6, 0.1)][rng.below(2)];
            let turn = |angle: f64| {
                let (sin, cos) = phys_math::det::sin_cos(angle as f32);
                [f64::from(cos), f64::from(sin)]
            };
            let place = |angle: f64| {
                let [x, y] = turn(angle);
                [size * x, wide * y]
            };
            // It leans any way, or over one of its sides, so that it stands on that.
            let up = if rng.below(2) == 0 {
                turn(rng.range(0.0, core::f64::consts::TAU))
            } else {
                let k = rng.below(count);
                let (p, q) = (place(angles[k]), place(angles[(k + 1) % count]));
                let long = larger(far2(p, q).sqrt(), 1e-12);
                [(p[1] - q[1]) / long, (q[0] - p[0]) / long]
            };
            let mut names: Vec<u32> = (0..count as u32).collect();
            for k in (1..count).rev() {
                names.swap(k, rng.below(k + 1));
            }
            let points: Vec<Candidate> = angles
                .iter()
                .zip(&names)
                .map(|(angle, name)| {
                    let at = place(*angle);
                    candidate(at, lean * (at[0] * up[0] + at[1] * up[1]), *name)
                })
                .collect();
            let want = by_the_rule(&points);
            let names_of = |points: &[Candidate]| {
                let mut names: Vec<u32> = reduce(points)
                    .places()
                    .iter()
                    .map(|k| points[*k].id)
                    .collect();
                names.sort_unstable();
                names
            };
            assert_eq!(names_of(&points), want, "case {case}: {points:?}");
            // From wherever the list starts, and the other way round.
            let mut other = points.clone();
            other.rotate_left(rng.below(count));
            other.reverse();
            assert_eq!(names_of(&other), want, "case {case}, turned: {points:?}");
            let deepest = (0..count)
                .min_by(|i, j| {
                    let (p, q) = (&points[*i], &points[*j]);
                    p.gap.total_cmp(&q.gap).then(p.id.cmp(&q.id))
                })
                .expect("points");
            on_edges += usize::from(edge_that_lies(&points, deepest).is_some());
            ties += usize::from(regular && lean == 0.0);
        }
        println!("{on_edges} with an edge that lies, {ties} with equal choices");
        assert!(on_edges > 300 && ties > 300, "{on_edges}, {ties}");
    }

    #[test]
    fn both_ends_of_an_edge_that_lies_stay() {
        // An edge from (0, 0) to (1, 0) in metres, and three corners high up on the far side. The
        // largest area is that of the far ones with one end, or without the edge: both ends stay.
        let far = [(3.0, 2.0, 0.015), (0.5, 4.0, 0.018), (-2.0, 2.0, 0.015)];
        let with = |more: &[(f64, f64, f64)]| -> Vec<(f64, f64, f64)> {
            more.iter().chain(&far).copied().collect()
        };
        let ends = |points: &[(f64, f64, f64)], two: [usize; 2]| {
            let kept = kept(points);
            assert!(
                kept.len() == 4 && two.iter().all(|k| kept.contains(k)),
                "{kept:?}"
            );
        };
        ends(&with(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0)]), [0, 1]);
        // It rises by a twentieth of a degree.
        ends(&with(&[(0.0, 0.0, 0.0), (1.0, 0.0, 8.7e-4)]), [0, 1]);
        // The deepest place is in the middle: that is no reason to give up an end.
        ends(
            &with(&[(0.0, 0.0, 2e-5), (0.5, 0.0, 0.0), (1.0, 0.0, 2e-5)]),
            [0, 2],
        );
        // A corner cut off right beside an end: a level point 1 mm beside the line, but 10 degrees up
        // the side of the shape. It makes no face of the edge, and is not the end: it is not as deep.
        ends(
            &with(&[(0.0, 0.0, 0.0), (0.999, 0.0, 0.0), (1.0, 0.001, 1.8e-4)]),
            [0, 1],
        );
    }

    #[test]
    fn what_is_no_edge_does_not_take_two_of_the_four() {
        // Two level corners 5 thousandths of a millimetre apart, and four more: one of the two is
        // enough, and all the area stays.
        let two = [
            (0.0, 0.0, 0.0),
            (5e-6, 0.0, 0.0),
            (0.03, 0.0, 0.005),
            (0.03, 0.03, 0.007),
            (0.0, 0.03, 0.005),
        ];
        let stay = kept(&two);
        assert_eq!(stay.len(), 4);
        assert!(stay.ends_with(&[2, 3, 4]), "{stay:?}");
        // A strip 3 mm wide that lies flat is a face, not an edge: the four corners of its long sides
        // cover more than its two tips would leave.
        let strip = [
            (0.0, 0.0015, 0.0),
            (0.1, 0.0, 0.0),
            (0.9, 0.0, 0.0),
            (1.0, 0.0015, 0.0),
            (0.9, 0.003, 0.0),
            (0.1, 0.003, 0.0),
        ];
        assert_eq!(kept(&strip), [1, 2, 4, 5]);
    }

    #[test]
    fn a_line_of_points_keeps_its_ends_and_the_deepest() {
        let line: Vec<(f64, f64, f64)> = [0.0, 1.0, 2.0, 3.0, 4.0]
            .iter()
            .map(|x| (*x, 0.5 * x, 0.01 + 0.003 * (x - 1.0) * (x - 1.0)))
            .collect();
        assert_eq!(kept(&line), [0, 1, 4]);
        // Four or fewer are all kept.
        assert_eq!(kept(&line[..4]), [0, 1, 2, 3]);
        assert_eq!(kept(&line[..1]), [0]);
    }
}
