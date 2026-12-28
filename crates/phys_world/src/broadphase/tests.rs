//! Unit tests of the broad-phase of a world. The expected pairs come from the words of
//! `docs/spec/MATH.md` 5.3 over all pairs of shapes, not from the trees.

use super::*;
use crate::body::{BodyDesc, BodyHandle, ShapeDesc, ShapeKind, WakeMode};
use crate::config::WorldConfig;
use crate::{AssetTable, RollbackSnapshot};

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

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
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
        loop {
            let q = [
                self.signed(1.0),
                self.signed(1.0),
                self.signed(1.0),
                self.signed(1.0),
            ];
            let length = q.iter().map(|x| x * x).sum::<f32>().sqrt();
            if length > 0.1 && length <= 1.0 {
                return Quat {
                    x: q[0] / length,
                    y: q[1] / length,
                    z: q[2] / length,
                    w: q[3] / length,
                };
            }
        }
    }
}

fn config(pairs: u32) -> WorldConfig {
    WorldConfig {
        capacities: Capacities {
            bodies: 64,
            shapes: 128,
            assets: 2,
            pairs,
        },
        ..WorldConfig::default()
    }
}

const HULL: u64 = 3;

fn hull_points() -> Vec<Vec3> {
    vec![
        v(-0.4, -0.3, -0.5),
        v(0.6, -0.2, -0.4),
        v(0.1, 0.7, -0.3),
        v(0.0, 0.1, 0.8),
        v(0.5, 0.5, 0.4),
    ]
}

fn world_with(pairs: u32) -> World {
    let mut world = World::new(&config(pairs)).expect("a world");
    world.register_hull(HULL, &hull_points()).expect("a hull");
    world
}

fn kind(random: &mut Random) -> ShapeKind {
    match random.below(4) {
        0 => ShapeKind::Sphere { radius: 0.5 },
        1 => ShapeKind::Capsule {
            radius: 0.25,
            half_height: 0.5,
        },
        2 => ShapeKind::Box {
            half_extents: v(0.5, 0.25, 0.75),
        },
        _ => ShapeKind::Hull { asset: HULL },
    }
}

fn add_shape(world: &mut World, random: &mut Random, body: BodyHandle) -> ShapeHandle {
    let desc = ShapeDesc {
        kind: kind(random),
        local_position: random.vec(0.5),
        local_rotation: random.rotation(),
        ..ShapeDesc::default()
    };
    world.create_shape(body, &desc).expect("room")
}

fn add_body(world: &mut World, random: &mut Random, size: f32) -> BodyHandle {
    let body_type = match random.below(5) {
        0 => BodyType::Static,
        1 => BodyType::Kinematic,
        _ => BodyType::Dynamic,
    };
    let moves = random.below(4) != 0;
    let body = world
        .create_body(&BodyDesc {
            body_type,
            position: random.vec(size),
            rotation: random.rotation(),
            linear_velocity: if moves { random.vec(20.0) } else { Vec3::ZERO },
            angular_velocity: if moves { random.vec(5.0) } else { Vec3::ZERO },
            enabled: random.below(8) != 0,
            ..BodyDesc::default()
        })
        .expect("room");
    for _ in 0..random.below(4) {
        add_shape(world, random, body);
    }
    if random.below(5) == 0 {
        world.set_asleep(body, true).expect("alive");
    }
    body
}

/// The boxes the trees hold, by shape slot.
fn boxes(world: &World) -> Vec<Option<Aabb>> {
    (0..world.shapes.len() as u32)
        .map(|slot| world.broad.trees.box_of(slot))
        .collect()
}

/// The pairs of `MATH.md` 5.3, by asking every two shapes: their bodies are different and
/// enabled; one of the bodies is dynamic and awake, or kinematic with a velocity; and the
/// enlarged boxes overlap, or the motion box of a shape of a moving kinematic body overlaps
/// the other's enlarged box.
fn expected(world: &World) -> Vec<u64> {
    let enlarged = boxes(world);
    let seconds = f64::from(world.substep) * f64::from(world.config.substeps);
    let moving = |hot: &BodyHot| {
        hot.body_type() == BodyType::Kinematic
            && (hot.linear_velocity != Vec3::ZERO || hot.angular_velocity != Vec3::ZERO)
    };
    let way = |slot: usize| {
        let record = &world.shapes[slot];
        let hot = &world.hot[record.body as usize];
        moving(hot).then(|| {
            let at = Frame::of_shape(
                hot.position,
                hot.orientation,
                world.cold[record.body as usize].center_of_mass,
                record.local_position,
                record.local_rotation,
            );
            let motion = Motion::steady(
                hot.position,
                hot.linear_velocity,
                hot.angular_velocity,
                seconds,
            );
            record
                .geometry
                .motion_box(&at, &motion, world.assets.hulls())
                .expect("a registered hull")
                .outward()
        })
    };
    let mut keys = Vec::new();
    for a in 0..world.shapes.len() {
        for b in a + 1..world.shapes.len() {
            let (first, second) = (&world.shapes[a], &world.shapes[b]);
            if !first.in_use || !second.in_use || first.body == second.body {
                continue;
            }
            let hot = [
                &world.hot[first.body as usize],
                &world.hot[second.body as usize],
            ];
            let acts = |hot: &BodyHot| {
                (hot.body_type() == BodyType::Dynamic && !hot.asleep()) || moving(hot)
            };
            if !hot[0].enabled() || !hot[1].enabled() || !(acts(hot[0]) || acts(hot[1])) {
                continue;
            }
            let (box_a, box_b) = (enlarged[a].expect("a leaf"), enlarged[b].expect("a leaf"));
            if box_a.overlaps(&box_b)
                || way(a).is_some_and(|way| way.overlaps(&box_b))
                || way(b).is_some_and(|way| way.overlaps(&box_a))
            {
                keys.push(((a as u64) << 32) | b as u64);
            }
        }
    }
    keys
}

/// Every shape in use has a leaf with a box that holds its reach box, the stored box is
/// that box, and no other slot has a leaf.
fn check_boxes(world: &World) {
    for (slot, record) in world.shapes.iter().enumerate() {
        let leaf = world.broad.trees.box_of(slot as u32);
        if !record.in_use {
            assert_eq!(leaf, None, "slot {slot}");
            assert_eq!(record.aabb, Aabb::ZERO, "slot {slot}");
            continue;
        }
        assert_eq!(leaf, Some(record.aabb), "slot {slot}");
        let body = record.body as usize;
        let pose = (world.hot[body].position, world.hot[body].orientation);
        let needed = reach(record, &world.cold[body], pose, world.assets.hulls());
        assert!(record.aabb.contains(&needed.outward()), "slot {slot}");
    }
}

fn random_command(world: &mut World, random: &mut Random, bodies: &mut Vec<BodyHandle>) {
    let body = bodies[random.below(bodies.len() as u64) as usize];
    match random.below(8) {
        0 => {
            if world.in_use(CapacityKind::Bodies) < 60 {
                bodies.push(add_body(world, random, 4.0));
            }
        }
        1 => {
            if bodies.len() > 10 {
                world.destroy_body(body).expect("alive");
                bodies.retain(|other| *other != body);
            }
        }
        2 => {
            if world.in_use(CapacityKind::Shapes) < 120 {
                add_shape(world, random, body);
            }
        }
        3 => {
            let slot = random.below(world.shapes.len() as u64) as usize;
            let record = &world.shapes[slot];
            if record.in_use {
                let handle = ShapeHandle::new(slot as u32, record.generation);
                world.destroy_shape(handle).expect("alive");
            }
        }
        4 => {
            let mut state = world.body_state(body).expect("alive");
            state.position = random.vec(4.0);
            state.rotation = random.rotation();
            // A static body takes no velocity; the call then changes nothing.
            let _ = world.set_body_state(body, &state, WakeMode::Wake);
        }
        5 => {
            let body_type = match random.below(3) {
                0 => BodyType::Static,
                1 => BodyType::Kinematic,
                _ => BodyType::Dynamic,
            };
            world.set_body_type(body, body_type).expect("alive");
        }
        6 => world
            .set_enabled(body, random.below(3) != 0)
            .expect("alive"),
        _ => world.set_asleep(body, random.below(2) == 0).expect("alive"),
    }
}

#[test]
fn the_pairs_of_every_step_are_those_of_the_rule() {
    // Worlds of every mix of types, sleep, enabling and speed, with commands between the
    // steps. What the sample must hold is counted, so that it cannot be empty.
    let (mut total, mut by_motion) = (0usize, 0usize);
    for seed in 0..12u64 {
        let mut random = Random(seed);
        let mut world = world_with(20_000);
        let mut bodies: Vec<BodyHandle> = (0..40)
            .map(|_| add_body(&mut world, &mut random, 4.0))
            .collect();
        check_boxes(&world);
        for _ in 0..25 {
            let want = expected(&world);
            let enlarged = boxes(&world);
            by_motion += want
                .iter()
                .filter(|key| {
                    let (a, b) = ((*key >> 32) as usize, (**key & 0xFFFF_FFFF) as usize);
                    !enlarged[a]
                        .expect("a leaf")
                        .overlaps(&enlarged[b].expect("a leaf"))
                })
                .count();
            total += want.len();
            let report = world.step().expect("a tick");
            assert_eq!(world.broad.pairs, want);
            assert_eq!(report.pairs as usize, want.len());
            assert_eq!(world.in_use(CapacityKind::Pairs) as usize, want.len());
            check_boxes(&world);
            for _ in 0..3 {
                random_command(&mut world, &mut random, &mut bodies);
                check_boxes(&world);
            }
        }
    }
    assert!(total > 3_000, "{total} pairs");
    assert!(by_motion > 50, "{by_motion} pairs by a motion box alone");
}

#[test]
fn a_pair_of_two_moving_kinematic_shapes_is_listed_once_however_it_is_found() {
    // Two kinematic bodies on a line, over distances and speeds at which neither, the
    // first, the second or both questions find the other one.
    let mut ways = [0u32; 4];
    for gap in [1.1f32, 1.3, 1.6, 2.5] {
        for speeds in [(0.0, -60.0), (60.0, 0.0), (60.0, -60.0), (1.0, 1.0)] {
            let mut world = world_with(8);
            for (x, speed) in [(0.0, speeds.0), (gap, speeds.1)] {
                let body = world
                    .create_body(&BodyDesc {
                        body_type: BodyType::Kinematic,
                        position: v(x, 0.0, 0.0),
                        // Both bodies move, also when the speed on the line is 0.
                        linear_velocity: v(speed, 1.0, 0.0),
                        ..BodyDesc::default()
                    })
                    .expect("room");
                world
                    .create_shape(body, &ShapeDesc::default())
                    .expect("room");
            }
            let want = expected(&world);
            // Stage 1 alone writes scratch only, so it can be looked at before the step.
            world.find_pairs().expect("room");
            let box_of = |slot: u32| world.shapes[slot as usize].aabb;
            let motion = |slot: u32| *motion_of(&world.broad.motions, slot).expect("it moves");
            let first = motion(0).overlaps(&box_of(1));
            let second = motion(1).overlaps(&box_of(0));
            ways[usize::from(first) + 2 * usize::from(second)] += 1;
            assert_eq!(world.step().expect("a tick").pairs as usize, want.len());
            assert_eq!(world.broad.pairs, want);
        }
    }
    // The four cases are all in the sample: neither, the first, the second, both.
    assert!(ways.iter().all(|count| *count > 0), "{ways:?}");
}

#[test]
fn who_asks_is_who_the_rule_names() {
    for body_type in [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic] {
        for enabled in [false, true] {
            for asleep in [false, true] {
                for (linear, angular) in [
                    (Vec3::ZERO, Vec3::ZERO),
                    (v(0.0, 0.0, -1.0e-30), Vec3::ZERO),
                    (Vec3::ZERO, v(0.0, 2.0, 0.0)),
                ] {
                    let mut hot = BodyHot::EMPTY;
                    hot.set_body_type(body_type);
                    hot.set_enabled(enabled);
                    hot.set_asleep(asleep);
                    hot.linear_velocity = linear;
                    hot.angular_velocity = angular;
                    let moves = linear != Vec3::ZERO || angular != Vec3::ZERO;
                    let kinematic = body_type == BodyType::Kinematic && moves;
                    assert_eq!(moves_by_itself(&hot), kinematic);
                    let dynamic = body_type == BodyType::Dynamic && !asleep;
                    assert_eq!(asks(&hot), enabled && (dynamic || kinematic));
                }
            }
        }
    }
    assert_eq!(group_of(BodyType::Static), Group::Static);
    assert_eq!(group_of(BodyType::Kinematic), Group::Moving);
    assert_eq!(group_of(BodyType::Dynamic), Group::Moving);
}

#[test]
fn a_box_is_kept_while_it_holds_what_it_must_and_else_made_with_the_margin() {
    let mut random = Random(5);
    let (mut kept, mut made) = (0, 0);
    for _ in 0..2000 {
        let corner = random.vec(10.0);
        let size = f64::from(random.signed(1.0).abs());
        let around = |by: f64| WideAabb {
            min: [corner.x, corner.y, corner.z].map(|x| f64::from(x) - by),
            max: [corner.x, corner.y, corner.z].map(|x| f64::from(x) + by),
        };
        let needed = around(size);
        let stored = around(size + f64::from(random.signed(0.2))).outward();
        let result = refitted(stored, &needed);
        assert!(result.contains(&needed.outward()));
        if stored.contains(&needed.outward()) {
            assert_eq!(result, stored);
            kept += 1;
        } else {
            assert_eq!(result, needed.grown(AABB_MARGIN).outward());
            made += 1;
        }
        // A box that was made is kept the next time.
        assert_eq!(refitted(result, &needed), result);
    }
    assert!(kept > 500 && made > 500, "{kept} {made}");
}

/// Five poses of the straight way with one turn, the short way round, from `start` to
/// `end`: the start itself, three between, and the end itself.
fn poses_between(start: (Vec3, Quat), end: (Vec3, Quat)) -> [(Vec3, Quat); 5] {
    let ((x, a), (y, b)) = (start, end);
    // `b` and `-b` are one orientation. The nearer of the two gives the short way.
    let same_side = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w >= 0.0;
    let sign = if same_side { 1.0 } else { -1.0 };
    let at = |s: f32| {
        let mix = |p: f32, q: f32| p * (1.0 - s) + q * s;
        let turned = Quat {
            x: mix(a.x, sign * b.x),
            y: mix(a.y, sign * b.y),
            z: mix(a.z, sign * b.z),
            w: mix(a.w, sign * b.w),
        };
        (
            v(mix(x.x, y.x), mix(x.y, y.y), mix(x.z, y.z)),
            turned.normalized(),
        )
    };
    [start, at(0.25), at(0.5), at(0.75), end]
}

#[test]
fn a_step_stores_the_box_of_the_whole_motion_of_a_dynamic_shape() {
    // `MATH.md` 5.2, "Stage 6 uses the box as the reach box of every awake dynamic shape";
    // `docs/DECISIONS.md` D-045, point 10. The stored box is state, and the sweep of Phase
    // 10 will read it. After a tick it holds the reach box at the start, at the end and on
    // the way between. What the substeps do beside that way is not judged here.
    //
    // Two rules that hold less are tried on the same motions, so that the sample is known
    // to tell them apart: the box of the end alone (the gate review's mutation m16), and
    // the box around the start and the end, which a turning corner leaves in between.
    let (mut shapes, mut end_alone_fails, mut both_ends_fail) = (0, 0, 0);
    for seed in 60..72u64 {
        let mut random = Random(seed);
        let mut world = world_with(20_000);
        for k in 0..40 {
            // Every speed with every spin, from a body at rest to 1.7 m and more than a
            // quarter turn in a tick.
            let speed = [0.0, 1.0, 10.0, 100.0][k % 4];
            let spin = [0.0, 5.0, 50.0, 80.0][k / 4 % 4];
            let body = world
                .create_body(&BodyDesc {
                    position: random.vec(4.0),
                    rotation: random.rotation(),
                    linear_velocity: random.vec(speed),
                    angular_velocity: random.vec(spin),
                    ..BodyDesc::default()
                })
                .expect("room");
            for _ in 0..1 + random.below(3) {
                // Far from the centre, so that a turn moves them far.
                let desc = ShapeDesc {
                    kind: kind(&mut random),
                    local_position: random.vec(2.0),
                    local_rotation: random.rotation(),
                    ..ShapeDesc::default()
                };
                world.create_shape(body, &desc).expect("room");
            }
        }
        for _ in 0..6 {
            let before = world.shapes.clone();
            let starts: Vec<(Vec3, Quat)> = world
                .hot
                .iter()
                .map(|hot| (hot.position, hot.orientation))
                .collect();
            world.step().expect("a tick");
            check_boxes(&world);
            let hulls = world.assets.hulls();
            for (slot, record) in world.shapes.iter().enumerate() {
                let body = record.body as usize;
                let cold = &world.cold[body];
                let start = starts[body];
                let end = (world.hot[body].position, world.hot[body].orientation);
                let needs = poses_between(start, end).map(|pose| reach(record, cold, pose, hulls));
                let holds_the_way = |stored: &Aabb| {
                    needs.iter().enumerate().all(|(k, need)| {
                        // The poses between are this test's own and rounded to `f32`.
                        let rounding = if k == 0 || k == 4 { 0.0 } else { 1.0e-5 };
                        stored.contains(&need.grown(-rounding).outward())
                    })
                };
                assert!(
                    holds_the_way(&record.aabb),
                    "seed {seed}, slot {slot}: the stored box {:?} does not hold the way from \
                     {start:?} to {end:?}",
                    record.aabb
                );
                // Not larger than the rule says either: the old box or the rule's new one.
                let motion = record
                    .geometry
                    .motion_box(
                        &frame(record, cold, start),
                        &Motion::between(start, end),
                        hulls,
                    )
                    .expect("a registered hull");
                let old = before[slot].aabb;
                assert_eq!(
                    record.aabb,
                    refitted(old, &motion),
                    "seed {seed}, slot {slot}"
                );

                let mut both = needs[0];
                both.include(needs[4].min);
                both.include(needs[4].max);
                shapes += 1;
                end_alone_fails += u32::from(!holds_the_way(&refitted(old, &needs[4])));
                both_ends_fail += u32::from(!holds_the_way(&refitted(old, &both)));
            }
        }
    }
    assert!(
        end_alone_fails > 2_000 && both_ends_fail > 50,
        "of {shapes} motions {end_alone_fails} and {both_ends_fail} tell the rules apart"
    );
}

#[test]
fn the_motion_list_is_searched_by_shape() {
    let boxed = |x: f32| Aabb {
        min: v(x, 0.0, 0.0),
        max: v(x + 1.0, 1.0, 1.0),
    };
    let list: Vec<(u32, Aabb)> = [2u32, 3, 9, 40].map(|k| (k, boxed(k as f32))).to_vec();
    for shape in 0..50u32 {
        let want = [2, 3, 9, 40].contains(&shape).then(|| boxed(shape as f32));
        assert_eq!(motion_of(&list, shape).copied(), want);
    }
    assert_eq!(motion_of(&[], 0), None);
}

/// A row of `n` balls that overlap their neighbours.
fn row(world: &mut World, n: u32) -> Vec<(BodyHandle, ShapeHandle)> {
    (0..n)
        .map(|k| {
            let body = world
                .create_body(&BodyDesc {
                    position: v(k as f32 * 0.9, 0.0, 0.0),
                    ..BodyDesc::default()
                })
                .expect("room");
            let shape = world
                .create_shape(body, &ShapeDesc::default())
                .expect("room");
            (body, shape)
        })
        .collect()
}

const NO_PAIR: ShapePair = ShapePair {
    a: ShapeHandle::NONE,
    b: ShapeHandle::NONE,
};

#[test]
fn a_step_with_more_pairs_than_room_changes_nothing_and_says_how_many() {
    for n in [3u32, 8, 20] {
        let needed = n - 1;
        for room in [0, 1, needed - 1, needed, needed + 5] {
            let mut world = world_with(room);
            row(&mut world, n);
            let before = world.state_hash().expect("usable");
            let records = world.shapes.clone();
            if room >= needed {
                assert_eq!(world.step().expect("room").pairs, needed);
                assert!(world.broad.found.capacity() == room as usize);
                continue;
            }
            for _ in 0..2 {
                assert_eq!(
                    world.step(),
                    Err(PhysError::CapacityExceeded {
                        kind: CapacityKind::Pairs,
                        needed
                    })
                );
                assert_eq!(world.state_hash(), Ok(before));
                assert_eq!((world.tick(), world.poisoned), (0, false));
                assert_eq!(world.shapes, records);
                assert_eq!(world.in_use(CapacityKind::Pairs), 0);
                // The buffer was not grown to hold them.
                assert_eq!(world.broad.found.capacity(), room as usize);
            }
        }
    }
}

#[test]
fn a_refused_step_leaves_the_list_of_the_last_completed_one() {
    let mut world = world_with(3);
    row(&mut world, 4);
    assert_eq!(world.step().expect("room").pairs, 3);
    let mut list = [NO_PAIR; 3];
    assert_eq!(world.debug_pairs(&mut list), Ok(3));
    // One more ball in the middle of them, and there is no room.
    let body = world
        .create_body(&BodyDesc {
            position: v(1.3, 0.0, 0.0),
            ..BodyDesc::default()
        })
        .expect("room");
    world
        .create_shape(body, &ShapeDesc::default())
        .expect("room");
    assert!(matches!(
        world.step(),
        Err(PhysError::CapacityExceeded { .. })
    ));
    let mut after = [NO_PAIR; 3];
    assert_eq!(world.debug_pairs(&mut after), Ok(3));
    assert_eq!(after, list);
}

#[test]
fn the_debug_views_say_how_much_room_they_need() {
    let mut world = world_with(16);
    assert_eq!(world.debug_pairs(&mut []), Ok(0));
    assert_eq!(world.debug_aabbs(&mut []), Ok(0));
    let balls = row(&mut world, 5);
    world.destroy_shape(balls[1].1).expect("alive");
    let none = ShapeAabb {
        shape: ShapeHandle::NONE,
        aabb: Aabb::ZERO,
    };
    // No step was made yet: no pairs, and every box is there.
    assert_eq!(world.debug_pairs(&mut []), Ok(0));
    for room in 0..4usize {
        assert_eq!(
            world.debug_aabbs(&mut vec![none; room]),
            Err(PhysError::BufferTooSmall { needed: 4 })
        );
    }
    let mut list = [none; 6];
    assert_eq!(world.debug_aabbs(&mut list), Ok(4));
    let slots: Vec<u32> = list[..4].iter().map(|entry| entry.shape.index()).collect();
    assert_eq!(slots, [0, 2, 3, 4]);
    for entry in &list[..4] {
        assert_eq!(entry.aabb, world.shapes[entry.shape.index() as usize].aabb);
        assert_eq!(entry.shape.generation(), 1);
    }
    assert_eq!(list[4..], [none; 2]);

    assert_eq!(world.step().expect("a tick").pairs, 2);
    assert_eq!(
        world.debug_pairs(&mut [NO_PAIR]),
        Err(PhysError::BufferTooSmall { needed: 2 })
    );
    let mut pairs = [NO_PAIR; 3];
    assert_eq!(world.debug_pairs(&mut pairs), Ok(2));
    assert_eq!(
        pairs,
        [
            ShapePair {
                a: balls[2].1,
                b: balls[3].1
            },
            ShapePair {
                a: balls[3].1,
                b: balls[4].1
            },
            NO_PAIR
        ]
    );
}

#[test]
fn a_pair_names_the_shape_it_was_found_for_also_after_its_slot_is_used_again() {
    let mut world = world_with(16);
    let balls = row(&mut world, 2);
    world.step().expect("a tick");
    world.destroy_shape(balls[1].1).expect("alive");
    let again = world
        .create_shape(balls[1].0, &ShapeDesc::default())
        .expect("room");
    assert_eq!(again.index(), balls[1].1.index());
    assert_ne!(again, balls[1].1);
    let mut pairs = [NO_PAIR];
    assert_eq!(world.debug_pairs(&mut pairs), Ok(1));
    assert_eq!((pairs[0].a, pairs[0].b), (balls[0].1, balls[1].1));
    // The next step finds the new shape.
    world.step().expect("a tick");
    assert_eq!(world.debug_pairs(&mut pairs), Ok(1));
    assert_eq!((pairs[0].a, pairs[0].b), (balls[0].1, again));
}

#[test]
fn trees_built_again_hold_the_same_boxes_and_find_the_same_pairs() {
    for seed in 20..26u64 {
        let mut random = Random(seed);
        let (mut world, mut twin) = (world_with(20_000), world_with(20_000));
        for _ in 0..40 {
            let start = random.0;
            add_body(&mut world, &mut random, 4.0);
            let after = random.0;
            random.0 = start;
            add_body(&mut twin, &mut random, 4.0);
            assert_eq!(random.0, after);
        }
        for tick in 0..30 {
            if tick % 7 == 3 {
                let before = boxes(&world);
                world.rebuild_broadphase().expect("usable");
                assert_eq!(boxes(&world), before);
                // A debug view of the last step, and the rebuild is no step.
                assert_eq!(world.broad.pairs, twin.broad.pairs);
            }
            assert_eq!(world.step(), twin.step());
            assert_eq!(world.broad.pairs, twin.broad.pairs);
            assert_eq!(world.state_hash(), twin.state_hash());
        }
    }
}

/// The world's image with the stored box of one shape replaced.
fn image_with_box(world: &World, slot: usize, aabb: Aabb) -> Vec<u8> {
    let mut edited = World::new(world.config()).expect("a world");
    edited.register_hull(HULL, &hull_points()).expect("a hull");
    let mut snapshot = RollbackSnapshot::new();
    world.save_rollback(&mut snapshot).expect("usable");
    edited.restore_rollback(&snapshot).expect("the same assets");
    edited.shapes[slot].aabb = aabb;
    image(&edited)
}

fn image(world: &World) -> Vec<u8> {
    let Err(PhysError::BufferTooSmall { needed }) = world.write_image(&mut []) else {
        panic!("an image is never empty");
    };
    let mut bytes = vec![0u8; needed as usize];
    world
        .write_image(&mut bytes)
        .expect("the room it asked for");
    bytes
}

fn load(bytes: &[u8]) -> World {
    let mut table = AssetTable::new(2).expect("a table");
    table.register_hull(HULL, &hull_points()).expect("a hull");
    World::read_image(bytes, &table, &config(64).capacities).expect("a valid image")
}

#[test]
fn a_stored_box_that_does_not_hold_its_shape_is_kept_and_not_used() {
    let mut world = world_with(64);
    row(&mut world, 3);
    let honest = world.shapes[1].aabb;
    let small = Aabb {
        min: v(50.0, 0.0, 0.0),
        max: v(50.5, 0.5, 0.5),
    };
    let large = Aabb {
        min: v(-30.0, -30.0, -30.0),
        max: v(30.0, 30.0, 30.0),
    };
    for (stored, used) in [(small, honest), (large, large), (honest, honest)] {
        let bytes = image_with_box(&world, 1, stored);
        let mut loaded = load(&bytes);
        // The stored bytes stay as they came; the trees hold a box that can be used.
        assert_eq!(image(&loaded), bytes);
        assert_eq!(loaded.shapes[1].aabb, stored);
        assert_eq!(loaded.broad.trees.box_of(1), Some(used));
        assert_eq!(loaded.step().expect("a tick").pairs, 2);
        // The refit of the step repaired a wrong box, and kept one that holds the shape.
        check_boxes(&loaded);
        assert_eq!(loaded.shapes[1].aabb == stored, stored == used);
    }
}

#[test]
fn the_tree_follows_a_stored_box_that_becomes_right_again() {
    // A loaded state whose stored box does not hold the shape: the trees use another box.
    // The shape then moves to where the stored box does hold it, and the refit keeps the
    // stored box. From then on the trees must hold that one too. If they kept the other,
    // this world and a copy loaded from its image could list different pairs.
    //
    // A step does that to a kinematic shape only (the motion box of a dynamic shape holds
    // the place it starts from), and a command does it to every shape.
    let ahead = Aabb {
        min: v(0.2, -2.0, -2.0),
        max: v(9.0, 2.0, 2.0),
    };
    for body_type in [BodyType::Kinematic, BodyType::Dynamic, BodyType::Static] {
        let mut world = world_with(64);
        let body = world
            .create_body(&BodyDesc {
                body_type,
                // 1 m in a tick.
                linear_velocity: v(60.0, 0.0, 0.0),
                ..BodyDesc::default()
            })
            .expect("room");
        world
            .create_shape(body, &ShapeDesc::default())
            .expect("room");
        let mut loaded = load(&image_with_box(&world, 0, ahead));
        assert_eq!(loaded.shapes[0].aabb, ahead);
        assert_ne!(loaded.broad.trees.box_of(0), Some(ahead));
        if body_type == BodyType::Kinematic {
            loaded.step().expect("a tick");
        } else {
            let mut state = loaded.body_state(body).expect("alive");
            state.position.x = 1.0;
            loaded
                .set_body_state(body, &state, WakeMode::Wake)
                .expect("valid");
        }
        assert_eq!(loaded.shapes[0].aabb, ahead, "the stored box is kept");
        check_boxes(&loaded);
        assert_eq!(boxes(&load(&image(&loaded))), boxes(&loaded));
    }
}

#[test]
fn a_restore_and_a_load_have_the_trees_of_their_state_and_no_pairs() {
    let mut random = Random(77);
    let mut world = world_with(20_000);
    let mut bodies: Vec<BodyHandle> = (0..40)
        .map(|_| add_body(&mut world, &mut random, 4.0))
        .collect();
    for _ in 0..10 {
        world.step().expect("a tick");
    }
    let mut saved = RollbackSnapshot::new();
    world.save_rollback(&mut saved).expect("usable");
    let want_boxes = boxes(&world);
    let bytes = image(&world);
    let mut pairs = Vec::new();
    let mut run = |world: &mut World, first: bool| {
        for tick in 0..10usize {
            world.step().expect("a tick");
            if first {
                pairs.push(world.broad.pairs.clone());
            } else {
                assert_eq!(world.broad.pairs, pairs[tick]);
            }
        }
    };
    run(&mut world, true);
    // Go elsewhere before the restore.
    for _ in 0..60 {
        random_command(&mut world, &mut random, &mut bodies);
    }
    world.step().expect("a tick");
    world.restore_rollback(&saved).expect("its own snapshot");
    assert_eq!(boxes(&world), want_boxes);
    assert!(world.broad.pairs.is_empty());
    check_boxes(&world);
    run(&mut world, false);

    let mut table = AssetTable::new(2).expect("a table");
    table.register_hull(HULL, &hull_points()).expect("a hull");
    let mut loaded =
        World::read_image(&bytes, &table, &world.config().capacities).expect("its image");
    assert_eq!(boxes(&loaded), want_boxes);
    assert_eq!(loaded.in_use(CapacityKind::Pairs), 0);
    run(&mut loaded, false);
    assert_eq!(loaded.state_hash(), world.state_hash());
}

/// The trees of a world, node for node.
fn trees(world: &World) -> String {
    format!("{:?}", world.broad.trees)
}

#[test]
fn a_restore_copies_the_trees_that_were_saved() {
    // `NETCODE.md` 2: "the broad-phase tree is copied to save a rebuild". After a history
    // the trees are not those a rebuild gives, so equal nodes show the copy. It goes back
    // into the world it came from, and into another one that has room for exactly the
    // slots the snapshot uses and held other trees.
    let mut unlike_a_rebuild = 0;
    for seed in 40..48u64 {
        let mut random = Random(seed);
        let mut world = world_with(20_000);
        let mut bodies: Vec<BodyHandle> = (0..30)
            .map(|_| add_body(&mut world, &mut random, 4.0))
            .collect();
        for _ in 0..20 {
            random_command(&mut world, &mut random, &mut bodies);
            world.step().expect("a tick");
        }
        let mut saved = RollbackSnapshot::new();
        world.save_rollback(&mut saved).expect("usable");
        let (want, want_boxes) = (trees(&world), boxes(&world));

        let mut other = World::new(&WorldConfig {
            capacities: Capacities {
                bodies: world.hot.len() as u32,
                shapes: world.shapes.len() as u32,
                assets: 1,
                pairs: 20_000,
            },
            ..WorldConfig::default()
        })
        .expect("a world");
        other.register_hull(HULL, &hull_points()).expect("a hull");
        for _ in 0..5 {
            add_body(&mut other, &mut random, 4.0);
        }

        let mut first = Vec::new();
        for _ in 0..10 {
            let pairs = world.step().expect("a tick").pairs;
            first.push((pairs, world.state_hash().expect("usable")));
        }
        for world in [&mut world, &mut other] {
            let room = world.broad.room_bytes();
            world.restore_rollback(&saved).expect("room and assets");
            assert_eq!(trees(world), want);
            assert_eq!(world.broad.room_bytes(), room, "a restore takes no memory");
            check_boxes(world);
            // Trees built from the same state hold the same boxes.
            let mut table = AssetTable::new(1).expect("a table");
            table.register_hull(HULL, &hull_points()).expect("a hull");
            let mut again =
                World::read_image(&image(world), &table, &config(20_000).capacities).expect("ours");
            assert_eq!(boxes(&again), want_boxes);
            unlike_a_rebuild += u32::from(trees(&again) != want);
            for want in &first {
                for world in [&mut *world, &mut again] {
                    let pairs = world.step().expect("a tick").pairs;
                    assert_eq!((pairs, world.state_hash().expect("usable")), *want);
                }
            }
        }
    }
    assert!(unlike_a_rebuild > 8, "{unlike_a_rebuild} of 16");
}

/// The trees of a world, node for node, without the links from the shapes. That list is as long as
/// the highest slot that was ever in a tree, which a world from an image does not know.
fn nodes(world: &World) -> String {
    let all = trees(world);
    let (nodes, _) = all.split_once(", leaf_of").expect("the name of the field");
    nodes.to_string()
}

#[test]
fn a_world_from_an_image_has_the_same_trees_after_the_next_tick_that_arranges_them() {
    // `MATH.md` 5.3, D-058 point 1. No result shows the arrangement of a tree, and none may; so
    // only this test sees that nothing but the tick number starts it and nothing but the shapes
    // and their boxes go into it. Many shapes stand on one place, so that centres are equal. Some of
    // them are not there while the trees are arranged for the first time: when they come back they
    // get the old shape slots and new nodes, so the order of their nodes is not that of their
    // shapes, and a builder that breaks ties by node number gives the two worlds different trees.
    let (mut other_before, mut looks) = (0, 0);
    for seed in 60..72u64 {
        let mut random = Random(seed);
        let mut world = world_with(20_000);
        let mut bodies: Vec<BodyHandle> = (0..30)
            .map(|_| add_body(&mut world, &mut random, 3.0))
            .collect();
        let mut on_one_place = Vec::new();
        for k in 0..20u32 {
            let body_type = [BodyType::Static, BodyType::Kinematic][k as usize % 2];
            let position = v((k / 7) as f32, 0.0, 0.0);
            let desc = BodyDesc {
                body_type,
                position,
                ..BodyDesc::default()
            };
            let body = world.create_body(&desc).expect("room");
            let shape = world.create_shape(body, &ShapeDesc::default());
            on_one_place.push((body, shape.expect("room")));
        }
        for (_, shape) in on_one_place.iter().step_by(3) {
            world.destroy_shape(*shape).expect("alive");
        }
        let first = 1 + random.below(18);
        while world.tick() < first {
            world.step().expect("a tick");
            random_command(&mut world, &mut random, &mut bodies);
        }
        for (body, _) in on_one_place.iter().step_by(3) {
            world
                .create_shape(*body, &ShapeDesc::default())
                .expect("room");
        }
        let mut loaded = {
            let mut table = AssetTable::new(2).expect("a table");
            table.register_hull(HULL, &hull_points()).expect("a hull");
            let capacities = world.config().capacities;
            World::read_image(&image(&world), &table, &capacities).expect("its image")
        };
        let mut arranged = false;
        while world.tick() < first + 25 {
            looks += u32::from(!arranged);
            other_before += u32::from(!arranged && nodes(&loaded) != nodes(&world));
            arranged |= world.tick().is_multiple_of(ARRANGE_EVERY);
            assert_eq!(world.step(), loaded.step());
            if arranged {
                assert_eq!(nodes(&loaded), nodes(&world), "tick {}", world.tick());
            }
            // The same commands for both.
            let (at, list) = (random.0, bodies.clone());
            random_command(&mut world, &mut random, &mut bodies);
            let (mut again, mut list) = (Random(at), list);
            random_command(&mut loaded, &mut again, &mut list);
            if arranged {
                assert_eq!(nodes(&loaded), nodes(&world), "tick {}", world.tick());
            }
        }
        assert!(arranged);
        assert_eq!(loaded.state_hash(), world.state_hash());
    }
    // The two are other trees before that, or this test would show nothing.
    assert!(other_before * 10 > looks * 9, "{other_before} of {looks}");
}

#[test]
fn the_trees_are_arranged_in_every_tenth_tick_and_in_no_other() {
    let mut random = Random(5);
    let mut world = world_with(20_000);
    for _ in 0..40 {
        add_body(&mut world, &mut random, 4.0);
    }
    for _ in 0..35 {
        let (tick, before, held) = (world.tick(), trees(&world), boxes(&world));
        world.find_pairs().expect("room");
        assert_eq!(boxes(&world), held, "a box changed");
        let expected = tick % 10 == 0;
        assert_eq!(trees(&world) != before, expected, "tick {tick}");
        // A second look for pairs in the same tick, as after a refused step, changes nothing more.
        let once = trees(&world);
        world.find_pairs().expect("room");
        assert_eq!(trees(&world), once);
        world.step().expect("a tick");
    }
}

const KINDS: [CapacityKind; 4] = [
    CapacityKind::Bodies,
    CapacityKind::Shapes,
    CapacityKind::Assets,
    CapacityKind::Pairs,
];

/// The room every array has that depends on a capacity: bodies, shapes, pairs.
fn rooms(world: &World) -> [usize; 3] {
    let broad = &world.broad;
    let least = |list: &[usize]| list.iter().copied().min().expect("not empty");
    [
        least(&[
            world.hot.capacity(),
            world.cold.capacity(),
            world.body_free.capacity(),
            broad.starts.capacity(),
        ]),
        least(&[
            world.shapes.capacity(),
            world.shape_free.capacity(),
            broad.motions.capacity(),
            broad.generations.capacity(),
        ]),
        least(&[broad.pairs.capacity(), broad.found.capacity()]),
    ]
}

#[test]
fn reserve_gives_every_array_its_room_and_changes_no_state() {
    let mut world = world_with(16);
    row(&mut world, 9);
    world.step().expect("room");
    let hash = world.state_hash().expect("usable");
    let boxed = boxes(&world);
    let pairs = world.broad.pairs.clone();
    for (kind, count) in [
        (CapacityKind::Bodies, 500),
        (CapacityKind::Shapes, 900),
        (CapacityKind::Assets, 7),
        (CapacityKind::Pairs, 4000),
    ] {
        let others: Vec<u32> = KINDS.iter().map(|k| world.capacity(*k)).collect();
        let trees = world.broad.trees.room_bytes();
        world.reserve(kind, count).expect("within the limit");
        for (k, before) in KINDS.iter().zip(others) {
            let want = if *k == kind { count } else { before };
            assert_eq!(world.capacity(*k), want);
        }
        if kind == CapacityKind::Shapes {
            // Two nodes for a leaf less one, and one link: `tree.rs`.
            let trees_of_a_new_world = BoxTrees::with_room(900).expect("memory").room_bytes();
            assert!(world.broad.trees.room_bytes() >= trees_of_a_new_world);
        } else {
            assert_eq!(world.broad.trees.room_bytes(), trees);
        }
    }
    let [bodies, shapes, pair_room] = rooms(&world);
    assert!(bodies >= 500 && shapes >= 900 && pair_room >= 4000);
    assert_eq!(world.state_hash(), Ok(hash));
    assert_eq!(boxes(&world), boxed);
    assert_eq!(world.broad.pairs, pairs);

    // At or below the capacity: `Ok`, and nothing changes.
    let (room, bytes) = (rooms(&world), world.broad.room_bytes());
    for (kind, capacity) in KINDS.into_iter().zip([500, 900, 7, 4000]) {
        for count in [0, 1, capacity - 1, capacity] {
            assert_eq!(world.reserve(kind, count), Ok(()));
            assert_eq!(world.capacity(kind), capacity);
        }
    }
    // Above the limit: refused, and nothing changes.
    for kind in [
        CapacityKind::Bodies,
        CapacityKind::Shapes,
        CapacityKind::Pairs,
    ] {
        for count in [MAX_SLOTS + 1, u32::MAX] {
            assert_eq!(world.reserve(kind, count), Err(PhysError::InvalidArgument));
        }
    }
    assert_eq!((rooms(&world), world.broad.room_bytes()), (room, bytes));
    assert_eq!(world.state_hash(), Ok(hash));
    // Assets have no such limit: the number is only compared.
    assert_eq!(world.reserve(CapacityKind::Assets, u32::MAX), Ok(()));
    assert_eq!(world.capacity(CapacityKind::Assets), u32::MAX);
}

#[test]
fn a_full_world_goes_on_after_reserve() {
    let mut world = World::new(&WorldConfig {
        capacities: Capacities {
            bodies: 3,
            shapes: 3,
            assets: 0,
            pairs: 1,
        },
        ..WorldConfig::default()
    })
    .expect("a world");
    row(&mut world, 3);
    let refused = |kind, needed| Some(PhysError::CapacityExceeded { kind, needed });
    assert_eq!(world.step().err(), refused(CapacityKind::Pairs, 2));
    world.reserve(CapacityKind::Pairs, 2).expect("room");
    assert_eq!(world.step().expect("room").pairs, 2);

    let far = BodyDesc {
        position: v(0.0, 50.0, 0.0),
        ..BodyDesc::default()
    };
    assert_eq!(
        world.create_body(&far).err(),
        refused(CapacityKind::Bodies, 4)
    );
    world.reserve(CapacityKind::Bodies, 4).expect("room");
    let body = world.create_body(&far).expect("room");
    assert_eq!((body.index(), body.generation()), (3, 1));
    assert_eq!(
        world.create_shape(body, &ShapeDesc::default()).err(),
        refused(CapacityKind::Shapes, 4)
    );
    world.reserve(CapacityKind::Shapes, 4).expect("room");
    let shape = world
        .create_shape(body, &ShapeDesc::default())
        .expect("room");
    assert_eq!((shape.index(), shape.generation()), (3, 1));
    assert_eq!(
        world.register_hull(HULL, &hull_points()).err(),
        refused(CapacityKind::Assets, 1)
    );
    world.reserve(CapacityKind::Assets, 1).expect("room");
    world.register_hull(HULL, &hull_points()).expect("room");
    check_boxes(&world);
    assert_eq!(world.step().expect("room").pairs, 2);

    // An image of it is loaded with the capacities it has now.
    let bytes = image(&world);
    let mut table = AssetTable::new(1).expect("a table");
    table.register_hull(HULL, &hull_points()).expect("a hull");
    let loaded = World::read_image(&bytes, &table, &world.config().capacities).expect("room");
    assert_eq!(loaded.state_hash(), world.state_hash());
}

#[test]
fn a_poisoned_world_refuses_what_changes_it_and_still_answers_what_looks_at_it() {
    let mut world = world_with(16);
    row(&mut world, 3);
    world.step().expect("room");
    world.poisoned = true;
    for kind in KINDS {
        for count in [0, 1000, u32::MAX] {
            assert_eq!(world.reserve(kind, count), Err(PhysError::WorldPoisoned));
        }
    }
    assert_eq!(world.rebuild_broadphase(), Err(PhysError::WorldPoisoned));
    assert_eq!(KINDS.map(|kind| world.capacity(kind)), [64, 128, 2, 16]);
    assert_eq!(KINDS.map(|kind| world.in_use(kind)), [3, 3, 1, 2]);
    assert_eq!(world.debug_pairs(&mut [NO_PAIR; 2]), Ok(2));
    let none = ShapeAabb {
        shape: ShapeHandle::NONE,
        aabb: Aabb::ZERO,
    };
    assert_eq!(world.debug_aabbs(&mut [none; 3]), Ok(3));
}

#[test]
fn the_counts_are_what_exists() {
    let mut world = world_with(16);
    let count = |world: &World| KINDS.map(|kind| world.in_use(kind));
    assert_eq!(count(&world), [0, 0, 1, 0]);
    let balls = row(&mut world, 4);
    assert_eq!(count(&world), [4, 4, 1, 0]);
    world.step().expect("a tick");
    assert_eq!(count(&world), [4, 4, 1, 3]);
    world.destroy_body(balls[0].0).expect("alive");
    world.destroy_shape(balls[2].1).expect("alive");
    // The pairs are the last step's until the next step.
    assert_eq!(count(&world), [3, 2, 1, 3]);
    world.step().expect("a tick");
    assert_eq!(count(&world), [3, 2, 1, 0]);
    assert_eq!(KINDS.map(|kind| world.capacity(kind)), [64, 128, 2, 16]);
}
