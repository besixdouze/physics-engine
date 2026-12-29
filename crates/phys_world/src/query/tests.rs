//! Unit tests of the queries of a world. The geometry of one shape is tested in
//! `phys_collision`; here: which shapes are asked, the order, the buffers, the arguments,
//! and that the trees leave nothing out.

use super::*;
use crate::body::{BodyDesc, ShapeDesc};
use crate::config::{Capacities, WorldConfig};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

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

    fn signed(&mut self, size: f32) -> f32 {
        let unit = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        ((2.0 * unit - 1.0) * f64::from(size)) as f32
    }

    fn vec(&mut self, size: f32) -> Vec3 {
        v(self.signed(size), self.signed(size), self.signed(size))
    }

    fn unit(&mut self) -> Vec3 {
        loop {
            let a = self.vec(1.0);
            if a.length() > 0.1 && a.length() <= 1.0 {
                return a.scale(1.0 / a.length());
            }
        }
    }

    fn rotation(&mut self) -> Quat {
        let a = self.unit();
        let b = self.signed(1.0);
        let size = (1.0 + b * b).sqrt();
        Quat {
            x: a.x / size,
            y: a.y / size,
            z: a.z / size,
            w: b / size,
        }
    }
}

const HULL: u64 = 9;

fn empty_world() -> World {
    let mut world = World::new(&WorldConfig {
        capacities: Capacities {
            bodies: 128,
            shapes: 256,
            assets: 1,
            pairs: 1 << 16,
        },
        ..WorldConfig::default()
    })
    .expect("a world");
    let points = [
        v(-0.5, -0.4, -0.5),
        v(0.6, -0.5, -0.3),
        v(0.0, 0.7, 0.1),
        v(0.1, -0.2, 0.8),
        v(0.4, 0.3, 0.5),
    ];
    world.register_hull(HULL, &points).expect("a hull");
    world
}

/// A hundred bodies of every type, some asleep, some disabled, with up to three shapes.
fn crowd(random: &mut Random) -> (World, Vec<BodyHandle>) {
    let mut world = empty_world();
    let mut bodies = Vec::new();
    for k in 0..100u32 {
        let body = world
            .create_body(&BodyDesc {
                body_type: [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic]
                    [k as usize % 3],
                position: random.vec(2.5),
                rotation: random.rotation(),
                linear_velocity: random.vec(3.0),
                angular_velocity: random.vec(3.0),
                enabled: !k.is_multiple_of(11),
                ..BodyDesc::default()
            })
            .expect("room");
        for _ in 0..random.next() % 3 {
            let kind = match random.next() % 4 {
                0 => ShapeKind::Sphere { radius: 0.5 },
                1 => ShapeKind::Box {
                    half_extents: v(0.5, 0.3, 0.7),
                },
                2 => ShapeKind::Capsule {
                    half_height: 0.6,
                    radius: 0.25,
                },
                _ => ShapeKind::Hull { asset: HULL },
            };
            let desc = ShapeDesc {
                kind,
                local_position: random.vec(0.5),
                local_rotation: random.rotation(),
                ..ShapeDesc::default()
            };
            world.create_shape(body, &desc).expect("room");
        }
        world.set_asleep(body, k.is_multiple_of(7)).expect("alive");
        bodies.push(body);
    }
    (world, bodies)
}

const NO_HIT: RayHit = RayHit {
    shape: ShapeHandle::NONE,
    body: BodyHandle::NONE,
    distance: -1.0,
    point: Vec3::ZERO,
    normal: Vec3::ZERO,
};

fn filters(random: &mut Random, bodies: &[BodyHandle]) -> QueryFilter {
    QueryFilter {
        statics: !random.next().is_multiple_of(4),
        kinematics: !random.next().is_multiple_of(4),
        dynamics: !random.next().is_multiple_of(4),
        exclude_body: if random.next().is_multiple_of(2) {
            BodyHandle::NONE
        } else {
            bodies[random.next() as usize % bodies.len()]
        },
    }
}

/// The shapes a query must look at, by slot, from the records alone.
fn looked_at(world: &World, filter: &QueryFilter) -> Vec<u32> {
    (0..world.shapes.len() as u32)
        .filter(|slot| {
            let record = &world.shapes[*slot as usize];
            if !record.in_use {
                return false;
            }
            let index = record.body as usize;
            let hot = &world.hot[index];
            let wanted = match hot.body_type() {
                BodyType::Static => filter.statics,
                BodyType::Kinematic => filter.kinematics,
                BodyType::Dynamic => filter.dynamics,
            };
            let out = filter.exclude_body.index() == record.body
                && filter.exclude_body.generation() == world.cold[index].generation;
            hot.enabled() && wanted && !out
        })
        .collect()
}

#[test]
fn the_trees_leave_no_hit_out() {
    // Every query against every shape it looks at, with no tree, over a moving world.
    let mut random = Random(3);
    // `found`: with balls and boxes, and with capsules and hulls.
    let (mut hits, mut found, mut several) = (0, [0; 2], 0);
    for _ in 0..6 {
        let (mut world, mut bodies) = crowd(&mut random);
        for _ in 0..10 {
            world.step().expect("a tick");
            let gone = bodies.swap_remove(random.next() as usize % bodies.len());
            world.destroy_body(gone).expect("alive");
            for _ in 0..100 {
                let filter = filters(&mut random, &bodies);
                let slots = looked_at(&world, &filter);
                let ray = Ray {
                    origin: random.vec(4.0),
                    direction: random.unit(),
                    max_distance: 10.0 + random.signed(10.0),
                };
                let beam = beam_of(&ray).expect("valid");
                let mut want: Vec<(f32, u32)> = slots
                    .iter()
                    .filter_map(|slot| {
                        let record = &world.shapes[*slot as usize];
                        record
                            .geometry
                            .ray_hit(&world.shape_frame(record), &beam, world.assets.hulls())
                            .expect("assets")
                            .map(|hit| (hit.distance as f32, *slot))
                    })
                    .collect();
                want.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
                let mut out = [NO_HIT; 64];
                let count = world
                    .ray_cast_all(&ray, &filter, &mut out)
                    .expect("enough room") as usize;
                let got: Vec<(f32, u32)> = out[..count]
                    .iter()
                    .map(|hit| (hit.distance, hit.shape.index()))
                    .collect();
                assert_eq!(got, want, "{ray:?} {filter:?}");
                let nearest = world.ray_cast(&ray, &filter).expect("valid");
                assert_eq!(nearest, out[..count].first().copied());
                for hit in &out[..count] {
                    let record = &world.shapes[hit.shape.index() as usize];
                    assert_eq!(hit.shape.generation(), record.generation);
                    assert_eq!(hit.body.index(), record.body);
                    assert!(world.body_state(hit.body).is_ok());
                    let at = ray.origin + ray.direction.scale(hit.distance);
                    assert!((hit.point - at).length() < 1.0e-4);
                    assert!(hit.distance >= 0.0 && hit.distance <= ray.max_distance);
                }
                hits += count;
                several += usize::from(count > 2);

                let (volume, rotation) = (random.vec(4.0), random.rotation());
                let size = random.vec(1.0);
                let half = v(size.x.abs() + 0.1, size.y.abs() + 0.1, size.z.abs() + 0.1);
                let hull = Geometry::Hull {
                    slot: world.assets.find(HULL).expect("registered"),
                };
                let (half_height, radius) = (half.y, 0.5 * half.x);
                let capsule = Geometry::Capsule {
                    half_height,
                    radius,
                };
                for (kind, solid) in [
                    (ShapeKind::Sphere { radius: half.x }, None),
                    (ShapeKind::Box { half_extents: half }, None),
                    (
                        ShapeKind::Capsule {
                            half_height,
                            radius,
                        },
                        Some(capsule),
                    ),
                    (ShapeKind::Hull { asset: HULL }, Some(hull)),
                ] {
                    let placed = Frame::new(volume, rotation);
                    let want: Vec<u32> = slots
                        .iter()
                        .copied()
                        .filter(|slot| {
                            let record = &world.shapes[*slot as usize];
                            let (frame, hulls) = (world.shape_frame(record), world.assets.hulls());
                            if let Some(geometry) = solid {
                                let volume = Posed {
                                    geometry,
                                    frame: placed,
                                };
                                let shape = Posed {
                                    geometry: record.geometry,
                                    frame,
                                };
                                let mut limits = LimitHits::default();
                                let answer = distance(&volume, &shape, hulls, &mut limits);
                                assert_eq!(limits, LimitHits::default());
                                return answer.expect("a pair").status
                                    == DistanceStatus::Overlapping;
                            }
                            match kind {
                                ShapeKind::Sphere { radius } => record.geometry.meets_ball(
                                    &frame,
                                    placed.origin(),
                                    f64::from(radius),
                                    hulls,
                                ),
                                _ => record.geometry.meets_box(
                                    &frame,
                                    &placed,
                                    [half.x, half.y, half.z].map(f64::from),
                                    hulls,
                                ),
                            }
                            .expect("assets")
                        })
                        .collect();
                    let mut out = [ShapeHandle::NONE; 64];
                    let count = world
                        .overlap(&kind, volume, rotation, &filter, &mut out)
                        .expect("enough room") as usize;
                    let got: Vec<u32> = out[..count].iter().map(|h| h.index()).collect();
                    assert_eq!(got, want, "{kind:?}");
                    found[usize::from(solid.is_some())] += count;
                }
            }
        }
    }
    assert!(
        hits > 2000 && found.iter().all(|n| *n > 1000) && several > 200,
        "{hits} {found:?} {several}"
    );
}

#[test]
fn of_two_hits_at_one_distance_the_lower_shape_index_comes_first() {
    // Walls at the same distance, made in an order in which the trees hold them otherwise.
    // Far away an `f32` is coarse: at 3 km walls a few hundredths of a millimetre apart are
    // at one distance too.
    for (distance, step) in [(10.0f32, 0.0f32), (3000.0, 0.0), (3000.0, 4.0e-5)] {
        let mut world = empty_world();
        for k in 0..9u32 {
            let body = world
                .create_body(&BodyDesc {
                    body_type: if k % 2 == 0 {
                        BodyType::Static
                    } else {
                        BodyType::Kinematic
                    },
                    position: v(distance + 0.5, 0.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("inside the bound");
            // Later shapes begin a little earlier along the ray.
            let half = 0.5 + step * k as f32 / 9.0;
            let wall = ShapeDesc {
                kind: ShapeKind::Box {
                    half_extents: v(half, 1.0, 1.0),
                },
                ..ShapeDesc::default()
            };
            world.create_shape(body, &wall).expect("room");
        }
        let ray = Ray {
            origin: Vec3::ZERO,
            direction: v(1.0, 0.0, 0.0),
            max_distance: 4000.0,
        };
        let filter = QueryFilter::default();
        let mut out = [NO_HIT; 9];
        assert_eq!(world.ray_cast_all(&ray, &filter, &mut out), Ok(9));
        let order: Vec<u32> = out.iter().map(|hit| hit.shape.index()).collect();
        assert!(out.iter().all(|hit| hit.distance == distance), "{out:?}");
        assert_eq!(order, (0..9).collect::<Vec<u32>>());
        assert_eq!(world.ray_cast(&ray, &filter), Ok(Some(out[0])));
        // The trees built again have another shape, and the answers are the same.
        world.rebuild_broadphase().expect("usable");
        assert_eq!(world.ray_cast(&ray, &filter), Ok(Some(out[0])));
    }
}

#[test]
fn a_buffer_that_is_too_small_is_told_the_count() {
    let mut random = Random(8);
    let (world, _) = crowd(&mut random);
    let before = world.state_hash().expect("usable");
    let all = QueryFilter::default();
    let everything = ShapeKind::Sphere { radius: 50.0 };
    let total = looked_at(&world, &all).len();
    assert!(total > 50);
    for room in [0, 1, total - 1, total, total + 3] {
        let mut out = vec![ShapeHandle::NONE; room];
        let answer = world.overlap(&everything, Vec3::ZERO, Quat::IDENTITY, &all, &mut out);
        if room >= total {
            assert_eq!(answer, Ok(total as u32));
            assert!(out[total..].iter().all(|h| *h == ShapeHandle::NONE));
        } else {
            let needed = total as u64;
            assert_eq!(answer, Err(PhysError::BufferTooSmall { needed }));
        }
    }
    let ray = Ray {
        origin: v(-9.0, 0.0, 0.0),
        direction: v(1.0, 0.0, 0.0),
        max_distance: 18.0,
    };
    let mut out = [NO_HIT; 64];
    let count = world.ray_cast_all(&ray, &all, &mut out).expect("room") as usize;
    assert!(count > 2, "{count}");
    for room in 0..count {
        assert_eq!(
            world.ray_cast_all(&ray, &all, &mut out[..room]),
            Err(PhysError::BufferTooSmall {
                needed: count as u64
            })
        );
    }
    // A ray that meets nothing needs no room.
    let away = Ray {
        origin: v(100.0, 0.0, 0.0),
        ..ray
    };
    assert_eq!(world.ray_cast_all(&away, &all, &mut []), Ok(0));
    assert_eq!(world.ray_cast(&away, &all), Ok(None));
    assert_eq!(world.state_hash(), Ok(before));
}

#[test]
fn arguments_that_are_no_query_are_refused() {
    let mut world = empty_world();
    let all = QueryFilter::default();
    let good = Ray {
        origin: Vec3::ZERO,
        direction: v(0.6, 0.0, 0.8),
        max_distance: 5.0,
    };
    assert_eq!(world.ray_cast(&good, &all), Ok(None));
    let mut bad = Vec::new();
    for number in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for field in 0..7 {
            let mut ray = good;
            match field {
                0 => ray.origin.x = number,
                1 => ray.origin.y = number,
                2 => ray.origin.z = number,
                3 => ray.direction.x = number,
                4 => ray.direction.y = number,
                5 => ray.direction.z = number,
                _ => ray.max_distance = number,
            }
            bad.push(ray);
        }
    }
    for length in [0.0f32, 0.5, 0.9985, 1.0015, 2.0, f32::MAX] {
        bad.push(Ray {
            direction: v(0.0, length, 0.0),
            ..good
        });
    }
    for length in [-1.0f32, -f32::MIN_POSITIVE] {
        bad.push(Ray {
            max_distance: length,
            ..good
        });
    }
    for ray in &bad {
        assert_eq!(
            world.ray_cast(ray, &all),
            Err(PhysError::InvalidArgument),
            "{ray:?}"
        );
        assert_eq!(
            world.ray_cast_all(ray, &all, &mut []),
            Err(PhysError::InvalidArgument)
        );
    }
    for length in [0.9991f32, 1.0009] {
        let ray = Ray {
            direction: v(0.0, length, 0.0),
            ..good
        };
        assert_eq!(world.ray_cast(&ray, &all), Ok(None));
    }

    let unit = Quat::IDENTITY;
    let ball = ShapeKind::Sphere { radius: 1.0 };
    let overlap = |world: &World, kind: ShapeKind, place: Vec3, turn: Quat| {
        world.overlap(&kind, place, turn, &all, &mut [])
    };
    assert_eq!(overlap(&world, ball, Vec3::ZERO, unit), Ok(0));
    for number in [0.0f32, -1.0, f32::NAN, f32::INFINITY] {
        for kind in [
            ShapeKind::Sphere { radius: number },
            ShapeKind::Box {
                half_extents: v(number, 1.0, 1.0),
            },
            ShapeKind::Box {
                half_extents: v(1.0, 1.0, number),
            },
        ] {
            assert_eq!(
                overlap(&world, kind, Vec3::ZERO, unit),
                Err(PhysError::InvalidArgument),
                "{kind:?}"
            );
        }
    }
    assert_eq!(
        overlap(&world, ball, v(0.0, f32::NAN, 0.0), unit),
        Err(PhysError::InvalidArgument)
    );
    let long = Quat { w: 1.1, ..unit };
    assert_eq!(
        overlap(&world, ball, Vec3::ZERO, long),
        Err(PhysError::InvalidArgument)
    );
    // A capsule and a hull are taken like the other two (Phase 6), and refused for the same faults.
    let rod = |half_height: f32, radius: f32| ShapeKind::Capsule {
        half_height,
        radius,
    };
    let hull = ShapeKind::Hull { asset: HULL };
    let unknown = ShapeKind::Hull { asset: HULL + 1 };
    for kind in [rod(1.0, 0.5), rod(0.0, 0.5), rod(-0.0, 0.5), hull] {
        assert_eq!(overlap(&world, kind, Vec3::ZERO, unit), Ok(0));
    }
    let mut bad = vec![rod(1.0, 0.0), rod(0.0, 0.0), rod(0.0, -1.0), rod(-1.0, 1.0)];
    for number in [f32::NAN, f32::INFINITY] {
        bad.extend([rod(number, 1.0), rod(1.0, number), rod(0.0, number)]);
    }
    for kind in bad {
        let answer = overlap(&world, kind, Vec3::ZERO, unit);
        assert_eq!(answer, Err(PhysError::InvalidArgument), "{kind:?}");
    }
    for kind in [rod(1.0, 0.5), rod(0.0, 0.5), hull, unknown] {
        for (place, turn) in [(v(0.0, f32::NAN, 0.0), unit), (Vec3::ZERO, long)] {
            let answer = overlap(&world, kind, place, turn);
            assert_eq!(answer, Err(PhysError::InvalidArgument), "{kind:?}");
        }
    }
    assert_eq!(
        overlap(&world, unknown, Vec3::ZERO, unit),
        Err(PhysError::AssetMissing)
    );
    // So large that no `f32` holds how far the pair reaches: an answer, not an empty set.
    let body = world.create_body(&BodyDesc::default()).expect("room");
    world
        .create_shape(body, &ShapeDesc::default())
        .expect("room");
    assert_eq!(
        overlap(&world, rod(f32::MAX, f32::MAX), Vec3::ZERO, unit),
        Err(PhysError::InvalidArgument)
    );

    world.poisoned = true;
    assert_eq!(world.ray_cast(&good, &all), Err(PhysError::WorldPoisoned));
    assert_eq!(
        world.ray_cast_all(&good, &all, &mut []),
        Err(PhysError::WorldPoisoned)
    );
    assert_eq!(
        overlap(&world, ball, Vec3::ZERO, unit),
        Err(PhysError::WorldPoisoned)
    );
}

#[test]
fn the_filter_takes_the_types_it_names() {
    for mask in 0..8u32 {
        let filter = QueryFilter {
            statics: mask & 1 != 0,
            kinematics: mask & 2 != 0,
            dynamics: mask & 4 != 0,
            ..QueryFilter::default()
        };
        assert_eq!(filter.takes(BodyType::Static), mask & 1 != 0);
        assert_eq!(filter.takes(BodyType::Kinematic), mask & 2 != 0);
        assert_eq!(filter.takes(BodyType::Dynamic), mask & 4 != 0);
    }
    // Excluding a body that is gone excludes nothing, also when its slot is used again.
    let mut world = empty_world();
    let first = world.create_body(&BodyDesc::default()).expect("room");
    world.destroy_body(first).expect("alive");
    let second = world.create_body(&BodyDesc::default()).expect("room");
    assert_eq!(first.index(), second.index());
    world
        .create_shape(second, &ShapeDesc::default())
        .expect("room");
    let ray = Ray {
        origin: v(-3.0, 0.0, 0.0),
        direction: v(1.0, 0.0, 0.0),
        max_distance: 5.0,
    };
    for (exclude_body, hit) in [(first, true), (second, false), (BodyHandle::NONE, true)] {
        let filter = QueryFilter {
            exclude_body,
            ..QueryFilter::default()
        };
        assert_eq!(world.ray_cast(&ray, &filter).expect("valid").is_some(), hit);
    }
}

#[test]
fn a_hull_without_its_asset_is_an_error_and_not_a_miss() {
    // No call can make such a world; this is the answer if one ever did.
    let mut world = empty_world();
    let body = world.create_body(&BodyDesc::default()).expect("room");
    let hull = ShapeDesc {
        kind: ShapeKind::Hull { asset: HULL },
        ..ShapeDesc::default()
    };
    world.create_shape(body, &hull).expect("room");
    world.shapes[0].geometry = Geometry::Hull { slot: 5 };
    let all = QueryFilter::default();
    let ray = Ray {
        origin: v(-3.0, 0.0, 0.0),
        direction: v(1.0, 0.0, 0.0),
        max_distance: 5.0,
    };
    assert_eq!(world.ray_cast(&ray, &all), Err(PhysError::AssetMissing));
    let ball = ShapeKind::Sphere { radius: 1.0 };
    let capsule = ShapeKind::Capsule {
        half_height: 1.0,
        radius: 0.5,
    };
    for volume in [ball, capsule, ShapeKind::Hull { asset: HULL }] {
        assert_eq!(
            world.overlap(&volume, Vec3::ZERO, Quat::IDENTITY, &all, &mut []),
            Err(PhysError::AssetMissing),
            "{volume:?}"
        );
    }
}
