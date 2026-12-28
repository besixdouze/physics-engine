//! Unit tests of `debug_contacts`. What a pair has to have is asked from `phys_collision::contact`,
//! which has tests of its own; here it is about which pairs, in which order, and what stays the same.

use super::*;
use crate::body::{BodyDesc, BodyHandle, BodyType, ShapeDesc, ShapeHandle, ShapeKind};
use crate::config::{Capacities, WorldConfig};
use crate::{AssetTable, Quat, RollbackSnapshot};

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

    /// Between -size and size.
    fn signed(&mut self, size: f32) -> f32 {
        let unit = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        ((2.0 * unit - 1.0) * f64::from(size)) as f32
    }

    fn vec(&mut self, size: f32) -> Vec3 {
        v(self.signed(size), self.signed(size), self.signed(size))
    }

    fn rotation(&mut self) -> Quat {
        let q = Quat {
            x: self.signed(1.0),
            y: self.signed(1.0),
            z: self.signed(1.0),
            w: 1.5 + self.signed(1.0),
        };
        q.normalized()
    }
}

const HULL: u64 = 3;

fn world() -> World {
    let mut world = World::new(&WorldConfig {
        capacities: Capacities {
            bodies: 64,
            shapes: 64,
            assets: 1,
            pairs: 1024,
        },
        ..WorldConfig::default()
    })
    .expect("a world");
    world.register_hull(HULL, &hull_points()).expect("a hull");
    world
}

fn hull_points() -> [Vec3; 5] {
    [
        v(-0.4, -0.3, -0.5),
        v(0.6, -0.2, -0.4),
        v(0.1, 0.7, -0.3),
        v(0.0, 0.1, 0.8),
        v(0.5, 0.5, 0.4),
    ]
}

const KINDS: [ShapeKind; 4] = [
    ShapeKind::Sphere { radius: 0.5 },
    ShapeKind::Box {
        half_extents: Vec3::new(0.5, 0.25, 0.75),
    },
    ShapeKind::Capsule {
        half_height: 0.5,
        radius: 0.25,
    },
    ShapeKind::Hull { asset: HULL },
];

fn body(world: &mut World, body_type: BodyType, position: Vec3, rotation: Quat) -> BodyHandle {
    let desc = BodyDesc {
        body_type,
        position,
        rotation,
        ..BodyDesc::default()
    };
    world.create_body(&desc).expect("room")
}

fn shape(world: &mut World, body: BodyHandle, kind: ShapeKind) -> ShapeHandle {
    let desc = ShapeDesc {
        kind,
        ..ShapeDesc::default()
    };
    world.create_shape(body, &desc).expect("room")
}

fn contacts(world: &World) -> Vec<DebugContact> {
    let mut room = vec![DebugContact::NONE; 1024];
    let count = world.debug_contacts(&mut room).expect("an answer");
    room.truncate(count);
    room
}

/// The bits of everything a contact says, so that 0.0 and -0.0 are two answers.
fn bits(contact: &Contact) -> Vec<u64> {
    let three = |p: Vec3| [p.x, p.y, p.z].map(|x| u64::from(x.to_bits()));
    let mut all = three(contact.normal).to_vec();
    for point in &contact.points[..contact.count as usize] {
        all.extend(three(point.on_a));
        all.extend(three(point.on_b));
        all.push(u64::from(point.separation.to_bits()));
        all.push(u64::from(point.feature));
    }
    all.push(u64::from(contact.limit_hit));
    all
}

/// `MATH.md` 6.7 and D-059. Every two kinds, in both orders of the slots; the moving body, which is
/// the one that asks the trees, has the lower or the higher slot; and the bodies were made in the
/// order of their shapes or in the other one.
#[test]
fn the_shape_with_the_lower_index_is_the_first_one_whoever_asks_and_whoever_was_made_first() {
    let mut random = Random(0x0659_0001);
    let (mut compared, mut swapped_differs) = (0u32, 0u32);
    for round in 0..40 {
        for low_kind in KINDS {
            for high_kind in KINDS {
                let moves_low = round % 2 == 0;
                let bodies_in_order = round % 4 < 2;
                let types = if moves_low {
                    [BodyType::Dynamic, BodyType::Static]
                } else {
                    [BodyType::Static, BodyType::Dynamic]
                };
                let poses = [
                    (random.vec(0.1), random.rotation()),
                    (random.vec(0.45), random.rotation()),
                ];
                let mut world = world();
                let made =
                    |world: &mut World, k: usize| body(world, types[k], poses[k].0, poses[k].1);
                let (low_body, high_body) = if bodies_in_order {
                    let low = made(&mut world, 0);
                    (low, made(&mut world, 1))
                } else {
                    let high = made(&mut world, 1);
                    (made(&mut world, 0), high)
                };
                let low = shape(&mut world, low_body, low_kind);
                let high = shape(&mut world, high_body, high_kind);
                assert!(low.index() < high.index());

                let (a, b) = (world.posed(low.index()), world.posed(high.index()));
                let mut limits = LimitHits::default();
                let mut ask = |a: &Posed, b: &Posed| {
                    let hulls = world.assets.hulls();
                    contact(a, b, SPECULATIVE_MARGIN, hulls, &mut limits).expect("two shapes")
                };
                let (right, wrong) = (ask(&a, &b), ask(&b, &a));
                let found = contacts(&world);
                assert_eq!(found.len(), usize::from(right.count > 0));
                for found in found {
                    assert_eq!(found.pair, ShapePair { a: low, b: high });
                    assert_eq!(bits(&found.contact), bits(&right));
                    compared += 1;
                    swapped_differs += u32::from(bits(&right) != bits(&wrong));
                }
            }
        }
    }
    // The control: a view that passed them the other way round would have been seen.
    assert!(compared > 300, "{compared}");
    assert!(swapped_differs > 300, "{swapped_differs} of {compared}");
}

/// A crowd: the pairs in order, each with what `contact` says, and no pair of the crowd without its
/// contact. The loop over all pairs is the oracle; it uses no tree.
#[test]
fn a_crowd_has_the_contacts_that_a_loop_over_all_pairs_finds_in_the_order_of_the_keys() {
    let mut random = Random(0x0659_0002);
    let mut world = world();
    let mut shapes = Vec::new();
    for k in 0..40 {
        let kind = if k % 5 == 0 {
            BodyType::Static
        } else {
            BodyType::Dynamic
        };
        let body = body(&mut world, kind, random.vec(1.5), random.rotation());
        shapes.push((shape(&mut world, body, KINDS[k % 4]), kind));
    }
    let mut expected = Vec::new();
    for (i, (low, low_type)) in shapes.iter().enumerate() {
        for (high, high_type) in &shapes[i + 1..] {
            if *low_type == BodyType::Static && *high_type == BodyType::Static {
                continue;
            }
            let (a, b) = (world.posed(low.index()), world.posed(high.index()));
            let hulls = world.assets.hulls();
            let mut limits = LimitHits::default();
            let found = contact(&a, &b, SPECULATIVE_MARGIN, hulls, &mut limits).expect("shapes");
            if found.count > 0 {
                expected.push((ShapePair { a: *low, b: *high }, bits(&found)));
            }
        }
    }
    assert!(expected.len() > 50, "{}", expected.len());
    let found = contacts(&world);
    let found: Vec<_> = found.iter().map(|c| (c.pair, bits(&c.contact))).collect();
    assert_eq!(found, expected);
}

/// The points in the world are the points in the frame of the first shape: here the frame is turned
/// by a quarter about Z and moved, so both can be written down.
#[test]
fn the_places_are_in_the_world_and_on_the_first_shape() {
    let mut world = world();
    let quarter = Quat {
        x: 0.0,
        y: 0.0,
        z: core::f32::consts::FRAC_1_SQRT_2,
        w: core::f32::consts::FRAC_1_SQRT_2,
    };
    let floor = body(&mut world, BodyType::Static, v(10.0, 20.0, 30.0), quarter);
    // Its local X, 0.5 long, points up; the ball lies on it, 1 cm above.
    shape(&mut world, floor, KINDS[1]);
    let ball = body(
        &mut world,
        BodyType::Dynamic,
        v(10.0, 21.01, 30.0),
        Quat::IDENTITY,
    );
    shape(&mut world, ball, KINDS[0]);
    let found = contacts(&world);
    assert_eq!(found.len(), 1);
    let (place, normal) = (found[0].places[0], found[0].contact.normal);
    assert!((place - v(10.0, 20.5, 30.0)).length() < 1.0e-5, "{place:?}");
    assert!((normal - v(0.0, 1.0, 0.0)).length() < 1.0e-5, "{normal:?}");
    assert!((found[0].contact.points[0].separation - 0.01).abs() < 1.0e-5);
}

/// A buffer that is too small gets the count; the view changes no state, asks nothing of the last
/// step, and says the same before a step, after a restore and twice in a row.
#[test]
fn the_view_counts_what_it_cannot_hold_and_changes_nothing() {
    let mut random = Random(0x0659_0003);
    let mut world = world();
    for k in 0..24 {
        let body = body(
            &mut world,
            BodyType::Dynamic,
            random.vec(1.0),
            random.rotation(),
        );
        shape(&mut world, body, KINDS[k % 4]);
    }
    let hash = world.state_hash();
    let all = contacts(&world);
    assert!(all.len() > 10);
    let mut small = vec![DebugContact::NONE; all.len() - 1];
    let needed = all.len() as u64;
    assert_eq!(
        world.debug_contacts(&mut small),
        Err(PhysError::BufferTooSmall { needed })
    );
    assert_eq!(
        world.debug_contacts(&mut []),
        Err(PhysError::BufferTooSmall { needed })
    );
    let mut exact = vec![DebugContact::NONE; all.len()];
    assert_eq!(world.debug_contacts(&mut exact), Ok(all.len()));
    assert_eq!(exact, all);
    assert_eq!(world.state_hash(), hash);

    // It is about now, not about the last step: a step moves the bodies and with them the contacts,
    // and a world that never made a step shows the contacts of the state it was given.
    let Err(PhysError::BufferTooSmall { needed }) = world.write_image(&mut []) else {
        panic!("an image has bytes");
    };
    let mut image = vec![0u8; needed as usize];
    world.write_image(&mut image).expect("room");
    let mut saved = RollbackSnapshot::new();
    world.save_rollback(&mut saved).expect("usable");
    world.step().expect("a tick");
    let after = contacts(&world);
    assert_ne!(after, all);

    let mut table = AssetTable::new(1).expect("room");
    table
        .register_hull(HULL, &hull_points())
        .expect("the same hull");
    let capacities = world.config().capacities;
    let loaded = World::read_image(&image, &table, &capacities).expect("its image");
    assert_eq!(contacts(&loaded), all);
    world.restore_rollback(&saved).expect("its own snapshot");
    assert_eq!(contacts(&world), all);
}

/// A world with a number that is not finite refuses the view, as it refuses the queries.
#[test]
fn a_poisoned_world_shows_no_contacts() {
    let mut world = world();
    let body = body(&mut world, BodyType::Dynamic, Vec3::ZERO, Quat::IDENTITY);
    shape(&mut world, body, KINDS[0]);
    assert_eq!(world.debug_contacts(&mut []), Ok(0));
    // A velocity at the edge of f32 and a gravity scale that takes it over.
    world.hot[0].linear_velocity = v(0.0, -f32::MAX, 0.0);
    world.cold[0].gravity_scale = f32::MAX;
    assert_eq!(world.step(), Err(PhysError::NonFinite));
    let refused = Err(PhysError::WorldPoisoned);
    assert_eq!(world.debug_contacts(&mut []), refused);
}
