//! Where a shape that moves on a straight line without turning first touches another one: conservative
//! advancement (`docs/spec/MATH.md` 14).
//!
//! **Why it is never late.** At each time the closest points of the two shapes give a direction and a
//! gap, and two planes square to that direction part the shapes by that gap. The shapes cannot touch
//! before the motion has used it up, so the time may go on by just that much.
//!
//! **When it is a hit.** Not when the gap is small: how many rounds that takes grows with the size of the
//! shapes. It is one when a second look proves that the touch is at most [`CAST_LEFT`] of the motion away.
//! The rounds that are left then go nearer to it, for the direction in which the shapes meet.

use super::closest::{Ended, closest};
use super::cores::{Cores, cores};
use super::pair::{Pair, TOUCH};
use super::{CAST_LEFT, CastStatus, LimitHits, TOI_MAX_ITER};
use crate::vector::{V3, along, dot, length, scaled};

/// The end of a cast. Everything is in the axes of the moving shape.
#[derive(Clone, Copy, Debug)]
pub(super) struct Touch {
    pub(super) status: CastStatus,
    /// The part of the motion up to which the shapes do not touch.
    pub(super) part: f64,
    /// Towards the other shape, of length 1. The last direction that was looked at; for a miss it says
    /// nothing.
    pub(super) normal: V3,
    pub(super) rounds: u32,
}

/// Two shapes at one time of the motion.
#[derive(Clone, Copy, Debug)]
enum Look {
    Touching,
    /// Two planes square to `normal` part them by `gap`.
    Apart {
        gap: f64,
        normal: V3,
    },
    /// The distance search stopped at its limit, and what it has proves nothing.
    Unknown,
}

/// The pair when the first shape has gone this part of its motion.
pub(super) fn at<'a>(pair: &Pair<'a>, motion: V3, part: f64) -> Pair<'a> {
    let mut there = *pair;
    there.between.shift = along(pair.between.shift, motion, -part);
    there.size = length(there.between.shift) + pair.a.reach + pair.b.reach;
    there
}

fn look(pair: &Pair, hits: &mut LimitHits) -> Look {
    let found = closest(pair, hits);
    let radii = pair.a.radius + pair.b.radius;
    // A search that stopped at its limit gives two points of the shapes: the distance is no larger, so
    // this holds for it too.
    if found.ended == Ended::Touching || found.distance - radii <= TOUCH * pair.size {
        return Look::Touching;
    }
    let normal = scaled(found.from_b, -1.0 / found.distance);
    if found.ended == Ended::Apart {
        let gap = found.distance - radii;
        return Look::Apart { gap, normal };
    }
    // But it may be smaller, and a step by too much would go past the touch. What the farthest corners
    // along this direction say is certain, whatever the search did.
    let gap = -pair.overlap(normal) - radii;
    if gap > 0.0 {
        Look::Apart { gap, normal }
    } else {
        Look::Unknown
    }
}

/// `motion` is that of the first shape, in its own axes.
pub(super) fn first_touch(pair: &Pair, motion: V3, hits: &mut LimitHits) -> Touch {
    let mut part = 0.0;
    let mut last = None;
    // Whether a second look has proved that they touch, at most `CAST_LEFT` after a time that was looked
    // at. The rounds that are left then only come nearer. What is nearest before the touch need not be what
    // touches: of two needles it can be two edges, and a little later a corner and a face. So the direction
    // of the round with the proof can be degrees off.
    let mut proven = false;
    for round in 1..=TOI_MAX_ITER {
        let end = |status, part, normal| Touch {
            status,
            part,
            normal,
            rounds: round,
        };
        let (gap, normal) = match look(&at(pair, motion, part), hits) {
            Look::Apart { gap, normal } => (gap, normal),
            Look::Unknown if !proven => {
                hits.cast += 1;
                let normal = last.unwrap_or_else(|| way_out(pair, hits));
                return end(CastStatus::IterationLimit, part, normal);
            }
            Look::Touching | Look::Unknown => {
                // The planes of the round before have come together here, so its direction parts the
                // shapes at the touch. Without such a round they touch or overlap from the start.
                let normal = last.unwrap_or_else(|| way_out(pair, hits));
                return end(CastStatus::Hit, part, normal);
            }
        };
        let closing = dot(motion, normal);
        let left = gap / closing;
        // They do not come nearer, now or later (this is also a motion of length zero), or not in time.
        if closing <= 0.0 || part + left > 1.0 {
            return match last {
                // It is rounding that says so, after the proof.
                Some(normal) if proven => end(CastStatus::Hit, part, normal),
                _ => end(CastStatus::Miss, 1.0, normal),
            };
        }
        if !proven && left <= CAST_LEFT {
            let next = if part + CAST_LEFT < 1.0 {
                part + CAST_LEFT
            } else {
                1.0
            };
            proven = matches!(look(&at(pair, motion, next), hits), Look::Touching);
        }
        part += left;
        last = Some(normal);
    }
    let status = if proven {
        CastStatus::Hit
    } else {
        hits.cast += 1;
        CastStatus::IterationLimit
    };
    Touch {
        status,
        part,
        normal: last.unwrap_or_else(|| way_out(pair, hits)),
        rounds: TOI_MAX_ITER,
    }
}

/// The direction of the least depth where the motion begins, as `penetration` gives it.
fn way_out(pair: &Pair, hits: &mut LimitHits) -> V3 {
    match cores(pair, hits) {
        Cores::Apart(found) => scaled(found.from_b, -1.0 / found.distance),
        Cores::Meet(axes) => axes.least().normal,
    }
}

/// As an `f32` that is not above it.
pub(super) fn rounded_down(part: f64) -> f32 {
    let near = part as f32;
    if f64::from(near) > part {
        near.next_down()
    } else {
        near
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bounds::Frame;
    use crate::narrow::oracle::pair;
    use crate::narrow::{Cast, Posed, cast, distance, penetration};
    use crate::shape::Geometry;
    use crate::testing::{KINDS, Rng, Two};
    use crate::vector::{ZERO, add, cross, narrow, sub, wide};
    use phys_math::{Quat, Vec3};

    fn ask(two: &Two, motion: Vec3) -> (Cast, LimitHits) {
        let mut hits = LimitHits::default();
        let found = cast(&two.a, motion, &two.b, &two.hulls, &mut hits).expect("numbers");
        assert_eq!(
            hits.cast,
            u64::from(found.status == CastStatus::IterationLimit)
        );
        assert!((1..=TOI_MAX_ITER).contains(&found.iterations));
        (found, hits)
    }

    /// The gap of the surfaces when A has gone this part of its way; 0 if they touch.
    fn gap(two: &Two, motion: Vec3, part: f64) -> f64 {
        let own = two.a.frame.turn_back(wide(motion));
        let there = pair(two);
        let there = at(&there, own, part);
        let found = closest(&there, &mut LimitHits::default());
        assert_ne!(found.ended, Ended::AtTheLimit);
        let gap = found.distance - there.a.radius - there.b.radius;
        if found.ended == Ended::Touching || gap < 0.0 {
            0.0
        } else {
            gap
        }
    }

    /// The least gap between two times. The gap is convex in the time, so it is looked for from both
    /// ends.
    fn least_gap(two: &Two, motion: Vec3, mut from: f64, mut to: f64) -> f64 {
        for _ in 0..60 {
            let third = (to - from) / 3.0;
            let (u, v) = (from + third, to - third);
            let (at_u, at_v) = (gap(two, motion, u), gap(two, motion, v));
            if at_u == 0.0 || at_v == 0.0 {
                return 0.0;
            }
            if at_u < at_v {
                to = v;
            } else {
                from = u;
            }
        }
        gap(two, motion, 0.5 * (from + to))
    }

    /// Two shapes of these kinds and a motion that brings them together near a time between 0 and
    /// 1.4, or past each other.
    fn thrown(rng: &mut Rng, kinds: [usize; 2]) -> (Two, Vec3) {
        let sizes = [0, 1].map(|_| rng.size(0.02, 5.0));
        let mut two = rng.two(kinds, sizes, 0.02, ZERO);
        let length = rng.size(0.01, 100.0);
        let way = rng.unit();
        let motion = narrow(scaled(way, length));
        // Beside the line from middle to middle, by up to the size of both.
        let beside = scaled(
            cross(way, rng.unit()),
            rng.range(0.0, 0.5) * (sizes[0] + sizes[1]),
        );
        let meet = scaled(wide(motion), rng.range(-0.1, 1.3));
        two.b.frame.origin = add(meet, beside);
        (two, motion)
    }

    #[test]
    fn a_hit_is_never_late_and_at_most_a_hundred_thousandth_early() {
        let mut rng = Rng(701);
        let mut counts = [[0usize; 3]; 16];
        let mut most = 0;
        for case in 0..16 * 1_500 {
            let number = case % 16;
            let kinds = [number / 4, number % 4];
            let (two, motion) = thrown(&mut rng, kinds);
            let (found, hits) = ask(&two, motion);
            let at = || format!("case {case}, {kinds:?}: {found:?}\n{motion:?}\n{two:?}");
            assert_eq!(hits.distance, 0, "{}", at());
            most = most.max(found.iterations);
            // `f64` in the gap, and 1e-12 of the size is a touch.
            let small = 4e-12 * (pair(&two).size + length(wide(motion)));
            let part = f64::from(found.fraction);
            match found.status {
                CastStatus::Hit if gap(&two, motion, 0.0) == 0.0 => {
                    counts[number][0] += 1;
                    assert_eq!(found.fraction, 0.0, "{}", at());
                    let mut hits = LimitHits::default();
                    let out = penetration(&two.a, &two.b, &two.hulls, &mut hits);
                    let out = out.expect("numbers").expect("they touch");
                    assert_eq!(found.normal, out.normal, "{}", at());
                }
                CastStatus::Hit => {
                    counts[number][1] += 1;
                    // Not late: apart until just before.
                    let before = part - 1e-7;
                    assert!(before < 0.0 || gap(&two, motion, before) > 0.0, "{}", at());
                    // Not early: they touch in what is left.
                    let step = f64::from(f32::EPSILON);
                    let end = part + CAST_LEFT + step;
                    let end = if end < 1.0 { end } else { 1.0 };
                    assert!(least_gap(&two, motion, part, end) <= small, "{}", at());
                    // The planes square to the normal part them there.
                    let normal = two.a.frame.turn_back(wide(found.normal));
                    let own = two.a.frame.turn_back(wide(motion));
                    let there = super::at(&pair(&two), own, part);
                    let deep = there.overlap(normal) + there.a.radius + there.b.radius;
                    assert!(deep <= small + 4e-7 * there.size, "{deep}: {}", at());
                }
                CastStatus::Miss => {
                    counts[number][2] += 1;
                    assert_eq!((found.fraction, found.normal), (1.0, Vec3::ZERO));
                    assert!(least_gap(&two, motion, 0.0, 1.0) > 0.0, "{}", at());
                }
                CastStatus::IterationLimit => panic!("the limit: {}", at()),
            }
        }
        println!("[at the start, hits, misses]: {counts:?}; at most {most} rounds");
        for (number, count) in counts.iter().enumerate() {
            let kinds = [KINDS[number / 4], KINDS[number % 4]];
            assert!(count[1] > 300 && count[2] > 300, "{kinds:?}: {count:?}");
        }
    }

    /// The time at which the shapes first touch, if they do between two times: the gap is convex, so
    /// thirds find a time at which they do, and halves the first one. This asks the distance only.
    fn touch_between(two: &Two, motion: Vec3, from: f64, to: f64) -> Option<f64> {
        let (mut low, mut high) = (from, to);
        let mut meet = None;
        for _ in 0..60 {
            let third = (high - low) / 3.0;
            let (u, v) = (low + third, high - third);
            let (at_u, at_v) = (gap(two, motion, u), gap(two, motion, v));
            if at_u == 0.0 || at_v == 0.0 {
                meet = Some(if at_u == 0.0 { u } else { v });
                break;
            }
            if at_u < at_v {
                high = v;
            } else {
                low = u;
            }
        }
        let (mut apart, mut meet) = (from, meet?);
        for _ in 0..60 {
            let half = 0.5 * (apart + meet);
            if gap(two, motion, half) == 0.0 {
                meet = half;
            } else {
                apart = half;
            }
        }
        Some(apart)
    }

    /// The normal of a hit is the direction in which the shapes meet, and not one from a little before:
    /// at the first touch two planes square to it have the shapes on their two sides. Any direction with
    /// that is right, and a wrong one lets them overlap, by its angle times the size of what meets there.
    /// Needles and plates too: what is nearest at a hundred thousandth of the motion before the touch need
    /// not be what touches (seed 40 of `p06_casts`).
    #[test]
    fn the_normal_parts_the_shapes_at_the_touch() {
        let mut rng = Rng(705);
        let mut counts = [0usize; 16];
        let mut worst = [0.0_f64; 16];
        for case in 0..16 * 1_500 {
            let number = case % 16;
            let kinds = [number / 4, number % 4];
            let (mut two, motion) = thrown(&mut rng, kinds);
            if case % 3 == 0 {
                // Small and thin things on a long way.
                for shape in [&mut two.a, &mut two.b] {
                    match &mut shape.geometry {
                        Geometry::Box { half_extents: h } => {
                            h.y = 0.02 * h.x;
                            h.z = 0.02 * h.x;
                        }
                        Geometry::Capsule {
                            half_height: h,
                            radius: r,
                        } => *r = 0.02 * *h,
                        _ => {}
                    }
                }
            }
            if gap(&two, motion, 0.0) == 0.0 {
                continue;
            }
            let own = two.a.frame.turn_back(wide(motion));
            let there = pair(&two);
            let mut hits = LimitHits::default();
            let found = first_touch(&there, own, &mut hits);
            if found.status != CastStatus::Hit {
                continue;
            }
            let end = found.part + 1.1 * CAST_LEFT;
            let touch = touch_between(&two, motion, found.part, end);
            let when = touch.unwrap_or(found.part);
            let there = at(&there, own, when);
            let deep = there.overlap(found.normal) + there.a.radius + there.b.radius;
            let share = deep / (there.size + length(own));
            assert!(
                share <= 1e-11,
                "case {case}, {kinds:?}: {deep} m deep, {share}: {found:?}, touch {when}\n{two:?}"
            );
            counts[number] += 1;
            if share > worst[number] {
                worst[number] = share;
            }
        }
        println!("hits: {counts:?}, deepest: {worst:?}");
        assert!(counts.iter().all(|n| *n > 300), "{counts:?}");
    }

    fn posed(geometry: Geometry, [x, y, z]: [f32; 3]) -> Posed {
        let none = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };
        Posed {
            geometry,
            frame: Frame::new(Vec3::new(x, y, z), none),
        }
    }

    fn both(a: Posed, b: Posed) -> Two {
        Two {
            a,
            b,
            hulls: Vec::new(),
        }
    }

    #[test]
    fn casts_that_can_be_worked_out_by_hand() {
        let ball = |radius: f32| Geometry::Sphere { radius };
        let cube = Geometry::Box {
            half_extents: Vec3::new(0.5, 0.5, 0.5),
        };
        let assert_hit = |two: &Two, motion: Vec3, part: f64, normal: V3| {
            let (found, hits) = ask(two, motion);
            assert_eq!(found.status, CastStatus::Hit, "{found:?}");
            let early = part - f64::from(found.fraction);
            assert!((-1e-9..=1.1e-5).contains(&early), "{found:?}, not {part}");
            assert!(length(sub(wide(found.normal), normal)) < 1e-5, "{found:?}");
            assert_eq!(hits, LimitHits::default());
        };
        let x = [1.0, 0.0, 0.0];
        // Two balls head on: 10 m between the middles, 8.5 m to go.
        let two = both(
            posed(ball(1.0), [0.0; 3]),
            posed(ball(0.5), [10.0, 0.0, 0.0]),
        );
        assert_hit(&two, Vec3::new(20.0, 0.0, 0.0), 0.425, x);
        // One passes the other at 0.9 m of the 1.5 m of both radii: they touch when the way left is
        // 1.2 m, and the normal is (1.2, 0.9) / 1.5.
        let two = both(
            posed(ball(1.0), [0.0; 3]),
            posed(ball(0.5), [10.0, 0.9, 0.0]),
        );
        assert_hit(&two, Vec3::new(20.0, 0.0, 0.0), 0.44, [0.8, 0.6, 0.0]);
        // A cube onto a cube, face on face, 100 m.
        let two = both(posed(cube, [0.0; 3]), posed(cube, [51.0, 0.25, -0.25]));
        assert_hit(&two, Vec3::new(100.0, 0.0, 0.0), 0.5, x);
        // It is there at the end of the motion, and a little short of it.
        assert_hit(&two, Vec3::new(50.5, 0.0, 0.0), 50.0 / 50.5, x);
        assert_eq!(
            ask(&two, Vec3::new(49.5, 0.0, 0.0)).0.status,
            CastStatus::Miss
        );
        // Away, and past it.
        assert_eq!(
            ask(&two, Vec3::new(-50.0, 0.0, 0.0)).0.status,
            CastStatus::Miss
        );
        assert_eq!(
            ask(&two, Vec3::new(100.0, 9.0, 0.0)).0.status,
            CastStatus::Miss
        );
    }

    #[test]
    fn a_motion_of_no_length_and_one_that_begins_in_the_other_shape() {
        let mut rng = Rng(702);
        let mut counts = [0usize; 2];
        for case in 0..3_200 {
            let kinds = [case / 4 % 4, case % 4];
            let (mut two, motion) = thrown(&mut rng, kinds);
            two.b.frame.origin = scaled(two.b.frame.origin, rng.range(0.0, 0.2));
            let mut hits = LimitHits::default();
            let near = distance(&two.a, &two.b, &two.hulls, &mut hits).expect("numbers");
            let touching = near.distance == 0.0;
            counts[usize::from(touching)] += 1;
            for still in [Vec3::ZERO, Vec3::new(-0.0, 0.0, -0.0)] {
                let (found, _) = ask(&two, still);
                let (status, fraction) = if touching {
                    (CastStatus::Hit, 0.0)
                } else {
                    (CastStatus::Miss, 1.0)
                };
                assert_eq!(
                    (found.status, found.fraction),
                    (status, fraction),
                    "{two:?}"
                );
            }
            if touching {
                let (found, _) = ask(&two, motion);
                assert_eq!((found.status, found.fraction), (CastStatus::Hit, 0.0));
            }
        }
        assert!(counts.iter().all(|n| *n > 500), "{counts:?}");
    }

    /// A ball that touches the other in one point as it goes by, half the way. Whatever is said, it is no
    /// miss and not after the touch.
    #[test]
    fn a_tangent_is_no_miss_that_nobody_proved() {
        let mut rng = Rng(703);
        let mut at_the_limit = 0;
        for _ in 0..4_000 {
            // Numbers with few digits, so that the touch is exact.
            let mut whole = |most: usize| (1 + rng.below(most)) as f32 / 64.0;
            let (r, s, half) = (whole(256), whole(256), whole(4_096));
            let ball = |radius: f32| Geometry::Sphere { radius };
            let two = both(posed(ball(r), [0.0; 3]), posed(ball(s), [half, r + s, 0.0]));
            let (found, _) = ask(&two, Vec3::new(2.0 * half, 0.0, 0.0));
            assert_ne!(found.status, CastStatus::Miss, "{two:?}");
            assert!(found.fraction <= 0.5, "{found:?}, {two:?}");
            at_the_limit += usize::from(found.status == CastStatus::IterationLimit);
        }
        println!("{at_the_limit} of 4,000 tangents stop at the limit");
    }

    #[test]
    fn a_part_is_rounded_down() {
        let mut rng = Rng(704);
        for _ in 0..10_000 {
            let part = rng.range(0.0, 1.0);
            let down = rounded_down(part);
            assert!(f64::from(down) <= part && f64::from(down.next_up()) > part);
        }
        assert_eq!((rounded_down(0.0), rounded_down(1.0)), (0.0, 1.0));
    }
}
