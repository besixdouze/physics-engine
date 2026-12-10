//! Worlds built through the engine's public API, shared by the Phase 3 tests: the scenes
//! of AT-03-01, 04, 05, 06, 07, 08, 11 and 13, which AT-03-09 hashes and AT-03-10 counts
//! allocations in.
//!
//! This is a helper, not an oracle. It builds, steps and reads. Every expected value comes
//! from `p03_rigid.rs` and `p03_mass.rs`, which import nothing from the engine.

use super::image;
use super::mass::{self, Geom, Part, Principal};
use super::num::*;
use super::rigid::{self, ConservationLimits, FallCase, OrientationLimits, Rotor, Spin};
use super::rng::{Draw, Rng};
use phys_world::{
    AssetId, AssetTable, BodyDesc, BodyHandle, BodyType, Capacities, Material, PhysError, Quat,
    RollbackSnapshot, ShapeDesc, ShapeHandle, ShapeKind, Vec3, WakeMode, World, WorldConfig,
};

pub fn vec3(v: V3) -> Vec3 {
    Vec3 {
        x: v[0] as f32,
        y: v[1] as f32,
        z: v[2] as f32,
    }
}

pub fn quat(q: Q4) -> Quat {
    Quat {
        x: q[0] as f32,
        y: q[1] as f32,
        z: q[2] as f32,
        w: q[3] as f32,
    }
}

pub fn v3(v: Vec3) -> V3 {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

pub fn q4(q: Quat) -> Q4 {
    [
        f64::from(q.x),
        f64::from(q.y),
        f64::from(q.z),
        f64::from(q.w),
    ]
}

/// "Tests run at 60 Hz and 120 Hz ticks unless they list other rates" (`ACCEPTANCE.md`
/// section 1). A test whose step is "defaults" runs at both.
pub const DEFAULT_RATES_HZ: [u32; 2] = [60, 120];

/// One tick of `1 / rate_hz` seconds in whole nanoseconds, rounded to nearest: 16,666,667
/// at 60 Hz, as `docs/spec/ACCEPTANCE.md` KT-3 part A writes it.
pub fn tick_nanos(rate_hz: u32) -> u64 {
    (1_000_000_000 + u64::from(rate_hz) / 2) / u64::from(rate_hz)
}

/// The substep the engine must step with (`docs/DECISIONS.md` D-033): the tick in
/// nanoseconds over `1e9 * substeps`, divided in `f64` and rounded to `f32`. Written here
/// from the definition; `new_world` compares the engine's own value with it.
pub fn expected_h(tick_nanos: u64, substeps: u32) -> f32 {
    (tick_nanos as f64 / (1.0e9 * f64::from(substeps))) as f32
}

// Starting from the engine's defaults keeps these tests compiling when a later phase adds
// a field. The helper functions avoid a struct literal that names every field.
fn default_config() -> WorldConfig {
    WorldConfig::default()
}

fn default_capacities() -> Capacities {
    Capacities::default()
}

fn default_material() -> Material {
    Material::default()
}

pub fn default_shape() -> ShapeDesc {
    ShapeDesc::default()
}

/// The substep count a world gets when the test asks for none: "the engine default at the
/// time" (`ACCEPTANCE.md` section 1). A test reads it here and never assumes one.
pub fn default_substeps() -> u32 {
    default_config().substeps
}

pub fn capacities(bodies: u32, shapes: u32, assets: u32) -> Capacities {
    let mut caps = default_capacities();
    caps.bodies = bodies;
    caps.shapes = shapes;
    caps.assets = assets;
    caps
}

pub fn material(static_friction: f32, kinetic_friction: f32, restitution: f32) -> Material {
    let mut m = default_material();
    m.static_friction = static_friction;
    m.kinetic_friction = kinetic_friction;
    m.restitution = restitution;
    m
}

/// A configuration with the engine's default substeps unless `substeps` is given.
pub fn config(
    tick_nanos: u64,
    substeps: Option<u32>,
    gravity: V3,
    caps: Capacities,
) -> WorldConfig {
    let mut config = default_config();
    config.tick_nanos = tick_nanos;
    config.gravity = vec3(gravity);
    config.capacities = caps;
    if let Some(n) = substeps {
        config.substeps = n;
    }
    config
}

/// Makes a world and checks that it steps with the substep the configuration defines:
/// an engine with a hard-coded step fails here, in every test that steps.
pub fn new_world(config: &WorldConfig) -> World {
    let world = World::new(config).expect("World::new refused a valid configuration");
    let substeps = world.config().substeps;
    assert!(substeps >= 1, "the world reports {substeps} substeps");
    let want = expected_h(config.tick_nanos, substeps);
    let got = world.substep_seconds();
    assert_eq!(
        got.to_bits(),
        want.to_bits(),
        "substep_seconds() is {got:e}; tick {} ns over {substeps} substeps is {want:e}",
        config.tick_nanos
    );
    world
}

/// The substep of a world as the exact `f64` of its `f32`.
pub fn h_of(world: &World) -> f64 {
    f64::from(world.substep_seconds())
}

pub fn shape_desc(part: &Part, asset: Option<AssetId>) -> ShapeDesc {
    let kind = match &part.geom {
        Geom::Sphere { radius } => ShapeKind::Sphere {
            radius: *radius as f32,
        },
        Geom::Box { half } => ShapeKind::Box {
            half_extents: vec3(*half),
        },
        Geom::Capsule {
            half_height,
            radius,
        } => ShapeKind::Capsule {
            half_height: *half_height as f32,
            radius: *radius as f32,
        },
        Geom::Hull { .. } => ShapeKind::Hull {
            asset: asset.expect("a hull part needs an asset"),
        },
    };
    ShapeDesc {
        kind,
        local_position: vec3(part.pos),
        local_rotation: quat(part.rot),
        density: part.density as f32,
        ..ShapeDesc::default()
    }
}

/// Attaches the parts to a body. A hull part is registered first under the next asset ID.
pub fn attach(
    world: &mut World,
    body: BodyHandle,
    parts: &[Part],
    next_asset: &mut AssetId,
) -> Vec<ShapeHandle> {
    let mut shapes = Vec::new();
    for part in parts {
        let asset = if let Geom::Hull { points } = &part.geom {
            let id = *next_asset;
            *next_asset += 1;
            let points: Vec<Vec3> = points.iter().map(|p| vec3(*p)).collect();
            world
                .register_hull(id, &points)
                .expect("register_hull refused a valid hull");
            Some(id)
        } else {
            None
        };
        shapes.push(
            world
                .create_shape(body, &shape_desc(part, asset))
                .expect("create_shape refused a valid shape"),
        );
    }
    shapes
}

/// Where a body starts: its origin, rotation, the velocity of its centre of mass and its
/// angular velocity, all in world axes.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub position: V3,
    pub rotation: Q4,
    pub linear_velocity: V3,
    pub angular_velocity: V3,
}

/// Makes a dynamic body, attaches the parts, then sets the velocities. The velocities are
/// set last, when the centre of mass is known, so that nothing depends on what a shape
/// added later does to a velocity given earlier.
pub fn spawn(
    world: &mut World,
    parts: &[Part],
    start: &Start,
    next_asset: &mut AssetId,
) -> BodyHandle {
    spawn_from(world, BodyDesc::default(), parts, start, next_asset)
}

/// As `spawn`, with the other fields of the body taken from `desc`.
pub fn spawn_from(
    world: &mut World,
    mut desc: BodyDesc,
    parts: &[Part],
    start: &Start,
    next_asset: &mut AssetId,
) -> BodyHandle {
    desc.position = vec3(start.position);
    desc.rotation = quat(start.rotation);
    let body = world
        .create_body(&desc)
        .expect("create_body refused a valid body");
    attach(world, body, parts, next_asset);
    let mut state = world.body_state(body).expect("body_state");
    state.linear_velocity = vec3(start.linear_velocity);
    state.angular_velocity = vec3(start.angular_velocity);
    world
        .set_body_state(body, &state, WakeMode::Wake)
        .expect("set_body_state refused valid velocities");
    body
}

/// The mass properties the engine reports for a body, with its principal axes as vectors.
pub fn reported(world: &World, body: BodyHandle) -> Principal {
    let m = world
        .body_mass_properties(body)
        .expect("body_mass_properties of a body with shapes");
    let r = qmat(qnormalize(q4(m.principal_rotation)));
    let axis = |j: usize| [r[0][j], r[1][j], r[2][j]];
    Principal {
        mass: f64::from(m.mass),
        center: v3(m.center),
        moments: v3(m.principal_moments),
        axes: [axis(0), axis(1), axis(2)],
    }
}

/// The portable image of a world, through the two calls a host makes: one with no room,
/// which must say how much is needed, and one with exactly that much.
pub fn image_of(world: &World) -> Vec<u8> {
    let needed = match world.write_image(&mut []) {
        Err(PhysError::BufferTooSmall { needed }) => needed as usize,
        other => panic!("write_image into an empty buffer gave {other:?}, expected BufferTooSmall"),
    };
    let mut bytes = vec![0u8; needed];
    let written = world
        .write_image(&mut bytes)
        .expect("write_image refused a buffer of the size it asked for");
    assert_eq!(
        written, needed,
        "write_image wrote another length than it asked for"
    );
    bytes
}

pub fn hash_of(world: &World) -> u64 {
    world.state_hash().expect("state_hash of a healthy world")
}

/// A world that a test steps: inputs before each tick, a look after it.
pub trait Scene {
    fn world(&mut self) -> &mut World;
    fn before_tick(&mut self) {}
    fn after_tick(&mut self) {}
}

pub fn plain_step(world: &mut World) {
    world.step().expect("World::step failed on a valid world");
}

/// Runs `ticks` ticks. `stepper` makes the one call of `World::step()`; the tests that
/// hash or count pass their own.
pub fn drive(scene: &mut dyn Scene, ticks: u64, stepper: &mut dyn FnMut(&mut World)) {
    for _ in 0..ticks {
        scene.before_tick();
        stepper(scene.world());
        scene.after_tick();
    }
}

// ---------------------------------------------------------------- AT-03-01

/// The ranges of AT-03-01.
#[derive(Clone, Copy, Debug)]
pub struct FallParams {
    pub g: f64,
    pub v0: f64,
    pub y0: f64,
    pub x0: f64,
    pub z0: f64,
    pub seconds: f64,
}

fn r32(x: f64) -> f64 {
    f64::from(x as f32)
}

fn r32v(v: V3) -> V3 {
    [r32(v[0]), r32(v[1]), r32(v[2])]
}

/// g 1 to 20, v0 and y0 -10 to 10, up to 4 s. The shortest run is a quarter of a second.
pub fn gen_fall(d: &mut Draw) -> FallParams {
    let g = r32(d.range(1.0, 20.0));
    let v0 = r32(d.range(-10.0, 10.0));
    let y0 = r32(d.range(-10.0, 10.0));
    let seconds = d.range(0.25, 4.0);
    let rng = d.rng();
    FallParams {
        g,
        v0,
        y0,
        x0: r32(rng.range(-10.0, 10.0)),
        z0: r32(rng.range(-10.0, 10.0)),
        seconds,
    }
}

pub fn fall_ticks(p: &FallParams, rate_hz: u32) -> u32 {
    ((p.seconds * f64::from(rate_hz)).round() as u32).max(1)
}

/// The case as the oracle sees it, for a given substep count.
pub fn fall_case(p: &FallParams, rate_hz: u32, substeps: u32, ticks: u32) -> FallCase {
    let h = f64::from(expected_h(tick_nanos(rate_hz), substeps));
    FallCase {
        g: p.g,
        v0: p.v0,
        y0: p.y0,
        h,
        substeps,
        ticks,
    }
}

/// One dynamic sphere falling, no contacts, damping at its default.
pub struct FallScene {
    world: World,
    body: BodyHandle,
    start: (u32, u32),
    pub case: FallCase,
    pub heights: Vec<f64>,
    pub sideways: Option<String>,
}

impl FallScene {
    pub fn new(p: &FallParams, rate_hz: u32, ticks: u32) -> FallScene {
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -p.g, 0.0],
            capacities(4, 4, 1),
        ));
        let case = fall_case(p, rate_hz, world.config().substeps, ticks);
        let parts = mass::single(Geom::Sphere { radius: 0.5 }, 1000.0);
        let start = Start {
            position: [p.x0, p.y0, p.z0],
            rotation: IDENTITY_Q,
            linear_velocity: [0.0, p.v0, 0.0],
            angular_velocity: [0.0; 3],
        };
        let body = spawn(&mut world, &parts, &start, &mut 1);
        let start = ((p.x0 as f32).to_bits(), (p.z0 as f32).to_bits());
        FallScene {
            world,
            body,
            start,
            case,
            heights: Vec::new(),
            sideways: None,
        }
    }

    /// AT-03-01's rule after every tick; and nothing may move the body sideways.
    pub fn check(&self) -> Result<(), String> {
        if let Some(problem) = &self.sideways {
            return Err(problem.clone());
        }
        rigid::fall_rule(&rigid::fall_table(&self.case), &self.heights)
    }
}

impl Scene for FallScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn after_tick(&mut self) {
        let state = self.world.body_state(self.body).expect("body_state");
        self.heights.push(f64::from(state.position.y));
        if (state.position.x.to_bits(), state.position.z.to_bits()) != self.start
            && self.sideways.is_none()
        {
            self.sideways = Some(format!(
                "tick {}: x and z are ({}, {}), and no force acts along them",
                self.heights.len(),
                state.position.x,
                state.position.z
            ));
        }
    }
}

// ---------------------------------------------------------------- AT-03-04, 05, 06

/// A free body for the rotation tests: its parts, starting rotation and world angular
/// velocity.
#[derive(Clone, Debug)]
pub struct RotorSpec {
    pub parts: Vec<Part>,
    pub q0: Q4,
    pub w0: V3,
}

/// The thinnest side of an AT-03-04 box is at least this share of its longest.
pub const FLIP_THINNEST: f64 = 1.0 / 50.0;

/// The largest `I3 / I2` a solid body can have for a given `I2 / I1`. Principal moments
/// obey `I1 + I2 >= I3` (the triangle rule for moments of inertia), so the square of
/// ranges in AT-03-04 is not all reachable. This bound keeps a box's thinnest side at
/// `FLIP_THINNEST` of its longest.
pub fn flip_ratio_limit(r21: f64) -> f64 {
    let k = FLIP_THINNEST * FLIP_THINNEST;
    ((1.0 + k) + (1.0 - k) * r21) / ((1.0 + k) * r21)
}

/// AT-03-04: a box with `I2 / I1` from 1.3 to 2.5 and `I3 / I2` from 1.3 to the limit
/// above, attached with a random local rotation, spun at 2 to 10 rad/s about its middle
/// axis with 10% to 30% of that on each other axis.
pub fn gen_flip(d: &mut Draw) -> RotorSpec {
    let r21 = d.range(1.3, 2.5);
    let r32 = d.range(1.3, flip_ratio_limit(r21).min(2.5));
    let spin = d.range(2.0, 10.0);
    let wobble1 = d.range(0.10, 0.30);
    let wobble3 = d.range(0.10, 0.30);
    let (i1, i2, i3) = (1.0, r21, r21 * r32);
    // Full sides a > b > c with I1 = m (b^2 + c^2) / 12 and so on.
    let sides = [
        (i2 + i3 - i1).sqrt(),
        (i1 + i3 - i2).sqrt(),
        (i1 + i2 - i3).sqrt(),
    ];
    let rng = d.rng();
    let longest_half = rng.range(0.1, 1.0);
    let half = r32v(scale(sides, longest_half / sides[0]));
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let rates = [
        rng.sign() * wobble1 * spin,
        spin,
        rng.sign() * wobble3 * spin,
    ];
    let w_body = mat_vec(qmat(qnormalize(local)), rates);
    let w0 = r32v(mat_vec(qmat(qnormalize(q0)), w_body));
    let parts = vec![Part {
        geom: Geom::Box { half },
        pos: [0.0; 3],
        rot: local,
        density: 1000.0,
    }];
    RotorSpec { parts, q0, w0 }
}

/// AT-03-05's extra bodies: symmetric tops (a box with two equal sides, a capsule) and
/// bodies with three equal moments (a sphere, a cube), spun at 2 to 10 rad/s about any
/// axis.
pub fn gen_top(d: &mut Draw) -> RotorSpec {
    let spin = d.range(2.0, 10.0);
    let shape = d.int(0, 3);
    let rng = d.rng();
    let size = rng.range(0.1, 1.0);
    let other = size * rng.range(0.3, 0.9);
    let geom = match shape {
        0 => Geom::Box {
            half: r32v([size, other, other]),
        },
        1 => Geom::Capsule {
            half_height: r32(size),
            radius: r32(other),
        },
        2 => Geom::Sphere { radius: r32(size) },
        _ => Geom::Box {
            half: r32v([size, size, size]),
        },
    };
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let w0 = r32v(scale(rng.unit_vec(), spin));
    RotorSpec {
        parts: vec![Part {
            geom,
            pos: [0.0; 3],
            rot: local,
            density: 1000.0,
        }],
        q0,
        w0,
    }
}

/// AT-03-06: a sphere or a cube, angular velocity 0.1 to 50 rad/s about any axis.
pub fn gen_equal(d: &mut Draw) -> RotorSpec {
    let spin = d.log_range(0.1, 50.0);
    let rng = d.rng();
    let size = r32(rng.range(0.1, 1.0));
    let geom = if rng.int(0, 1) == 0 {
        Geom::Sphere { radius: size }
    } else {
        Geom::Box { half: [size; 3] }
    };
    let local = mass::rot32(rng.quat());
    let q0 = mass::rot32(rng.quat());
    let w0 = r32v(scale(rng.unit_vec(), spin));
    RotorSpec {
        parts: vec![Part {
            geom,
            pos: [0.0; 3],
            rot: local,
            density: 1000.0,
        }],
        q0,
        w0,
    }
}

/// The oracle's view of a rotor spec for a given step.
pub fn rotor_of(spec: &RotorSpec, h: f64, substeps: u32) -> (Rotor, Spin) {
    let rotor = Rotor::new(mass::body_props(&spec.parts).inertia, h, substeps);
    (
        rotor,
        Spin {
            q: qnormalize(spec.q0),
            w: spec.w0,
        },
    )
}

/// One free body, no gravity.
pub struct RotorScene {
    world: World,
    body: BodyHandle,
    pub rotor: Rotor,
    pub start: Spin,
    pub states: Vec<Spin>,
}

impl RotorScene {
    pub fn new(spec: &RotorSpec, tick_nanos: u64, substeps: Option<u32>) -> RotorScene {
        let mut world = new_world(&config(tick_nanos, substeps, [0.0; 3], capacities(4, 4, 1)));
        let (rotor, start) = rotor_of(spec, h_of(&world), world.config().substeps);
        let begin = Start {
            position: [0.0; 3],
            rotation: spec.q0,
            linear_velocity: [0.0; 3],
            angular_velocity: spec.w0,
        };
        let body = spawn(&mut world, &spec.parts, &begin, &mut 1);
        RotorScene {
            world,
            body,
            rotor,
            start,
            states: Vec::new(),
        }
    }

    pub fn tick_seconds(&self) -> f64 {
        self.rotor.h * f64::from(self.rotor.substeps)
    }

    /// The body's orientation and angular velocity as the engine has them now.
    pub fn spin_now(&self) -> Spin {
        let state = self.world.body_state(self.body).expect("body_state");
        Spin {
            q: q4(state.rotation),
            w: v3(state.angular_velocity),
        }
    }

    pub fn check_flip(&self, tol: f64, intervals: usize) -> Result<f64, String> {
        rigid::flip_rule(&self.rotor, &self.start, &self.states, tol, intervals)
    }

    pub fn check_conservation(&self, limits: &ConservationLimits) -> Result<(), String> {
        rigid::conservation_rule(&self.rotor, &self.start, &self.states, limits)
    }

    pub fn check_orientation(&self, limits: &OrientationLimits) -> Result<(), String> {
        let orientations: Vec<Q4> = self.states.iter().map(|s| s.q).collect();
        rigid::orientation_rule(
            self.start.w,
            self.rotor.h,
            self.rotor.substeps,
            self.start.q,
            &orientations,
            limits,
        )
    }
}

impl Scene for RotorScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn after_tick(&mut self) {
        let now = self.spin_now();
        self.states.push(now);
    }
}

// ---------------------------------------------------------------- AT-03-07

/// 50 bodies in free flight with forces that depend on the tick number alone.
pub struct FlightScene {
    world: World,
    bodies: Vec<BodyHandle>,
    /// Mass and reach of each body by the oracle, to give the scripted pushes a size that
    /// suits the body: an acceleration of up to 50 m/s^2 and 20 rad/s^2.
    sizes: Vec<(f64, f64)>,
    seed: u64,
}

pub const FLIGHT_BODIES: usize = 50;

impl FlightScene {
    pub fn new(seed: u64, rate_hz: u32) -> FlightScene {
        let mut rng = Rng::new(seed, 0x0307_0001);
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -9.81, 0.0],
            capacities(64, 64, 1),
        ));
        let (mut bodies, mut sizes) = (Vec::new(), Vec::new());
        for case in 0..FLIGHT_BODIES {
            let mut d = Draw::new(&mut rng, case + 1000);
            let geom = match d.rng().int(0, 2) {
                0 => mass::gen_sphere(&mut d),
                1 => mass::gen_box(&mut d),
                _ => mass::gen_capsule(&mut d),
            };
            let density = mass::gen_density(&mut d);
            let rng = d.rng();
            let start = Start {
                position: r32v(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
                rotation: mass::rot32(rng.quat()),
                linear_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
                angular_velocity: r32v(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
            };
            let parts = mass::single(geom, density);
            let props = mass::body_props(&parts);
            sizes.push((props.mass, mass::body_radius(&parts, props.center)));
            bodies.push(spawn(&mut world, &parts, &start, &mut 1));
        }
        FlightScene {
            world,
            bodies,
            sizes,
            seed,
        }
    }

    pub fn tick(&self) -> u64 {
        self.world.tick()
    }

    pub fn hash(&self) -> u64 {
        hash_of(&self.world)
    }
}

impl Scene for FlightScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    /// Eight forces and two torques, a function of the seed and the tick number only.
    fn before_tick(&mut self) {
        let mut rng = Rng::new(self.seed, 0x0307_1000_0000 + self.world.tick());
        for k in 0..10 {
            let index = rng.int(0, FLIGHT_BODIES as i64 - 1) as usize;
            let (body, (mass, reach)) = (self.bodies[index], self.sizes[index]);
            let direction = rng.unit_vec();
            if k < 8 {
                let force = vec3(scale(direction, mass * rng.range(0.0, 50.0)));
                let at = self.world.body_state(body).expect("body_state").position;
                self.world
                    .apply_force(body, force, at)
                    .expect("apply_force");
            } else {
                let torque = vec3(scale(
                    direction,
                    mass * reach * reach * rng.range(0.0, 20.0),
                ));
                self.world.apply_torque(body, torque).expect("apply_torque");
            }
        }
    }
}

// ---------------------------------------------------------------- AT-03-08

/// What the host must keep next to a snapshot: the handles it holds.
#[derive(Clone, Debug)]
pub struct Host {
    pub bodies: Vec<BodyHandle>,
    pub shapes: Vec<Vec<ShapeHandle>>,
}

/// A random world with forces, sleeping flags and changed properties.
pub struct StateScene {
    pub world: World,
    pub host: Host,
    pub seed: u64,
    pub assets: AssetTable,
    pub caps: Capacities,
}

const STATE_HULLS: u64 = 2;

fn state_shape(rng: &mut Rng) -> ShapeDesc {
    let size = rng.range(0.05, 1.0) as f32;
    let other = size * rng.range(0.3, 1.0) as f32;
    let kind = match rng.int(0, 3) {
        0 => ShapeKind::Sphere { radius: size },
        1 => ShapeKind::Box {
            half_extents: Vec3 {
                x: size,
                y: other,
                z: other,
            },
        },
        2 => ShapeKind::Capsule {
            half_height: size,
            radius: other,
        },
        _ => ShapeKind::Hull {
            asset: 1 + rng.next_u64() % STATE_HULLS,
        },
    };
    let static_friction = rng.range(0.05, 1.2) as f32;
    let mut desc = default_shape();
    desc.kind = kind;
    desc.local_position = vec3(scale(rng.unit_vec(), rng.range(0.0, 0.5)));
    desc.local_rotation = quat(mass::rot32(rng.quat()));
    desc.density = rng.range(100.0, 5000.0) as f32;
    desc.material = material(
        static_friction,
        static_friction * rng.range(0.2, 1.0) as f32,
        rng.range(0.05, 0.95) as f32,
    );
    desc
}

fn state_body(world: &mut World, host: &mut Host, rng: &mut Rng, slot: Option<usize>) {
    let body_type = match rng.int(0, 9) {
        0 => BodyType::Static,
        1 => BodyType::Kinematic,
        _ => BodyType::Dynamic,
    };
    let desc = BodyDesc {
        body_type,
        position: vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
        rotation: quat(mass::rot32(rng.quat())),
        gravity_scale: rng.range(-2.0, 2.0) as f32,
        linear_damping: if rng.int(0, 1) == 0 {
            0.0
        } else {
            rng.range(0.0, 2.0) as f32
        },
        angular_damping: if rng.int(0, 1) == 0 {
            0.0
        } else {
            rng.range(0.0, 2.0) as f32
        },
        user_tag: rng.next_u64(),
        ..BodyDesc::default()
    };
    let body = world.create_body(&desc).expect("create_body");
    let mut shapes = Vec::new();
    for _ in 0..rng.int(1, 2) {
        shapes.push(
            world
                .create_shape(body, &state_shape(rng))
                .expect("create_shape"),
        );
    }
    let mut state = world.body_state(body).expect("body_state");
    state.linear_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
    state.angular_velocity = vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0)));
    world
        .set_body_state(body, &state, WakeMode::Wake)
        .expect("set_body_state");
    if rng.int(0, 7) == 0 {
        world.set_asleep(body, true).expect("set_asleep");
    }
    if rng.int(0, 15) == 0 {
        world.set_enabled(body, false).expect("set_enabled");
    }
    match slot {
        Some(i) => {
            host.bodies[i] = body;
            host.shapes[i] = shapes;
        }
        None => {
            host.bodies.push(body);
            host.shapes.push(shapes);
        }
    }
}

fn hull_points(rng: &mut Rng, count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|_| {
            vec3([
                rng.range(-0.5, 0.5),
                rng.range(-0.4, 0.4),
                rng.range(-0.3, 0.3),
            ])
        })
        .collect()
}

/// The gravity of a `StateScene`'s world.
pub const STATE_GRAVITY: V3 = [0.0, -9.81, 0.0];

impl StateScene {
    pub fn new(seed: u64, bodies: usize, rate_hz: u32) -> StateScene {
        StateScene::with_substeps(seed, bodies, rate_hz, None)
    }

    /// As `new`, with the substep count given; `None` is the engine's default. The bodies
    /// are the same for every count.
    pub fn with_substeps(
        seed: u64,
        bodies: usize,
        rate_hz: u32,
        substeps: Option<u32>,
    ) -> StateScene {
        let mut rng = Rng::new(seed, 0x0308_0001);
        let caps = capacities(
            bodies as u32 + 8,
            2 * bodies as u32 + 16,
            STATE_HULLS as u32 + 2,
        );
        let mut world = new_world(&config(tick_nanos(rate_hz), substeps, STATE_GRAVITY, caps));
        let mut assets = AssetTable::new(caps.assets).expect("AssetTable::new");
        for id in 1..=STATE_HULLS {
            let points = hull_points(&mut rng, 6 + 5 * id as usize);
            let in_world = world.register_hull(id, &points).expect("register_hull");
            let in_table = assets
                .register_hull(id, &points)
                .expect("AssetTable::register_hull");
            assert_eq!(in_world, in_table, "one hull, two content hashes");
        }
        let mut host = Host {
            bodies: Vec::new(),
            shapes: Vec::new(),
        };
        for _ in 0..bodies {
            state_body(&mut world, &mut host, &mut rng, None);
        }
        StateScene {
            world,
            host,
            seed,
            assets,
            caps,
        }
    }

    /// The commands of one tick: a function of the seed, the tick number and the handles
    /// the host holds. Replaying them after a restore is "the same inputs".
    pub fn inputs(&mut self) {
        let tick = self.world.tick();
        let mut rng = Rng::new(self.seed, 0x0308_1000_0000 + tick);
        let world = &mut self.world;
        for _ in 0..rng.int(0, 3) {
            let i = rng.int(0, self.host.bodies.len() as i64 - 1) as usize;
            let body = self.host.bodies[i];
            // Sizes that keep the lightest body of this scene (about 0.05 kg) at speeds a
            // game has: up to 10 N, 0.01 N m and 0.5 N s.
            let push = scale(rng.unit_vec(), rng.range(0.0, 1.0));
            match rng.int(0, 21) {
                0..=3 => {
                    let at = world.body_state(body).expect("body_state").position;
                    world
                        .apply_force(body, vec3(scale(push, 10.0)), at)
                        .expect("apply_force");
                }
                4..=5 => world
                    .apply_torque(body, vec3(scale(push, 0.01)))
                    .expect("apply_torque"),
                6..=7 => {
                    let at = world.body_state(body).expect("body_state").position;
                    world
                        .apply_impulse(body, vec3(scale(push, 0.5)), at)
                        .expect("apply_impulse");
                }
                8..=9 => world
                    .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
                    .expect("set_gravity_scale"),
                10..=11 => world
                    .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
                    .expect("set_damping"),
                12..=13 => world
                    .set_asleep(body, rng.int(0, 1) == 0)
                    .expect("set_asleep"),
                14 => world
                    .set_enabled(body, rng.int(0, 3) != 0)
                    .expect("set_enabled"),
                15 => {
                    let shape = self.host.shapes[i][0];
                    let s = rng.range(0.05, 1.2) as f32;
                    world
                        .set_shape_material(
                            shape,
                            &material(s, s * 0.5, rng.range(0.0, 1.0) as f32),
                        )
                        .expect("set_shape_material");
                }
                16 => {
                    let t = [BodyType::Static, BodyType::Kinematic, BodyType::Dynamic]
                        [rng.int(0, 2) as usize];
                    world.set_body_type(body, t).expect("set_body_type");
                }
                17..=18 => {
                    let mut state = world.body_state(body).expect("body_state");
                    state.position = vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0)));
                    state.rotation = quat(mass::rot32(rng.quat()));
                    let mode =
                        [WakeMode::Wake, WakeMode::Keep, WakeMode::Auto][rng.int(0, 2) as usize];
                    world
                        .set_body_state(body, &state, mode)
                        .expect("set_body_state");
                }
                // A shape comes or goes (second test review, finding m1: no input called
                // `destroy_shape`). A body of this scene has one or two shapes at all
                // times, which is what the capacities of `with_substeps` have room for:
                // with two, one of them is destroyed; with one, another is attached.
                19..=20 => {
                    let shapes = &mut self.host.shapes[i];
                    if shapes.len() > 1 {
                        let gone = shapes.remove(rng.int(0, shapes.len() as i64 - 1) as usize);
                        world.destroy_shape(gone).expect("destroy_shape");
                    } else {
                        shapes.push(
                            world
                                .create_shape(body, &state_shape(&mut rng))
                                .expect("create_shape"),
                        );
                    }
                }
                _ => {
                    world.destroy_body(body).expect("destroy_body");
                    state_body(world, &mut self.host, &mut rng, Some(i));
                }
            }
        }
    }

    /// AT-03-08's expected result, for this scene: save at tick `save_tick`, run `k`
    /// ticks, hash; restore, replay the same inputs, hash; equal at every tick. Once
    /// through the in-process snapshot and once through the portable image. Also: the
    /// engine's hash is the test's own FNV-1a over sections 2 to 10 of the image, and an
    /// image read and written again is the same bytes. Returns the hash after every tick
    /// of the first run, from the scene's next tick to tick `save_tick + k`.
    pub fn replay_check(&mut self, save_tick: u64, k: u64) -> Result<Vec<u64>, String> {
        fn step_and_hash(scene: &mut StateScene, ticks: u64) -> Vec<u64> {
            let mut hashes = Vec::new();
            for _ in 0..ticks {
                scene.inputs();
                plain_step(&mut scene.world);
                hashes.push(hash_of(&scene.world));
            }
            hashes
        }
        let mut all = step_and_hash(self, save_tick);
        if self.world.tick() != save_tick {
            return Err(format!(
                "after {save_tick} ticks the world says tick {}",
                self.world.tick()
            ));
        }
        let saved_hash = hash_of(&self.world);
        let saved_image = image_of(&self.world);
        let own_hash = image::independent_hash(&saved_image)?;
        if own_hash != saved_hash {
            return Err(format!(
                "state_hash() is {saved_hash:016x}; FNV-1a over sections 2 to 10 of the image is {own_hash:016x}"
            ));
        }
        let mut snapshot = RollbackSnapshot::new();
        self.world
            .save_rollback(&mut snapshot)
            .map_err(|e| format!("save_rollback: {e:?}"))?;
        let saved_host = self.host.clone();
        let first = step_and_hash(self, k);

        self.world
            .restore_rollback(&snapshot)
            .map_err(|e| format!("restore_rollback: {e:?}"))?;
        self.host = saved_host.clone();
        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
            return Err("after restore_rollback the tick or the hash is not the saved one".into());
        }
        let second = step_and_hash(self, k);
        if let Some(t) = (0..first.len()).find(|&t| first[t] != second[t]) {
            return Err(format!(
                "replay after restore_rollback differs {} ticks after the save",
                t + 1
            ));
        }

        self.world = World::read_image(&saved_image, &self.assets, &self.caps)
            .map_err(|e| format!("read_image: {e:?}"))?;
        self.host = saved_host;
        if self.world.tick() != save_tick || hash_of(&self.world) != saved_hash {
            return Err("after read_image the tick or the hash is not the saved one".into());
        }
        if image_of(&self.world) != saved_image {
            return Err("an image read and written again is not the same bytes".into());
        }
        let third = step_and_hash(self, k);
        if let Some(t) = (0..first.len()).find(|&t| first[t] != third[t]) {
            return Err(format!(
                "replay after read_image differs {} ticks after the save",
                t + 1
            ));
        }
        all.extend(first);
        Ok(all)
    }
}

impl Scene for StateScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn before_tick(&mut self) {
        self.inputs();
    }
}

// ---------------------------------------------------------------- AT-03-11, AT-03-13

/// One body pushed by the same force every tick, with a gravity scale and damping set:
/// the stepping of AT-03-11 and AT-03-13 as a scene, for AT-03-10.
pub struct PushScene {
    world: World,
    body: BodyHandle,
    force: Vec3,
}

impl PushScene {
    pub fn new(seed: u64, rate_hz: u32) -> PushScene {
        let mut rng = Rng::new(seed, 0x0311_0001);
        let mut world = new_world(&config(
            tick_nanos(rate_hz),
            None,
            [0.0, -9.81, 0.0],
            capacities(4, 8, 8),
        ));
        let mut d = Draw::new(&mut rng, 1000);
        let parts = mass::gen_compound(&mut d);
        let start = Start {
            position: [0.0, 5.0, 0.0],
            rotation: mass::rot32(rng.quat()),
            linear_velocity: [1.0, 2.0, 3.0],
            angular_velocity: [0.5, -1.0, 2.0],
        };
        let body = spawn(&mut world, &parts, &start, &mut 1);
        world
            .set_gravity_scale(body, rng.range(-2.0, 2.0) as f32)
            .expect("set_gravity_scale");
        world
            .set_damping(body, rng.range(0.0, 2.0) as f32, rng.range(0.0, 2.0) as f32)
            .expect("set_damping");
        PushScene {
            world,
            body,
            force: vec3(scale(rng.unit_vec(), 50.0)),
        }
    }
}

impl Scene for PushScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }

    fn before_tick(&mut self) {
        let at = self
            .world
            .body_state(self.body)
            .expect("body_state")
            .position;
        self.world
            .apply_force(self.body, self.force, at)
            .expect("apply_force");
    }
}

// ---------------------------------------------------------------- AT-03-10

/// What happens to the guests of a world between two steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// This many bodies come.
    Come(usize),
    /// Guests leave, one after the other. Each number is a place in the list of guests as
    /// it is at that moment; the last guest of the list then takes the place.
    Leave(Vec<usize>),
    Stay,
}

/// The plan of AT-03-10's guests: bodies that a test adds to a scene's world and removes
/// from it between steps, so that the number of bodies rises to what the world has room
/// for and falls again (second test review, finding M1; the user's decision of
/// 2026-12-10, `docs/DECISIONS.md` D-036). The plan is a function of the generator, the
/// number of guests and the room alone. It uses no engine, so a model follows the same
/// plan before the engine is called:
/// - a full house empties down to a quarter of the room or less;
/// - otherwise, 6 times in 10 one to four bodies come (never more than there is room
///   for), 3 times in 10 one to three leave, and once in 10 nothing happens.
pub fn guest_change(rng: &mut Rng, guests: usize, room: usize) -> Change {
    let leave = |rng: &mut Rng, count: usize| {
        Change::Leave(
            (0..count)
                .map(|gone| rng.int(0, (guests - gone) as i64 - 1) as usize)
                .collect(),
        )
    };
    if room == 0 {
        return Change::Stay;
    }
    if guests == room {
        let keep = rng.int(0, room as i64 / 4) as usize;
        return leave(rng, guests - keep);
    }
    match rng.int(0, 9) {
        0..=5 => Change::Come((rng.int(1, 4) as usize).min(room - guests)),
        6..=8 if guests > 0 => {
            let count = (rng.int(1, 3) as usize).min(guests);
            leave(rng, count)
        }
        _ => Change::Stay,
    }
}

/// The generator of a world's guest plan.
pub fn guest_plan(seed: u64) -> Rng {
    Rng::new(seed, 0x0310_0002)
}

/// The guests of one world: the plan, and the bodies it has made through the engine.
pub struct Guests {
    plan: Rng,
    detail: Rng,
    room: usize,
    live: Vec<BodyHandle>,
    /// How many times the world was full of guests.
    pub full_houses: usize,
}

impl Guests {
    pub fn new(seed: u64, room: usize) -> Guests {
        Guests {
            plan: guest_plan(seed),
            detail: Rng::new(seed, 0x0310_0003),
            room,
            live: Vec::new(),
            full_houses: 0,
        }
    }

    /// One body with one shape: a sphere, a box or a capsule, dynamic 9 times in 10 and
    /// kinematic otherwise, moving and turning.
    fn come(&mut self, world: &mut World) {
        let rng = &mut self.detail;
        let desc = BodyDesc {
            body_type: if rng.int(0, 9) == 0 {
                BodyType::Kinematic
            } else {
                BodyType::Dynamic
            },
            position: vec3(scale(rng.unit_vec(), rng.range(0.0, 20.0))),
            rotation: quat(mass::rot32(rng.quat())),
            linear_velocity: vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
            angular_velocity: vec3(scale(rng.unit_vec(), rng.range(0.0, 5.0))),
            ..BodyDesc::default()
        };
        let body = world
            .create_body(&desc)
            .expect("create_body: the world has room for this guest");
        let size = rng.range(0.05, 0.5) as f32;
        let other = size * rng.range(0.3, 1.0) as f32;
        let mut shape = default_shape();
        shape.kind = match rng.int(0, 2) {
            0 => ShapeKind::Sphere { radius: size },
            1 => ShapeKind::Box {
                half_extents: Vec3 {
                    x: size,
                    y: other,
                    z: other,
                },
            },
            _ => ShapeKind::Capsule {
                half_height: size,
                radius: other,
            },
        };
        world
            .create_shape(body, &shape)
            .expect("create_shape: the world has room for this guest's shape");
        self.live.push(body);
    }

    /// The change the plan has for this tick, made through the engine, and a small force
    /// on one guest. Called between two steps, never inside one.
    pub fn between_steps(&mut self, world: &mut World) {
        match guest_change(&mut self.plan, self.live.len(), self.room) {
            Change::Come(count) => {
                for _ in 0..count {
                    self.come(world);
                }
            }
            Change::Leave(places) => {
                for place in places {
                    let body = self.live.swap_remove(place);
                    world.destroy_body(body).expect("destroy_body of a guest");
                }
            }
            Change::Stay => {}
        }
        if self.room > 0 && self.live.len() == self.room {
            self.full_houses += 1;
        }
        if !self.live.is_empty() {
            let rng = &mut self.detail;
            let body = self.live[rng.int(0, self.live.len() as i64 - 1) as usize];
            let at = world.body_state(body).expect("body_state").position;
            world
                .apply_force(body, vec3(scale(rng.unit_vec(), 0.01)), at)
                .expect("apply_force on a guest");
        }
    }
}

/// An empty world with room for `CROWD_ROOM` bodies: every body in it is a guest.
pub struct CrowdScene {
    world: World,
}

/// Far more than any buffer of a few entries holds, so the number of bodies passes many
/// doublings on its way up.
pub const CROWD_ROOM: usize = 300;

impl CrowdScene {
    pub fn new(rate_hz: u32) -> CrowdScene {
        CrowdScene {
            world: new_world(&config(
                tick_nanos(rate_hz),
                None,
                STATE_GRAVITY,
                capacities(CROWD_ROOM as u32, CROWD_ROOM as u32, 1),
            )),
        }
    }
}

impl Scene for CrowdScene {
    fn world(&mut self) -> &mut World {
        &mut self.world
    }
}

/// The scenes of `stepping_scenes`, in its order: the name, the bodies the scene itself
/// keeps at every tick, and how many guests (one body with one shape each) its world has
/// room for besides. The room follows from the capacities each scene asks for: 4 bodies
/// and 4 shapes for the one-body scenes; 64 and 64 for the 50 bodies of the flight; 8
/// bodies and 16 shapes more than the state world can use; 4 bodies and 8 shapes for the
/// push scene, whose body has up to 6 shapes.
pub const STEPPING: [(&str, usize, usize); 8] = [
    ("AT-03-01 free fall", 1, 3),
    ("AT-03-04 flip", 1, 3),
    ("AT-03-05 symmetric top", 1, 3),
    ("AT-03-06 equal moments", 1, 3),
    ("AT-03-07 flight", FLIGHT_BODIES, 14),
    ("AT-03-08 state world", STEPPING_STATE_BODIES, 8),
    ("AT-03-11 and AT-03-13 push", 1, 2),
    ("AT-03-10 bodies come and go", 0, CROWD_ROOM),
];
const STEPPING_STATE_BODIES: usize = 50;

/// One world from every scene of this phase that steps, built from `seed`
/// (AT-03-10, "worlds from every scene of this phase"), and one that is empty until the
/// test's guests come. The order and the names are `STEPPING`'s.
pub fn stepping_scenes(seed: u64, rate_hz: u32) -> Vec<(&'static str, Box<dyn Scene>)> {
    let mut rng = Rng::new(seed, 0x0310_0001);
    let fall = gen_fall(&mut Draw::new(&mut rng, 1000));
    let flip = gen_flip(&mut Draw::new(&mut rng, 1000));
    let top = gen_top(&mut Draw::new(&mut rng, 1000));
    let equal = gen_equal(&mut Draw::new(&mut rng, 1000));
    vec![
        (
            "AT-03-01 free fall",
            Box::new(FallScene::new(&fall, rate_hz, 0)),
        ),
        (
            "AT-03-04 flip",
            Box::new(RotorScene::new(&flip, tick_nanos(rate_hz), Some(1))),
        ),
        (
            "AT-03-05 symmetric top",
            Box::new(RotorScene::new(&top, tick_nanos(rate_hz), None)),
        ),
        (
            "AT-03-06 equal moments",
            Box::new(RotorScene::new(&equal, tick_nanos(rate_hz), None)),
        ),
        ("AT-03-07 flight", Box::new(FlightScene::new(seed, rate_hz))),
        (
            "AT-03-08 state world",
            Box::new(StateScene::new(seed, STEPPING_STATE_BODIES, rate_hz)),
        ),
        (
            "AT-03-11 and AT-03-13 push",
            Box::new(PushScene::new(seed, rate_hz)),
        ),
        (
            "AT-03-10 bodies come and go",
            Box::new(CrowdScene::new(rate_hz)),
        ),
    ]
}
