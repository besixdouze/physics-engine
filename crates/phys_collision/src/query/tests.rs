//! Unit tests of the queries of one shape. Nothing here is compared with the code's own
//! answer: distances are checked by the condition a nearest point must fulfil, separations
//! by how the pair was built.

use super::*;
use phys_math::Quat;

/// SplitMix64 (Steele, Lea and Flood 2014): a fixed sequence for a fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }

    fn vec(&mut self, size: f64) -> V3 {
        [
            self.range(-size, size),
            self.range(-size, size),
            self.range(-size, size),
        ]
    }

    fn unit(&mut self) -> V3 {
        loop {
            let v = self.vec(1.0);
            let size = length(v);
            if size > 0.1 && size <= 1.0 {
                return v.map(|x| x / size);
            }
        }
    }

    fn rotation(&mut self) -> Quat {
        let (a, b) = (self.unit(), self.range(-1.0, 1.0));
        let size = (1.0 + b * b).sqrt();
        Quat {
            x: (a[0] / size) as f32,
            y: (a[1] / size) as f32,
            z: (a[2] / size) as f32,
            w: (b / size) as f32,
        }
    }

    fn frame(&mut self, size: f64) -> Frame {
        Frame::new(narrow(self.vec(size)), self.rotation())
    }
}

fn narrow(v: V3) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

/// Two hulls: one drawn at random, one with large flat sides.
fn hulls(random: &mut Random) -> Vec<HullAsset> {
    let cloud: Vec<Vec3> = (0..40).map(|_| narrow(random.vec(0.8))).collect();
    let prism: Vec<Vec3> = (0..12)
        .map(|k| {
            let angle = f64::from(k / 2) * core::f64::consts::FRAC_PI_3;
            let (s, c) = phys_math::det::sin_cos(angle as f32);
            Vec3::new(c, if k % 2 == 0 { -0.4 } else { 0.4 }, s)
        })
        .collect();
    [cloud, prism]
        .iter()
        .map(|points| HullAsset::build(points).expect("a hull"))
        .collect()
}

fn shapes() -> [Geometry; 6] {
    [
        Geometry::Sphere { radius: 0.6 },
        Geometry::Capsule {
            half_height: 0.7,
            radius: 0.3,
        },
        Geometry::Capsule {
            half_height: 0.0,
            radius: 0.5,
        },
        Geometry::Box {
            half_extents: Vec3::new(0.9, 0.2, 0.5),
        },
        Geometry::Hull { slot: 0 },
        Geometry::Hull { slot: 1 },
    ]
}

/// The distance from a local point to the solid, by the function the ball query uses. Its
/// own tests are the first two below.
fn distance(shape: &Geometry, p: V3, hulls: &[HullAsset]) -> f64 {
    match *shape {
        Geometry::Sphere { radius } => larger(0.0, length(p) - f64::from(radius)),
        Geometry::Capsule {
            half_height,
            radius,
        } => {
            let off = off_the_axis(p, f64::from(half_height));
            larger(0.0, length(off) - f64::from(radius))
        }
        Geometry::Box { half_extents } => box_distance2(p, wide(half_extents)).sqrt(),
        Geometry::Hull { slot } => hull_distance2(p, &hulls[slot as usize]).sqrt(),
    }
}

/// How far the solid reaches along a local direction: the support function.
fn support(shape: &Geometry, u: V3, hulls: &[HullAsset]) -> f64 {
    match *shape {
        Geometry::Sphere { radius } => f64::from(radius) * length(u),
        Geometry::Capsule {
            half_height,
            radius,
        } => f64::from(half_height) * u[1].abs() + f64::from(radius) * length(u),
        Geometry::Box { half_extents: h } => {
            let h = wide(h);
            h[0] * u[0].abs() + h[1] * u[1].abs() + h[2] * u[2].abs()
        }
        Geometry::Hull { slot } => hulls[slot as usize]
            .corners()
            .iter()
            .map(|c| dot(wide(*c), u))
            .fold(f64::NEG_INFINITY, larger),
    }
}

#[test]
fn the_distance_to_a_solid_is_the_distance_to_its_nearest_point() {
    // A distance d from p to a convex solid is proved by a direction u, here the slope of
    // the distance itself. It is not too long if a plane across u has the solid behind it
    // and is d away from p. It is not too short if `p - d u` is a point of the solid, that
    // is, if no plane across any direction has it in front and the solid behind.
    // `support` is all that is asked of the solid, and it shares no code with the distance.
    let mut random = Random(1);
    let hulls = hulls(&mut random);
    for shape in shapes() {
        let (mut inside, mut outside) = (0, 0);
        for round in 0..1000 {
            let p = random.vec(if round % 3 == 0 { 0.4 } else { 1.8 });
            let d = distance(&shape, p, &hulls);
            // How far a point is in front of the plane across u that touches the solid.
            let gap = |q: V3, u: V3| dot(u, q) - support(&shape, u, &hulls);
            if d == 0.0 {
                inside += 1;
                for _ in 0..200 {
                    assert!(gap(p, random.unit()) <= 1.0e-12, "{shape:?} at {p:?}");
                }
                continue;
            }
            if d < 1.0e-3 {
                continue;
            }
            outside += 1;
            let h = 1.0e-4 * smaller(d, 1.0);
            let slope = AXES.map(|axis| {
                let at = |t: f64| distance(&shape, along(p, axis, t), &hulls);
                (at(h) - at(-h)) / (2.0 * h)
            });
            let size = length(slope);
            assert!((size - 1.0).abs() < 1.0e-6, "{shape:?} at {p:?}: {size}");
            let u = slope.map(|x| x / size);
            assert!(
                gap(p, u) > d - 1.0e-7,
                "{shape:?} at {p:?}: {d} is too long"
            );
            let nearest = along(p, u, -d);
            for v in (0..60).map(|_| random.unit()).chain([u]) {
                assert!(
                    gap(nearest, v) < 1.0e-7,
                    "{shape:?} at {p:?}: {d} is too short"
                );
            }
        }
        assert!(
            inside > 50 && outside > 500,
            "{shape:?}: {inside} {outside}"
        );
    }
}

#[test]
fn a_point_on_a_flat_side_of_many_triangles_is_on_the_hull() {
    // A prism with a flat top and bottom of `sides - 2` triangles each, turned so that its
    // planes have no round numbers. The first version measured to a triangle on the other
    // side of the flat face for some of these points.
    let mut random = Random(12);
    for sides in [4usize, 6, 11, 32] {
        for _ in 0..20 {
            let turn = Frame::new(Vec3::ZERO, random.rotation());
            let points: Vec<Vec3> = (0..2 * sides)
                .map(|k| {
                    let angle = (k / 2) as f64 / sides as f64 * core::f64::consts::TAU;
                    let (s, c) = phys_math::det::sin_cos(angle as f32);
                    let y = if k % 2 == 0 { -0.4 } else { 0.4 };
                    narrow(turn.turn([f64::from(c), y, f64::from(s)]))
                })
                .collect();
            let hull = HullAsset::build(&points).expect("a prism");
            for _ in 0..200 {
                // Between corners of one triangle of the surface.
                let triangle = hull.triangles()[random.next() as usize % hull.triangles().len()];
                let [a, b, c] = corners_of(&hull, &triangle);
                let (s, t) = (random.range(0.0, 1.0), random.range(0.0, 1.0));
                let (s, t) = if s + t > 1.0 {
                    (1.0 - s, 1.0 - t)
                } else {
                    (s, t)
                };
                let p = along(along(a, sub(b, a), s), sub(c, a), t);
                let d = hull_distance2(p, &hull).sqrt();
                assert!(d < 1.0e-15, "{sides} sides: {d} at {p:?}");
            }
        }
    }
}

#[test]
fn a_ball_meets_a_shape_when_its_radius_is_the_distance_or_more() {
    let mut random = Random(2);
    let hulls = hulls(&mut random);
    for shape in shapes() {
        for size in [3.0, 4000.0] {
            for _ in 0..300 {
                let frame = random.frame(size);
                let p = random.vec(2.0);
                let center = frame.to_world(p);
                let d = distance(&shape, p, &hulls);
                // Going to the world and back costs some units in the last place of 4 km.
                for (radius, want) in [(d + 1.0e-9, true), (d - 1.0e-9, false)] {
                    if radius <= 0.0 {
                        continue;
                    }
                    assert_eq!(
                        shape.meets_ball(&frame, center, radius, &hulls),
                        Ok(want),
                        "{shape:?}, {p:?}, distance {d}"
                    );
                }
            }
        }
    }
    // Touching counts, where the numbers are exact.
    let here = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    let cube = Geometry::Box {
        half_extents: Vec3::new(0.5, 0.5, 0.5),
    };
    let ball = Geometry::Sphere { radius: 0.5 };
    for shape in [cube, ball] {
        let at = |x: f64| shape.meets_ball(&here, [x, 0.0, 0.0], 1.0, &[]);
        assert_eq!((at(1.5), at(1.5f64.next_up())), (Ok(true), Ok(false)));
    }
}

#[test]
fn a_ray_stops_where_the_shape_begins() {
    let mut random = Random(3);
    let hulls = hulls(&mut random);
    for shape in shapes() {
        let (mut hits, mut misses, mut starts_inside) = (0, 0, 0);
        for size in [4.0, 4000.0] {
            for round in 0..2000 {
                let frame = random.frame(size);
                let start = random.vec(if round % 10 == 0 { 0.4 } else { 3.0 });
                let aim = random.vec(1.2);
                let way = sub(aim, start);
                if length(way) < 0.1 {
                    continue;
                }
                let direction = frame.turn(way.map(|x| x / length(way)));
                let beam = Beam {
                    origin: frame.to_world(start),
                    direction,
                    length: random.range(0.5, 6.0),
                };
                let local = |t: f64| frame.to_local(beam.at(t));
                let hit = shape.ray_hit(&frame, &beam, &hulls).expect("assets");
                // Rounding on the way to the world and back, at 4 km.
                let slack = 1.0e-11 * size;
                let end = hit.map_or(beam.length, |hit| hit.distance);
                // No point before the hit is inside, or none at all. (For a hit the plane
                // below says the same, so a few points are enough.)
                let samples = if hit.is_some() { 5 } else { 30 };
                for k in 0..samples {
                    let t = end * f64::from(k) / f64::from(samples);
                    if end - t < 1.0e-6 {
                        break;
                    }
                    let d = distance(&shape, local(t), &hulls);
                    assert!(d > 0.0, "{shape:?}: inside at {t}, before {end}");
                }
                let Some(hit) = hit else {
                    misses += 1;
                    continue;
                };
                assert!(hit.distance >= 0.0 && hit.distance <= beam.length);
                assert!((length(hit.normal) - 1.0).abs() < 1.0e-12);
                let p = local(hit.distance);
                assert!(distance(&shape, p, &hulls) <= slack, "{shape:?}");
                if hit.distance == 0.0 {
                    starts_inside += 1;
                    assert_eq!(hit.normal, beam.direction.map(|x| -x));
                    continue;
                }
                hits += 1;
                // The normal is the outward one: the plane through the point with that
                // normal has the whole solid behind it. And the ray goes against it.
                let n = frame.turn_back(hit.normal);
                assert!(
                    support(&shape, n, &hulls) - dot(n, p) <= 1.0e-7,
                    "{shape:?}"
                );
                assert!(dot(hit.normal, beam.direction) <= 1.0e-12);
                // A ray that ends just before the hit does not reach it.
                let short = Beam {
                    length: hit.distance - 1.0e-9 * (1.0 + size),
                    ..beam
                };
                if short.length > 0.0 {
                    assert_eq!(shape.ray_hit(&frame, &short, &hulls), Ok(None));
                }
            }
        }
        assert!(
            hits > 400 && misses > 300 && starts_inside > 100,
            "{shape:?}: {hits} {misses} {starts_inside}"
        );
    }
}

#[test]
fn rays_along_edges_faces_and_axes() {
    // The cases in which a component of the direction is zero, with exact numbers.
    let here = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    let ray = |origin: [f32; 3], direction: [f32; 3], length: f32| {
        Beam::new(
            Vec3::new(origin[0], origin[1], origin[2]),
            Vec3::new(direction[0], direction[1], direction[2]),
            length,
        )
    };
    let cube = Geometry::Box {
        half_extents: Vec3::new(1.0, 1.0, 1.0),
    };
    let capsule = Geometry::Capsule {
        half_height: 1.0,
        radius: 0.5,
    };
    let ball = Geometry::Sphere { radius: 1.0 };
    let at = |shape: Geometry, beam: Beam| {
        shape
            .ray_hit(&here, &beam, &[])
            .expect("no hull")
            .map(|hit| (hit.distance, hit.normal))
    };
    let x = [1.0, 0.0, 0.0];
    let back = [-1.0, 0.0, 0.0];
    // In the plane of a face, and one step outside it.
    assert_eq!(
        at(cube, ray([-3.0, 1.0, 0.0], [1.0, 0.0, 0.0], 9.0)),
        Some((2.0, back))
    );
    let above = 1.0f32.next_up();
    assert_eq!(
        at(cube, ray([-3.0, above, 0.0], [1.0, 0.0, 0.0], 9.0)),
        None
    );
    // Exactly as long as the way there, and one step shorter.
    assert_eq!(
        at(cube, ray([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0], 2.0)),
        Some((2.0, back))
    );
    let short = 2.0f32.next_down();
    assert_eq!(
        at(cube, ray([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0], short)),
        None
    );
    // Away from it, and from on the surface outward: the surface belongs to the solid.
    assert_eq!(at(cube, ray([3.0, 0.0, 0.0], [1.0, 0.0, 0.0], 9.0)), None);
    assert_eq!(
        at(cube, ray([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 9.0)),
        Some((0.0, back))
    );
    // Along the axis of a capsule, and beside it in parallel.
    let down = ray([0.0, 4.0, 0.0], [0.0, -1.0, 0.0], 9.0);
    assert_eq!(at(capsule, down), Some((2.5, [0.0, 1.0, 0.0])));
    assert_eq!(
        at(capsule, ray([0.6, 4.0, 0.0], [0.0, -1.0, 0.0], 9.0)),
        None
    );
    // Its round side.
    let side = ray([4.0, 0.25, 0.0], [-1.0, 0.0, 0.0], 9.0);
    assert_eq!(at(capsule, side), Some((3.5, x)));
    // A ray that touches a ball in one point.
    let (t, n) = at(ball, ray([-3.0, 1.0, 0.0], [1.0, 0.0, 0.0], 9.0)).expect("it touches");
    assert_eq!((t, n), (3.0, [0.0, 1.0, 0.0]));
    // Length 0: a point.
    assert_eq!(
        at(ball, ray([0.5, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0)),
        Some((0.0, back))
    );
    assert_eq!(at(ball, ray([1.5, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0)), None);
    // A direction that is not of length 1 is made so: the distance is in metres.
    for size in [0.999f32, 1.001] {
        let (t, _) = at(cube, ray([-3.0, 0.0, 0.0], [size, 0.0, 0.0], 9.0)).expect("a hit");
        assert!((t - 2.0).abs() < 1.0e-15);
    }
}

#[test]
fn a_ray_meets_a_box_of_the_tree_whenever_it_meets_what_is_inside() {
    let mut random = Random(5);
    let (mut met, mut missed) = (0, 0);
    for round in 0..20_000 {
        // Far from the origin too: 1e30 m is a place a body can fly to.
        let size = [2.0, 5000.0, 1.0e30][round % 3];
        let (a, b) = (narrow(random.vec(size)), narrow(random.vec(size)));
        let low = |a: f32, b: f32| if a < b { a } else { b };
        let aabb = Aabb {
            min: Vec3::new(low(a.x, b.x), low(a.y, b.y), low(a.z, b.z)),
            max: Vec3::new(-low(-a.x, -b.x), -low(-a.y, -b.y), -low(-a.z, -b.z)),
        };
        // A point of the box, often as near to its faces as rounding lets one be sure that
        // it is inside, and a ray through it. (A shape is 2 cm inside its leaf's box.)
        let (lo, hi) = (wide(aabb.min), wide(aabb.max));
        let sure = 1.0e-14 * size;
        let mut target = [0.0; 3];
        for k in 0..3 {
            let t = within(random.range(-0.5, 1.5), 0.0, 1.0);
            target[k] = within(lo[k] + t * (hi[k] - lo[k]), lo[k] + sure, hi[k] - sure);
        }
        let mut direction = random.unit();
        if round % 5 == 0 {
            direction[round % 3] = 0.0;
            let size = length(direction);
            direction = direction.map(|x| x / size);
        }
        let back = random.range(0.0, 3.0 * size);
        let beam = Beam {
            origin: along(target, direction, -back),
            direction,
            length: 4.0 * size,
        };
        if (0..3).all(|k| hi[k] - lo[k] > 2.0 * sure) {
            met += 1;
            assert!(beam.meets(&aabb, beam.length), "{aabb:?} {beam:?}");
            // Cut off before the box begins, it does not.
            let room = Beam {
                origin: along(target, direction, -10.0 * size),
                ..beam
            };
            assert!(!room.meets(&aabb, 2.0 * size), "{aabb:?} {room:?}");
        }
        // A plane with the box behind it and the ray in front of it.
        let n = random.unit();
        let far = (0..3)
            .map(|k| larger(n[k] * lo[k], n[k] * hi[k]))
            .sum::<f64>();
        let start = n.map(|x| x * (far + 0.01 * size));
        let off = random.unit();
        let side = along(off, n, smaller(0.0, dot(off, n)).abs());
        if length(side) > 0.01 {
            let size = length(side);
            let away = Beam {
                origin: start,
                direction: side.map(|x| x / size),
                length: f64::MAX,
            };
            missed += 1;
            assert!(!away.meets(&aabb, 1.0e40), "{aabb:?} {away:?}");
        }
    }
    assert!(met > 10_000 && missed > 10_000, "{met} {missed}");
}

#[test]
fn the_segment_is_nearest_to_the_box_where_no_point_is_nearer() {
    let mut random = Random(6);
    for round in 0..4000 {
        let half = random.vec(1.0).map(|x| x.abs() + 0.05);
        let (mut a, mut b) = (random.vec(3.0), random.vec(3.0));
        match round % 4 {
            // Along an axis; in a plane; a point.
            0 => b = [b[0], a[1], a[2]],
            1 => b[2] = a[2],
            2 if round % 8 == 2 => a = b,
            _ => {}
        }
        let d2 = segment_box_distance2(a, b, half);
        // No sample is nearer.
        for k in 0..=100 {
            let p = along(a, sub(b, a), f64::from(k) / 100.0);
            assert!(box_distance2(p, half) >= d2 - 1.0e-12);
        }
        // And the distance is there: the function is convex, so a search by thirds finds
        // the least value.
        let at = |t: f64| box_distance2(along(a, sub(b, a), t), half);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let (x, y) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if at(x) <= at(y) { hi = y } else { lo = x }
        }
        assert!(
            (at(0.5 * (lo + hi)) - d2).abs() < 1.0e-9,
            "{a:?} {b:?} {half:?}"
        );
    }
}

/// The world axes of a frame, and the support of a placed shape along a world direction.
fn placed_support(shape: &Geometry, frame: &Frame, u: V3, hulls: &[HullAsset]) -> f64 {
    dot(frame.origin, u) + support(shape, frame.turn_back(u), hulls)
}

fn moved(frame: &Frame, by: V3) -> Frame {
    frame.place(frame.turn_back(by), Quat::IDENTITY)
}

#[test]
fn a_box_meets_a_shape_unless_a_plane_is_between_them() {
    // Every answer is known from how the pair is made. Apart: the box is moved along a
    // random direction until a plane across it, with a gap, is between the two. Together:
    // a point of each, inside it, is put at the same place.
    let mut random = Random(7);
    let hulls = hulls(&mut random);
    for shape in shapes() {
        for _ in 0..1500 {
            let frame = random.frame(5.0);
            let half = random.vec(1.0).map(|x| x.abs() + 0.05);
            let query = Geometry::Box {
                half_extents: narrow(half),
            };
            let half = wide(narrow(half));
            let at = random.frame(5.0);
            let u = random.unit();
            let gap = random.range(1.0e-9, 0.01);
            let far = placed_support(&shape, &frame, u, &hulls);
            let near = -placed_support(&query, &at, u.map(|x| -x), &hulls);
            let apart = moved(&at, u.map(|x| x * (far - near + gap)));
            assert_eq!(
                shape.meets_box(&frame, &apart, half, &hulls),
                Ok(false),
                "{shape:?}: a gap of {gap} along {u:?}"
            );
            // A point of the shape, found by a short ray to its middle.
            let mut p = random.vec(1.0);
            while distance(&shape, p, &hulls) > 0.0 {
                p = random.vec(1.0);
            }
            let q = [0, 1, 2].map(|k| random.range(-1.0, 1.0) * half[k]);
            let together = moved(&at, sub(frame.to_world(p), at.to_world(q)));
            assert_eq!(
                shape.meets_box(&frame, &together, half, &hulls),
                Ok(true),
                "{shape:?}: {p:?} is in both"
            );
        }
    }
}

#[test]
fn a_box_that_barely_touches_is_told_from_one_that_barely_does_not() {
    // The nearest features are a face and a corner, or two edges that cross: moved in by a
    // nanometre the solids have a point in common, moved out by one they do not.
    let mut random = Random(8);
    let hulls = hulls(&mut random);
    const STEP: f64 = 1.0e-9;
    let (mut by_face, mut by_edges) = (0, 0);
    for round in 0..8000 {
        let own = [Geometry::Hull { slot: 0 }, shapes()[3]][round % 2];
        let frame = random.frame(5.0);
        let half = wide(narrow(random.vec(1.0).map(|x| x.abs() + 0.1)));
        let at = random.frame(5.0);
        // The corners of both, each in its own frame.
        let mine: Vec<V3> = match own {
            Geometry::Hull { slot } => {
                let corners = hulls[slot as usize].corners();
                corners.iter().map(|c| wide(*c)).collect()
            }
            _ => {
                let h = wide(Vec3::new(0.9, 0.2, 0.5));
                (0..8).map(|k| corner(k, h)).collect()
            }
        };
        let world_edge = |f: &Frame, a: V3, b: V3| (f.to_world(a), f.to_world(b));
        // An edge of the query box, and an edge of the shape: two corners between which no
        // other corner lies farther out along the axis across both edges.
        let axis = (random.next() % 3) as usize;
        let first = (random.next() % 8) as usize & !(1 << axis);
        let (a, b) = world_edge(&at, corner(first, half), corner(first | 1 << axis, half));
        let (i, j) = (
            random.next() as usize % mine.len(),
            random.next() as usize % mine.len(),
        );
        if i == j {
            continue;
        }
        let (c, d) = world_edge(&frame, mine[i], mine[j]);
        let n = cross(sub(b, a), sub(d, c));
        let size = length(n);
        if size < 0.05 {
            continue;
        }
        for sign in [-1.0, 1.0] {
            let n = n.map(|x| x * sign / size);
            let query = Geometry::Box {
                half_extents: narrow(half),
            };
            // Are the two edges the farthest features along n?
            let top = placed_support(&own, &frame, n, &hulls) - dot(n, c);
            let low = placed_support(&query, &at, n.map(|x| -x), &hulls) + dot(n, a);
            if top > 1.0e-9 || low > 1.0e-9 {
                continue;
            }
            by_edges += 1;
            // The middle of one edge on the middle of the other, then in or out along n.
            let middle = |a: V3, b: V3| along(a, sub(b, a), 0.5);
            let onto = sub(middle(c, d), middle(a, b));
            for (by, want) in [(-STEP, true), (STEP, false)] {
                let placed = moved(&at, along(onto, n, by));
                assert_eq!(own.meets_box(&frame, &placed, half, &hulls), Ok(want));
            }
        }
        // A corner of the query box on the middle of a face of the shape.
        if let Geometry::Hull { slot } = own {
            let hull = &hulls[slot as usize];
            let k = random.next() as usize % hull.triangles().len();
            let corners = corners_of(hull, &hull.triangles()[k]);
            let n = frame.turn(normal_of(corners));
            let size = length(n);
            let n = n.map(|x| x / size);
            let mut lowest = corner(0, half);
            for index in 1..8 {
                let p = corner(index, half);
                if dot(at.turn(p), n) < dot(at.turn(lowest), n) {
                    lowest = p;
                }
            }
            let mut middle = [0.0; 3];
            for c in corners {
                middle = along(middle, c, 1.0 / 3.0);
            }
            let onto = sub(frame.to_world(middle), at.to_world(lowest));
            by_face += 1;
            for (by, want) in [(-STEP, true), (STEP, false)] {
                let placed = moved(&at, along(onto, n, by));
                assert_eq!(own.meets_box(&frame, &placed, half, &hulls), Ok(want));
            }
        }
    }
    assert!(by_face > 500 && by_edges > 100, "{by_face} {by_edges}");
}

fn corner(index: usize, half: V3) -> V3 {
    [0, 1, 2].map(|k| {
        if index >> k & 1 == 1 {
            half[k]
        } else {
            -half[k]
        }
    })
}

#[test]
fn a_box_that_touches_exactly_meets() {
    let here = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    let half = [0.5, 0.5, 0.5];
    let cube = Geometry::Box {
        half_extents: Vec3::new(0.5, 0.5, 0.5),
    };
    let points: Vec<Vec3> = (0..8).map(|k| narrow(corner(k, half))).collect();
    let hulls = [HullAsset::build(&points).expect("a cube")];
    let standing = Geometry::Capsule {
        half_height: 1.0,
        radius: 0.5,
    };
    for shape in [
        cube,
        Geometry::Sphere { radius: 0.5 },
        Geometry::Hull { slot: 0 },
        standing,
    ] {
        let at = |x: f32| {
            let frame = Frame::new(Vec3::new(x, 0.0, 0.0), Quat::IDENTITY);
            shape.meets_box(&here, &frame, half, &hulls)
        };
        assert_eq!(at(1.0), Ok(true), "{shape:?}");
        assert_eq!(at(1.0f32.next_up()), Ok(false), "{shape:?}");
        assert_eq!(at(-1.0), Ok(true), "{shape:?}");
        assert_eq!(at((-1.0f32).next_down()), Ok(false), "{shape:?}");
    }
}

#[test]
fn a_hull_with_the_corners_of_a_box_answers_as_the_box() {
    let mut random = Random(9);
    for _ in 0..60 {
        let size = random.vec(1.0).map(|x| x.abs() + 0.05);
        let solid = Geometry::Box {
            half_extents: narrow(size),
        };
        let points: Vec<Vec3> = (0..8)
            .map(|k| narrow(corner(k, wide(narrow(size)))))
            .collect();
        let hulls = [HullAsset::build(&points).expect("a box")];
        let hull = Geometry::Hull { slot: 0 };
        for _ in 0..60 {
            let (frame, at) = (random.frame(1.5), random.frame(1.5));
            let half = random.vec(1.0).map(|x| x.abs() + 0.05);
            assert_eq!(
                solid.meets_box(&frame, &at, half, &hulls),
                hull.meets_box(&frame, &at, half, &hulls)
            );
            let beam = Beam {
                origin: random.vec(4.0),
                direction: random.unit(),
                length: 10.0,
            };
            let a = solid.ray_hit(&frame, &beam, &hulls).expect("assets");
            let b = hull.ray_hit(&frame, &beam, &hulls).expect("assets");
            assert_eq!(a.is_some(), b.is_some());
            if let (Some(a), Some(b)) = (a, b) {
                assert!((a.distance - b.distance).abs() < 1.0e-12);
                assert!(length(sub(a.normal, b.normal)) < 1.0e-12);
            }
        }
    }
}

#[test]
fn a_hull_without_its_asset_is_reported() {
    let here = Frame::new(Vec3::ZERO, Quat::IDENTITY);
    let lost = Geometry::Hull { slot: 3 };
    let beam = Beam::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 1.0);
    assert_eq!(lost.ray_hit(&here, &beam, &[]), Err(NoAsset));
    assert_eq!(lost.meets_ball(&here, [0.0; 3], 1.0, &[]), Err(NoAsset));
    assert_eq!(lost.meets_box(&here, &here, [1.0; 3], &[]), Err(NoAsset));
}
