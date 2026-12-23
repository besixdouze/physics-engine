//! AT-03-08 for the state that Phase 4 adds: the enlarged box of every shape.
//! `docs/spec/MATH.md` 5.2: "The enlarged boxes are simulation state (they depend on
//! history) and are in snapshots." `docs/spec/NETCODE.md` 3, "Rule for later phases": "a run
//! that adds simulation state adds it to this table, to both snapshot kinds and to the hash
//! in the same run." The form is the user's decision of 2026-12-14 (`docs/DECISIONS.md`
//! D-042, point 1, option B): image format version 2, with `aabb_min` at byte 80 and
//! `aabb_max` at byte 92 of a shape's record of 104 bytes (`docs/spec/SNAPSHOT.md` 4).
//!
//! The locked tests of Phase 3 change every field the engine's schema names, and they hold
//! the layout to version 1 **or** version 2. They cannot say that the boxes have to be
//! there. This test does: it reads them from the bytes with offsets of its own, without the
//! engine's schema.
//!
//! What a loader does with a box that does not hold its shape (PLAN.md, C3): it does not
//! judge it, as it does not judge a mass that does not fit the shapes. It takes the image
//! and keeps the bytes. The broad-phase then uses, in place of that box, the one a refit
//! would give, so no pair is missed. The engine never writes such an image; the locked
//! tests AT-03-08 and AT-03-12 do, by changing a position alone, and need it to be taken.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p04.rs"]
mod p04;

use p03::image;
use p03::num::*;
use p03::rng::{Rng, seeds};
use p03::scenes as base;
use p04::bp::Subject;
use p04::bp::{self, ModelBody, ModelBroadPhase, ModelKind, ModelWorld, Observation, ShapeView};
use p04::geom::Box3;
use p04::scene::{self, Book, EngineSubject, Scene};
use phys_world::{AssetTable, Capacities, FieldKind, PhysError, World, image_schema};

/// `SNAPSHOT.md` 4, section 6 since format version 2. Version 3 changes section 4 only
/// (`docs/phases/phase-05/PLAN.md` section 6).
const RECORD: usize = 104;
const BOX_AT: usize = 80;
const BOX_LEN: usize = 24;

/// The number of shapes of the two scenes of a seed, and the numbers of the scenes: not
/// among those of AT-04-01. One scene runs at 60 Hz and one at 120 Hz.
const SCENES: [(u64, usize); 2] = [(10, 10), (11, 100)];
/// Ticks of a run. The scenes get commands between ticks, so shapes come and go.
const TICKS: u64 = 60;
/// Shapes of a world whose boxes are changed in the image.
const EDITED: usize = 8;

/// The box of one shape slot as the image holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ImageBox {
    slot: u32,
    in_use: bool,
    min: [f32; 3],
    max: [f32; 3],
    /// The offset of `aabb_min` in the image.
    at: usize,
}

impl ImageBox {
    fn as_box(&self) -> Box3 {
        Box3 {
            min: self.min.map(f64::from),
            max: self.max.map(f64::from),
        }
    }
}

/// Reads the boxes of an image with the offsets of `SNAPSHOT.md` 2 and 4 and with nothing
/// of the engine's: the version at byte 8, entry 6 of the section table, the count, and
/// records of 104 bytes.
fn read_boxes(bytes: &[u8]) -> Result<Vec<ImageBox>, String> {
    let version = image::read_u32(bytes, 8);
    if !(2..=3).contains(&version) {
        return Err(format!(
            "the image has format version {version}, expected 2 or 3: the enlarged boxes are state \
             and are not in it"
        ));
    }
    let entry = 40 + 24 * 5;
    if image::read_u32(bytes, entry) != 6 {
        return Err("entry 6 of the section table is not section 6".into());
    }
    let start = image::read_u64(bytes, entry + 8) as usize;
    let length = image::read_u64(bytes, entry + 16) as usize;
    let count = image::read_u32(bytes, start) as usize;
    if length != 4 + count * RECORD {
        return Err(format!(
            "section 6 has {length} bytes for {count} shapes, expected {} with records of \
             {RECORD}",
            4 + count * RECORD
        ));
    }
    Ok((0..count)
        .map(|k| {
            let record = start + 4 + k * RECORD;
            let at = record + BOX_AT;
            let float = |i: usize| image::read_f32(bytes, at + 4 * i);
            ImageBox {
                slot: k as u32,
                in_use: image::read_u32(bytes, record + 4) == 1,
                min: [float(0), float(1), float(2)],
                max: [float(3), float(4), float(5)],
                at,
            }
        })
        .collect())
}

/// The pass rule for an image the engine wrote: the box of every shape in use is the box
/// the engine lists for it, to the bit, and holds the shape's exact reach box; a free slot
/// holds zeros. `seen` has the exact boxes and the engine's list.
fn box_rule(bytes: &[u8], seen: &Observation) -> Result<(), String> {
    let boxes = read_boxes(bytes)?;
    let used: Vec<&ImageBox> = boxes.iter().filter(|b| b.in_use).collect();
    if used.len() != seen.shapes.len() || used.len() != seen.boxes.len() {
        return Err(format!(
            "{} boxes in the image, {} shapes in use, {} boxes listed",
            used.len(),
            seen.shapes.len(),
            seen.boxes.len()
        ));
    }
    for ((b, shape), (_, index, listed)) in used.iter().zip(&seen.shapes).zip(&seen.boxes) {
        if b.slot != shape.index || b.slot != *index {
            return Err(format!(
                "shape slot {} stands where {} is expected",
                b.slot, shape.index
            ));
        }
        let stored = b.as_box();
        if stored != *listed {
            return Err(format!(
                "shape {index}: the image holds {stored:?}, the engine lists {listed:?}"
            ));
        }
        if !stored.contains(&shape.reach) {
            return Err(format!(
                "shape {index}: the box {stored:?} of the image does not hold the reach box {:?}",
                shape.reach
            ));
        }
    }
    for b in boxes.iter().filter(|b| !b.in_use) {
        if b.min.iter().chain(&b.max).any(|x| x.to_bits() != 0) {
            return Err(format!("free shape slot {} holds the box {b:?}", b.slot));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- N-oracles

/// Bytes with a header, the entry of section 6 and section 6: as much of an image as
/// `read_boxes` reads.
fn fake_image(boxes: &[ImageBox], version: u32, record: usize, box_at: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; image::HEADER_LEN];
    let length = 4 + boxes.len() * record;
    image::write_u32(&mut bytes, 8, version);
    let entry = 40 + 24 * 5;
    image::write_u32(&mut bytes, entry, 6);
    image::write_u64(&mut bytes, entry + 8, image::HEADER_LEN as u64);
    image::write_u64(&mut bytes, entry + 16, length as u64);
    bytes.extend((boxes.len() as u32).to_le_bytes());
    for b in boxes {
        let mut one = vec![0u8; record.max(box_at + BOX_LEN)];
        image::write_u32(&mut one, 0, 1);
        image::write_u32(&mut one, 4, u32::from(b.in_use));
        for (i, x) in b.min.iter().chain(&b.max).enumerate() {
            image::write_f32(&mut one, box_at + 4 * i, *x);
        }
        one.truncate(record);
        bytes.extend(one);
    }
    bytes
}

/// The rule accepts the boxes of the reference broad-phase (`p04_bp.rs`) written as
/// `SNAPSHOT.md` says, and rejects eight images with one fault each. No engine is asked.
fn check_the_rule() {
    let bodies: Vec<ModelBody> = (0..6)
        .map(|k| ModelBody {
            kind: ModelKind::Dynamic,
            pos: [3.0 * f64::from(k), 0.25, -1.5],
            vel: [0.0; 3],
            radius: 0.5 + 0.125 * f64::from(k),
        })
        .collect();
    let mut seen = ModelWorld::new(ModelBroadPhase::Reference, 1.0 / 60.0, bodies).observe();
    // A box in `f32`, rounded outwards, as an engine has to.
    let outwards = |b: &Box3| {
        (
            b.min.map(|x| (x as f32).next_down()),
            b.max.map(|x| (x as f32).next_up()),
        )
    };
    let mut boxes: Vec<ImageBox> = Vec::new();
    for (_, index, b) in &mut seen.boxes {
        let (min, max) = outwards(b);
        let one = ImageBox {
            slot: *index,
            in_use: true,
            min,
            max,
            at: 0,
        };
        *b = one.as_box();
        boxes.push(one);
    }
    // And a free slot after them.
    boxes.push(ImageBox {
        slot: boxes.len() as u32,
        in_use: false,
        min: [0.0; 3],
        max: [0.0; 3],
        at: 0,
    });
    let written = |boxes: &[ImageBox]| fake_image(boxes, 2, RECORD, BOX_AT);
    if let Err(why) = box_rule(&written(&boxes), &seen) {
        panic!("the rule rejects the reference model, so no engine can pass: {why}");
    }

    let changed = |change: &dyn Fn(&mut Vec<ImageBox>)| {
        let mut copy = boxes.clone();
        change(&mut copy);
        written(&copy)
    };
    let last = boxes.len() - 1;
    let wrong: [(&str, Vec<u8>); 8] = [
        ("format version 1", fake_image(&boxes, 1, RECORD, BOX_AT)),
        (
            "the record of version 1, with no box",
            fake_image(&boxes, 2, BOX_AT, BOX_AT),
        ),
        (
            "the box one field too early",
            fake_image(&boxes, 2, RECORD, BOX_AT - 4),
        ),
        (
            "aabb_max before aabb_min",
            changed(&|b| {
                for x in b.iter_mut() {
                    (x.min, x.max) = (x.max, x.min);
                }
            }),
        ),
        (
            "every shape has the box of the next one",
            changed(&|b| {
                for k in 0..last {
                    (b[k].min, b[k].max) = (boxes[(k + 1) % last].min, boxes[(k + 1) % last].max);
                }
            }),
        ),
        (
            "one number one f32 step off",
            changed(&|b| b[2].max[1] = b[2].max[1].next_up()),
        ),
        (
            "a free slot that keeps its old box",
            changed(&|b| (b[last].min, b[last].max) = (boxes[0].min, boxes[0].max)),
        ),
        (
            "the exact box in place of the enlarged one",
            changed(&|b| (b[1].min, b[1].max) = outwards(&seen.shapes[1].tight)),
        ),
    ];
    for (what, bytes) in &wrong {
        assert!(
            box_rule(bytes, &seen).is_err(),
            "N-oracle: the rule accepts an image with this fault: {what}"
        );
    }
    println!(
        "AT-03-08 boxes, N-oracles: the rule accepts the reference model and rejects {:?}",
        wrong.iter().map(|w| w.0).collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------- the engine

/// The state the edits start from.
struct Run<'a> {
    scene: &'a Scene,
    book: Book,
    assets: AssetTable,
    caps: Capacities,
    image: Vec<u8>,
    hash: u64,
    at: String,
}

impl<'a> Run<'a> {
    /// Loads a changed image. It must be taken, its bytes kept, and the hash must be
    /// another one than that of the state it was made from: the hash of these bytes.
    fn load(&self, changed: &[u8], what: &str) -> EngineSubject<'a> {
        let at = &self.at;
        let loaded = World::read_image(changed, &self.assets, &self.caps)
            .unwrap_or_else(|why| panic!("{at}, {what}: the loader refused it with {why:?}"));
        assert!(
            base::image_of(&loaded) == changed,
            "{at}, {what}: the loader did not keep the bytes"
        );
        let hash = base::hash_of(&loaded);
        assert_ne!(
            hash, self.hash,
            "{at}, {what}: the state hash did not change"
        );
        assert_eq!(
            Ok(hash),
            image::independent_hash(changed),
            "{at}, {what}: the state hash is not the hash of sections 2 to 10"
        );
        EngineSubject {
            scene: self.scene,
            world: loaded,
            book: self.book.clone(),
        }
    }

    /// The image with one box in place of another.
    fn with_box(&self, b: &ImageBox, to: &Box3) -> Vec<u8> {
        let mut changed = self.image.clone();
        for (i, x) in to.min.iter().chain(&to.max).enumerate() {
            image::write_f32(&mut changed, b.at + 4 * i, *x as f32);
        }
        changed
    }

    /// The image must be refused with `BadImage` inside `bytes`.
    fn refused(&self, changed: &[u8], bytes: std::ops::Range<usize>, what: &str) {
        match World::read_image(changed, &self.assets, &self.caps) {
            Err(PhysError::BadImage { offset }) => assert!(
                bytes.contains(&(offset as usize)),
                "{}, {what}: refused at byte {offset}, expected one of {bytes:?}",
                self.at
            ),
            other => panic!(
                "{}, {what}: expected BadImage, got {:?}",
                self.at,
                other.map(|_| "a world")
            ),
        }
    }
}

/// One step of a loaded world under the pair rules of AT-04-01, from what it shows before
/// the step. The boxes the engine lists must hold the shapes, whatever the image held.
/// Returns the pair list and the number of pairs the exact boxes ask for with `shape`.
fn step_by_the_rules(
    subject: &mut EngineSubject,
    shape: u32,
    at: &str,
) -> (Vec<(u32, u32)>, usize) {
    let seen = subject.observe();
    assert_eq!(seen.boxes.len(), seen.shapes.len(), "{at}: boxes listed");
    for (s, (_, index, b)) in seen.shapes.iter().zip(&seen.boxes) {
        assert!(
            s.index == *index && b.is_finite() && b.contains(&s.reach),
            "{at}: the box {b:?} listed for shape {index} does not hold the reach box {:?}",
            s.reach
        );
    }
    let needed = bp::required_pairs(&seen.shapes)
        .iter()
        .filter(|(a, b, _)| *a == shape || *b == shape)
        .count();
    let (pairs, reported) = subject.step();
    if let Err(why) = bp::check_pairs(&seen, &pairs, reported) {
        panic!("{at}: {why}");
    }
    (pairs, needed)
}

/// Whether `MATH.md` 5.3 lets the two shapes be a pair, the boxes aside.
fn may_pair(a: &ShapeView, b: &ShapeView) -> bool {
    a.body != b.body && a.enabled && b.enabled && (a.active || b.active)
}

/// How often each kind of edit was tried, so that no loop can have been empty.
#[derive(Debug, Default)]
struct Tried {
    larger: usize,
    paired_by_the_box: usize,
    collapsed: usize,
    collapsed_with_a_pair: usize,
    moved: usize,
    moved_with_a_pair: usize,
    free_slots: usize,
}

/// Every edit for one shape. `seen` is the state before any edit.
fn edit_one(run: &Run, b: &ImageBox, seen: &Observation, rng: &mut Rng, tried: &mut Tried) {
    let k = seen
        .shapes
        .iter()
        .position(|s| s.index == b.slot)
        .expect("a shape in use");
    let own = b.as_box();

    // 1. One number changed alone, so that the box is larger: taken, and the engine's
    // list has the new box, not one of its own making.
    for i in 0..6 {
        let mut to = own;
        let by = rng.range(0.25, 2.0);
        if i < 3 {
            to.min[i] = f64::from((own.min[i] - by) as f32);
        } else {
            to.max[i - 3] = f64::from((own.max[i - 3] + by) as f32);
        }
        let what = format!("shape {}, box number {i} from {own:?} to {to:?}", b.slot);
        let mut loaded = run.load(&run.with_box(b, &to), &what);
        assert_eq!(
            scene::enlarged_boxes(&loaded.world)[k].2,
            to,
            "{}, {what}: the box the engine lists after the load",
            run.at
        );
        step_by_the_rules(&mut loaded, b.slot, &format!("{}, {what}", run.at));
        tried.larger += 1;
    }

    // 2. The box grown until it covers the box of a shape it has no pair with. "The
    // enlarged boxes overlap" is what makes a pair (`MATH.md` 5.3), so now there is one.
    let other = (1..seen.shapes.len())
        .map(|n| (k + n) % seen.shapes.len())
        .find(|&j| may_pair(&seen.shapes[k], &seen.shapes[j]) && !own.overlaps(&seen.boxes[j].2));
    if let Some(j) = other {
        let to = own.join(&seen.boxes[j].2);
        let what = format!(
            "shape {}, box grown over shape {}",
            b.slot, seen.shapes[j].index
        );
        let mut loaded = run.load(&run.with_box(b, &to), &what);
        let at = format!("{}, {what}", run.at);
        let (pairs, _) = step_by_the_rules(&mut loaded, b.slot, &at);
        let (a, c) = (b.slot, seen.shapes[j].index);
        assert!(
            pairs.contains(&(a.min(c), a.max(c))),
            "{at}: the enlarged boxes overlap and the pair is not in the list: the box of the \
             image is not the box the broad-phase uses"
        );
        tried.paired_by_the_box += 1;
    }

    // 3. The box collapsed to its middle: it holds nothing. Taken, bytes kept, and no
    // pair is missed.
    let middle: V3 = std::array::from_fn(|i| f64::from((0.5 * (own.min[i] + own.max[i])) as f32));
    let what = format!("shape {}, box collapsed to {middle:?}", b.slot);
    let to = Box3 {
        min: middle,
        max: middle,
    };
    let mut loaded = run.load(&run.with_box(b, &to), &what);
    let at = format!("{}, {what}", run.at);
    let (_, needed) = step_by_the_rules(&mut loaded, b.slot, &at);
    tried.collapsed += 1;
    tried.collapsed_with_a_pair += usize::from(needed > 0);

    // 4. The body moved onto another body, its boxes left behind. The same must hold.
    let target = (1..seen.shapes.len())
        .map(|n| (k + n) % seen.shapes.len())
        .find(|&j| {
            may_pair(&seen.shapes[k], &seen.shapes[j])
                && !own.overlaps(&Box3 {
                    min: seen.shapes[j].body_pos,
                    max: seen.shapes[j].body_pos,
                })
        });
    if let Some(j) = target {
        let to = seen.shapes[j].body_pos;
        let mut changed = run.image.clone();
        let body = &p04::stored::read(&run.image).bodies[seen.shapes[k].body as usize];
        for (i, x) in to.iter().enumerate() {
            image::write_f32(&mut changed, body.position_at + 4 * i, *x as f32);
        }
        let what = format!("the body of shape {} moved to {to:?}, boxes left", b.slot);
        let mut loaded = run.load(&changed, &what);
        let at = format!("{}, {what}", run.at);
        let (_, needed) = step_by_the_rules(&mut loaded, b.slot, &at);
        tried.moved += 1;
        tried.moved_with_a_pair += usize::from(needed > 0);
    }

    // 5. What is no box is refused: a number that is not finite, and a side turned round.
    for i in 0..6 {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut changed = run.image.clone();
            image::write_f32(&mut changed, b.at + 4 * i, bad);
            let field = b.at + 12 * (i / 3);
            let what = format!("shape {}, box number {i} = {bad}", b.slot);
            run.refused(&changed, field..field + 12, &what);
        }
    }
    for i in 0..3 {
        let mut changed = run.image.clone();
        image::write_f32(&mut changed, b.at + 4 * i, b.max[i].next_up());
        let what = format!("shape {}, aabb_min[{i}] above aabb_max[{i}]", b.slot);
        run.refused(&changed, b.at..b.at + BOX_LEN, &what);
    }
}

// AT-03-08 for the enlarged boxes ("Changing only that field changes the hash" and "Restore
// must give the same bits, or replay diverges"), in image format version 2.
// For worlds of 10 and 100 shapes with commands between ticks, at every tenth tick and at
// the end: the image holds the box of every shape in use at bytes 80 to 103 of its record,
// the same bits as the engine lists and large enough for the shape, and zeros in a free
// slot. Then, with the image changed:
// - each of the six numbers alone, outwards: taken, bytes kept, another hash, and the
//   broad-phase uses that box;
// - a box that does not hold its shape, because the box or the body was changed: taken,
//   bytes kept, and no pair is missed;
// - NaN, infinity, `min` above `max`, or a box in a free slot: `BadImage` at the place.
// Catches: an engine that leaves the boxes out of the image (format version 1: the engine
// of Phase 3) and whose restored world then has other pairs than the one that went on; one
// that makes the boxes anew when it loads; one that saves them and does not hash them; a
// loader that refuses a state because a box is old; one that trusts an old box and loses a
// contact.
// Negative checks (N-oracle, before the engine is called): the rule accepts the reference
// broad-phase's boxes and rejects eight wrong images; and the edits must have met shapes
// that have pairs, or "no pair is missed" would say nothing.
#[test]
fn at_03_08_the_image_holds_the_enlarged_boxes() {
    check_the_rule();

    let shapes = image_schema()
        .iter()
        .find(|s| s.name == "shapes")
        .expect("image_schema() has no section shapes");
    let mut tried = Tried::default();
    for seed in seeds() {
        for (number, count) in SCENES {
            let scene = Scene::random(seed, number, count);
            let at = format!("seed {seed:#x}, {count} shapes at {} Hz", scene.rate_hz);
            let (world, book) = scene.build(scene.pair_capacity());
            // Before any broad-phase call: the bytes alone.
            if let Err(why) = read_boxes(&base::image_of(&world)) {
                panic!("{at}, before the first step: {why}");
            }
            for (name, offset) in [("aabb_min", BOX_AT), ("aabb_max", BOX_AT + 12)] {
                let field = shapes.parts[0].fields.iter().find(|f| f.name == name);
                assert!(
                    field.is_some_and(|f| f.kind == FieldKind::Vec3 && f.offset as usize == offset)
                        && shapes.parts[0].record_len as usize == RECORD,
                    "image_schema() does not have shapes.{name} as a Vec3 at byte {offset} of \
                     {RECORD}: {field:?}"
                );
            }
            let mut subject = EngineSubject {
                scene: &scene,
                world,
                book,
            };
            let hold = |subject: &EngineSubject, when: &str| {
                let seen = subject.observe();
                if let Err(why) = box_rule(&base::image_of(&subject.world), &seen) {
                    panic!("{at}, {when}: {why}");
                }
                seen
            };
            hold(&subject, "before the first step");
            for tick in 1..=TICKS {
                subject.commands(tick);
                if tick % 10 == 0 {
                    hold(&subject, &format!("after the commands before tick {tick}"));
                }
                subject.step();
                if tick % 10 == 0 {
                    hold(&subject, &format!("after tick {tick}"));
                }
            }
            // A slot that had a box and is free.
            let gone = subject.book.bodies.swap_remove(0);
            subject
                .world
                .destroy_body(gone.handle)
                .expect("destroy_body refused a live body");
            let seen = hold(&subject, "after a body was destroyed");

            let image = base::image_of(&subject.world);
            let run = Run {
                scene: &scene,
                book: subject.book.clone(),
                assets: scene.asset_table(),
                caps: subject.world.config().capacities,
                hash: base::hash_of(&subject.world),
                image,
                at: at.clone(),
            };
            let boxes = read_boxes(&run.image).expect("read above");
            let mut rng = Rng::new(seed, 0x3408 + number);
            let used: Vec<&ImageBox> = boxes.iter().filter(|b| b.in_use).collect();
            for b in used.iter().step_by(used.len().div_ceil(EDITED)) {
                edit_one(&run, b, &seen, &mut rng, &mut tried);
            }
            for b in boxes.iter().filter(|b| !b.in_use) {
                let mut changed = run.image.clone();
                image::write_f32(&mut changed, b.at + 4 * rng.int(0, 5) as usize, 1.0);
                let record = b.at - BOX_AT;
                run.refused(
                    &changed,
                    record..record + RECORD,
                    &format!("a box in the free slot {}", b.slot),
                );
                tried.free_slots += 1;
            }
        }
    }
    println!("AT-03-08 boxes: edits tried: {tried:?}");
    assert!(
        tried.larger > 0
            && tried.paired_by_the_box > 0
            && tried.collapsed_with_a_pair > 0
            && tried.moved_with_a_pair > 0
            && tried.free_slots > 0,
        "N-oracle: one of the edits was never tried on a shape it can matter for: {tried:?}"
    );
}
