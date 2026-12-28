//! The scenes, one file for each, and the stage they all stand on: a world, the list of what
//! the viewer put into it, and what it shows about it.
//!
//! **There is no physics here.** Every motion comes from `World::step()`, every query from
//! `World`, and a body is changed only with the commands a game has. The stage needs no
//! window, so the tests and `--check` run the very scenes the window shows.

mod caster;
mod s10_far;
mod s11_hard;
mod s12_casts;
mod s1_falling;
mod s2_sizes;
mod s3_queries;
mod s4_capacity;
mod s5_restore;
mod s6_bound;
mod s7_kinematic;
mod s8_pairs;
mod s9_rocking;

use crate::camera::{Camera, V3, add};
pub use caster::{Caster, ROW_HALF};
use phys_collision::HullAsset;
use phys_world::{
    AssetTable, BodyDesc, BodyHandle, BodyState, BodyType, CapacityKind, DebugContact, FixedStep,
    PhysError, Quat, QueryFilter, Ray, RayHit, RollbackSnapshot, ShapeAabb, ShapeDesc, ShapeHandle,
    ShapeKind, ShapePair, StepReport, Vec3, WakeMode, World, WorldConfig,
};
use std::time::{Duration, Instant};

/// One scene and what its panel says. The texts are the lists of PLAN.md section 7 of Phase 4 (S1 to
/// S7) and of Phase 6 (S8 to S12).
pub struct Scene {
    /// How it is named on the command line.
    pub key: &'static str,
    pub title: &'static str,
    /// What to do.
    pub todo: &'static str,
    /// What correct looks like.
    pub right: &'static str,
    /// What wrong looks like.
    pub wrong: &'static str,
    pub button: Option<Button>,
    pub build: fn() -> Result<Stage, PhysError>,
}

/// A button of one scene only: its words, and what it does.
pub type Button = (&'static str, fn(&mut Stage));

pub static SCENES: [&Scene; 12] = [
    &s1_falling::SCENE,
    &s2_sizes::SCENE,
    &s3_queries::SCENE,
    &s4_capacity::SCENE,
    &s5_restore::SCENE,
    &s6_bound::SCENE,
    &s7_kinematic::SCENE,
    &s8_pairs::SCENE,
    &s9_rocking::SCENE,
    &s10_far::SCENE,
    &s11_hard::SCENE,
    &s12_casts::SCENE,
];

/// What is farther than this from the origin on an axis can be shown elsewhere: [`Stage::far`].
const FAR: f64 = 2000.0;

/// The most ticks one frame runs: the proposal of `ARCHITECTURE.md` section 6.
const MAX_TICKS_PER_FRAME: u32 = 4;

/// How many of the hulls a spawn chooses from. The fourth is for S11 alone.
const SPAWNED_HULLS: u64 = 3;

/// The points of the hulls the scenes use: a wedge, a cut gem, a rough stone and a six-sided
/// prism. The asset ID of each is its place in this list plus one.
pub fn hull_points() -> [Vec<Vec3>; 4] {
    let points = |list: &[[f32; 3]]| list.iter().map(|p| Vec3::new(p[0], p[1], p[2])).collect();
    [
        points(&[
            [-0.5, -0.3, -0.4],
            [0.5, -0.3, -0.4],
            [-0.5, -0.3, 0.4],
            [0.5, -0.3, 0.4],
            [-0.5, 0.4, -0.4],
            [-0.5, 0.4, 0.4],
        ]),
        points(&[
            [0.0, 0.6, 0.0],
            [0.0, -0.6, 0.0],
            [0.4, 0.1, 0.0],
            [-0.4, 0.1, 0.0],
            [0.0, 0.1, 0.4],
            [0.0, 0.1, -0.4],
            [0.3, -0.2, 0.3],
            [-0.3, -0.2, 0.3],
            [0.3, -0.2, -0.3],
            [-0.3, -0.2, -0.3],
        ]),
        points(&[
            [0.45, 0.1, -0.05],
            [-0.4, 0.2, 0.1],
            [0.1, 0.35, 0.2],
            [-0.05, -0.35, 0.1],
            [0.2, -0.2, 0.4],
            [-0.2, 0.0, -0.45],
            [0.3, 0.1, -0.35],
            [-0.3, -0.2, 0.3],
            [0.35, -0.25, -0.1],
        ]),
        // 0.43301 is half of the root of 3 times the radius of 0.5.
        points(&[
            [0.5, -0.3, 0.0],
            [0.25, -0.3, 0.43301],
            [-0.25, -0.3, 0.43301],
            [-0.5, -0.3, 0.0],
            [-0.25, -0.3, -0.43301],
            [0.25, -0.3, -0.43301],
            [0.5, 0.3, 0.0],
            [0.25, 0.3, 0.43301],
            [-0.25, 0.3, 0.43301],
            [-0.5, 0.3, 0.0],
            [-0.25, 0.3, -0.43301],
            [0.25, 0.3, -0.43301],
        ]),
    ]
}

/// Random-looking numbers for the scenes: the same at every start (SplitMix64, public
/// domain, S. Vigna).
pub struct Dice(pub u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// From `low` to `high`.
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        let part = (self.next() >> 40) as f32 / (1u32 << 24) as f32;
        low + (high - low) * part
    }

    pub fn point(&mut self, half: [f32; 3]) -> Vec3 {
        let [x, y, z] = half.map(|h| self.range(-h, h));
        Vec3::new(x, y, z)
    }

    pub fn rotation(&mut self) -> Quat {
        loop {
            let [x, y, z, w] = [0; 4].map(|_| self.range(-1.0, 1.0));
            let q = Quat { x, y, z, w };
            if (0.1..=1.0).contains(&q.length_squared_f64()) {
                return q.normalized();
            }
        }
    }
}

/// The kinds of shape the panel offers for a spawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sphere,
    Box,
    Capsule,
    Hull,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Sphere, Kind::Box, Kind::Capsule, Kind::Hull];

    /// A shape of this kind, about `size` metres from its middle to its side.
    pub fn shape(self, size: f32, dice: &mut Dice) -> ShapeKind {
        match self {
            Kind::Sphere => ShapeKind::Sphere { radius: size },
            Kind::Box => ShapeKind::Box {
                half_extents: Vec3::new(
                    size * dice.range(0.6, 1.0),
                    size * dice.range(0.6, 1.0),
                    size * dice.range(0.6, 1.0),
                ),
            },
            Kind::Capsule => ShapeKind::Capsule {
                half_height: size * dice.range(0.4, 1.0),
                radius: size * 0.5,
            },
            // A hull has the size its points have.
            Kind::Hull => ShapeKind::Hull {
                asset: 1 + dice.next() % SPAWNED_HULLS,
            },
        }
    }
}

/// One shape the viewer put into the world. A game keeps such a list too: the world does not
/// hand out the descriptions again.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub body: BodyHandle,
    pub shape: ShapeHandle,
    pub body_type: BodyType,
    pub desc: ShapeDesc,
}

/// What is compared between two runs from the same save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub hash: u64,
    pub pairs: u32,
    /// A digest of the pair list: the state hash does not cover it.
    pub pair_digest: u64,
}

/// A save, and what the runs from it gave.
pub struct Save {
    rollback: RollbackSnapshot,
    image: Vec<u8>,
    things: Vec<Thing>,
    watched: Vec<(&'static str, BodyHandle)>,
    variant: Variant,
    selected: Option<BodyHandle>,
    pub tick: u64,
    /// What the first run from here gave at each tick, the save itself first.
    first_run: Vec<Moment>,
    /// The user changed the world after the save or the last restore. From there on the
    /// run is another one, and it is neither kept nor compared.
    touched: bool,
    /// Ticks of later runs that were compared, and how many of them differed.
    pub compared: u64,
    pub different: u64,
    /// The last comparison: the tick, the first run, this run.
    pub last: Option<(u64, Moment, Moment)>,
}

/// The volume or the ray that follows the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeKind {
    Off,
    Ray,
    Sphere,
    Box,
}

/// What the probe asks and what the world answered.
pub struct Probe {
    pub kind: ProbeKind,
    /// The probe stays where it is, so that the camera can go round and look at it.
    pub held: bool,
    /// How far from the eye the volume is, metres.
    pub depth: f64,
    /// Radius of the sphere, half side of the box, metres.
    pub size: f32,
    pub ray: Option<Ray>,
    /// Where the volume is.
    pub at: Vec3,
    pub rotation: Quat,
    /// `World::ray_cast`.
    pub nearest: Option<RayHit>,
    /// `World::ray_cast_all`.
    pub hits: Vec<RayHit>,
    /// `World::overlap`.
    pub touched: Vec<ShapeHandle>,
    pub error: Option<PhysError>,
}

/// Lines that only the viewer draws, to see motion against.
#[derive(Clone, Copy, Debug)]
pub struct Guide {
    pub from: Vec3,
    pub to: Vec3,
    pub colour: [f32; 3],
}

/// Which of its variants a scene shows, and what the picture of it needs. It belongs to the state of
/// the scene: a save keeps it, a restore brings it back.
#[derive(Clone, Copy, Debug)]
pub struct Variant {
    pub number: u32,
    /// What the panel says about it.
    pub says: &'static str,
    /// Where the camera goes when this variant is chosen. `None`: it stays where it is.
    pub camera: Option<Camera>,
    /// The radius of a contact point in the picture and the length of its normal, metres.
    pub dot: f32,
    pub normal: f32,
}

/// A scene that runs.
pub struct Stage {
    pub world: World,
    pub things: Vec<Thing>,
    /// The hulls in the order of their asset IDs, for their meshes.
    pub hulls: Vec<HullAsset>,
    /// The same assets for the loader of a portable image.
    assets: AssetTable,
    clock: FixedStep,
    /// What the scene does before every tick, with the commands of a game. It must depend on
    /// the world's state only, so that a restored world runs the same way again.
    script: fn(&mut Stage) -> Result<(), PhysError>,
    pub paused: bool,
    /// Of the last completed step.
    pub report: Option<StepReport>,
    /// Why the last step was refused, if it was.
    pub refused: Option<PhysError>,
    /// Ticks the host dropped because a frame took too long.
    pub dropped: u64,
    /// How long the last call of `World::step()` took.
    pub physics: Duration,
    /// `World::debug_pairs` and `World::debug_aabbs`, read again by `refresh`.
    pub pairs: Vec<ShapePair>,
    pub boxes: Vec<ShapeAabb>,
    /// Every shape that is in a pair, sorted.
    paired: Vec<ShapeHandle>,
    /// `World::debug_contacts`, read again by `read_contacts`. They are those of the poses that are
    /// drawn, so not of the pairs above, which the last tick began with.
    pub contacts: Vec<DebugContact>,
    /// What the last button did.
    pub message: String,
    pub selected: Option<BodyHandle>,
    /// Bodies with a name: the panel lists them, the picture labels them.
    pub watched: Vec<(&'static str, BodyHandle)>,
    /// Where the watched bodies were, every so many ticks (0: no trail).
    pub trail: Vec<Vec3>,
    trail_every: u64,
    pub guides: Vec<Guide>,
    pub probe: Probe,
    pub save: Option<Save>,
    /// Where the camera stands when the scene opens, and whether it goes with the selected
    /// body.
    pub camera: Camera,
    pub follow: bool,
    /// Whether the scene opens with the boxes and the pairs drawn.
    pub show_boxes: bool,
    /// Whether it opens with the contacts drawn.
    pub show_contacts: bool,
    /// The shapes are drawn as glass, so that one sees the contact points inside them.
    pub see_through: bool,
    pub variant: Variant,
    /// What the picture adds to the place of everything that is more than [`FAR`] from the origin,
    /// so that two far places stand side by side. A click does not know of it: what is shown
    /// elsewhere cannot be selected.
    pub far: V3,
    pub caster: Option<Caster>,
    dice: Dice,
}

/// The place in the picture of something in the world: see [`Stage::far`].
pub fn seen(at: V3, far: V3) -> V3 {
    if at.iter().any(|x| x.abs() > FAR) {
        add(at, far)
    } else {
        at
    }
}

impl Stage {
    /// An empty world with the hulls registered.
    fn new(config: &WorldConfig, camera: Camera) -> Result<Stage, PhysError> {
        let mut world = World::new(config)?;
        let mut assets = AssetTable::new(config.capacities.assets)?;
        let mut hulls = Vec::new();
        for (points, id) in hull_points().iter().zip(1..) {
            world.register_hull(id, points)?;
            assets.register_hull(id, points)?;
            hulls.push(HullAsset::build(points).map_err(|_| PhysError::InvalidArgument)?);
        }
        Ok(Stage {
            world,
            things: Vec::new(),
            hulls,
            assets,
            clock: FixedStep::new(config.tick_nanos, MAX_TICKS_PER_FRAME)?,
            script: |_| Ok(()),
            paused: false,
            report: None,
            refused: None,
            dropped: 0,
            physics: Duration::ZERO,
            pairs: Vec::new(),
            boxes: Vec::new(),
            paired: Vec::new(),
            contacts: Vec::new(),
            message: String::new(),
            selected: None,
            watched: Vec::new(),
            trail: Vec::new(),
            trail_every: 0,
            guides: Vec::new(),
            probe: Probe {
                kind: ProbeKind::Off,
                held: false,
                depth: 8.0,
                size: 0.8,
                ray: None,
                at: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                nearest: None,
                hits: Vec::new(),
                touched: Vec::new(),
                error: None,
            },
            save: None,
            camera,
            follow: false,
            show_boxes: false,
            show_contacts: false,
            see_through: false,
            variant: Variant {
                number: 0,
                says: "",
                camera: None,
                dot: 0.035,
                normal: 0.35,
            },
            far: [0.0; 3],
            caster: None,
            dice: Dice(0x5eed),
        })
    }

    /// A stage to look at contacts on: no gravity, the contacts drawn, the shapes of glass.
    fn for_contacts(camera: Camera) -> Result<Stage, PhysError> {
        let config = WorldConfig {
            gravity: Vec3::ZERO,
            ..WorldConfig::default()
        };
        let mut stage = Stage::new(&config, camera)?;
        stage.show_contacts = true;
        stage.see_through = true;
        Ok(stage)
    }

    /// One body with its shapes. If a shape is refused, the body goes again: nothing half
    /// made is left.
    fn add(&mut self, body: &BodyDesc, shapes: &[ShapeDesc]) -> Result<BodyHandle, PhysError> {
        let handle = self.world.create_body(body)?;
        let kept = self.things.len();
        for desc in shapes {
            match self.world.create_shape(handle, desc) {
                Ok(shape) => self.things.push(Thing {
                    body: handle,
                    shape,
                    body_type: body.body_type,
                    desc: *desc,
                }),
                Err(error) => {
                    self.things.truncate(kept);
                    self.world.destroy_body(handle)?;
                    return Err(error);
                }
            }
        }
        Ok(handle)
    }

    // ---- Time ------------------------------------------------------------------------------

    /// One frame of the window: the host's clock says how many ticks to run.
    pub fn frame(&mut self, nanos: u64) {
        if self.paused {
            return;
        }
        let ticks = self.clock.advance(nanos);
        self.dropped += ticks.dropped;
        for _ in 0..ticks.run {
            if !self.tick() {
                return;
            }
        }
    }

    /// One tick, whatever the clock says: what `--check` and the pictures run on.
    pub fn one_tick_of_time(&mut self) {
        self.paused = false;
        self.frame(self.world.config().tick_nanos);
    }

    /// One press is one `World::step()`.
    pub fn single_step(&mut self) {
        self.paused = true;
        self.tick();
    }

    /// The script of the scene and one `World::step()`. False if the step was refused: the
    /// world is then as it was.
    fn tick(&mut self) -> bool {
        if let Err(error) = (self.script)(self) {
            self.message = format!("the scene's script was refused: {error:?}");
        }
        let start = Instant::now();
        let answer = self.world.step();
        self.physics = start.elapsed();
        match answer {
            Ok(report) => {
                self.report = Some(report);
                self.refused = None;
                self.note_trail();
                self.note_moment();
                true
            }
            Err(error) => {
                self.refused = Some(error);
                false
            }
        }
    }

    fn note_trail(&mut self) {
        if self.trail_every != 0 && self.world.tick().is_multiple_of(self.trail_every) {
            for (_, body) in &self.watched {
                if let Ok(state) = self.world.body_state(*body) {
                    self.trail.push(state.position);
                }
            }
        }
    }

    // ---- What is shown ---------------------------------------------------------------------

    /// Reads the debug views of the world again.
    pub fn refresh(&mut self) {
        let room = |world: &World, kind| world.in_use(kind) as usize;
        let none = ShapePair {
            a: ShapeHandle::NONE,
            b: ShapeHandle::NONE,
        };
        self.pairs
            .resize(room(&self.world, CapacityKind::Pairs), none);
        let pairs = self.world.debug_pairs(&mut self.pairs);
        self.boxes.resize(
            room(&self.world, CapacityKind::Shapes),
            ShapeAabb {
                shape: ShapeHandle::NONE,
                aabb: phys_world::Aabb::ZERO,
            },
        );
        let boxes = self.world.debug_aabbs(&mut self.boxes);
        if let Err(error) = pairs.and(boxes) {
            self.message = format!("a debug view was refused: {error:?}");
        }
        self.paired.clear();
        self.paired
            .extend(self.pairs.iter().flat_map(|pair| [pair.a, pair.b]));
        self.paired.sort_unstable();
        self.paired.dedup();
        self.cast_again();
    }

    /// Asks the world for its contacts as it stands now. It costs what the contacts of a step will
    /// cost, so the viewer asks only while they are shown.
    pub fn read_contacts(&mut self) {
        let mut answer = self.world.debug_contacts(&mut self.contacts);
        if let Err(PhysError::BufferTooSmall { needed }) = answer {
            self.contacts.resize(needed as usize, DebugContact::NONE);
            answer = self.world.debug_contacts(&mut self.contacts);
        }
        if let Err(error) = &answer {
            self.message = format!("debug_contacts was refused: {error:?}");
        }
        self.contacts.truncate(answer.unwrap_or(0));
    }

    /// Whether a shape is in a pair of the last step.
    pub fn in_a_pair(&self, shape: ShapeHandle) -> bool {
        self.paired.binary_search(&shape).is_ok()
    }

    /// Awake and sleeping bodies that are not static, of those the viewer made.
    pub fn awake_and_asleep(&self) -> (u32, u32) {
        let (mut awake, mut asleep) = (0, 0);
        let mut last = BodyHandle::NONE;
        for thing in &self.things {
            // The shapes of one body stand side by side in the list.
            if thing.body == last || thing.body_type == BodyType::Static {
                continue;
            }
            last = thing.body;
            match self.world.body_state(thing.body) {
                Ok(state) if state.asleep => asleep += 1,
                Ok(_) => awake += 1,
                Err(_) => {}
            }
        }
        (awake, asleep)
    }

    /// Where a body is, for the camera and the labels: its place in the picture.
    pub fn place_of(&self, body: BodyHandle) -> Option<V3> {
        let state = self.world.body_state(body).ok()?;
        let p = state.position;
        Some(seen([p.x, p.y, p.z].map(f64::from), self.far))
    }

    // ---- What the user does ----------------------------------------------------------------

    /// Every command of the user goes through here: the run is then another one than the
    /// first run from the save.
    fn touch(&mut self) {
        if let Some(save) = &mut self.save {
            save.touched = true;
        }
    }

    /// Puts `count` bodies of one kind around a place.
    pub fn spawn(&mut self, kind: Kind, at: V3, count: u32) {
        self.touch();
        // A cloud that grows with the number, so that a thousand bodies are not one heap.
        let half = if count == 1 {
            0.0
        } else {
            (count as f32).cbrt()
        };
        let mut made = 0;
        for _ in 0..count {
            let beside = self.dice.point([half; 3]);
            let size = self.dice.range(0.2, 0.45);
            let body = BodyDesc {
                position: narrow(at) + beside,
                rotation: self.dice.rotation(),
                angular_velocity: self.dice.point([1.5; 3]),
                ..BodyDesc::default()
            };
            let shape = ShapeDesc {
                kind: kind.shape(size, &mut self.dice),
                ..ShapeDesc::default()
            };
            match self.add(&body, &[shape]) {
                Ok(_) => made += 1,
                Err(error) => {
                    self.message = format!("{made} of {count} made, then refused: {error:?}");
                    return;
                }
            }
        }
        self.message = format!("{made} made: {kind:?}");
    }

    /// Gives the world the room the refused step asked for.
    pub fn reserve(&mut self) {
        let Some(PhysError::CapacityExceeded { kind, needed }) = self.refused else {
            self.message = "no step was refused for lack of room".into();
            return;
        };
        self.message = match self.world.reserve(kind, needed) {
            Ok(()) => format!("reserved room for {needed} {kind:?}"),
            Err(error) => format!("reserve was refused: {error:?}"),
        };
    }

    /// Puts the selected body to sleep, or wakes it.
    pub fn toggle_sleep(&mut self) {
        let Some(body) = self.selected else {
            self.message = "no body is selected: click on one".into();
            return;
        };
        self.touch();
        let asleep = self.world.body_state(body).is_ok_and(|state| state.asleep);
        self.message = match self.world.set_asleep(body, !asleep) {
            Ok(()) => format!("set_asleep({})", !asleep),
            Err(error) => format!("set_asleep was refused: {error:?}"),
        };
    }

    pub fn rebuild(&mut self) {
        let before = self.moment();
        self.message = match self.world.rebuild_broadphase() {
            Ok(()) if self.moment() == before => {
                "rebuilt: the state hash and the pairs are the same as before".into()
            }
            Ok(()) => "rebuilt: THE STATE HASH OR THE PAIRS CHANGED".into(),
            Err(error) => format!("rebuild was refused: {error:?}"),
        };
    }

    // ---- The probe -------------------------------------------------------------------------

    /// The ray a mouse position stands for.
    pub fn ray_from(eye: V3, direction: V3, length: f32) -> Ray {
        Ray {
            origin: narrow(eye),
            direction: narrow(direction),
            max_distance: length,
        }
    }

    /// Selects the body under the mouse, with `World::ray_cast`.
    pub fn pick(&mut self, ray: &Ray) {
        match self.world.ray_cast(ray, &QueryFilter::default()) {
            Ok(hit) => self.selected = hit.map(|hit| hit.body),
            Err(error) => self.message = format!("ray_cast was refused: {error:?}"),
        }
    }

    /// Moves the probe to the mouse, unless it is held or the mouse is elsewhere, and asks
    /// the world again: the shapes may have moved.
    pub fn probe_with(&mut self, ray: Option<Ray>) {
        if let Some(ray) = ray.filter(|_| !self.probe.held) {
            let far = ray.direction.scale(self.probe.depth as f32);
            self.probe.ray = Some(ray);
            self.probe.at = ray.origin + far;
        }
        self.ask();
    }

    fn ask(&mut self) {
        let (world, probe) = (&self.world, &mut self.probe);
        let filter = QueryFilter::default();
        probe.nearest = None;
        probe.hits.clear();
        probe.touched.clear();
        // As many shapes as there are can answer, so no buffer is too small.
        let room = world.in_use(CapacityKind::Shapes) as usize;
        let answer = match (probe.kind, probe.ray) {
            (ProbeKind::Off, _) | (ProbeKind::Ray, None) => Ok(0),
            (ProbeKind::Ray, Some(ray)) => world.ray_cast(&ray, &filter).and_then(|nearest| {
                probe.nearest = nearest;
                let empty = RayHit {
                    shape: ShapeHandle::NONE,
                    body: BodyHandle::NONE,
                    distance: 0.0,
                    point: Vec3::ZERO,
                    normal: Vec3::ZERO,
                };
                probe.hits.resize(room, empty);
                let count = world.ray_cast_all(&ray, &filter, &mut probe.hits)?;
                probe.hits.truncate(count as usize);
                Ok(count)
            }),
            (ProbeKind::Sphere | ProbeKind::Box, _) => {
                probe.touched.resize(room, ShapeHandle::NONE);
                let kind = probe.volume();
                let count =
                    world.overlap(&kind, probe.at, probe.rotation, &filter, &mut probe.touched);
                probe
                    .touched
                    .truncate(*count.as_ref().unwrap_or(&0) as usize);
                count
            }
        };
        probe.error = answer.err();
    }

    // ---- Save and restore ------------------------------------------------------------------

    fn moment(&self) -> Option<Moment> {
        let room = self.world.in_use(CapacityKind::Pairs) as usize;
        let none = ShapePair {
            a: ShapeHandle::NONE,
            b: ShapeHandle::NONE,
        };
        let mut pairs = vec![none; room];
        let count = self.world.debug_pairs(&mut pairs).ok()?;
        // In the manner of FNV-1a, over the numbers of the handles.
        let numbers = pairs.iter().flat_map(|pair| {
            let [a, b] = [pair.a, pair.b];
            [a.index(), a.generation(), b.index(), b.generation()]
        });
        let digest = numbers.fold(0xcbf2_9ce4_8422_2325, |digest: u64, n| {
            (digest ^ u64::from(n)).wrapping_mul(0x0000_0100_0000_01b3)
        });
        Some(Moment {
            hash: self.world.state_hash().ok()?,
            pairs: count,
            pair_digest: digest,
        })
    }

    /// After a tick: keeps the state hash of the first run from the save, or compares.
    fn note_moment(&mut self) {
        let wanted = self.save.as_ref().is_some_and(|save| !save.touched);
        let Some(now) = wanted.then(|| self.moment()).flatten() else {
            return;
        };
        let tick = self.world.tick();
        let Some(save) = &mut self.save else { return };
        let place = (tick - save.tick) as usize;
        match save.first_run.get(place) {
            Some(first) => {
                save.compared += 1;
                save.different += u64::from(*first != now);
                save.last = Some((tick, *first, now));
            }
            None => save.first_run.push(now),
        }
    }

    /// Saves the world both ways: the rollback snapshot and the portable image.
    pub fn save_now(&mut self) {
        let mut rollback = RollbackSnapshot::new();
        let saved = self.world.save_rollback(&mut rollback);
        let needed = match self.world.write_image(&mut []) {
            Err(PhysError::BufferTooSmall { needed }) => needed as usize,
            _ => 0,
        };
        let mut image = vec![0; needed];
        let written = self.world.write_image(&mut image);
        let (Ok(()), Ok(_), Some(first)) = (saved, written, self.moment()) else {
            self.message = "the save was refused".into();
            return;
        };
        self.message = format!(
            "saved at tick {}: a rollback snapshot of {} bytes, an image of {} bytes",
            self.world.tick(),
            rollback.size_bytes(),
            image.len()
        );
        self.save = Some(Save {
            rollback,
            image,
            things: self.things.clone(),
            watched: self.watched.clone(),
            variant: self.variant,
            selected: self.selected,
            tick: self.world.tick(),
            first_run: vec![first],
            touched: false,
            compared: 0,
            different: 0,
            last: None,
        });
    }

    /// Goes back to the save: with the rollback snapshot, or by building a new world from
    /// the portable image.
    pub fn restore(&mut self, from_image: bool) {
        let Some(save) = &mut self.save else {
            self.message = "nothing is saved".into();
            return;
        };
        let done = if from_image {
            let limits = self.world.config().capacities;
            World::read_image(&save.image, &self.assets, &limits).map(|world| self.world = world)
        } else {
            self.world.restore_rollback(&save.rollback)
        };
        if let Err(error) = done {
            self.message = format!("the restore was refused: {error:?}");
            return;
        }
        save.touched = false;
        self.things.clone_from(&save.things);
        self.watched.clone_from(&save.watched);
        self.variant = save.variant;
        self.selected = save.selected;
        self.report = None;
        self.refused = None;
        let first = save.first_run[0].hash;
        let same = self.world.state_hash() == Ok(first);
        self.message = format!(
            "restored {} at tick {}: the state hash is {}",
            if from_image {
                "from the portable image"
            } else {
                "from the rollback snapshot"
            },
            self.world.tick(),
            if same {
                "the saved one"
            } else {
                "NOT THE SAVED ONE"
            }
        );
    }
}

impl Probe {
    /// The volume as `World::overlap` takes it.
    pub fn volume(&self) -> ShapeKind {
        match self.kind {
            ProbeKind::Box => ShapeKind::Box {
                half_extents: Vec3::new(self.size, self.size, self.size),
            },
            _ => ShapeKind::Sphere { radius: self.size },
        }
    }
}

pub fn narrow(v: V3) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

/// A grid of lines in the plane through `corner` that `u` and `v` span, `nu` by `nv` cells.
fn grid(corner: Vec3, u: Vec3, v: Vec3, cells: [u32; 2], colour: [f32; 3]) -> Vec<Guide> {
    let mut lines = Vec::new();
    for (along, across, count, length) in [(u, v, cells[1], cells[0]), (v, u, cells[0], cells[1])] {
        for line in 0..=count {
            let from = corner + across.scale(line as f32);
            lines.push(Guide {
                from,
                to: from + along.scale(length as f32),
                colour,
            });
        }
    }
    lines
}

/// A shape of this kind with everything else as it is by default.
fn shape_of(kind: ShapeKind) -> ShapeDesc {
    ShapeDesc {
        kind,
        ..ShapeDesc::default()
    }
}

/// The rotation by `angle` radians about an axis of length 1.
fn turned_about(axis: Vec3, angle: f32) -> Quat {
    let (sin, cos) = (0.5 * angle).sin_cos();
    Quat {
        x: axis.x * sin,
        y: axis.y * sin,
        z: axis.z * sin,
        w: cos,
    }
}

/// Puts a body somewhere and leaves it at rest: what the scenes do whose bodies follow a plan.
fn put_at(stage: &mut Stage, body: BodyHandle, at: Vec3, turn: Quat) -> Result<(), PhysError> {
    let mut state = stage.world.body_state(body)?;
    state.position = at;
    state.rotation = turn;
    state.linear_velocity = Vec3::ZERO;
    state.angular_velocity = Vec3::ZERO;
    set_state(stage, body, &state)
}

/// Gives a body a new place or velocity and leaves its sleep flag: what the scripts use.
fn set_state(stage: &mut Stage, body: BodyHandle, state: &BodyState) -> Result<(), PhysError> {
    stage.world.set_body_state(body, state, WakeMode::Keep)
}

#[cfg(test)]
mod tests;
