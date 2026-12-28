//! Unit tests of what goes in and out of the narrow-phase. The methods inside have their own, each in
//! its file.

use super::oracle::{contact_is_right, pair};
use super::*;
use crate::testing::{Rng, Two, cube};
use crate::vector::{V3, ZERO};
use phys_math::Quat;

fn moved(two: &Two, by: V3) -> Posed {
    let mut b = two.b;
    for (x, d) in b.frame.origin.iter_mut().zip(by) {
        *x += d;
    }
    b
}

#[test]
fn numbers_that_are_none_are_refused_and_counted_once() {
    let mut rng = Rng(601);
    for kinds in (0..16).map(|k| [k % 4, k / 4]) {
        let two = rng.two(kinds, [1.0, 0.5], 0.3, ZERO);
        let ask = |a: &Posed, b: &Posed| {
            let mut hits = LimitHits::default();
            let said = distance(a, b, &two.hulls, &mut hits);
            (said.map(|_| ()), hits.bad_input)
        };
        let far = moved(&two, [0.0, 5.0, 0.0]);
        assert_eq!(ask(&two.a, &far), (Ok(()), 0));
        let refused = (Err(PairError::BadInput), 1);

        let turn = |x: f32, y: f32, z: f32, w: f32| Frame::new(Vec3::ZERO, Quat { x, y, z, w });
        let mut frames = vec![turn(0.0, 0.0, 0.0, 0.0), turn(0.0, f32::NAN, 0.0, 1.0)];
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for k in 0..3 {
                let mut frame = two.a.frame;
                frame.origin[k] = x;
                frames.push(frame);
            }
        }
        for frame in frames {
            let bad = |good: &Posed| Posed { frame, ..*good };
            assert_eq!(ask(&bad(&two.a), &far), refused, "{frame:?}");
            assert_eq!(ask(&two.a, &bad(&two.b)), refused, "{frame:?}");
        }
        let geometry = Geometry::Sphere { radius: -1.0 };
        assert_eq!(ask(&Posed { geometry, ..two.a }, &far), refused);
        assert_eq!(ask(&two.a, &Posed { geometry, ..far }), refused);

        // As far apart as an `f32` can say, and farther.
        let most = f64::from(f32::MAX);
        assert_eq!(ask(&two.a, &moved(&two, [0.0, 0.9 * most, 0.0])).1, 0);
        assert_eq!(ask(&two.a, &moved(&two, [most, most, 0.0])), refused);

        // A motion of a cast, and with it the reach: 0.9 of the most, and 0.2 more.
        let throw = |x: f32| {
            let mut hits = LimitHits::default();
            let beyond = moved(&two, [0.0, 0.9 * most, 0.0]);
            let said = cast(
                &two.a,
                Vec3::new(x, 0.0, 0.0),
                &beyond,
                &two.hulls,
                &mut hits,
            );
            (said.map(|_| ()), hits.bad_input)
        };
        assert_eq!(throw(1.0), (Ok(()), 0));
        for x in [f32::NAN, f32::INFINITY, 0.2 * f32::MAX] {
            assert_eq!(throw(x), refused, "{x}");
        }

        // The numbers come before the asset.
        let geometry = Geometry::Hull { slot: 1_000 };
        let mut lost = Posed { geometry, ..two.a };
        assert_eq!(ask(&lost, &far), (Err(PairError::NoAsset), 0));
        lost.frame.origin[1] = f64::NAN;
        assert_eq!(ask(&lost, &far), refused);
    }
}

/// By what it says it is: moved by the depth along the normal the shapes only touch, and no shorter
/// move in any direction gets them apart.
#[test]
fn the_depth_is_the_shortest_way_out() {
    let mut rng = Rng(603);
    let mut overlapping = 0;
    for case in 0..16 * 150 {
        let kinds = [case % 4, case / 4 % 4];
        let two = rng.two(kinds, [1.0, 0.6], [0.3, 0.05][case % 2], ZERO);
        // One time in five the two centres are at one place, and axes cross.
        let way = rng.unit().map(|x| x * [0.0, 0.1, 0.4, 0.8, 1.2][case % 5]);
        let b = moved(&two, way);
        let at = format!("case {case}, {kinds:?}: {two:?}, moved by {way:?}");
        let mut hits = LimitHits::default();
        let gap = |b: &Posed| {
            let mut hits = LimitHits::default();
            let found = distance(&two.a, b, &two.hulls, &mut hits).expect("numbers");
            (found.status, f64::from(found.distance))
        };
        let found = penetration(&two.a, &b, &two.hulls, &mut hits).expect("numbers");
        let Some(found) = found else {
            assert_eq!(gap(&b).0, DistanceStatus::Separated, "{at}");
            continue;
        };
        overlapping += 1;
        assert_eq!(gap(&b).0, DistanceStatus::Overlapping, "{at}");
        assert!(!found.limit_hit && hits == LimitHits::default(), "{at}");
        let (depth, n) = (f64::from(found.depth), crate::vector::wide(found.normal));
        let by = |n: V3, far: f64| gap(&moved(&two, [0, 1, 2].map(|k| way[k] + n[k] * far)));
        // The depth and the normal are rounded to `f32`.
        let (_, left) = by(n, depth + 1e-6);
        assert!(left < 3e-6, "{at}: {left} too far with {found:?}");
        assert_eq!(by(n, depth + 1e-6).0, DistanceStatus::Separated, "{at}");
        for _ in 0..20 {
            let (status, left) = by(rng.unit(), 0.99 * depth);
            assert_eq!(
                status,
                DistanceStatus::Overlapping,
                "{at}: {left}, {found:?}"
            );
        }
    }
    assert!(overlapping > 1_200, "{overlapping}");
}

/// A shape whose sizes have nothing to do with each other: up to a million times as long as thick, and
/// one in eight with a size that is nothing next to a rounding of the others.
fn out_of_proportion(rng: &mut Rng, kind: usize, hulls: &mut Vec<HullAsset>) -> Geometry {
    let long = rng.size(1e-3, 10.0);
    let mut size = || match rng.below(16) {
        0 => rng.size(1e-44, 1e-20) as f32,
        1..=5 => (long * rng.size(1e-6, 1e-2)) as f32,
        _ => long as f32,
    };
    let half = Vec3::new(size(), size(), size());
    match kind {
        0 => Geometry::Sphere { radius: half.x },
        1 => Geometry::Capsule {
            half_height: half.x,
            radius: half.y,
        },
        2 => Geometry::Box { half_extents: half },
        _ => {
            let corners: Vec<Vec3> = cube()
                .iter()
                .map(|p| {
                    let [x, y, z] = p.map(|x| x as f32);
                    Vec3::new(x * half.x, y * half.y, z * half.z)
                })
                .collect();
            hulls.push(HullAsset::build(&corners).expect("a hull"));
            Geometry::Hull {
                slot: hulls.len() as u32 - 1,
            }
        }
    }
}

/// Of what nobody would build on purpose the points are on both shapes all the same.
#[test]
fn the_points_of_shapes_out_of_all_proportion_are_on_them() {
    let mut rng = Rng(604);
    let mut counts = [[0usize; 5]; 16];
    for case in 0..16 * 5_000 {
        let kinds = [case % 4, case / 4 % 4];
        let mut two = rng.two([0, 0], [1.0, 1.0], 1.0, ZERO);
        two.a.geometry = out_of_proportion(&mut rng, kinds[0], &mut two.hulls);
        two.b.geometry = out_of_proportion(&mut rng, kinds[1], &mut two.hulls);
        let way = rng.unit();
        let there = pair(&two);
        let far = if rng.below(2) == 0 {
            rng.range(0.0, 0.7) * (there.a.reach + there.b.reach)
        } else {
            there.overlap(way) + there.a.radius + there.b.radius + rng.range(-0.01, 0.04)
        };
        two.b.frame.origin = two.a.frame.turn(scaled(way, far));

        let mut hits = LimitHits::default();
        let (a, b, hulls) = (&two.a, &two.b, &two.hulls);
        let gap = match penetration(a, b, hulls, &mut hits).expect("numbers") {
            Some(found) => -f64::from(found.depth),
            None => {
                let found = distance(a, b, hulls, &mut hits);
                found.expect("numbers").distance.into()
            }
        };
        let margin = 0.02;
        let found = contact(a, b, margin, hulls, &mut hits).expect("numbers");
        assert_eq!((hits.distance, found.limit_hit), (0, false), "{two:?}");
        // What the preference for a face may cost (`MATH.md` 6.4), and what a face may be off by: a
        // millionth of a metre at its sides (6.5), and the rounding of a hull's corners.
        let room = 1.1e-4 + 0.05 * larger(-gap, 0.0);
        let flat = 1e-6 + 1e-6 * pair(&two).size;
        if let Err(wrong) = contact_is_right(&two, margin, gap, &found, (room, flat)) {
            panic!("case {case}, {kinds:?}: {wrong}\n{found:?}\n{two:?}");
        }
        counts[case % 16][found.count as usize] += 1;
    }
    println!("contacts by kinds and number of points: {counts:?}");
    for count in counts {
        let contacts: usize = count[1..].iter().sum();
        assert!(count[0] > 500 && contacts > 1_500, "{count:?}");
    }
}

/// `contact` leaves as soon as one direction proves that the gap is larger than the margin. What it gives
/// is, bit for bit, what the search gives that is never allowed to leave; and where it leaves, that search
/// has no point either.
#[test]
fn leaving_early_changes_no_contact() {
    let mut rng = Rng(605);
    let mut with_points = [0; 16];
    let (mut by_the_balls, mut without) = (0, 0);
    for case in 0..16 * 4_000 {
        let kinds = [case % 4, case / 4 % 4];
        let thin = [0.3, 0.02][rng.below(2)];
        let mut two = rng.two(kinds, [1.0, 0.6], thin, ZERO);
        let way = rng.unit();
        let margin = [0.02, 0.0, rng.range(0.0, 0.2)][rng.below(3)];
        let apart = match rng.below(4) {
            // At the margin, to a rounding or to a little more.
            0 => margin + rng.range(-1.0, 1.0) * [1e-15, 1e-9, 1e-7, 1e-3][rng.below(4)],
            1 => margin * rng.range(0.0, 1.0),
            2 => -rng.range(0.0, 0.3),
            _ => rng.range(0.0, 1.5),
        };
        let there = pair(&two);
        let far = there.overlap(way) + there.a.radius + there.b.radius + apart;
        two.b = moved(&two, two.a.frame.turn(scaled(way, far)));

        let mut hits = LimitHits::default();
        let got = contact(&two.a, &two.b, margin, &two.hulls, &mut hits).expect("numbers");
        let mut all_the_way = LimitHits::default();
        let there = pair(&two);
        let want = manifold(&there, margin, f64::INFINITY, &mut all_the_way);
        let at = || format!("case {case}, {kinds:?}, margin {margin}: {got:?}\n{want:?}\n{two:?}");
        assert_eq!((hits, got.limit_hit), (all_the_way, false), "{}", at());
        assert_eq!(got.count as usize, want.spots().len(), "{}", at());
        for (point, spot) in got.points.iter().zip(want.spots()) {
            let bits = |p: Vec3| [p.x, p.y, p.z].map(f32::to_bits);
            assert_eq!(bits(point.on_a), bits(narrow(spot.on_a)), "{}", at());
            assert_eq!(bits(point.on_b), bits(narrow(spot.on_b)), "{}", at());
            let gap = spot.gap as f32;
            assert_eq!(point.separation.to_bits(), gap.to_bits(), "{}", at());
            assert_eq!(point.feature, spot.id, "{}", at());
        }
        if want.spots().is_empty() {
            assert_eq!(got.normal, Vec3::ZERO, "{}", at());
            let checked =
                Checked::new(&two.a, &two.b, 0.0, &two.hulls, &mut hits).expect("numbers");
            without += 1;
            by_the_balls += usize::from(checked.between_the_balls() > margin);
        } else {
            assert_eq!(
                got.normal,
                narrow(two.a.frame.turn(want.normal)),
                "{}",
                at()
            );
            with_points[case % 16] += 1;
        }
    }
    println!("{with_points:?} with points; {without} without, {by_the_balls} of them by the balls");
    assert!(with_points.iter().all(|count| *count > 500));
    assert!(without > 40_000 && by_the_balls > 10_000);
}

#[test]
fn a_capsule_with_no_cylinder_is_the_sphere() {
    let mut rng = Rng(602);
    for case in 0..2_000 {
        let two = rng.two([0, case % 4], [1.0, 0.7], 0.3, ZERO);
        let far = rng.range(0.0, 3.0);
        let way = rng.unit().map(|x| x * far);
        let b = moved(&two, way);
        // Towards the other one, or past it.
        let motion = narrow(crate::vector::add(way, rng.unit()));
        let Geometry::Sphere { radius } = two.a.geometry else {
            panic!("the first is a sphere")
        };
        for half_height in [0.0, -0.0] {
            let capsule = Posed {
                geometry: Geometry::Capsule {
                    half_height,
                    radius,
                },
                ..two.a
            };
            for swap in [false, true] {
                let ask = |a: &Posed| {
                    let mut hits = LimitHits::default();
                    let (a, b) = if swap { (&b, a) } else { (a, &b) };
                    (
                        distance(a, b, &two.hulls, &mut hits),
                        penetration(a, b, &two.hulls, &mut hits),
                        contact(a, b, 0.3, &two.hulls, &mut hits),
                        cast(a, motion, b, &two.hulls, &mut hits),
                        hits,
                    )
                };
                assert_eq!(ask(&capsule), ask(&two.a));
            }
        }
    }
}
