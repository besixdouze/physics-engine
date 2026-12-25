//! AT-06-07 (gate item E4; `docs/spec/ACCEPTANCE.md`, Phase 6; the user's decision of 2026-12-24,
//! `docs/DECISIONS.md` D-056 and D-058): a world that is saved just before, at and just after a
//! tick in which the broad-phase trees are arranged anew goes on, bit for bit, as if it had not
//! been saved.
//!
//! `docs/spec/MATH.md` 5.3: "The tick number and nothing else starts it", and the shape of a tree is
//! not a result. This file uses the public API only and holds for an engine that never arranges its
//! trees as well. There is no tolerance: it is a comparison of bits.
//!
//! **How a counter is seen.** A rebuild that keeps a counter of its own gives every result right,
//! because no result depends on a tree. Only the trees are others than in the run that went on. The
//! one thing the API shows of them is what a query leaves in a buffer that is too small, in the
//! order of its walk. The engine says that this must not be used, and no host may; here it is the
//! window through which the trees are looked at, and nothing about its content is expected, only
//! that it is the same twice. If a later engine closes the window, the negative check fails and says
//! so.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::scene::{pair_list, shape_id};
use p06::on_all_processors;
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, CapacityKind, PhysError, QueryFilter, Ray,
    RayHit, RollbackSnapshot, ShapeAabb, ShapeDesc, ShapeHandle, ShapeKind, StepReport, Vec3,
    WakeMode, World,
};

/// The run that goes on takes this many ticks.
const LAST: u64 = 45;
/// The order's words: "saves at ticks 9, 10, 11, 19, 20 and 21".
const SAVES: [u64; 6] = [9, 10, 11, 19, 20, 21];
/// `MATH.md` 5.3: the trees are arranged in the ticks that this divides.
const EVERY: u64 = 10;
const SCENES: usize = 4;
const BODIES: usize = 36;
/// Half the side of the cube in which bodies are put.
const HALF: f64 = 4.0;
const PAIR_ROOM: u32 = 20_000;
const HULL: AssetId = 7;
/// Where four equal balls stand on top of each other, so that hits have equal distances.
const TWINS: V3 = [0.0, 0.0, 9.0];
const RAYS: usize = 24;
const VOLUMES: usize = 12;

/// Where a kinematic ball starts that creeps at 1 mm/s. In the whole run it goes less than 1 mm, and
/// its box has 0.1 m of room (`AABB_MARGIN`), so there is never a reason to make its box anew.
const CREEPER: V3 = [0.0, 0.0, -9.0];
const CREEP: V3 = [1.0e-3, 0.0, 0.0];

struct Host {
    world: World,
    /// The bodies that the commands may pick.
    bodies: Vec<BodyHandle>,
}

/// What a host is promised after a tick, bit for bit.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    report: StepReport,
    hash: u64,
    pairs: Vec<(u64, u64)>,
    boxes: Vec<(u64, [u32; 6])>,
    /// Every query between the commands and the step, and after the step.
    answers: Vec<u64>,
}

const PARTS: [&str; 5] = ["report", "hash", "pairs", "boxes", "queries"];

impl Seen {
    fn differs(&self, other: &Seen) -> [bool; 5] {
        [
            self.report != other.report,
            self.hash != other.hash,
            self.pairs != other.pairs,
            self.boxes != other.boxes,
            self.answers != other.answers,
        ]
    }
}

/// The pass rule: everything a host is promised is the same.
fn same(got: &Seen, want: &Seen) -> Result<(), String> {
    let differs = got.differs(want);
    let names: Vec<&str> = (0..5).filter(|k| differs[*k]).map(|k| PARTS[k]).collect();
    if names.is_empty() {
        Ok(())
    } else {
        Err(format!("not the same: {names:?}"))
    }
}

/// What the queries of one moment give, and what they leave in buffers that are one entry short.
#[derive(Default)]
struct Asked {
    answers: Vec<u64>,
    left: Vec<u64>,
    /// Two hits of one ray at one distance.
    ties: usize,
}

fn vec3(v: V3) -> Vec3 {
    base::vec3(v)
}

fn hull_points() -> Vec<Vec3> {
    [
        [0.5, 0.0, 0.1],
        [-0.4, 0.3, 0.0],
        [-0.3, -0.4, 0.1],
        [0.1, 0.1, 0.6],
        [0.0, -0.1, -0.5],
        [0.3, 0.4, -0.2],
    ]
    .map(vec3)
    .to_vec()
}

fn inside(rng: &mut Rng, half: f64) -> V3 {
    [0; 3].map(|_| rng.range(-half, half))
}

/// The same questions at every call: no number here depends on the world.
fn ask(world: &World) -> Asked {
    const NO_HIT: RayHit = RayHit {
        shape: ShapeHandle::NONE,
        body: BodyHandle::NONE,
        distance: -1.0,
        point: Vec3::ZERO,
        normal: Vec3::ZERO,
    };
    fn bits(hit: &RayHit, out: &mut Vec<u64>) {
        out.extend([hit.shape.to_bits(), hit.body.to_bits()]);
        let (p, n) = (hit.point, hit.normal);
        let numbers = [hit.distance, p.x, p.y, p.z, n.x, n.y, n.z];
        out.extend(numbers.map(|x| u64::from(x.to_bits())));
    }
    let mut rng = Rng::new(0xD056, 0x0607);
    let all = QueryFilter::default();
    let mut asked = Asked::default();
    let mut rays: Vec<(V3, V3, f64)> = (0..RAYS)
        .map(|_| {
            let from = inside(&mut rng, 1.5 * HALF);
            let to = inside(&mut rng, 0.5 * HALF);
            (from, unit(sub(to, from)), 14.0)
        })
        .collect();
    // From far away through the four balls, and from inside them.
    rays.push(([0.0, 0.0, 30.0], [0.0, 0.0, -1.0], 60.0));
    rays.push((TWINS, [0.0, -1.0, 0.0], 40.0));
    for (from, way, far) in rays {
        let ray = Ray {
            origin: vec3(from),
            direction: vec3(way),
            max_distance: far as f32,
        };
        match world.ray_cast(&ray, &all).expect("ray_cast") {
            Some(hit) => bits(&hit, &mut asked.answers),
            None => asked.answers.push(u64::MAX),
        }
        let mut out = [NO_HIT; 80];
        let count = world.ray_cast_all(&ray, &all, &mut out).expect("room");
        let hits = &out[..count as usize];
        asked.answers.push(u64::from(count));
        hits.iter().for_each(|hit| bits(hit, &mut asked.answers));
        let tied = hits.windows(2).filter(|h| h[0].distance == h[1].distance);
        asked.ties += tied.count();
        if count >= 2 {
            let short = &mut [NO_HIT; 80][..count as usize - 1];
            let needed = u64::from(count);
            assert_eq!(
                world.ray_cast_all(&ray, &all, short),
                Err(PhysError::BufferTooSmall { needed })
            );
            let left = short.iter().map(|hit| hit.shape.to_bits());
            asked.left.extend(left);
        }
    }
    for k in 0..VOLUMES {
        let at = vec3(inside(&mut rng, HALF));
        let turn = base::quat(rng.quat());
        let kind = if k % 2 == 0 {
            ShapeKind::Sphere { radius: 1.5 }
        } else {
            let half_extents = vec3([1.5, 1.0, 0.5]);
            ShapeKind::Box { half_extents }
        };
        let mut out = [ShapeHandle::NONE; 80];
        let count = world.overlap(&kind, at, turn, &all, &mut out);
        let count = count.expect("room") as usize;
        asked.answers.push(count as u64);
        let found = out[..count].iter().map(|shape| shape.to_bits());
        asked.answers.extend(found);
        if count >= 2 {
            let short = &mut [ShapeHandle::NONE; 80][..count - 1];
            let needed = count as u64;
            assert_eq!(
                world.overlap(&kind, at, turn, &all, short),
                Err(PhysError::BufferTooSmall { needed })
            );
            asked.left.extend(short.iter().map(|shape| shape.to_bits()));
        }
    }
    asked
}

fn some_shape(rng: &mut Rng) -> ShapeDesc {
    let kind = match rng.int(0, 3) {
        0 => ShapeKind::Sphere {
            radius: rng.range(0.2, 0.8) as f32,
        },
        1 => ShapeKind::Box {
            half_extents: vec3([0; 3].map(|_| rng.range(0.1, 0.8))),
        },
        2 => ShapeKind::Capsule {
            half_height: rng.range(0.1, 0.6) as f32,
            radius: rng.range(0.1, 0.4) as f32,
        },
        _ => ShapeKind::Hull { asset: HULL },
    };
    ShapeDesc {
        kind,
        ..base::default_shape()
    }
}

fn add_body(host: &mut Host, rng: &mut Rng) {
    let kinds = [BodyType::Dynamic, BodyType::Kinematic, BodyType::Static];
    let body_type = kinds[[0, 0, 0, 0, 1, 2][rng.int(0, 5) as usize]];
    let mut desc = BodyDesc {
        body_type,
        position: vec3(inside(rng, HALF)),
        rotation: base::quat(rng.quat()),
        ..BodyDesc::default()
    };
    if body_type != BodyType::Static {
        desc.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 6.0)));
        desc.angular_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 3.0)));
    }
    let body = host.world.create_body(&desc).expect("room for a body");
    let shape = some_shape(rng);
    host.world.create_shape(body, &shape).expect("a shape");
    host.bodies.push(body);
}

/// A world with room for so many pairs, and the hull.
fn new_world(pairs: u32) -> World {
    let mut capacities = base::capacities(200, 300, 2);
    capacities.pairs = pairs;
    let gravity = [0.0, -9.81, 0.0];
    let config = base::config(base::tick_nanos(60), None, gravity, capacities);
    let mut world = base::new_world(&config);
    world.register_hull(HULL, &hull_points()).expect("a hull");
    world
}

fn start(rng: &mut Rng) -> Host {
    let mut host = Host {
        world: new_world(PAIR_ROOM),
        bodies: Vec::new(),
    };
    // They stay out of the host's list, so no command moves them. The creeper is shape 0.
    for (body_type, position, velocity) in [
        (BodyType::Kinematic, CREEPER, CREEP),
        (BodyType::Static, TWINS, [0.0; 3]),
        (BodyType::Kinematic, TWINS, [0.0; 3]),
        (BodyType::Dynamic, TWINS, [0.0; 3]),
        (BodyType::Dynamic, TWINS, [0.0; 3]),
    ] {
        let desc = BodyDesc {
            body_type,
            position: vec3(position),
            linear_velocity: vec3(velocity),
            ..BodyDesc::default()
        };
        let body = host.world.create_body(&desc).expect("room for a body");
        let shape = base::default_shape();
        host.world.create_shape(body, &shape).expect("a shape");
    }
    for _ in 0..BODIES {
        add_body(&mut host, rng);
    }
    host
}

/// What the host does before a tick: a function of the scene's number, the tick and the host's
/// list, so a restored run gets the commands of the run that went on. The first one always moves a
/// body: three others may happen to change nothing, and then a tick without them is no other tick.
fn commands(host: &mut Host, scene: u64) {
    let tick = host.world.tick();
    let mut rng = Rng::new(scene, 0x0607_0000 + tick);
    for number in 0..3 {
        let k = rng.int(0, host.bodies.len() as i64 - 1) as usize;
        let body = host.bodies[k];
        let world = &mut host.world;
        match if number == 0 { 0 } else { rng.int(0, 9) } {
            0..=4 => {
                let mut state = world.body_state(body).expect("alive");
                state.position = vec3(inside(&mut rng, HALF));
                state.rotation = base::quat(rng.quat());
                let wake = WakeMode::Wake;
                world.set_body_state(body, &state, wake).expect("alive");
            }
            5 => add_body(host, &mut rng),
            6 if host.bodies.len() > BODIES / 2 => {
                world.destroy_body(body).expect("alive");
                host.bodies.swap_remove(k);
            }
            7 => {
                let next = [BodyType::Dynamic, BodyType::Static, BodyType::Kinematic];
                let next = next[rng.int(0, 2) as usize];
                world.set_body_type(body, next).expect("alive");
            }
            8 => world.set_enabled(body, rng.unit() < 0.7).expect("alive"),
            _ => {
                let mut state = world.body_state(body).expect("alive");
                state.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 6.0)));
                let is_static = world
                    .body_at(body.index())
                    .is_none_or(|info| info.body_type == BodyType::Static);
                if !is_static {
                    let wake = WakeMode::Wake;
                    world.set_body_state(body, &state, wake).expect("alive");
                }
            }
        }
    }
}

fn boxes(world: &World) -> Vec<(u64, [u32; 6])> {
    let none = ShapeAabb {
        shape: ShapeHandle::NONE,
        aabb: phys_world::Aabb {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        },
    };
    let mut out = vec![none; world.in_use(CapacityKind::Shapes) as usize];
    let count = world.debug_aabbs(&mut out).expect("room");
    assert_eq!(count as usize, out.len());
    out.iter()
        .map(|b| {
            let (low, high) = (b.aabb.min, b.aabb.max);
            let numbers = [low.x, low.y, low.z, high.x, high.y, high.z];
            (b.shape.to_bits(), numbers.map(f32::to_bits))
        })
        .collect()
}

/// One tick: the commands, the queries, the step, the queries. Gives what a host is promised, what
/// is left in buffers that are too small after the step, and the number of ties.
///
/// With `refused` the world has no room for a pair. The step must then be refused if there is one,
/// and the world must be what it was; the host makes room and steps again.
fn tick(host: &mut Host, scene: u64, late: bool, refused: Option<&mut usize>) -> (Seen, Asked) {
    if !late {
        commands(host, scene);
    }
    let before = ask(&host.world);
    if let Some(times) = refused {
        let was = (base::hash_of(&host.world), boxes(&host.world));
        if let Err(why) = host.world.step() {
            let kind = CapacityKind::Pairs;
            assert!(
                matches!(why, PhysError::CapacityExceeded { kind: k, .. } if k == kind),
                "a step without room for a pair gave {why:?}"
            );
            // `ARCHITECTURE.md` 5: the same hash, boxes and answers, whatever became of the trees.
            let is = (base::hash_of(&host.world), boxes(&host.world));
            assert!(was == is, "a refused step changed the world");
            let again = ask(&host.world);
            assert!(before.answers == again.answers, "a refused step: queries");
            host.world.reserve(kind, PAIR_ROOM).expect("memory");
            *times += 1;
        } else {
            panic!("a step that finds pairs and has no room for one was not refused");
        }
    }
    let report = host.world.step().expect("World::step on a valid world");
    let mut after = ask(&host.world);
    let mut answers = before.answers;
    answers.append(&mut after.answers);
    let pairs = pair_list(&host.world);
    let pairs = pairs.iter().map(|p| (shape_id(p.a), shape_id(p.b)));
    let seen = Seen {
        report,
        hash: base::hash_of(&host.world),
        pairs: pairs.collect(),
        boxes: boxes(&host.world),
        answers,
    };
    (seen, after)
}

/// The ways a saved world goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The rollback snapshot, in the world that has gone on to the last tick.
    Same,
    /// The rollback snapshot, in a world with another past and more room.
    Other,
    /// The rollback snapshot, in a world with no room for pairs: its first step is refused.
    Refused,
    /// The portable image, in a new world, as on another machine.
    Image,
    /// The rollback snapshot, and then `rebuild_broadphase`: other trees on purpose.
    Anew,
}

const WAYS: [Way; 5] = [Way::Same, Way::Other, Way::Refused, Way::Image, Way::Anew];

impl Way {
    /// A rollback snapshot holds the trees, so the run that goes on from it must have the trees of
    /// the run that was not saved, in every tick. An image does not hold them.
    fn has_the_trees(self) -> bool {
        matches!(self, Way::Same | Way::Other | Way::Refused)
    }
}

/// What one scene showed.
#[derive(Clone, Copy, Default)]
struct Tally {
    pairs: usize,
    ties: usize,
    compared: usize,
    refused: usize,
    /// Ticks before the next rebuild after `Way::Anew`, and in how many the trees differed.
    window: [usize; 2],
    /// Right after a tick that `EVERY` divides: looks, and in how many the trees were those of the
    /// run that went on; for `Way::Anew` and for `Way::Image`.
    back: [[usize; 2]; 2],
    /// Neighbouring ticks compared, and how often each part was not the same.
    neighbours: usize,
    parts: [usize; 5],
    /// Runs with one tick's commands left out, and how many of them the rule refused.
    late: [usize; 2],
}

fn one_scene(scene: u64) -> Tally {
    let mut tally = Tally::default();
    let mut rng = Rng::new(scene, 0x0607_FFFF);
    let mut on = start(&mut rng);
    let mut saves = Vec::new();
    let mut want: Vec<(Seen, Asked)> = Vec::new();
    for t in 0..LAST {
        assert_eq!(on.world.tick(), t);
        if SAVES.contains(&t) {
            let mut snapshot = RollbackSnapshot::new();
            on.world.save_rollback(&mut snapshot).expect("usable");
            let image = base::image_of(&on.world);
            saves.push((t, snapshot, image, on.bodies.clone()));
        }
        let now = tick(&mut on, scene, false, None);
        tally.pairs += now.0.pairs.len();
        tally.ties += now.1.ties;
        want.push(now);
    }
    // "A rebuild inside a step rearranges the leaves and changes no box" (D-058). Every replay would
    // change it in the same tick, so only a box that has no reason to change shows it.
    let creeper = |seen: &Seen| {
        let first = seen.boxes[0];
        assert_eq!(first.0 as u32, 0, "the first box is not that of shape 0");
        first.1
    };
    let first = creeper(&want[0].0);
    for (t, (seen, _)) in want.iter().enumerate() {
        let now = creeper(seen);
        assert_eq!(now, first, "scene {scene:#x}, tick {t}: a box changed");
    }
    // Negative check: the rule sees one tick from the next, in each of its five parts.
    for two in want.windows(2) {
        tally.neighbours += 1;
        let differs = two[0].0.differs(&two[1].0);
        (0..5).for_each(|k| tally.parts[k] += usize::from(differs[k]));
    }

    for (t, snapshot, image, bodies) in &saves {
        let t = *t;
        for way in WAYS {
            let mut other;
            let host = match way {
                Way::Same => {
                    on.world.restore_rollback(snapshot).expect("its own");
                    on.bodies.clone_from(bodies);
                    &mut on
                }
                Way::Other => {
                    other = Host {
                        world: new_world(PAIR_ROOM + 1_000),
                        bodies: Vec::new(),
                    };
                    // Another past: other bodies, and 7 ticks.
                    (0..20).for_each(|_| add_body(&mut other, &mut rng));
                    (0..7).for_each(|_| base::plain_step(&mut other.world));
                    other.world.restore_rollback(snapshot).expect("room");
                    other.bodies.clone_from(bodies);
                    &mut other
                }
                Way::Refused | Way::Anew => {
                    let room = if way == Way::Anew { PAIR_ROOM } else { 0 };
                    let mut world = new_world(room);
                    world.restore_rollback(snapshot).expect("room");
                    if way == Way::Anew {
                        world.rebuild_broadphase().expect("usable");
                    }
                    other = Host {
                        world,
                        bodies: bodies.clone(),
                    };
                    &mut other
                }
                Way::Image => {
                    let mut table = AssetTable::new(2).expect("a table");
                    table.register_hull(HULL, &hull_points()).expect("a hull");
                    let mut capacities = base::capacities(200, 300, 2);
                    capacities.pairs = PAIR_ROOM;
                    other = Host {
                        world: World::read_image(image, &table, &capacities).expect("an image"),
                        bodies: bodies.clone(),
                    };
                    &mut other
                }
            };
            for u in t..LAST {
                let refuse = way == Way::Refused && u == t;
                let refused = refuse.then_some(&mut tally.refused);
                let (got, left) = tick(host, scene, false, refused);
                let (seen, trees) = &want[u as usize];
                let place = || format!("scene {scene:#x}, saved at {t}, {way:?}, tick {u}");
                if let Err(wrong) = same(&got, seen) {
                    panic!("{wrong}: {}", place());
                }
                tally.compared += 1;
                let same_trees = left.left == trees.left;
                assert!(
                    same_trees || !way.has_the_trees(),
                    "the trees are not those of the run that went on, though the snapshot holds \
                     them: something else than the tick number changes them: {}",
                    place()
                );
                if way == Way::Anew && (t..=u).all(|x| x % EVERY != 0) {
                    tally.window[0] += 1;
                    tally.window[1] += usize::from(!same_trees);
                }
                let k = match way {
                    Way::Anew => 0,
                    Way::Image => 1,
                    _ => continue,
                };
                if u % EVERY == 0 && t % EVERY != 0 {
                    tally.back[k][0] += 1;
                    tally.back[k][1] += usize::from(same_trees);
                }
            }
        }
    }

    // Negative check: a run that leaves out the commands of its first tick is refused.
    for (t, snapshot, _, bodies) in &saves {
        on.world.restore_rollback(snapshot).expect("its own");
        on.bodies.clone_from(bodies);
        let (got, _) = tick(&mut on, scene, true, None);
        tally.late[0] += 1;
        tally.late[1] += usize::from(same(&got, &want[*t as usize].0).is_err());
    }
    tally
}

// AT-06-07: "saves at ticks 9, 10, 11, 19, 20 and 21, as rollback snapshot and as image; reports,
// hashes, pairs, boxes and queries compared".
// Catches: a rebuild that keeps its own counter and does not go back with a rollback, or is cleared by
// one, or counts a refused step; a rebuild that makes boxes anew; pairs, hits or overlaps in tree
// order; a refused step that leaves another world.
// Negative checks: the window sees other trees (`Way::Anew`); each part of the comparison sees one
// tick from the next; a run without one tick's commands is refused; there are hits at equal
// distances, which only the shape index can put in order.
#[test]
fn at_06_07_saved_around_a_rebuild() {
    let scenes: Vec<u64> = seeds()
        .iter()
        .flat_map(|seed| (0..SCENES as u64).map(move |k| seed.wrapping_mul(64) + k))
        .collect();
    let found = on_all_processors(scenes.len(), |k| one_scene(scenes[k]));
    let mut all = Tally::default();
    for one in &found {
        all.pairs += one.pairs;
        all.ties += one.ties;
        all.compared += one.compared;
        all.refused += one.refused;
        all.neighbours += one.neighbours;
        for k in 0..2 {
            all.window[k] += one.window[k];
            all.late[k] += one.late[k];
            (0..2).for_each(|j| all.back[k][j] += one.back[k][j]);
        }
        (0..5).for_each(|k| all.parts[k] += one.parts[k]);
    }
    println!(
        "AT-06-07: {} scenes, {} pairs and {} ties in the runs that went on; {} ticks compared, {} \
         first steps refused",
        scenes.len(),
        all.pairs,
        all.ties,
        all.compared,
        all.refused
    );
    println!(
        "AT-06-07: trees made anew are seen in {} of {} ticks; of {} neighbouring ticks {PARTS:?} \
         differ in {:?}; {} of {} runs without one tick's commands refused",
        all.window[1], all.window[0], all.neighbours, all.parts, all.late[1], all.late[0]
    );
    let [anew, image] = all.back;
    println!(
        "AT-06-07: right after a tick that {EVERY} divides the trees are again those of the run that \
         went on in {} of {} looks at trees made anew, in {} of {} at trees from an image",
        anew[1], anew[0], image[1], image[0]
    );
    assert_eq!(all.refused, SAVES.len() * scenes.len(), "refused steps");
    assert!(all.pairs > 100 * scenes.len(), "too few pairs");
    assert!(all.ties > 20 * scenes.len(), "too few ties");
    assert!(
        all.window[1] * 2 > all.window[0],
        "the window does not show the trees any more, so this test cannot see a counter: {:?}",
        all.window
    );
    assert!(
        all.parts.iter().all(|n| n * 4 > all.neighbours) && all.late[1] == all.late[0],
        "N-oracle: the comparison does not see one tick from the next: {:?}, {:?}",
        all.parts,
        all.late
    );
    // An engine that arranges its trees by the tick (seen on trees that were made anew) does it in a
    // world from an image in the same ticks. A counter that a rollback snapshot holds and an image
    // does not would come here.
    if anew[1] * 2 > anew[0] {
        assert!(
            image[1] * 2 > image[0],
            "the trees of a world from an image are arranged in other ticks: {image:?}"
        );
    }
}
