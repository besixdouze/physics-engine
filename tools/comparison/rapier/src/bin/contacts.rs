//! Times Rapier's contact stage on the blocks of `tools/comparison/contacts/blocks.py`.
//!
//! NOT engine code. Three ways, because Rapier keeps data from tick to tick and our engine keeps
//! none (D-058):
//! - `pair-cold`: Parry's function for one pair, called for every pair of the file with nothing kept
//!   from the call before. This is the same work as ours.
//! - `pair-warm`: the same function with each pair's own manifold kept, while the bodies move. Parry
//!   then only updates the old points where little has changed, and starts its search from the last
//!   direction.
//! - `stage-noreuse` and `stage`: `World::step` with the bodies put in their places before every
//!   step; the time is the one of Rapier's own narrow-phase timer. `stage` has the defaults, in which
//!   a pair that moved by less than 5 cm since its last full test is not tested. `stage-noreuse` has
//!   `contact_recycling` off; Parry's own update of old points cannot be switched off there.
//!
//! Usage: contacts_rapier <file.blk>...    One line of CSV per measurement on stdout.

use rapier3d::geometry::ContactManifold;
use rapier3d::parry::query::{DefaultQueryDispatcher, PersistentQueryDispatcher};
use rapier3d::prelude::*;
use std::time::Instant;

const PASSES: usize = 41;

struct Block {
    shapes: Vec<SharedShape>,
    bodies: Vec<usize>,
    pairs: Vec<(usize, usize)>,
    frames: Vec<Vec<Pose>>,
}

struct Reader {
    bytes: Vec<u8>,
    at: usize,
}

impl Reader {
    fn four(&mut self) -> [u8; 4] {
        let b = self.bytes[self.at..self.at + 4].try_into().expect("four bytes");
        self.at += 4;
        b
    }
    fn u(&mut self) -> usize {
        u32::from_le_bytes(self.four()) as usize
    }
    fn f(&mut self) -> f32 {
        f32::from_le_bytes(self.four())
    }
    fn v(&mut self) -> Vector {
        Vector::new(self.f(), self.f(), self.f())
    }
}

fn read(path: &str) -> Block {
    let mut r = Reader { bytes: std::fs::read(path).expect("the block file"), at: 0 };
    assert_eq!(&r.four(), b"BLK1", "not a block file: {path}");
    let (shapes, bodies, pairs, frames) = (r.u(), r.u(), r.u(), r.u());
    let shapes = (0..shapes)
        .map(|_| {
            let (kind, size, n) = (r.u(), r.v(), r.u());
            let points: Vec<Vector> = (0..n).map(|_| r.v()).collect();
            match kind {
                0 => SharedShape::ball(size.x),
                1 => SharedShape::cuboid(size.x, size.y, size.z),
                2 => SharedShape::capsule_y(size.x, size.y),
                _ => SharedShape::convex_hull(&points).expect("a hull"),
            }
        })
        .collect();
    let bodies: Vec<usize> = (0..bodies).map(|_| r.u()).collect();
    let pairs = (0..pairs).map(|_| (r.u(), r.u())).collect();
    let frames = (0..frames)
        .map(|_| {
            bodies
                .iter()
                .map(|_| {
                    let at = r.v();
                    Pose::from_parts(at, Rotation::from_xyzw(r.f(), r.f(), r.f(), r.f()))
                })
                .collect()
        })
        .collect();
    assert_eq!(r.at, r.bytes.len(), "bytes left over in {path}");
    Block { shapes, bodies, pairs, frames }
}

fn line(name: &str, mode: &str, pairs: usize, touching: usize, points: usize, reused: &str, mut ms: Vec<f64>) {
    ms.sort_by(f64::total_cmp);
    let mid = ms[ms.len() / 2];
    println!(
        "rapier-0.36.1,{name},{mode},{pairs},{touching},{points},{reused},{},{mid:.3},{:.3},{:.3},{:.4}",
        ms.len(),
        ms[0],
        ms[ms.len() - 1],
        mid * 1e3 / pairs as f64
    );
}

type Manifolds = Vec<ContactManifold>;

struct Seen {
    ms: f64,
    points: usize,
    touching: usize,
}

/// One pass over the pairs. `kept` has one place per pair, or one place for all of them.
fn pass(block: &Block, pairs: &[(usize, usize)], poses: &[Pose], kept: &mut [Manifolds], margin: f32) -> Seen {
    let cold = kept.len() == 1;
    let (mut points, mut touching) = (0, 0);
    let start = Instant::now();
    for (k, (a, b)) in pairs.iter().enumerate() {
        let manifolds = &mut kept[if cold { 0 } else { k }];
        if cold {
            // Nothing is kept but the memory, so no time goes into asking for memory.
            for m in manifolds.iter_mut() {
                m.points.clear();
                m.local_n1 = Vector::ZERO;
                m.local_n2 = Vector::ZERO;
            }
        }
        let pos12 = poses[*a].inv_mul(&poses[*b]);
        let (one, two) = (&*block.shapes[block.bodies[*a]], &*block.shapes[block.bodies[*b]]);
        DefaultQueryDispatcher
            .contact_manifolds(&pos12, one, two, margin, manifolds, &mut None)
            .expect("a supported pair");
        let n: usize = manifolds.iter().map(|m| m.points.len()).sum();
        points += n;
        touching += usize::from(n > 0);
    }
    Seen { ms: start.elapsed().as_secs_f64() * 1e3, points, touching }
}

fn stage(block: &Block, reuse: bool) -> (Vec<f64>, usize, usize, usize) {
    let mut world = PhysicsWorld::new();
    world.gravity = Vector::ZERO;
    world.integration_parameters.contact_recycling = reuse;
    world.physics_pipeline.counters.enable();
    let handles: Vec<RigidBodyHandle> = block
        .bodies
        .iter()
        .zip(&block.frames[0])
        .map(|(shape, pose)| {
            let body = world.bodies.insert(RigidBodyBuilder::dynamic().pose(*pose).can_sleep(false));
            let collider = ColliderBuilder::new(block.shapes[*shape].clone());
            world.colliders.insert_with_parent(collider, body, &mut world.bodies);
            body
        })
        .collect();
    let mut ms = Vec::new();
    for (tick, frame) in block.frames.iter().enumerate() {
        for (handle, pose) in handles.iter().zip(frame) {
            let body = &mut world.bodies[*handle];
            body.set_position(*pose, true);
            body.set_linvel(Vector::ZERO, true);
            body.set_angvel(Vector::ZERO, true);
        }
        world.step();
        // The first ticks make the pairs and the memory.
        if tick >= 5 {
            ms.push(world.physics_pipeline.counters.cd.narrow_phase_time.time_ms());
        }
    }
    let (mut pairs, mut touching, mut points) = (0, 0, 0);
    for pair in world.contact_pairs() {
        pairs += 1;
        let n: usize = pair.manifolds().iter().map(|m| m.data.solver_contacts.len()).sum();
        points += n;
        touching += usize::from(n > 0);
    }
    (ms, pairs, touching, points)
}

fn main() {
    let margin = IntegrationParameters::default().prediction_distance();
    eprintln!("contact margin {margin} m");
    for path in std::env::args().skip(1) {
        let block = read(&path);
        let name = std::path::Path::new(&path).file_stem().expect("a name").to_string_lossy().to_string();
        let first = &block.frames[0];

        // Frame 0 is the same in the slow and in the fast file: once is enough.
        if !name.ends_with(".fast") {
            let mut one: Vec<Manifolds> = vec![Vec::new()];
            let mut all = Vec::new();
            for _ in 0..PASSES {
                all.push(pass(&block, &block.pairs, first, &mut one, margin));
            }
            let last = all.last().expect("a pass");
            let (points, touching) = (last.points, last.touching);
            line(&name, "pair-cold", block.pairs.len(), touching, points, "", all[1..].iter().map(|s| s.ms).collect());

            // The same for the touching pairs alone.
            let near: Vec<(usize, usize)> = block
                .pairs
                .iter()
                .copied()
                .filter(|p| pass(&block, &[*p], first, &mut one, margin).points > 0)
                .collect();
            let ms: Vec<f64> = (0..PASSES).map(|_| pass(&block, &near, first, &mut one, margin).ms).collect();
            line(&name, "pair-cold-touching", near.len(), near.len(), points, "", ms[1..].to_vec());
        }

        let mut kept: Vec<Manifolds> = block.pairs.iter().map(|_| Vec::new()).collect();
        let warm: Vec<Seen> =
            block.frames.iter().map(|poses| pass(&block, &block.pairs, poses, &mut kept, margin)).collect();
        let last = warm.last().expect("a pass");
        let (points, touching) = (last.points, last.touching);
        line(&name, "pair-warm", block.pairs.len(), touching, points, "", warm[5..].iter().map(|s| s.ms).collect());

        for (mode, reuse) in [("stage-noreuse", false), ("stage", true)] {
            let (ms, pairs, touching, points) = stage(&block, reuse);
            line(&name, mode, pairs, touching, points, if reuse { "default" } else { "off" }, ms);
        }
    }
}
