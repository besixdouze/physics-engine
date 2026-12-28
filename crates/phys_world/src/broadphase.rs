//! The broad-phase of a world: the enlarged box of every shape, the trees they are in, and
//! the candidate pairs of a step (`docs/spec/MATH.md` 5; `docs/spec/ARCHITECTURE.md`
//! sections 5, 6 and 8; `docs/phases/phase-04/PLAN.md`, C1 to C7). The trees themselves and
//! the boxes of a shape are in `phys_collision`.
//!
//! **What is state and what is not.** The enlarged box in each shape record is state: it
//! depends on the history of the shape. Everything in [`BroadPhase`] is not: the trees
//! follow from the boxes, the pairs and the motion boxes are scratch, and a capacity never
//! changes a result.
//!
//! **The box that is used** (`MATH.md` 5.2) is the stored box if it holds the shape's reach
//! box, and else the box a refit would give. In a world that was only stepped and commanded
//! the stored box always holds it. An image whose bytes were changed can break that, and
//! then no pair may be missed. The tree's leaf holds the box that is used.

use crate::body::ShapeHandle;
use crate::config::{Capacities, MAX_SLOTS};
use crate::error::{CapacityKind, PhysError};
use crate::room::{make_room, with_room};
use crate::world::World;
use phys_collision::{
    AABB_MARGIN, BoxTrees, Frame, Group, HullAsset, Motion, NoMemory, ShapeRecord, Visit,
};
use phys_dynamics::{BodyCold, BodyHot, BodyType};
use phys_math::{Aabb, Quat, Vec3, WideAabb};

#[cfg(test)]
mod tests;

/// The trees are arranged anew in every tick whose number this divides (`MATH.md` 5.3; D-056 has
/// what ten costs and gives). The tick number and nothing else starts it, so there is no counter
/// that a restore could bring out of step.
const ARRANGE_EVERY: u64 = 10;

/// One candidate pair of a step: two shapes of different bodies with `a.index() <
/// b.index()` (`MATH.md` 5.3). Its key is `(a.index() << 32) | b.index()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapePair {
    pub a: ShapeHandle,
    pub b: ShapeHandle,
}

/// The enlarged box of one shape, as the broad-phase uses it (`MATH.md` 5.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeAabb {
    pub shape: ShapeHandle,
    pub aabb: Aabb,
}

/// What the world keeps for the broad-phase beside its state. All room is taken in
/// [`BroadPhase::new`] and by `World::reserve`, never in a step. Both ask for it and can be
/// refused (`room.rs`).
#[derive(Debug)]
pub(crate) struct BroadPhase {
    trees: BoxTrees,
    /// The keys of the last completed step's pairs, ascending.
    pairs: Vec<u64>,
    /// The buffer stage 1 writes. It changes places with `pairs` when the step succeeds,
    /// so the list of the last completed step outlives a step that is refused.
    found: Vec<u64>,
    /// Stage 1's scratch: the motion box of every moving kinematic shape, in ascending
    /// shape index.
    motions: Vec<(u32, Aabb)>,
    /// The pose of every body slot at the start of the tick.
    starts: Vec<(Vec3, Quat)>,
    /// The generation every shape slot had at the last completed step, so that a pair
    /// still names the shape it was found for when the host has destroyed that shape.
    generations: Vec<u32>,
    /// Whether a shape slot was taken or freed since `generations` was written.
    slots_changed: bool,
}

impl BroadPhase {
    /// The room for these capacities, one list at a time. `OutOfMemory` if the system
    /// refuses one; the lists that were taken are given back.
    pub(crate) fn new(capacities: &Capacities) -> Result<BroadPhase, PhysError> {
        let (bodies, shapes, pairs) = (
            capacities.bodies as usize,
            capacities.shapes as usize,
            capacities.pairs as usize,
        );
        Ok(BroadPhase {
            trees: BoxTrees::with_room(shapes).map_err(no_memory)?,
            pairs: with_room(pairs)?,
            found: with_room(pairs)?,
            motions: with_room(shapes)?,
            starts: with_room(bodies)?,
            generations: with_room(shapes)?,
            slots_changed: false,
        })
    }

    /// The bytes of heap memory all this holds.
    #[cfg(test)]
    pub(crate) fn room_bytes(&self) -> usize {
        self.trees.room_bytes()
            + (self.pairs.capacity() + self.found.capacity()) * size_of::<u64>()
            + self.motions.capacity() * size_of::<(u32, Aabb)>()
            + self.starts.capacity() * size_of::<(Vec3, Quat)>()
            + self.generations.capacity() * size_of::<u32>()
    }
}

/// The trees' refusal, as the world says it.
fn no_memory(_: NoMemory) -> PhysError {
    PhysError::OutOfMemory
}

/// Which tree the shapes of such a body are in (`MATH.md` 5.1).
fn group_of(body_type: BodyType) -> Group {
    match body_type {
        BodyType::Static => Group::Static,
        BodyType::Kinematic | BodyType::Dynamic => Group::Moving,
    }
}

/// `MATH.md` 5.3, "a moving kinematic" body: one with a velocity. Its sleep flag plays no
/// part: the rule names sleep for dynamic bodies only, and what puts a kinematic body to
/// sleep is Phase 9's to say.
fn moves_by_itself(hot: &BodyHot) -> bool {
    let (v, w) = (hot.linear_velocity, hot.angular_velocity);
    hot.body_type() == BodyType::Kinematic
        && [v.x, v.y, v.z, w.x, w.y, w.z].iter().any(|x| *x != 0.0)
}

/// Whether the shapes of this body look for pairs: the body is enabled, and it is dynamic
/// and awake or a moving kinematic one (`MATH.md` 5.3). A pair needs at least one such
/// body.
fn asks(hot: &BodyHot) -> bool {
    hot.enabled()
        && ((hot.body_type() == BodyType::Dynamic && !hot.asleep()) || moves_by_itself(hot))
}

/// Where a shape is when its body's stored pose is `(position, orientation)`.
fn frame(record: &ShapeRecord, cold: &BodyCold, pose: (Vec3, Quat)) -> Frame {
    Frame::of_shape(
        pose.0,
        pose.1,
        cold.center_of_mass,
        record.local_position,
        record.local_rotation,
    )
}

/// The box of a shape whose size cannot be told: a hull with no asset in its slot. No world
/// holds one (`create_shape`, the loader and the restore refuse it). If one did, this box
/// would make a pair with everything near and far, and not miss any.
const EVERYTHING: WideAabb = WideAabb {
    min: [f64::NEG_INFINITY; 3],
    max: [f64::INFINITY; 3],
};

/// The reach box of a shape at a pose of its body (`MATH.md` 5.2), not yet rounded.
fn reach(
    record: &ShapeRecord,
    cold: &BodyCold,
    pose: (Vec3, Quat),
    hulls: &[HullAsset],
) -> WideAabb {
    record
        .geometry
        .reach_box(&frame(record, cold, pose), hulls)
        .unwrap_or(EVERYTHING)
}

/// The refit (`MATH.md` 5.2): a stored box that holds `needed` stays as it is; else the new
/// box is `needed` grown by [`AABB_MARGIN`].
fn refitted(stored: Aabb, needed: &WideAabb) -> Aabb {
    if stored.contains(&needed.outward()) {
        stored
    } else {
        needed.grown(AABB_MARGIN).outward()
    }
}

/// The motion box of `shape` in the list, if it is a moving kinematic one.
fn motion_of(motions: &[(u32, Aabb)], shape: u32) -> Option<&Aabb> {
    let at = motions
        .binary_search_by_key(&shape, |(slot, _)| *slot)
        .ok()?;
    Some(&motions[at].1)
}

/// One shape's question to a tree: which shapes make a pair with it (`PLAN.md`, C4).
struct Asker<'a> {
    shapes: &'a [ShapeRecord],
    hot: &'a [BodyHot],
    motions: &'a [(u32, Aabb)],
    shape: u32,
    body: u32,
    /// The enlarged box of the shape.
    own: Aabb,
    /// Its motion box, if its body is a moving kinematic one.
    motion: Option<Aabb>,
    /// The box around both: what the tree is asked with.
    around: Aabb,
    found: &'a mut Vec<u64>,
    /// How many keys `found` may hold.
    room: usize,
    /// Every pair found, also when there is no room for its key.
    count: &'a mut u64,
}

impl Visit for Asker<'_> {
    fn enters(&mut self, aabb: &Aabb) -> bool {
        self.around.overlaps(aabb)
    }

    fn shape(&mut self, other: u32, theirs: &Aabb) {
        let body = self.shapes[other as usize].body;
        let hot = &self.hot[body as usize];
        if body == self.body || !hot.enabled() {
            return;
        }
        // The box around both boxes can meet a box that neither of them meets.
        let boxes_meet = self.own.overlaps(theirs);
        if !boxes_meet && !self.motion.is_some_and(|m| m.overlaps(theirs)) {
            return;
        }
        // When both shapes ask, the one with the lower index lists the pair, unless only
        // the other one's question finds it. So every pair is listed once.
        if other < self.shape && asks(hot) {
            let other_finds_it =
                boxes_meet || motion_of(self.motions, other).is_some_and(|m| m.overlaps(&self.own));
            if other_finds_it {
                return;
            }
        }
        let (a, b) = if other < self.shape {
            (other, self.shape)
        } else {
            (self.shape, other)
        };
        *self.count += 1;
        if self.found.len() < self.room {
            self.found.push((u64::from(a) << 32) | u64::from(b));
        }
    }
}

// What the rest of the world calls.
impl World {
    /// Stage 1 (`ARCHITECTURE.md` 5): finds every candidate pair and sorts the keys. It
    /// reads state and writes scratch only. If there are more pairs than room, it goes on
    /// counting, and the step is refused with the exact number needed (section 8).
    ///
    /// In every tick that [`ARRANGE_EVERY`] divides it first arranges the trees anew. They are not
    /// state, so this is no exception to "writes scratch only": a step that is refused after it
    /// leaves a world in which nothing that can be asked is different.
    pub(crate) fn find_pairs(&mut self) -> Result<(), PhysError> {
        if self.tick.is_multiple_of(ARRANGE_EVERY) {
            self.arrange_trees();
        }
        let room = self.config.capacities.pairs;
        // The search reads the world and writes these two lists, so they are taken out of the world
        // while it runs. An empty list takes no memory.
        let mut motions = core::mem::take(&mut self.broad.motions);
        let mut found = core::mem::take(&mut self.broad.found);
        self.list_motions(&mut motions);
        let count = self.list_pairs(&motions, room as usize, &mut found);
        self.broad.motions = motions;
        self.broad.found = found;
        let count = count?;
        if count > u64::from(room) {
            return Err(PhysError::CapacityExceeded {
                kind: CapacityKind::Pairs,
                needed: u32::try_from(count).unwrap_or(u32::MAX),
            });
        }
        Ok(())
    }

    /// The keys of the pairs that stage 1 of the next step will find, if nothing is changed before
    /// it, ascending. For a debug view: it takes the memory for its lists each time, and no
    /// capacity limits it.
    pub(crate) fn pairs_now(&self) -> Result<Vec<u64>, PhysError> {
        // At most one motion for each shape slot.
        let mut motions = with_room(self.shapes.len())?;
        self.list_motions(&mut motions);
        let mut found = Vec::new();
        let count = self.list_pairs(&motions, 0, &mut found)?;
        let count = usize::try_from(count).map_err(|_| PhysError::OutOfMemory)?;
        make_room(&mut found, count)?;
        self.list_pairs(&motions, count, &mut found)?;
        Ok(found)
    }

    /// The motion box of every shape of a moving kinematic body, in ascending shape index.
    fn list_motions(&self, motions: &mut Vec<(u32, Aabb)>) {
        let seconds = f64::from(self.substep) * f64::from(self.config.substeps);
        let hulls = self.assets.hulls();
        let (shapes, hot, cold) = (&self.shapes[..], &self.hot[..], &self.cold[..]);
        motions.clear();
        for (slot, record) in shapes.iter().enumerate() {
            let Some(body) = hot.get(record.body as usize).filter(|_| record.in_use) else {
                continue;
            };
            if !body.enabled() || !moves_by_itself(body) {
                continue;
            }
            // A kinematic body keeps its velocities for the whole tick.
            let motion = Motion::steady(
                body.position,
                body.linear_velocity,
                body.angular_velocity,
                seconds,
            );
            let pose = (body.position, body.orientation);
            let at = frame(record, &cold[record.body as usize], pose);
            let way = record
                .geometry
                .motion_box(&at, &motion, hulls)
                .unwrap_or(EVERYTHING);
            motions.push((slot as u32, way.outward()));
        }
    }

    /// Writes the keys of the candidate pairs of the world as it stands (`MATH.md` 5.3), ascending,
    /// as many as `room` says, and gives back how many there are, also when that is more.
    fn list_pairs(
        &self,
        motions: &[(u32, Aabb)],
        room: usize,
        found: &mut Vec<u64>,
    ) -> Result<u64, PhysError> {
        let (shapes, hot, trees) = (&self.shapes[..], &self.hot[..], &self.broad.trees);
        found.clear();
        let mut count = 0u64;
        for (slot, record) in shapes.iter().enumerate() {
            if !record.in_use || !asks(&hot[record.body as usize]) {
                continue;
            }
            let shape = slot as u32;
            let Some(own) = trees.box_of(shape) else {
                continue;
            };
            let motion = motion_of(motions, shape).copied();
            let mut asker = Asker {
                shapes,
                hot,
                motions,
                shape,
                body: record.body,
                own,
                motion,
                around: motion.map_or(own, |m| own.join(&m)),
                found,
                room,
                count: &mut count,
            };
            for group in [Group::Static, Group::Moving] {
                // The trees are never as deep as that (`phys_collision`, `tree.rs`). If
                // one were, the step is refused and no pair is left out.
                trees
                    .walk(group, &mut asker)
                    .map_err(|_| PhysError::Unsupported)?;
            }
        }
        // Every key is there once, so an unstable sort has one result. It sorts in place.
        found.sort_unstable();
        Ok(count)
    }

    /// The handle of a shape slot in use.
    pub(crate) fn shape_at(&self, slot: u32) -> ShapeHandle {
        ShapeHandle::new(slot, self.shapes[slot as usize].generation)
    }

    /// Shows a visitor the shapes of one tree, for a query. The walk cannot run out of room
    /// (see `find_pairs`); if it did, the query would be refused and not cut short.
    pub(crate) fn walk_tree<V: Visit>(
        &self,
        group: Group,
        visitor: &mut V,
    ) -> Result<(), PhysError> {
        self.broad
            .trees
            .walk(group, visitor)
            .map_err(|_| PhysError::Unsupported)
    }

    /// Where a shape is now.
    pub(crate) fn shape_frame(&self, record: &ShapeRecord) -> Frame {
        let body = record.body as usize;
        let hot = &self.hot[body];
        frame(record, &self.cold[body], (hot.position, hot.orientation))
    }

    /// Keeps the pose of every body before the tick moves it.
    pub(crate) fn note_starts(&mut self) {
        let starts = &mut self.broad.starts;
        starts.clear();
        starts.extend(self.hot.iter().map(|hot| (hot.position, hot.orientation)));
    }

    /// The refits of stages 6 and 8 (`ARCHITECTURE.md` 5), in ascending shape index. A
    /// shape of an awake dynamic body gets the box of its motion in this tick, a shape of
    /// a kinematic body that moved the reach box at its new pose. They are one pass,
    /// because nothing stands between the two stages until the sweep of Phase 10.
    ///
    /// Every pose must be finite: the caller has checked that.
    pub(crate) fn refit(&mut self) {
        let hulls = self.assets.hulls();
        for (slot, record) in self.shapes.iter_mut().enumerate() {
            let body = record.body as usize;
            let (Some(hot), true) = (self.hot.get(body), record.in_use) else {
                continue;
            };
            if !hot.is_simulated() {
                continue;
            }
            let cold = &self.cold[body];
            let now = (hot.position, hot.orientation);
            let needed = if hot.body_type() == BodyType::Dynamic {
                let start = self.broad.starts[body];
                record
                    .geometry
                    .motion_box(
                        &frame(record, cold, start),
                        &Motion::between(start, now),
                        hulls,
                    )
                    .unwrap_or(EVERYTHING)
            } else {
                reach(record, cold, now, hulls)
            };
            record.aabb = refitted(record.aabb, &needed);
            // Also when the stored box stays: the tree may hold another one, if the
            // stored box of a loaded image did not hold the shape before and does now.
            self.broad.trees.set_box(slot as u32, record.aabb);
        }
    }

    /// The end of a step that succeeded: the pairs of stage 1 become the list of the last
    /// completed step. Gives back how many there are.
    pub(crate) fn commit_pairs(&mut self) -> u32 {
        let broad = &mut self.broad;
        core::mem::swap(&mut broad.pairs, &mut broad.found);
        if broad.slots_changed {
            broad.generations.clear();
            broad
                .generations
                .extend(self.shapes.iter().map(|record| record.generation));
            broad.slots_changed = false;
        }
        // At most the capacity, which is a `u32`.
        broad.pairs.len() as u32
    }

    /// Puts a shape that was just attached into the tree of its body's group. Its box is
    /// made by [`World::fit_shapes`], which the caller runs next.
    pub(crate) fn enter_shape(&mut self, slot: usize) {
        let record = &self.shapes[slot];
        let group = group_of(self.hot[record.body as usize].body_type());
        self.broad.trees.insert(group, slot as u32, record.aabb);
        self.broad.slots_changed = true;
    }

    /// Takes a shape that is destroyed out of its tree.
    pub(crate) fn leave_shape(&mut self, slot: usize) {
        self.broad.trees.remove(slot as u32);
        self.broad.slots_changed = true;
    }

    /// Refits every shape of a body after a command that moved one of them: "a command
    /// that moves a shape updates its broad-phase entry in the same call"
    /// (`ARCHITECTURE.md` 5). A command that moves the centre of mass moves every shape of
    /// the body by a rounding.
    pub(crate) fn fit_shapes(&mut self, body: usize) {
        let (hot, cold) = (&self.hot[body], &self.cold[body]);
        let hulls = self.assets.hulls();
        let mut next = cold.first_shape;
        for _ in 0..self.shapes.len() {
            let slot = next;
            let Some(record) = self.shapes.get_mut(slot as usize) else {
                return;
            };
            let needed = reach(record, cold, (hot.position, hot.orientation), hulls);
            record.aabb = refitted(record.aabb, &needed);
            self.broad.trees.set_box(slot, record.aabb);
            next = record.next_shape;
        }
    }

    /// Moves the shapes of a body into the tree of its type, after the type changed.
    pub(crate) fn regroup_shapes(&mut self, body: usize) {
        let group = group_of(self.hot[body].body_type());
        let mut next = self.cold[body].first_shape;
        for _ in 0..self.shapes.len() {
            let Some(record) = self.shapes.get(next as usize) else {
                return;
            };
            self.broad.trees.insert(group, next, record.aabb);
            next = record.next_shape;
        }
    }

    /// Cuts the leaves of both trees in halves again (`MATH.md` 5.3, D-056). No box changes.
    fn arrange_trees(&mut self) {
        let (shapes, hot) = (&self.shapes[..], &self.hot[..]);
        self.broad.trees.arrange(|shape| {
            let body = shapes[shape as usize].body;
            group_of(hot[body as usize].body_type())
        });
    }

    /// Builds both trees again from the state, each shape with the box that is used (the top of
    /// this file), arranged as a step arranges them.
    pub(crate) fn build_trees(&mut self) {
        let hulls = self.assets.hulls();
        let (shapes, hot, cold) = (&self.shapes[..], &self.hot[..], &self.cold[..]);
        self.broad.trees.build(shapes.len(), |slot| {
            let record = &shapes[slot as usize];
            let body = record.body as usize;
            let hot = hot.get(body).filter(|_| record.in_use)?;
            let pose = (hot.position, hot.orientation);
            let needed = reach(record, &cold[body], pose, hulls);
            let used = refitted(record.aabb, &needed);
            Some((group_of(hot.body_type()), used))
        });
    }

    /// The room [`World::save_trees`] needs in a snapshot's trees. It changes nothing they
    /// hold: a save asks first, and writes only when all its room is there.
    pub(crate) fn room_to_save_trees(&self, into: &mut BoxTrees) -> Result<(), PhysError> {
        into.reserve_for_copy(&self.broad.trees).map_err(no_memory)
    }

    /// Copies the trees for a rollback snapshot, "to save a rebuild" (`NETCODE.md` 2). The
    /// caller has taken the room ([`World::room_to_save_trees`]), so this takes no memory.
    pub(crate) fn save_trees(&self, into: &mut BoxTrees) {
        into.copy_from(&self.broad.trees);
    }

    /// The room [`World::restore_trees`] needs. Saved trees of no more shape slots than
    /// this world has room for fit (`phys_collision`, `tree.rs`), and the restore checks
    /// the slots first, so this asks for nothing. It stands here so that a restore cannot
    /// end the process even if that reasoning were wrong: it would be `OutOfMemory`.
    pub(crate) fn room_to_restore_trees(&mut self, from: &BoxTrees) -> Result<(), PhysError> {
        self.broad.trees.reserve_for_copy(from).map_err(no_memory)
    }

    /// After a rollback restore put the state back: the trees that were saved with it. Their
    /// leaves hold the box that is used (the top of this file). That box follows from the
    /// state, so they find what trees built anew would find.
    pub(crate) fn restore_trees(&mut self, from: &BoxTrees) {
        self.broad.trees.copy_from(from);
        self.forget_pairs();
    }

    /// After an image was loaded: trees built from its state.
    pub(crate) fn reset_broadphase(&mut self) {
        self.build_trees();
        self.forget_pairs();
    }

    /// The state was replaced: there are no pairs, because no step of this world found any
    /// in it.
    fn forget_pairs(&mut self) {
        self.broad.pairs.clear();
        self.broad.found.clear();
        self.broad.slots_changed = true;
    }
}

// The public calls.
impl World {
    /// Raises a capacity to at least `count`. May allocate; only between ticks
    /// (`ARCHITECTURE.md` section 8). A `count` at or below the capacity changes nothing
    /// and is `Ok`. More than 2^24 bodies, shapes or pairs is `InvalidArgument`: nothing
    /// is allocated and nothing changes. Capacities are not state and are not hashed.
    ///
    /// All the memory is taken here, so that no step takes any. Room for assets is only a
    /// limit: their memory is taken as they are registered.
    ///
    /// If the system refuses the memory: `OutOfMemory`. The capacity is raised only after
    /// every array has its room, so it never says there is room that there is not. The
    /// state, the hash and every result are what they were, and the same call can be made
    /// again later (`docs/phases/phase-05/PLAN.md` section 7). An array that got its room
    /// before another was refused keeps it; nothing can see that.
    pub fn reserve(&mut self, kind: CapacityKind, count: u32) -> Result<(), PhysError> {
        self.usable()?;
        if kind != CapacityKind::Assets && count > MAX_SLOTS {
            return Err(PhysError::InvalidArgument);
        }
        if count <= self.capacity(kind) {
            return Ok(());
        }
        let room = count as usize;
        let broad = &mut self.broad;
        match kind {
            CapacityKind::Bodies => {
                make_room(&mut self.hot, room)?;
                make_room(&mut self.cold, room)?;
                make_room(&mut self.body_free, room)?;
                make_room(&mut broad.starts, room)?;
                self.config.capacities.bodies = count;
            }
            CapacityKind::Shapes => {
                make_room(&mut self.shapes, room)?;
                make_room(&mut self.shape_free, room)?;
                make_room(&mut broad.motions, room)?;
                make_room(&mut broad.generations, room)?;
                broad.trees.reserve(room).map_err(no_memory)?;
                self.config.capacities.shapes = count;
            }
            CapacityKind::Assets => {
                self.assets.set_capacity(count);
                self.config.capacities.assets = count;
            }
            CapacityKind::Pairs => {
                make_room(&mut broad.pairs, room)?;
                make_room(&mut broad.found, room)?;
                self.config.capacities.pairs = count;
            }
        }
        Ok(())
    }

    /// The room the world has for this kind.
    pub fn capacity(&self, kind: CapacityKind) -> u32 {
        let capacities = &self.config.capacities;
        match kind {
            CapacityKind::Bodies => capacities.bodies,
            CapacityKind::Shapes => capacities.shapes,
            CapacityKind::Assets => capacities.assets,
            CapacityKind::Pairs => capacities.pairs,
        }
    }

    /// How many of this kind exist now: live bodies, live shapes, registered assets, and
    /// for `Pairs` the candidate pairs of the last completed step. Bodies and shapes are
    /// counted at every call.
    pub fn in_use(&self, kind: CapacityKind) -> u32 {
        // No array is longer than a capacity, which is a `u32`.
        let count = match kind {
            CapacityKind::Bodies => self.cold.iter().filter(|cold| cold.in_use).count(),
            CapacityKind::Shapes => self.shapes.iter().filter(|record| record.in_use).count(),
            CapacityKind::Assets => self.assets.rows().len(),
            CapacityKind::Pairs => self.broad.pairs.len(),
        };
        count as u32
    }

    /// Builds the broad-phase trees again from the stored boxes. It changes no result: the trees'
    /// shape is not state (`MATH.md` 5.3; AT-04-02). A step arranges the trees anew by itself, in
    /// every tenth tick, so no host has to call this to keep them good.
    pub fn rebuild_broadphase(&mut self) -> Result<(), PhysError> {
        self.usable()?;
        self.build_trees();
        Ok(())
    }

    /// Copies the candidate pairs that stage 1 of the last completed step found, in
    /// ascending key order, and returns how many there are. If `out` is too small:
    /// `BufferTooSmall` with the count, and nothing is copied. A debug view: read only, and
    /// not state (there are none before the first step and after a restore).
    ///
    /// A pair names the shapes it was found for. If the host has destroyed one since that
    /// step, its handle is dead.
    pub fn debug_pairs(&self, out: &mut [ShapePair]) -> Result<u32, PhysError> {
        let broad = &self.broad;
        let count = broad.pairs.len();
        let room = out.get_mut(..count).ok_or(PhysError::BufferTooSmall {
            needed: count as u64,
        })?;
        let handle = |slot: u32| {
            let generation = broad.generations.get(slot as usize).copied();
            ShapeHandle::new(slot, generation.unwrap_or(0))
        };
        for (entry, key) in room.iter_mut().zip(&broad.pairs) {
            *entry = ShapePair {
                a: handle((key >> 32) as u32),
                b: handle(*key as u32),
            };
        }
        Ok(count as u32)
    }

    /// Copies the enlarged box of every shape in use, in ascending shape index, and
    /// returns how many there are. If `out` is too small: `BufferTooSmall` with the count,
    /// and what was copied up to there must not be used. A debug view (`ARCHITECTURE.md`
    /// section 6): the viewer draws these.
    pub fn debug_aabbs(&self, out: &mut [ShapeAabb]) -> Result<u32, PhysError> {
        let mut count = 0usize;
        for (slot, record) in self.shapes.iter().enumerate() {
            if !record.in_use {
                continue;
            }
            if let Some(entry) = out.get_mut(count) {
                *entry = ShapeAabb {
                    shape: ShapeHandle::new(slot as u32, record.generation),
                    // Every shape in use has a leaf.
                    aabb: self.broad.trees.box_of(slot as u32).unwrap_or(record.aabb),
                };
            }
            count += 1;
        }
        if count > out.len() {
            return Err(PhysError::BufferTooSmall {
                needed: count as u64,
            });
        }
        Ok(count as u32)
    }
}
