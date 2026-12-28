//! Unit tests of what goes in and out of the narrow-phase. The methods inside have their own, each in
//! its file.

use super::*;
use crate::testing::{Rng, Two};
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

#[test]
fn a_capsule_with_no_cylinder_is_the_sphere() {
    let mut rng = Rng(602);
    for case in 0..2_000 {
        let two = rng.two([0, case % 4], [1.0, 0.7], 0.3, ZERO);
        let far = rng.range(0.0, 3.0);
        let b = moved(&two, rng.unit().map(|x| x * far));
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
                        hits,
                    )
                };
                assert_eq!(ask(&capsule), ask(&two.a));
            }
        }
    }
}
