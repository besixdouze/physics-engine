//! The brute-force pair finder and the pass rules of AT-04-01 and AT-04-02
//! (`docs/spec/ACCEPTANCE.md`, Phase 4; `docs/spec/MATH.md` 5.2 and 5.3), and the model
//! broad-phases that the rules must accept or reject (the N-oracles).
//!
//! **The oracle is independent of any broad-phase.** It gets, for every shape, a box that
//! was computed from the shape's exact geometry in `f64` (`p04_geom.rs`), and it tests
//! every pair of shapes: `ACCEPTANCE.md` section 1, "Brute-force pair finder. All pairs,
//! exact AABB test." No tree, no grid, no sorting by an axis.
//!
//! The rules look at plain data, so the engine and the models are judged by the same
//! code (`drive`). Nothing here imports the engine.

use super::geom::{Box3, motion_box};
use crate::p03::num::*;

/// `MATH.md` 1: "contacts are made when closer than this". The reach box is the tight box
/// grown by it (`MATH.md` 5.2).
pub const SPECULATIVE_MARGIN: f64 = 0.02;
/// `MATH.md` 1: "enlarged boxes in the broad-phase".
pub const AABB_MARGIN: f64 = 0.1;

/// How much larger than "its reach box plus `AABB_MARGIN`" a new enlarged box may be:
/// 1e-5 m plus 1e-5 of the box's size and distance from the origin. Reason: the engine
/// computes the box in `f32` and must round it outwards (the first rule below has no
/// tolerance at all, so the engine needs room on this side). One `f32` step is 6e-8 of a
/// number; 1e-5 is about 170 steps, and a ten-thousandth of `AABB_MARGIN`. A box that is
/// "everything" or "twice the margin" is far outside it.
pub const BOX_SLACK_ABS: f64 = 1.0e-5;
pub const BOX_SLACK_REL: f64 = 1.0e-5;

pub fn slack(b: &Box3) -> f64 {
    BOX_SLACK_ABS + BOX_SLACK_REL * (b.reach() + b.extent())
}

/// One shape as the oracle sees it at one moment.
#[derive(Clone, Debug)]
pub struct ShapeView {
    /// The same number for the same shape at every moment; another number for a new
    /// shape in the same slot.
    pub id: u64,
    /// The shape index of `MATH.md` 5.3.
    pub index: u32,
    pub body: u32,
    pub enabled: bool,
    /// The body is dynamic and awake, or kinematic and moving (`MATH.md` 5.3).
    pub active: bool,
    pub moving_kinematic: bool,
    /// The exact box of the shape.
    pub tight: Box3,
    /// `tight` grown by `SPECULATIVE_MARGIN`.
    pub reach: Box3,
    /// For a moving kinematic shape: the box of its motion over the next tick
    /// (`MATH.md` 5.2), with the smallest `r_max` that is true (the shape's own).
    pub motion: Option<Box3>,
    /// The same box with the largest `r_max` an engine may take (the whole body's), grown
    /// by the slack: the most an engine's motion box may cover.
    pub motion_loose: Option<Box3>,
    /// The stored pose of the body, for the box of the motion between two moments.
    pub body_pos: V3,
    pub body_rot: Q4,
    /// The largest distance from `body_pos` to a point of the shape.
    pub r_max: f64,
}

/// The shapes of a world at one moment, in ascending shape index, and the enlarged boxes
/// the subject reports for them: `(id, index, box)` in the order it gave them.
#[derive(Clone, Debug, Default)]
pub struct Observation {
    pub shapes: Vec<ShapeView>,
    pub boxes: Vec<(u64, u32, Box3)>,
}

impl Observation {
    fn find(&self, index: u32) -> Option<usize> {
        self.shapes.binary_search_by_key(&index, |s| s.index).ok()
    }
}

/// What made the boxes change since the observation before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Since {
    /// Commands between two ticks (or the start of the world).
    Commands,
    /// One step.
    Step,
}

/// The rules for the enlarged boxes. They are what gives AT-04-01's second sentence a
/// meaning: "nothing else than pairs whose enlarged AABBs overlap" says nothing if the
/// enlarged boxes may be anything.
/// 1. One box for each shape in use, in ascending shape index.
/// 2. No tolerance: the box contains the shape's exact reach box.
/// 3. A box that is new or has changed since `before` is not larger than the reach box
///    grown by `AABB_MARGIN` and the slack. After a step, the reach box is the box of the
///    shape's motion in that step (`MATH.md` 5.2; `ARCHITECTURE.md` 5, stage 6), so a
///    refit to the end pose and a refit to the whole motion both pass.
///
/// A box that has not changed is only held to rule 2: it may be old (`MATH.md` 5.2: "it
/// changes only when the reach box leaves it").
pub fn check_boxes(
    before: Option<&Observation>,
    now: &Observation,
    since: Since,
) -> Result<(), String> {
    if now.boxes.len() != now.shapes.len() {
        return Err(format!(
            "{} enlarged boxes for {} shapes in use",
            now.boxes.len(),
            now.shapes.len()
        ));
    }
    for (s, &(id, index, b)) in now.shapes.iter().zip(&now.boxes) {
        if id != s.id || index != s.index {
            return Err(format!(
                "the enlarged boxes are not one for each shape in ascending shape index: \
                 box of shape {index} where shape {} is expected",
                s.index
            ));
        }
        if !b.is_finite() || (0..3).any(|i| b.min[i] > b.max[i]) {
            return Err(format!("shape {index}: the enlarged box {b:?} is no box"));
        }
        if !b.contains(&s.reach) {
            return Err(format!(
                "shape {index}: the enlarged box {b:?} does not contain the reach box {:?} \
                 (the exact box grown by SPECULATIVE_MARGIN)",
                s.reach
            ));
        }
        let old = before.and_then(|o| {
            o.find(index)
                .filter(|&k| o.shapes[k].id == id)
                .map(|k| (o, k))
        });
        if let Some((o, k)) = old
            && o.boxes[k].2 == b
        {
            continue;
        }
        let around = match (since, old) {
            (Since::Step, Some((o, k))) => {
                let was = &o.shapes[k];
                motion_box(
                    &was.reach,
                    sub(s.body_pos, was.body_pos),
                    was.r_max,
                    qangle(qnormalize(was.body_rot), qnormalize(s.body_rot)),
                )
                .join(&s.reach)
            }
            _ => s.reach,
        };
        let allowed = around.grown(AABB_MARGIN + slack(&around));
        if !allowed.contains(&b) {
            return Err(format!(
                "shape {index}: the new enlarged box {b:?} is larger than the reach box \
                 {around:?} grown by AABB_MARGIN"
            ));
        }
    }
    Ok(())
}

/// What a run of the pair rule saw, so that a test can say its scene held the cases it
/// is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairStats {
    /// Pairs the list must hold, over all ticks.
    pub must: u64,
    /// Of those: the exact boxes do not touch, the reach boxes do (inside the contact
    /// margin).
    pub margin_only: u64,
    /// Of those: only a kinematic shape's motion box gives the pair.
    pub motion_only: u64,
    /// Of those: one shape is `LARGE_RATIO` times as large as the other, or more.
    pub large_ratio: u64,
    /// Pairs listed, over all ticks.
    pub listed: u64,
}

/// The size ratio from which a pair counts as `PairStats::large_ratio`. AT-04-01: "sizes
/// from 0.01 to 100 m in one scene (ratio 1e4)". A tenth of that: a shape of at most about
/// 10 cm with one of at least about 10 m.
pub const LARGE_RATIO: f64 = 1000.0;

/// How many times as large the larger of the two shapes is, by the longest side of its
/// exact box.
fn size_ratio(a: &ShapeView, b: &ShapeView) -> f64 {
    let (a, b) = (a.tight.extent(), b.tight.extent());
    a.max(b) / a.min(b)
}

impl PairStats {
    pub fn add(&mut self, o: &PairStats) {
        self.must += o.must;
        self.margin_only += o.margin_only;
        self.motion_only += o.motion_only;
        self.large_ratio += o.large_ratio;
        self.listed += o.listed;
    }
}

/// `MATH.md` 5.3, without the filter and the joints, which Phase 4 does not have: "the
/// shapes are on different bodies; at least one body is dynamic and awake (or a moving
/// kinematic one)". A disabled body has no pairs (`docs/DECISIONS.md` D-042).
fn eligible(a: &ShapeView, b: &ShapeView) -> bool {
    a.body != b.body && a.enabled && b.enabled && (a.active || b.active)
}

/// The pass rule of AT-04-01 for one tick. `obs` is the world before the step, `pairs`
/// the list of shape indices the step produced, `reported` the count the step reported.
///
/// 1. The count reported is the length of the list.
/// 2. AT-04-02: the list is in strictly ascending order of the key `(A << 32) | B`, with
///    `A < B`.
/// 3. No tolerance: the list holds every pair that `MATH.md` 5.3 allows and whose reach
///    boxes overlap, and every such pair that a moving kinematic shape's motion box makes
///    with a reach box. Brute force over all pairs.
/// 4. It holds nothing else than pairs that 5.3 allows and whose enlarged boxes overlap,
///    or that a motion box gives.
pub fn check_pairs(
    obs: &Observation,
    pairs: &[(u32, u32)],
    reported: u32,
) -> Result<PairStats, String> {
    if reported as usize != pairs.len() {
        return Err(format!(
            "the step reported {reported} pairs and listed {}",
            pairs.len()
        ));
    }
    for w in pairs.windows(2) {
        if w[0] >= w[1] {
            return Err(format!(
                "the list is not in ascending key order: {:?} comes before {:?}",
                w[0], w[1]
            ));
        }
    }
    let shapes = &obs.shapes;
    for &(a, b) in pairs {
        if a >= b {
            return Err(format!("the pair ({a}, {b}) does not have A < B"));
        }
        let (Some(i), Some(j)) = (obs.find(a), obs.find(b)) else {
            return Err(format!(
                "the pair ({a}, {b}) names a shape that is not in use"
            ));
        };
        let (sa, sb) = (&shapes[i], &shapes[j]);
        if !eligible(sa, sb) {
            return Err(format!(
                "the pair ({a}, {b}) is not allowed by MATH.md 5.3: same body, a disabled \
                 body, or neither body awake and dynamic nor a moving kinematic one"
            ));
        }
        let (ea, eb) = (&obs.boxes[i].2, &obs.boxes[j].2);
        let by_motion =
            |m: &Option<Box3>, other: &Box3| m.as_ref().is_some_and(|m| m.overlaps(other));
        if !(ea.overlaps(eb) || by_motion(&sa.motion_loose, eb) || by_motion(&sb.motion_loose, ea))
        {
            return Err(format!(
                "the pair ({a}, {b}) is listed, but the enlarged boxes do not overlap and no \
                 motion box gives it"
            ));
        }
    }

    let required = required_pairs(shapes);
    let stats = PairStats {
        listed: pairs.len() as u64,
        ..PairStats::of_pairs(shapes, &required)
    };
    for (a, b, need) in required {
        if pairs.binary_search(&(a, b)).is_err() {
            return Err(format!(
                "the pair ({a}, {b}) is missing: {}",
                match need {
                    Need::Motion =>
                        "the motion box of a moving kinematic shape overlaps the other's reach box",
                    Need::Overlap => "the exact boxes overlap",
                    Need::Margin =>
                        "the reach boxes overlap (the shapes are inside the contact margin)",
                }
            ));
        }
    }
    Ok(stats)
}

/// Why a pair must be in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// The exact boxes overlap.
    Overlap,
    /// Only the reach boxes do: the shapes are inside the contact margin.
    Margin,
    /// Only a moving kinematic shape's motion box gives the pair.
    Motion,
}

impl PairStats {
    /// The counts of these required pairs, with nothing listed.
    fn of_pairs(shapes: &[ShapeView], required: &[(u32, u32, Need)]) -> PairStats {
        let view = |index: u32| {
            let k = shapes.binary_search_by_key(&index, |s| s.index);
            &shapes[k.expect("a required pair names a shape in use")]
        };
        let mut stats = PairStats::default();
        for &(a, b, need) in required {
            stats.must += 1;
            match need {
                Need::Overlap => {}
                Need::Margin => stats.margin_only += 1,
                Need::Motion => stats.motion_only += 1,
            }
            stats.large_ratio += u64::from(size_ratio(view(a), view(b)) >= LARGE_RATIO);
        }
        stats
    }

    /// What a list must hold for these shapes, with nothing listed: for a test that asks
    /// what its scene contains before any broad-phase is asked.
    pub fn of_required(shapes: &[ShapeView]) -> PairStats {
        PairStats::of_pairs(shapes, &required_pairs(shapes))
    }
}

/// The brute-force pair finder (`ACCEPTANCE.md` section 1): every pair of shapes that
/// `MATH.md` 5.3 allows and whose reach boxes overlap, or that a moving kinematic shape's
/// motion box makes with a reach box. All pairs, the exact boxes, in ascending key order.
pub fn required_pairs(shapes: &[ShapeView]) -> Vec<(u32, u32, Need)> {
    let mut out = Vec::new();
    for i in 0..shapes.len() {
        let a = &shapes[i];
        for b in &shapes[i + 1..] {
            let reach = a.reach.overlaps(&b.reach);
            let motion = !reach
                && (a.motion.as_ref().is_some_and(|m| m.overlaps(&b.reach))
                    || b.motion.as_ref().is_some_and(|m| m.overlaps(&a.reach)));
            if !(reach || motion) || !eligible(a, b) {
                continue;
            }
            let need = if motion {
                Need::Motion
            } else if a.tight.overlaps(&b.tight) {
                Need::Overlap
            } else {
                Need::Margin
            };
            out.push((a.index, b.index, need));
        }
    }
    out
}

/// What the rules are run on: the engine, or a model.
pub trait Subject {
    /// The commands the host gives before the tick with this number (the first is 1).
    fn commands(&mut self, tick: u64);
    fn observe(&self) -> Observation;
    /// One step: the pair list it produced, as shape indices, and the count it reported.
    fn step(&mut self) -> (Vec<(u32, u32)>, u32);
}

/// What a test does after every tick: it gets the tick number and that tick's pair list.
pub type EachTick<'a> = &'a mut dyn FnMut(u64, &[(u32, u32)]);

/// Runs `ticks` ticks under the rules above. `each` is called after every tick, for the
/// tests that also compare runs.
pub fn drive(subject: &mut dyn Subject, ticks: u64, each: EachTick) -> Result<PairStats, String> {
    let mut stats = PairStats::default();
    let mut before: Option<Observation> = None;
    for tick in 1..=ticks {
        let fail = |why: String| format!("tick {tick}: {why}");
        subject.commands(tick);
        let start = subject.observe();
        check_boxes(before.as_ref(), &start, Since::Commands).map_err(fail)?;
        let (pairs, reported) = subject.step();
        stats.add(&check_pairs(&start, &pairs, reported).map_err(fail)?);
        let end = subject.observe();
        check_boxes(Some(&start), &end, Since::Step).map_err(fail)?;
        each(tick, &pairs);
        before = Some(end);
    }
    Ok(stats)
}

// ---------------------------------------------------------------- models (N-oracles)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind {
    Static,
    Kinematic,
    Dynamic,
    /// Dynamic and asleep: it does not move.
    Asleep,
}

/// One body of a model world: a ball that moves in a straight line.
#[derive(Clone, Copy, Debug)]
pub struct ModelBody {
    pub kind: ModelKind,
    pub pos: V3,
    pub vel: V3,
    pub radius: f64,
}

/// The broad-phases the rules are tried on. `Reference` is `MATH.md` 5.2 and 5.3 as
/// written; the rules must accept it. Each of the others has one fault; the rules must
/// reject it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelBroadPhase {
    Reference,
    /// AT-04-01's second N-mutation: the enlarged box is made from the tight box, not
    /// from the reach box.
    TightBoxEnlarged,
    /// AT-04-01's first N-mutation: a moved shape keeps the box it was created with.
    NoRefit,
    /// No motion box for a moving kinematic shape: its pairs come a tick late.
    NoMotionBox,
    /// AT-04-02's N-mutation: the list is not sorted.
    Unsorted,
    /// Every allowed pair is listed, whatever the boxes say.
    EveryPair,
    /// Every box reaches 1 km further than the shape.
    HugeBoxes,
    /// Two sleeping bodies, or a sleeping and a static one, are listed like awake ones.
    IgnoresSleep,
}

#[derive(Clone)]
pub struct ModelWorld {
    pub which: ModelBroadPhase,
    pub tick_seconds: f64,
    pub bodies: Vec<ModelBody>,
    boxes: Vec<Box3>,
}

fn ball(b: &ModelBody) -> Box3 {
    Box3 {
        min: b.pos,
        max: b.pos,
    }
    .grown(b.radius)
}

impl ModelWorld {
    pub fn new(which: ModelBroadPhase, tick_seconds: f64, bodies: Vec<ModelBody>) -> ModelWorld {
        let mut world = ModelWorld {
            which,
            tick_seconds,
            bodies,
            boxes: Vec::new(),
        };
        world.boxes = world.bodies.iter().map(|b| world.fresh(b)).collect();
        world
    }

    fn moves(b: &ModelBody) -> bool {
        b.kind != ModelKind::Static && b.kind != ModelKind::Asleep && b.vel != [0.0; 3]
    }

    fn fresh(&self, b: &ModelBody) -> Box3 {
        let tight = ball(b);
        match self.which {
            ModelBroadPhase::TightBoxEnlarged => tight.grown(AABB_MARGIN),
            ModelBroadPhase::HugeBoxes => tight.grown(1000.0),
            _ => tight.grown(SPECULATIVE_MARGIN).grown(AABB_MARGIN),
        }
    }

    fn refit(&mut self) {
        for k in 0..self.bodies.len() {
            let b = self.bodies[k];
            let asked = match self.which {
                ModelBroadPhase::NoRefit => continue,
                ModelBroadPhase::TightBoxEnlarged => ball(&b),
                _ => ball(&b).grown(SPECULATIVE_MARGIN),
            };
            if !self.boxes[k].contains(&asked) {
                self.boxes[k] = self.fresh(&b);
            }
        }
    }

    fn view(&self, k: usize) -> ShapeView {
        let b = &self.bodies[k];
        let tight = ball(b);
        let reach = tight.grown(SPECULATIVE_MARGIN);
        let moving_kinematic = b.kind == ModelKind::Kinematic && b.vel != [0.0; 3];
        let motion = moving_kinematic
            .then(|| motion_box(&reach, scale(b.vel, self.tick_seconds), b.radius, 0.0));
        ShapeView {
            id: k as u64,
            index: k as u32,
            body: k as u32,
            enabled: true,
            active: b.kind == ModelKind::Dynamic || moving_kinematic,
            moving_kinematic,
            tight,
            reach,
            motion,
            motion_loose: motion.map(|m| m.grown(slack(&m))),
            body_pos: b.pos,
            body_rot: IDENTITY_Q,
            r_max: b.radius,
        }
    }
}

impl Subject for ModelWorld {
    fn commands(&mut self, _tick: u64) {}

    fn observe(&self) -> Observation {
        Observation {
            shapes: (0..self.bodies.len()).map(|k| self.view(k)).collect(),
            boxes: self
                .boxes
                .iter()
                .enumerate()
                .map(|(k, b)| (k as u64, k as u32, *b))
                .collect(),
        }
    }

    fn step(&mut self) -> (Vec<(u32, u32)>, u32) {
        let views: Vec<ShapeView> = (0..self.bodies.len()).map(|k| self.view(k)).collect();
        let mut pairs = Vec::new();
        for i in 0..views.len() {
            for j in i + 1..views.len() {
                let (a, b) = (&views[i], &views[j]);
                let allowed = match self.which {
                    ModelBroadPhase::IgnoresSleep => a.body != b.body,
                    _ => eligible(a, b),
                };
                let by_motion = |m: &Option<Box3>, other: &Box3| {
                    self.which != ModelBroadPhase::NoMotionBox
                        && m.as_ref().is_some_and(|m| m.overlaps(other))
                };
                let found = self.which == ModelBroadPhase::EveryPair
                    || self.boxes[i].overlaps(&self.boxes[j])
                    || by_motion(&a.motion, &self.boxes[j])
                    || by_motion(&b.motion, &self.boxes[i]);
                if allowed && found {
                    pairs.push((i as u32, j as u32));
                }
            }
        }
        if self.which == ModelBroadPhase::Unsorted {
            pairs.reverse();
        }
        let dt = self.tick_seconds;
        for b in &mut self.bodies {
            if ModelWorld::moves(b) {
                b.pos = add(b.pos, scale(b.vel, dt));
            }
        }
        self.refit();
        let count = pairs.len() as u32;
        (pairs, count)
    }
}
