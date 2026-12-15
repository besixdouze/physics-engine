//! The scenes of AT-04-01 (`docs/spec/ACCEPTANCE.md`, Phase 4), which AT-04-02 and
//! AT-04-03 use again: worlds built through the engine's public API, the commands a host
//! gives between ticks, and the engine's state turned into the plain data the oracles
//! take.
//!
//! This is a helper, not an oracle. It builds, commands, steps and reads; it computes no
//! expected value. The boxes it hands to the pass rules come from `p04_geom.rs`, which
//! imports nothing from the engine, applied to the stored state (`p04_stored.rs`).
//!
//! AT-04-01's ranges, as this file reads them: 10 to 2,000 shapes at the start; the
//! largest dimension of a shape from 0.01 m to 100 m, with one shape at each end in every
//! scene; kinematic bodies at up to 20 m/s, with one at 20 m/s in every scene that has a
//! kinematic body; bodies teleported, created and removed between ticks, shapes added
//! and removed, bodies disabled, put to sleep, and changed in type.

use super::bp::{ModelBody, ModelKind, Observation, SPECULATIVE_MARGIN, ShapeView, Subject, slack};
use super::geom::{Box3, Hull, Placed, Solid, motion_box};
use super::query::{self, QueryShape};
use super::stored::{self, Kind, Stored};
use crate::p03::num::*;
use crate::p03::rng::Rng;
use crate::p03::scenes as base;
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, CapacityKind, PhysError, ShapeAabb,
    ShapeDesc, ShapeHandle, ShapeKind, ShapePair, Vec3, WakeMode, World,
};
use std::sync::Arc;

pub const SHAPES_MIN: i64 = 10;
pub const SHAPES_MAX: i64 = 2000;
pub const SIZE_MIN: f64 = 0.01;
pub const SIZE_MAX: f64 = 100.0;
pub const KINEMATIC_SPEED_MAX: f64 = 20.0;
/// Hull assets of a scene, spread over the size range.
const HULLS: usize = 8;
/// Bodies and shapes a scene may gain during a run.
const SPARE_BODIES: u32 = 64;
const SPARE_SHAPES: u32 = 256;

fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

/// A convex hull the scene registers: the points as the engine gets them, and the oracle's
/// own hull of the same points.
#[derive(Clone, Debug)]
pub struct HullAsset {
    pub id: AssetId,
    pub points: Vec<V3>,
    pub size: f64,
    pub oracle: Arc<Hull>,
}

/// One body to create.
#[derive(Clone, Debug)]
pub struct BodySpec {
    pub desc: BodyDesc,
    pub shapes: Vec<ShapeDesc>,
    pub asleep: bool,
    /// The largest dimension of its first shape, for shapes added later.
    pub size: f64,
}

/// A scene: everything that is decided before the world exists.
#[derive(Clone, Debug)]
pub struct Scene {
    pub seed: u64,
    pub number: u64,
    pub rate_hz: u32,
    pub gravity: V3,
    /// Bodies are placed, and teleported, inside this cube.
    pub center: V3,
    pub half: f64,
    pub hulls: Vec<HullAsset>,
    pub bodies: Vec<BodySpec>,
    /// Whether the host gives random commands between ticks.
    pub churn: bool,
}

/// One live body as the host knows it.
#[derive(Clone, Debug)]
pub struct Live {
    pub handle: BodyHandle,
    pub shapes: Vec<ShapeHandle>,
    pub kind: BodyType,
    pub enabled: bool,
    pub size: f64,
}

/// The host's own list. A test that restores a world restores a copy of this with it.
#[derive(Clone, Debug, Default)]
pub struct Book {
    pub bodies: Vec<Live>,
    pub next_tag: u64,
}

fn shape_of_size(rng: &mut Rng, size: f64, hulls: &[HullAsset]) -> (ShapeDesc, f64) {
    let mut size = size;
    let kind = match rng.int(0, 3) {
        0 => ShapeKind::Sphere {
            radius: (size / 2.0) as f32,
        },
        1 => {
            let h = size / 2.0;
            let turn = rng.int(0, 2) as usize;
            let f = [1.0, rng.range(0.2, 1.0), rng.range(0.2, 1.0)];
            ShapeKind::Box {
                half_extents: base::vec3([
                    h * f[turn],
                    h * f[(turn + 1) % 3],
                    h * f[(turn + 2) % 3],
                ]),
            }
        }
        2 => {
            let radius = size * rng.range(0.1, 0.5) / 2.0;
            ShapeKind::Capsule {
                half_height: (size / 2.0 - radius) as f32,
                radius: radius as f32,
            }
        }
        _ => {
            // The registered hull whose size is nearest, on a logarithmic scale.
            let nearest = hulls
                .iter()
                .min_by(|a, b| {
                    let (da, db) = ((a.size / size).ln().abs(), (b.size / size).ln().abs());
                    da.total_cmp(&db)
                })
                .expect("a scene has hull assets");
            size = nearest.size;
            ShapeKind::Hull { asset: nearest.id }
        }
    };
    let desc = ShapeDesc {
        kind,
        ..base::default_shape()
    };
    (desc, size)
}

fn offset_shape(rng: &mut Rng, desc: &mut ShapeDesc, reach: f64) {
    desc.local_position = base::vec3([
        rng.range(-reach, reach),
        rng.range(-reach, reach),
        rng.range(-reach, reach),
    ]);
    desc.local_rotation = base::quat(rng.quat());
}

/// A body of a random type with one to three shapes. `size` is the largest dimension of
/// its first shape. Its position is set by the caller.
fn draw_body(rng: &mut Rng, size: f64, hulls: &[HullAsset], fastest: bool) -> BodySpec {
    let (mut first, size) = shape_of_size(rng, size, hulls);
    if rng.unit() < 0.5 {
        offset_shape(rng, &mut first, 0.5 * size);
    }
    let mut shapes = vec![first];
    if rng.unit() < 0.15 {
        // A compound: one or two more shapes of a like size nearby. Like sizes keep the
        // smallest moment of inertia far above the engine's limit (`MATH.md` 4.6).
        for _ in 0..rng.int(1, 2) {
            let smaller = size * rng.range(0.3, 1.0);
            let (mut more, _) = shape_of_size(rng, smaller, hulls);
            offset_shape(rng, &mut more, size);
            shapes.push(more);
        }
    }
    let roll = rng.unit();
    let body_type = if fastest || (0.6..0.8).contains(&roll) {
        BodyType::Kinematic
    } else if roll < 0.6 {
        BodyType::Dynamic
    } else {
        BodyType::Static
    };
    let (mut linear, mut angular) = ([0.0; 3], [0.0; 3]);
    match body_type {
        BodyType::Dynamic => {
            linear = scale(rng.unit_vec(), rng.range(0.0, 5.0));
            angular = scale(rng.unit_vec(), rng.range(0.0, 3.0));
        }
        BodyType::Kinematic if fastest => {
            // AT-04-01: "kinematic bodies at up to 20 m/s". This one is at the end of
            // the range, along one axis so that the speed is exactly 20.
            linear = [rng.sign() * KINEMATIC_SPEED_MAX, 0.0, 0.0];
        }
        BodyType::Kinematic => {
            if rng.unit() < 0.8 {
                linear = scale(
                    rng.unit_vec(),
                    rng.log_range(0.01, KINEMATIC_SPEED_MAX) * 0.999,
                );
            }
            if rng.unit() < 0.5 {
                angular = scale(rng.unit_vec(), rng.range(0.0, 5.0));
            }
        }
        BodyType::Static => {}
    }
    BodySpec {
        desc: BodyDesc {
            body_type,
            rotation: base::quat(rng.quat()),
            linear_velocity: base::vec3(linear),
            angular_velocity: base::vec3(angular),
            enabled: rng.unit() >= 0.05,
            ..BodyDesc::default()
        },
        shapes,
        asleep: body_type == BodyType::Dynamic && rng.unit() < 0.1,
        size,
    }
}

fn place(rng: &mut Rng, scene_center: V3, half: f64) -> Vec3 {
    base::vec3([
        scene_center[0] + rng.range(-half, half),
        scene_center[1] + rng.range(-half, half),
        scene_center[2] + rng.range(-half, half),
    ])
}

fn stream(number: u64, part: u64) -> u64 {
    0x0400_0000 + number * 100_003 + part
}

impl Scene {
    /// A random scene of AT-04-01. `shapes` is drawn by the caller, so that the two ends
    /// of its range are always among the scenes.
    pub fn random(seed: u64, number: u64, shapes: usize) -> Scene {
        let mut rng = Rng::new(seed, stream(number, 0));
        // Hull assets: 4 to 12 points in a box, at sizes spread over the range.
        let hulls: Vec<HullAsset> = (0..HULLS)
            .map(|k| {
                let size = SIZE_MIN * (SIZE_MAX / SIZE_MIN).powf(k as f64 / (HULLS - 1) as f64);
                let points: Vec<V3> = (0..rng.int(4, 12))
                    .map(|_| {
                        r32v([
                            rng.range(-0.5, 0.5) * size,
                            rng.range(-0.5, 0.5) * size,
                            rng.range(-0.5, 0.5) * size,
                        ])
                    })
                    .collect();
                // The size a hull shape counts with is what its points span.
                let span = points
                    .iter()
                    .flat_map(|p| points.iter().map(move |q| norm(sub(*p, *q))))
                    .fold(0.0, f64::max);
                HullAsset {
                    id: 100 + k as AssetId,
                    oracle: Arc::new(Hull::new(&points)),
                    points,
                    size: span,
                }
            })
            .collect();

        let mut bodies: Vec<BodySpec> = Vec::new();
        let mut count = 0usize;
        while count < shapes {
            // The two ends of the size range are in every scene; the rest is spread
            // evenly over the decades.
            let size = match bodies.len() {
                0 => SIZE_MIN,
                1 => SIZE_MAX,
                _ => rng.log_range(SIZE_MIN, SIZE_MAX),
            };
            let mut body = draw_body(&mut rng, size, &hulls, bodies.len() == 2);
            if bodies.len() < 2 {
                // The two shapes at the ends of the range are spheres of exactly that
                // diameter, alone on their bodies.
                let radius = (size / 2.0) as f32;
                body.shapes = vec![ShapeDesc {
                    kind: ShapeKind::Sphere { radius },
                    ..base::default_shape()
                }];
                body.size = size;
            }
            body.shapes.truncate(shapes - count);
            count += body.shapes.len();
            bodies.push(body);
        }
        // A cube whose volume is about that of the shapes' own boxes, so that a shape
        // overlaps a few others and not all of them. (Counted in the plan run with the
        // brute-force finder alone, 2,000 shapes: about 1,290 pairs in a tick; with 0.8
        // in place of 0.5 it was about 360.)
        let volume: f64 = bodies.iter().map(|b| b.size.powi(3)).sum();
        let half = (0.5 * volume.cbrt()).max(1.0);
        let center = if number.is_multiple_of(3) {
            [0.0; 3]
        } else {
            r32v([
                rng.range(-1000.0, 1000.0),
                rng.range(-1000.0, 1000.0),
                rng.range(-1000.0, 1000.0),
            ])
        };
        for body in &mut bodies {
            body.desc.position = place(&mut rng, center, half);
        }
        Scene {
            seed,
            number,
            rate_hz: base::DEFAULT_RATES_HZ[(number % 2) as usize],
            gravity: if (number / 2).is_multiple_of(2) {
                [0.0, -9.81, 0.0]
            } else {
                [0.0; 3]
            },
            center,
            half,
            hulls,
            bodies,
            churn: true,
        }
    }

    /// The scene of a model world (`p04_bp.rs`): one ball for each model body, no gravity,
    /// no commands. The engine and the model are then given the same bodies.
    pub fn of_model(bodies: &[ModelBody], rate_hz: u32) -> Scene {
        let specs = bodies
            .iter()
            .map(|b| BodySpec {
                desc: BodyDesc {
                    body_type: match b.kind {
                        ModelKind::Static => BodyType::Static,
                        ModelKind::Kinematic => BodyType::Kinematic,
                        ModelKind::Dynamic | ModelKind::Asleep => BodyType::Dynamic,
                    },
                    position: base::vec3(b.pos),
                    linear_velocity: base::vec3(b.vel),
                    ..BodyDesc::default()
                },
                shapes: vec![ShapeDesc {
                    kind: ShapeKind::Sphere {
                        radius: b.radius as f32,
                    },
                    ..base::default_shape()
                }],
                asleep: b.kind == ModelKind::Asleep,
                size: 2.0 * b.radius,
            })
            .collect();
        Scene {
            seed: 0,
            number: 0,
            rate_hz,
            gravity: [0.0; 3],
            center: [0.0; 3],
            half: 1.0,
            hulls: Vec::new(),
            bodies: specs,
            churn: false,
        }
    }

    /// A scene of exactly these bodies: no hulls, and no commands between ticks.
    pub fn fixed(rate_hz: u32, gravity: V3, bodies: Vec<BodySpec>) -> Scene {
        Scene {
            seed: 0,
            number: 0,
            rate_hz,
            gravity,
            center: [0.0; 3],
            half: 1.0,
            hulls: Vec::new(),
            bodies,
            churn: false,
        }
    }

    /// The shapes of the scene as it is planned, before any world exists: each shape at
    /// `x_origin + R(q) p_local` of the body it is created on, numbered in the order of
    /// creation. For the checks a test makes on its own rules before it calls the engine.
    pub fn planned_shapes(&self) -> Vec<QueryShape> {
        let mut out = Vec::new();
        for (slot, body) in self.bodies.iter().enumerate() {
            let origin = base::v3(body.desc.position);
            let r = qmat(qnormalize(base::q4(body.desc.rotation)));
            for desc in &body.shapes {
                let solid = match desc.kind {
                    ShapeKind::Sphere { radius } => Solid::Sphere {
                        radius: f64::from(radius),
                    },
                    ShapeKind::Box { half_extents } => Solid::Box {
                        half: base::v3(half_extents),
                    },
                    ShapeKind::Capsule {
                        half_height,
                        radius,
                    } => Solid::Capsule {
                        half_height: f64::from(half_height),
                        radius: f64::from(radius),
                    },
                    ShapeKind::Hull { asset } => Solid::Hull(
                        self.hulls
                            .iter()
                            .find(|h| h.id == asset)
                            .expect("a planned hull shape names a hull of the scene")
                            .oracle
                            .clone(),
                    ),
                };
                let placed = Placed {
                    solid,
                    pos: add(origin, mat_vec(r, base::v3(desc.local_position))),
                    rot: mat_mul(r, qmat(qnormalize(base::q4(desc.local_rotation)))),
                };
                let index = out.len() as u32;
                out.push(QueryShape {
                    index,
                    id: id_of(index, 1),
                    body_id: id_of(slot as u32, 1),
                    kind: match body.desc.body_type {
                        BodyType::Static => query::Kind::Static,
                        BodyType::Kinematic => query::Kind::Kinematic,
                        BodyType::Dynamic => query::Kind::Dynamic,
                    },
                    enabled: body.desc.enabled,
                    radius: placed.farthest(placed.pos),
                    placed,
                });
            }
        }
        out
    }

    pub fn shape_count(&self) -> usize {
        self.bodies.iter().map(|b| b.shapes.len()).sum()
    }

    pub fn body_capacity(&self) -> u32 {
        self.bodies.len() as u32 + SPARE_BODIES
    }

    pub fn shape_capacity(&self) -> u32 {
        self.shape_count() as u32 + SPARE_SHAPES
    }

    /// Room for every pair there could be: the pair tests are not about the capacity.
    pub fn pair_capacity(&self) -> u32 {
        let n = self.shape_capacity();
        n * (n - 1) / 2
    }

    /// The assets of the scene, for a loader (`World::read_image`).
    pub fn asset_table(&self) -> AssetTable {
        let mut table = AssetTable::new(self.hulls.len() as u32).expect("an asset table");
        for hull in &self.hulls {
            let points: Vec<Vec3> = hull.points.iter().map(|p| base::vec3(*p)).collect();
            table
                .register_hull(hull.id, &points)
                .expect("AssetTable::register_hull refused a valid hull");
        }
        table
    }

    pub fn capacities(&self, pairs: u32) -> phys_world::Capacities {
        let mut caps = base::capacities(
            self.body_capacity(),
            self.shape_capacity(),
            self.hulls.len() as u32,
        );
        caps.pairs = pairs;
        caps
    }

    /// Makes the world and every body of the scene.
    pub fn build(&self, pairs: u32) -> (World, Book) {
        let config = base::config(
            base::tick_nanos(self.rate_hz),
            None,
            self.gravity,
            self.capacities(pairs),
        );
        let mut world = base::new_world(&config);
        for hull in &self.hulls {
            let points: Vec<Vec3> = hull.points.iter().map(|p| base::vec3(*p)).collect();
            world
                .register_hull(hull.id, &points)
                .expect("register_hull refused a valid hull");
        }
        let mut book = Book::default();
        for spec in &self.bodies {
            spawn(&mut world, &mut book, spec);
        }
        (world, book)
    }

    /// One tick in seconds, as the world steps it: the substep the engine reports times
    /// its substep count.
    pub fn tick_seconds(world: &World) -> f64 {
        f64::from(world.substep_seconds()) * f64::from(world.config().substeps)
    }
}

fn spawn(world: &mut World, book: &mut Book, spec: &BodySpec) {
    let mut desc = spec.desc;
    book.next_tag += 1;
    desc.user_tag = book.next_tag;
    let handle = world
        .create_body(&desc)
        .expect("create_body refused a valid body");
    let shapes: Vec<ShapeHandle> = spec
        .shapes
        .iter()
        .map(|s| {
            world
                .create_shape(handle, s)
                .expect("create_shape refused a valid shape")
        })
        .collect();
    // The velocities last, when the centre of mass is known (as `p03_scenes::spawn_from`).
    let mut state = world.body_state(handle).expect("body_state");
    state.linear_velocity = desc.linear_velocity;
    state.angular_velocity = desc.angular_velocity;
    world
        .set_body_state(handle, &state, WakeMode::Wake)
        .expect("set_body_state refused valid velocities");
    if spec.asleep {
        world.set_asleep(handle, true).expect("set_asleep");
    }
    book.bodies.push(Live {
        handle,
        shapes,
        kind: desc.body_type,
        enabled: desc.enabled,
        size: spec.size,
    });
}

/// The commands a host gives before tick `tick`: a pure function of the scene, the tick
/// and the host's list, so that a run that was restored gives the same commands as the
/// run that was not.
pub fn commands(scene: &Scene, world: &mut World, book: &mut Book, tick: u64) {
    if !scene.churn {
        return;
    }
    let mut rng = Rng::new(scene.seed, stream(scene.number, tick));
    let total_shapes = |book: &Book| book.bodies.iter().map(|b| b.shapes.len()).sum::<usize>();
    for _ in 0..1 + book.bodies.len() / 200 {
        let roll = rng.int(0, 99);
        if book.bodies.is_empty() && !(30..42).contains(&roll) {
            continue;
        }
        let pick = |rng: &mut Rng, book: &Book| rng.int(0, book.bodies.len() as i64 - 1) as usize;
        match roll {
            // Teleport, as a network correction does.
            0..=29 => {
                let k = pick(&mut rng, book);
                let handle = book.bodies[k].handle;
                let mut state = world.body_state(handle).expect("body_state");
                state.position = place(&mut rng, scene.center, scene.half);
                if rng.unit() < 0.5 {
                    state.rotation = base::quat(rng.quat());
                }
                let wake = [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto][rng.int(0, 2) as usize];
                world
                    .set_body_state(handle, &state, wake)
                    .expect("set_body_state refused a valid state");
            }
            30..=41 => {
                let room = (book.bodies.len() as u32) < scene.body_capacity()
                    && total_shapes(book) as u32 + 3 <= scene.shape_capacity();
                if room {
                    let size = rng.log_range(SIZE_MIN, SIZE_MAX);
                    let mut spec = draw_body(&mut rng, size, &scene.hulls, false);
                    spec.desc.position = place(&mut rng, scene.center, scene.half);
                    spawn(world, book, &spec);
                }
            }
            42..=53 => {
                let k = pick(&mut rng, book);
                world
                    .destroy_body(book.bodies[k].handle)
                    .expect("destroy_body refused a live body");
                book.bodies.swap_remove(k);
            }
            54..=58 => {
                let k = pick(&mut rng, book);
                if book.bodies[k].shapes.len() > 1 {
                    let shape = book.bodies[k].shapes.pop().expect("a shape");
                    world
                        .destroy_shape(shape)
                        .expect("destroy_shape refused a live shape");
                }
            }
            59..=63 => {
                let k = pick(&mut rng, book);
                if (total_shapes(book) as u32) < scene.shape_capacity()
                    && book.bodies[k].shapes.len() < 3
                {
                    let size = book.bodies[k].size;
                    let smaller = size * rng.range(0.3, 1.0);
                    let (mut desc, _) = shape_of_size(&mut rng, smaller, &scene.hulls);
                    offset_shape(&mut rng, &mut desc, size);
                    let shape = world
                        .create_shape(book.bodies[k].handle, &desc)
                        .expect("create_shape refused a valid shape");
                    book.bodies[k].shapes.push(shape);
                }
            }
            64..=68 => {
                let k = pick(&mut rng, book);
                let enabled = !book.bodies[k].enabled;
                world
                    .set_enabled(book.bodies[k].handle, enabled)
                    .expect("set_enabled");
                book.bodies[k].enabled = enabled;
            }
            69..=73 => {
                let k = pick(&mut rng, book);
                if book.bodies[k].kind == BodyType::Dynamic {
                    let handle = book.bodies[k].handle;
                    let asleep = world.body_state(handle).expect("body_state").asleep;
                    world.set_asleep(handle, !asleep).expect("set_asleep");
                }
            }
            74..=80 => {
                let k = pick(&mut rng, book);
                if book.bodies[k].kind == BodyType::Kinematic {
                    let handle = book.bodies[k].handle;
                    let mut state = world.body_state(handle).expect("body_state");
                    let speed = rng.log_range(0.01, KINEMATIC_SPEED_MAX) * 0.999;
                    state.linear_velocity = base::vec3(scale(rng.unit_vec(), speed));
                    state.angular_velocity = base::vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
                    world
                        .set_body_state(handle, &state, WakeMode::Keep)
                        .expect("set_body_state refused valid velocities");
                }
            }
            81..=84 => {
                let k = pick(&mut rng, book);
                let next = match book.bodies[k].kind {
                    BodyType::Dynamic => BodyType::Static,
                    BodyType::Static => BodyType::Kinematic,
                    BodyType::Kinematic => BodyType::Dynamic,
                };
                world
                    .set_body_type(book.bodies[k].handle, next)
                    .expect("set_body_type refused a body with shapes");
                book.bodies[k].kind = next;
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- reading the engine

fn id_of(index: u32, generation: u32) -> u64 {
    (u64::from(generation) << 32) | u64::from(index)
}

pub fn shape_id(h: ShapeHandle) -> u64 {
    id_of(h.index(), h.generation())
}

pub fn body_id(h: BodyHandle) -> u64 {
    id_of(h.index(), h.generation())
}

/// Every shape in use with its exact place in the world, in ascending shape index: the
/// body's stored pose, `x_shape = x_com + R(q) (p_local - c)` (`MATH.md` 1 and 2.4).
pub fn query_shapes(stored: &Stored, hulls: &[HullAsset]) -> Vec<QueryShape> {
    let mut out = Vec::new();
    for (index, s) in stored.shapes.iter().enumerate() {
        if !s.in_use {
            continue;
        }
        let body = &stored.bodies[s.body as usize];
        assert!(body.in_use, "shape {index} names a body slot that is free");
        let r = qmat(qnormalize(body.rot));
        let solid = match s.kind {
            0 => Solid::Sphere { radius: s.size[0] },
            1 => Solid::Box { half: s.size },
            2 => Solid::Capsule {
                half_height: s.size[0],
                radius: s.size[1],
            },
            3 => {
                let id = stored.asset_ids[s.asset_slot as usize];
                let hull = hulls.iter().find(|h| h.id == id).unwrap_or_else(|| {
                    panic!("shape {index} names asset {id}, which the test did not register")
                });
                Solid::Hull(hull.oracle.clone())
            }
            other => panic!("shape {index} has kind {other}"),
        };
        let placed = Placed {
            solid,
            pos: add(body.pos, mat_vec(r, sub(s.local_pos, body.com))),
            rot: mat_mul(r, qmat(qnormalize(s.local_rot))),
        };
        out.push(QueryShape {
            index: index as u32,
            id: id_of(index as u32, s.generation),
            body_id: id_of(s.body, body.generation),
            kind: match body.kind {
                Kind::Static => query::Kind::Static,
                Kind::Kinematic => query::Kind::Kinematic,
                Kind::Dynamic => query::Kind::Dynamic,
            },
            enabled: body.enabled,
            radius: placed.farthest(placed.pos),
            placed,
        });
    }
    out
}

/// The largest coordinate, as a size, of any body in use: how far the world reaches from
/// the origin.
pub fn farthest_coordinate(stored: &Stored) -> f64 {
    stored
        .bodies
        .iter()
        .filter(|b| b.in_use)
        .map(|b| max_abs(b.pos))
        .fold(0.0, f64::max)
}

/// The shapes as the pair rules take them. `tick_seconds` is the length of the next tick.
pub fn shape_views(stored: &Stored, hulls: &[HullAsset], tick_seconds: f64) -> Vec<ShapeView> {
    let shapes = query_shapes(stored, hulls);
    // The farthest point of each body from its stored position.
    let mut body_reach = vec![0.0f64; stored.bodies.len()];
    for q in &shapes {
        let slot = stored.shapes[q.index as usize].body as usize;
        body_reach[slot] = body_reach[slot].max(q.placed.farthest(stored.bodies[slot].pos));
    }
    shapes
        .iter()
        .map(|q| {
            let slot = stored.shapes[q.index as usize].body as usize;
            let body = &stored.bodies[slot];
            let moves = body.linear != [0.0; 3] || body.angular != [0.0; 3];
            let moving_kinematic = body.kind == Kind::Kinematic && moves;
            let tight = q.placed.tight_box();
            let reach = tight.grown(SPECULATIVE_MARGIN);
            let displacement = scale(body.linear, tick_seconds);
            let angle = norm(body.angular) * tick_seconds;
            let motion = moving_kinematic
                .then(|| motion_box(&reach, displacement, q.placed.farthest(body.pos), angle));
            let motion_loose = moving_kinematic.then(|| {
                let m = motion_box(&reach, displacement, body_reach[slot], angle);
                m.grown(slack(&m))
            });
            ShapeView {
                id: q.id,
                index: q.index,
                body: slot as u32,
                enabled: body.enabled,
                active: (body.kind == Kind::Dynamic && !body.asleep) || moving_kinematic,
                moving_kinematic,
                tight,
                reach,
                motion,
                motion_loose,
                body_pos: body.pos,
                body_rot: body.rot,
                r_max: body_reach[slot],
            }
        })
        .collect()
}

pub fn box_of(aabb: &phys_world::Aabb) -> Box3 {
    Box3 {
        min: base::v3(aabb.min),
        max: base::v3(aabb.max),
    }
}

/// The engine's enlarged boxes, as it lists them.
pub fn enlarged_boxes(world: &World) -> Vec<(u64, u32, Box3)> {
    let none = ShapeAabb {
        shape: ShapeHandle::NONE,
        aabb: phys_world::Aabb {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        },
    };
    let mut out = vec![none; world.in_use(CapacityKind::Shapes) as usize];
    let count = world
        .debug_aabbs(&mut out)
        .expect("debug_aabbs refused a buffer of in_use(Shapes) entries");
    assert_eq!(
        count as usize,
        out.len(),
        "debug_aabbs and in_use(Shapes) count the shapes differently"
    );
    out.iter()
        .map(|b| (shape_id(b.shape), b.shape.index(), box_of(&b.aabb)))
        .collect()
}

/// The pair list of the last step, as the engine lists it, through the two calls a host
/// makes: the count, and a buffer of exactly that size. A buffer one short must be refused
/// with the count.
pub fn pair_list(world: &World) -> Vec<ShapePair> {
    let count = world.in_use(CapacityKind::Pairs) as usize;
    let none = ShapePair {
        a: ShapeHandle::NONE,
        b: ShapeHandle::NONE,
    };
    let mut out = vec![none; count];
    if count > 0 {
        match world.debug_pairs(&mut out[..count - 1]) {
            Err(PhysError::BufferTooSmall { needed }) => assert_eq!(
                needed, count as u64,
                "debug_pairs asks for another size than in_use(Pairs)"
            ),
            other => panic!("debug_pairs with a buffer one short gave {other:?}"),
        }
    }
    let written = world
        .debug_pairs(&mut out)
        .expect("debug_pairs refused a buffer of in_use(Pairs) entries");
    assert_eq!(written as usize, count, "debug_pairs wrote another count");
    out
}

/// A world of a scene under the pair rules.
pub struct EngineSubject<'a> {
    pub scene: &'a Scene,
    pub world: World,
    pub book: Book,
}

impl EngineSubject<'_> {
    pub fn stored(&self) -> Stored {
        stored::read(&base::image_of(&self.world))
    }
}

impl Subject for EngineSubject<'_> {
    fn commands(&mut self, tick: u64) {
        commands(self.scene, &mut self.world, &mut self.book, tick);
    }

    fn observe(&self) -> Observation {
        Observation {
            shapes: shape_views(
                &self.stored(),
                &self.scene.hulls,
                Scene::tick_seconds(&self.world),
            ),
            boxes: enlarged_boxes(&self.world),
        }
    }

    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
        let report = self
            .world
            .step()
            .expect("World::step failed on a valid world");
        let pairs = pair_list(&self.world)
            .iter()
            .map(|p| (p.a.index(), p.b.index()))
            .collect();
        (pairs, report.pairs)
    }
}

/// Random scenes for each seed. Scene 0 has 10 shapes and scene 1 has 2,000, the two ends
/// of AT-04-01's range; the others have a number between, uniform in the logarithm.
pub const SCENES: usize = 5;

/// "The scenes of AT-04-01" for one seed, which AT-04-02 and AT-04-03 use again.
pub fn scenes_of(seed: u64) -> Vec<Scene> {
    (0..SCENES)
        .map(|case| Scene::random(seed, case as u64, draw_shape_count(seed, case)))
        .collect()
}

/// Draws the number of shapes of scene `case`, with both ends of the range always there
/// (`ACCEPTANCE.md` section 1): case 0 has 10 shapes, case 1 has 2,000, and every other
/// case a number between them, uniform in the logarithm.
pub fn draw_shape_count(seed: u64, case: usize) -> usize {
    let mut rng = Rng::new(seed, stream(case as u64, 99));
    let count = match case {
        0 => SHAPES_MIN,
        1 => SHAPES_MAX,
        _ => rng.log_int(SHAPES_MIN, SHAPES_MAX),
    };
    count as usize
}
