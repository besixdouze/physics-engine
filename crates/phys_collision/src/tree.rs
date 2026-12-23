//! The broad-phase's dynamic trees of boxes (`docs/spec/MATH.md` 5.1): one for the shapes of
//! static bodies and one for all others, in one pool of nodes.
//!
//! A leaf holds the box of one shape. A branch holds the smallest box around its two
//! children. A search for "what overlaps this box" goes down only where the boxes overlap.
//!
//! **Source.** The dynamic tree of Box2D, `src/collision/b2_dynamic_tree.cpp` of version
//! 2.4.1 (Erin Catto, MIT License), opened on 2026-12-15: the choice of the sibling by the
//! growth of the area, and the rotation that raises the taller child. The code here was
//! written for this engine from that description; no code was copied. Three things differ:
//! - an insertion always goes down to a leaf. Box2D's may stop at a branch, which puts a
//!   leaf next to a whole subtree, and then one rotation for each ancestor does not keep the
//!   tree balanced. Here it does, so the height has a bound that can be proved (below);
//! - which of two equal children is taken is fixed: the one with the lower node index;
//! - areas are in `f64`, so no finite box overflows them.
//!
//! **The height, and why the stack of a walk cannot run out.** At every branch the heights
//! of the two children differ by at most 1 (the rule of Adelson-Velsky and Landis, 1962).
//! An insertion or a removal changes the height of a subtree by at most 1, so on the way up
//! a difference is at most 2, and one rotation mends it ([`BoxTrees::raise`]; the children
//! have no order that a rotation would have to keep, so one kind of rotation is enough).
//! The fewest leaves a tree of height `h` can have is then `F(h) = F(h-1) + F(h-2)` with
//! `F(0) = 1` and `F(1) = 2`. `F(35)` is 24,157,817, more than the 2^24 shapes a world can
//! have, so no tree is higher than 34. A walk keeps at most one waiting node for each level
//! and the one it is at: 35. [`WALK_ROOM`] is 64. If it ran out all the same, the walk would
//! say so ([`TooDeep`]); it never leaves a shape out.
//!
//! **The shape of the trees is not state** (`MATH.md` 5.3). It depends on the history of the
//! boxes, so nothing may depend on the order in which a walk finds the shapes: callers sort.
//!
//! Nothing here allocates except [`BoxTrees::with_room`], [`BoxTrees::reserve`] and
//! [`BoxTrees::reserve_for_copy`], as long as no more shapes are in the trees than there is
//! room for. Trees of `n` shape slots never have more than `2 n - 1` nodes, used and free
//! together, so trees that are copied ([`BoxTrees::copy_from`]) fit wherever there is room
//! for their slots.
//!
//! **Those three ask for their memory and can be told no** ([`NoMemory`]; Phase 5,
//! `docs/phases/phase-05/PLAN.md` section 7). They reserve with `try_reserve_exact`, so a
//! system without memory gives an answer and does not end the process. The trees are what
//! they were after a refusal.

use crate::room::{NoMemory, make_room};
use phys_math::Aabb;

/// "No node" in a link, and "no leaf" for a shape that is in no tree.
const NONE: u32 = u32::MAX;

/// The room of a walk for nodes that wait. See the top of this file.
const WALK_ROOM: usize = 64;

/// Which of the two trees a shape is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// The shapes of static bodies.
    Static,
    /// The shapes of kinematic and dynamic bodies.
    Moving,
}

/// A leaf has height 0, its shape in `children[0]` and [`NONE`] in `children[1]`. A node on
/// the free list has the next free node in `parent`.
#[derive(Clone, Copy, Debug)]
struct Node {
    aabb: Aabb,
    parent: u32,
    children: [u32; 2],
    height: u32,
}

/// A walk had no room for the nodes that wait. It cannot happen with trees this module
/// built (see the top of this file); the caller must treat the result as incomplete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooDeep;

/// What a walk asks and tells.
pub trait Visit {
    /// Whether anything inside this box can matter. `false` leaves out everything in it.
    fn enters(&mut self, aabb: &Aabb) -> bool;
    /// A shape whose own box was entered.
    fn shape(&mut self, shape: u32, aabb: &Aabb);
}

/// The two trees.
#[derive(Debug)]
pub struct BoxTrees {
    nodes: Vec<Node>,
    /// The head of the list of nodes that can be used again.
    free: u32,
    /// The root of each group, by `Group as usize`.
    roots: [u32; 2],
    /// The leaf of each shape slot.
    leaf_of: Vec<u32>,
}

/// The nodes that `shapes` leaves need: a tree of `n` leaves has `n - 1` branches, and two
/// trees together have one branch less than one tree.
fn node_room(shapes: usize) -> usize {
    shapes.saturating_mul(2).saturating_sub(1)
}

impl Default for BoxTrees {
    fn default() -> BoxTrees {
        BoxTrees::new()
    }
}

impl BoxTrees {
    /// Two empty trees with no room. Takes no memory.
    pub const fn new() -> BoxTrees {
        BoxTrees {
            nodes: Vec::new(),
            free: NONE,
            roots: [NONE; 2],
            leaf_of: Vec::new(),
        }
    }

    /// Two empty trees with room for shape slots 0 to `shapes - 1`.
    pub fn with_room(shapes: usize) -> Result<BoxTrees, NoMemory> {
        let mut trees = BoxTrees::new();
        trees.reserve(shapes)?;
        Ok(trees)
    }

    /// Raises the room to `shapes` slots. Never lowers it. On [`NoMemory`] the trees hold
    /// what they held; one of their two lists may have more room than before, which
    /// nothing can see.
    pub fn reserve(&mut self, shapes: usize) -> Result<(), NoMemory> {
        make_room(&mut self.nodes, node_room(shapes))?;
        make_room(&mut self.leaf_of, shapes)
    }

    /// Takes the room [`BoxTrees::copy_from`] needs for `other`, and changes nothing else:
    /// after it the copy takes no memory. A rollback snapshot asks before it overwrites
    /// what it holds.
    pub fn reserve_for_copy(&mut self, other: &BoxTrees) -> Result<(), NoMemory> {
        make_room(&mut self.nodes, other.nodes.len())?;
        make_room(&mut self.leaf_of, other.leaf_of.len())
    }

    /// The bytes of heap memory the trees hold, used or not.
    pub fn room_bytes(&self) -> usize {
        self.nodes.capacity() * size_of::<Node>() + self.leaf_of.capacity() * size_of::<u32>()
    }

    /// Makes these trees the same as `other`, node for node. The memory they have is used
    /// again; more is taken only if `other` holds more than there is room for.
    pub fn copy_from(&mut self, other: &BoxTrees) {
        self.nodes.clear();
        self.nodes.extend_from_slice(&other.nodes);
        self.leaf_of.clear();
        self.leaf_of.extend_from_slice(&other.leaf_of);
        self.free = other.free;
        self.roots = other.roots;
    }

    /// The bytes of the nodes and leaves in use: what [`BoxTrees::copy_from`] copies.
    pub fn used_bytes(&self) -> usize {
        size_of_val(self.nodes.as_slice()) + size_of_val(self.leaf_of.as_slice())
    }

    /// Takes every shape out of both trees.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.leaf_of.clear();
        self.free = NONE;
        self.roots = [NONE; 2];
    }

    /// The box of a shape, or `None` if the shape is in no tree.
    #[inline]
    pub fn box_of(&self, shape: u32) -> Option<Aabb> {
        let leaf = self.leaf(shape)?;
        Some(self.nodes[leaf as usize].aabb)
    }

    fn leaf(&self, shape: u32) -> Option<u32> {
        self.leaf_of
            .get(shape as usize)
            .copied()
            .filter(|leaf| *leaf != NONE)
    }

    /// Puts a shape into a tree. If it is in one already, it is taken out of it first.
    pub fn insert(&mut self, group: Group, shape: u32, aabb: Aabb) {
        self.remove(shape);
        let slot = shape as usize;
        if self.leaf_of.len() <= slot {
            self.leaf_of.resize(slot + 1, NONE);
        }
        let leaf = self.take(Node {
            aabb,
            parent: NONE,
            children: [shape, NONE],
            height: 0,
        });
        self.leaf_of[slot] = leaf;
        self.join(group, leaf);
    }

    /// Takes a shape out of its tree. Does nothing if it is in none.
    pub fn remove(&mut self, shape: u32) {
        if let Some(leaf) = self.leaf(shape) {
            self.part(leaf);
            self.give(leaf);
            self.leaf_of[shape as usize] = NONE;
        }
    }

    /// Gives a shape another box. It stays in its tree. Does nothing if the box is the
    /// one it has, or if the shape is in no tree.
    pub fn set_box(&mut self, shape: u32, aabb: Aabb) {
        let Some(leaf) = self.leaf(shape) else {
            return;
        };
        if self.nodes[leaf as usize].aabb == aabb {
            return;
        }
        let group = self.part(leaf);
        self.nodes[leaf as usize].aabb = aabb;
        self.join(group, leaf);
    }

    /// Visits every shape of a group whose box, and every box around it, `visit` enters.
    /// In no particular order: it depends on the history of the tree.
    pub fn walk<V: Visit>(&self, group: Group, visit: &mut V) -> Result<(), TooDeep> {
        self.walk_in::<WALK_ROOM, V>(group, visit)
    }

    fn walk_in<const ROOM: usize, V: Visit>(
        &self,
        group: Group,
        visit: &mut V,
    ) -> Result<(), TooDeep> {
        let mut waiting = [NONE; ROOM];
        let mut count = 0;
        let mut at = self.roots[group as usize];
        loop {
            if at != NONE {
                let node = &self.nodes[at as usize];
                if visit.enters(&node.aabb) {
                    if node.height == 0 {
                        visit.shape(node.children[0], &node.aabb);
                    } else {
                        // One child waits, the other is next.
                        *waiting.get_mut(count).ok_or(TooDeep)? = node.children[1];
                        count += 1;
                        at = node.children[0];
                        continue;
                    }
                }
            }
            if count == 0 {
                return Ok(());
            }
            count -= 1;
            at = waiting[count];
        }
    }

    // ---- Nodes ----

    /// A node from the free list, or the next one never used.
    fn take(&mut self, node: Node) -> u32 {
        if self.free == NONE {
            self.nodes.push(node);
            return (self.nodes.len() - 1) as u32;
        }
        let index = self.free;
        self.free = self.nodes[index as usize].parent;
        self.nodes[index as usize] = node;
        index
    }

    fn give(&mut self, index: u32) {
        self.nodes[index as usize].parent = self.free;
        self.free = index;
    }

    /// Puts `new` where `old` hangs: under `parent`, or at the root of `group` if there is
    /// no parent.
    fn hang(&mut self, group: Group, parent: u32, old: u32, new: u32) {
        self.nodes[new as usize].parent = parent;
        if parent == NONE {
            self.roots[group as usize] = new;
        } else {
            let children = &mut self.nodes[parent as usize].children;
            let side = usize::from(children[0] != old);
            children[side] = new;
        }
    }

    /// Puts a leaf that hangs nowhere into a tree.
    fn join(&mut self, group: Group, leaf: u32) {
        let aabb = self.nodes[leaf as usize].aabb;
        let mut at = self.roots[group as usize];
        if at == NONE {
            self.nodes[leaf as usize].parent = NONE;
            self.roots[group as usize] = leaf;
            return;
        }
        // Down to the leaf that gets the new one as its sibling. At each branch: the child
        // whose box the new leaf makes larger by the smallest area. A child that is a leaf
        // gets a new branch above it, so there the whole area of that branch is new.
        while self.nodes[at as usize].height > 0 {
            let [a, b] = self.nodes[at as usize].children;
            let growth = |child: u32| {
                let node = &self.nodes[child as usize];
                let joined = node.aabb.join(&aabb).half_area();
                if node.height == 0 {
                    joined
                } else {
                    joined - node.aabb.half_area()
                }
            };
            let (ga, gb) = (growth(a), growth(b));
            at = if ga < gb || (ga == gb && a < b) { a } else { b };
        }
        let parent = self.nodes[at as usize].parent;
        let branch = self.take(Node {
            aabb: self.nodes[at as usize].aabb.join(&aabb),
            parent,
            children: [at, leaf],
            height: 1,
        });
        self.hang(group, parent, at, branch);
        self.nodes[at as usize].parent = branch;
        self.nodes[leaf as usize].parent = branch;
        self.mend(group, parent);
    }

    /// Takes a leaf out of its tree; its sibling takes the place of their branch. Gives
    /// back which tree it was. The leaf's own node is kept.
    fn part(&mut self, leaf: u32) -> Group {
        let mut top = leaf;
        while self.nodes[top as usize].parent != NONE {
            top = self.nodes[top as usize].parent;
        }
        let group = if self.roots[Group::Static as usize] == top {
            Group::Static
        } else {
            Group::Moving
        };
        let branch = self.nodes[leaf as usize].parent;
        if branch == NONE {
            self.roots[group as usize] = NONE;
            return group;
        }
        let Node {
            parent,
            children: [a, b],
            ..
        } = self.nodes[branch as usize];
        let sibling = if a == leaf { b } else { a };
        self.hang(group, parent, branch, sibling);
        self.give(branch);
        self.mend(group, parent);
        group
    }

    /// Goes up from `from` to the root: the box and the height of every branch are made
    /// right again, and a branch whose children differ in height by 2 is rotated. Stops
    /// where nothing changes any more: everything above was right before.
    fn mend(&mut self, group: Group, from: u32) {
        let mut at = from;
        while at != NONE {
            let Node { aabb, height, .. } = self.nodes[at as usize];
            let [a, b] = self.nodes[at as usize].children;
            let (ha, hb) = (self.nodes[a as usize].height, self.nodes[b as usize].height);
            let top = if ha > hb + 1 {
                self.raise(group, at, a, b)
            } else if hb > ha + 1 {
                self.raise(group, at, b, a)
            } else {
                self.refresh(at);
                at
            };
            let now = &self.nodes[top as usize];
            if now.aabb == aabb && now.height == height {
                return;
            }
            at = now.parent;
        }
    }

    /// The box and the height of a branch from its children's.
    fn refresh(&mut self, branch: u32) {
        let [a, b] = self.nodes[branch as usize].children;
        let (a, b) = (self.nodes[a as usize], self.nodes[b as usize]);
        let node = &mut self.nodes[branch as usize];
        node.aabb = a.aabb.join(&b.aabb);
        node.height = 1 + if a.height > b.height {
            a.height
        } else {
            b.height
        };
    }

    /// The rotation. `tall` and `short` are the children of `branch`, and `tall` is higher
    /// by 2. `tall` takes the place of `branch` and keeps its own higher child; `branch`
    /// goes under it and gets the other child next to `short`:
    ///
    /// ```text
    ///       branch                  tall
    ///       /    \                 /    \
    ///    short   tall     ->    keep   branch
    ///            /  \                  /    \
    ///         keep  pass            short   pass
    /// ```
    ///
    /// With `short` of height `h`, `keep` has `h + 1` and `pass` has `h` or `h + 1`. So
    /// `branch` gets `h + 1` or `h + 2`, and the children of both differ by at most 1.
    /// Returns `tall`, the new top.
    fn raise(&mut self, group: Group, branch: u32, tall: u32, short: u32) -> u32 {
        let [a, b] = self.nodes[tall as usize].children;
        let (ha, hb) = (self.nodes[a as usize].height, self.nodes[b as usize].height);
        let passes_a = if ha != hb {
            ha < hb
        } else {
            // Either may go down: the one that fits `short` better.
            let beside = self.nodes[short as usize].aabb;
            let area = |x: u32| self.nodes[x as usize].aabb.join(&beside).half_area();
            let (aa, ab) = (area(a), area(b));
            aa < ab || (aa == ab && a < b)
        };
        let (pass, keep) = if passes_a { (a, b) } else { (b, a) };
        let parent = self.nodes[branch as usize].parent;
        self.hang(group, parent, branch, tall);
        self.nodes[branch as usize].children = [short, pass];
        self.nodes[branch as usize].parent = tall;
        self.nodes[pass as usize].parent = branch;
        self.refresh(branch);
        self.nodes[tall as usize].children = [keep, branch];
        self.refresh(tall);
        tall
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phys_math::Vec3;

    const GROUPS: [Group; 2] = [Group::Static, Group::Moving];

    /// Trees with room for `shapes` slots. The tests have the memory.
    fn roomy(shapes: usize) -> BoxTrees {
        BoxTrees::with_room(shapes).expect("memory")
    }

    /// SplitMix64 (Steele, Lea and Flood, 2014).
    struct Rng(u64);

    impl Rng {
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

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
        }

        fn vec(&mut self, size: f64) -> Vec3 {
            let mut x = || self.range(-size, size) as f32;
            Vec3::new(x(), x(), x())
        }

        /// A box within `size` of the origin. One in eight is large.
        fn aabb(&mut self, size: f64) -> Aabb {
            let side = if self.below(8) == 0 {
                0.5 * size
            } else {
                0.02 * size
            };
            let min = self.vec(size);
            let mut d = || self.range(0.0, side) as f32;
            Aabb {
                min,
                max: min + Vec3::new(d(), d(), d()),
            }
        }
    }

    /// Finds the shapes whose boxes overlap a box.
    struct Finder {
        wanted: Aabb,
        found: Vec<u32>,
        entered: usize,
    }

    impl Visit for Finder {
        fn enters(&mut self, aabb: &Aabb) -> bool {
            self.entered += 1;
            self.wanted.overlaps(aabb)
        }

        fn shape(&mut self, shape: u32, aabb: &Aabb) {
            assert!(self.wanted.overlaps(aabb));
            self.found.push(shape);
        }
    }

    fn find(trees: &BoxTrees, group: Group, wanted: Aabb) -> Vec<u32> {
        let mut finder = Finder {
            wanted,
            found: Vec::new(),
            entered: 0,
        };
        trees.walk(group, &mut finder).expect("room for the walk");
        finder.found.sort_unstable();
        finder.found
    }

    /// Everything that must hold of a tree, for both: every link goes both ways, a branch
    /// has exactly the box around its children and their height plus one, the children
    /// differ in height by at most one, every shape has one leaf, and no node is lost.
    fn check(trees: &BoxTrees) -> [usize; 2] {
        let mut leaves = [0usize; 2];
        let mut nodes = 0;
        for group in GROUPS {
            let root = trees.roots[group as usize];
            if root == NONE {
                continue;
            }
            assert_eq!(trees.nodes[root as usize].parent, NONE);
            let mut waiting = vec![root];
            while let Some(at) = waiting.pop() {
                nodes += 1;
                let node = &trees.nodes[at as usize];
                if node.height == 0 {
                    leaves[group as usize] += 1;
                    assert_eq!(node.children[1], NONE);
                    assert_eq!(trees.leaf_of[node.children[0] as usize], at);
                    continue;
                }
                let [a, b] = node.children;
                let (a_node, b_node) = (&trees.nodes[a as usize], &trees.nodes[b as usize]);
                assert_ne!(a, b);
                assert_eq!((a_node.parent, b_node.parent), (at, at));
                assert_eq!(node.aabb, a_node.aabb.join(&b_node.aabb));
                assert!(node.aabb.contains(&a_node.aabb) && node.aabb.contains(&b_node.aabb));
                let (low, high) = if a_node.height < b_node.height {
                    (a_node.height, b_node.height)
                } else {
                    (b_node.height, a_node.height)
                };
                assert!(high - low <= 1, "heights {low} and {high}");
                assert_eq!(node.height, high + 1);
                waiting.extend([a, b]);
            }
            let height = trees.nodes[root as usize].height;
            assert!(fewest_leaves(height) <= leaves[group as usize] as u64);
        }
        let held = trees.leaf_of.iter().filter(|leaf| **leaf != NONE).count();
        assert_eq!(leaves[0] + leaves[1], held, "one leaf for each shape");
        let mut free = 0;
        let mut at = trees.free;
        while at != NONE {
            free += 1;
            at = trees.nodes[at as usize].parent;
        }
        assert_eq!(
            nodes + free,
            trees.nodes.len(),
            "every node is in a tree or free"
        );
        leaves
    }

    /// `F` of the top of this file.
    fn fewest_leaves(height: u32) -> u64 {
        let (mut at, mut next) = (1u64, 2u64);
        for _ in 0..height {
            (at, next) = (next, at + next);
        }
        at
    }

    #[test]
    fn no_tree_of_a_world_is_higher_than_34() {
        assert_eq!(
            (fewest_leaves(0), fewest_leaves(1), fewest_leaves(2)),
            (1, 2, 3)
        );
        assert_eq!(fewest_leaves(35), 24_157_817);
        assert!(fewest_leaves(34) <= 1 << 24);
        assert!(fewest_leaves(35) > 1 << 24);
        // A waiting node for each level, and the one the walk is at.
        const { assert!(WALK_ROOM > 35) };
    }

    /// `PLAN.md`, step 2. A random history of boxes that come, move, change trees and go,
    /// against a plain list: after every step the structure holds, and a search finds what
    /// a loop over all boxes finds.
    #[test]
    fn a_random_history_agrees_with_a_plain_list() {
        for seed in 1..=3u64 {
            let mut rng = Rng(seed);
            let room = 200usize;
            let mut trees = roomy(room);
            let mut list: Vec<Option<(Group, Aabb)>> = vec![None; room];
            let mut most = 0;
            for step in 0..6000 {
                let shape = rng.below(room as u64) as usize;
                let aabb = rng.aabb(50.0);
                // Grows in the first third and shrinks in the last.
                let roll = rng.below(10);
                let removes = match step / 2000 {
                    0 => roll < 1,
                    1 => roll < 3,
                    _ => roll < 6,
                };
                if removes {
                    trees.remove(shape as u32);
                    list[shape] = None;
                } else if let (Some((group, _)), true) = (list[shape], roll < 8) {
                    trees.set_box(shape as u32, aabb);
                    list[shape] = Some((group, aabb));
                } else {
                    let group = GROUPS[rng.below(2) as usize];
                    trees.insert(group, shape as u32, aabb);
                    list[shape] = Some((group, aabb));
                }
                let leaves = check(&trees);
                if leaves[0] + leaves[1] > most {
                    most = leaves[0] + leaves[1];
                }
                assert_eq!(trees.box_of(shape as u32), list[shape].map(|(_, b)| b));

                let wanted = rng.aabb(50.0);
                for group in GROUPS {
                    let by_loop: Vec<u32> = list
                        .iter()
                        .enumerate()
                        .filter(|(_, entry)| {
                            entry.is_some_and(|(g, b)| g == group && b.overlaps(&wanted))
                        })
                        .map(|(slot, _)| slot as u32)
                        .collect();
                    assert_eq!(find(&trees, group, wanted), by_loop);
                }
            }
            assert!(most > 150, "the history holds large trees: {most}");
            assert!(
                trees.nodes.len() <= node_room(room),
                "no more nodes than planned"
            );
            trees.clear();
            assert_eq!(check(&trees), [0, 0]);
            assert_eq!(trees.box_of(0), None);
        }
    }

    /// Copies at many points of a random history, into one set of trees that keeps its
    /// memory: the copy is the same node for node, finds the same, and goes on as the
    /// original does. What the copy held before plays no part.
    #[test]
    fn a_copy_is_the_same_and_goes_on_the_same() {
        let same = |a: &BoxTrees, b: &BoxTrees| {
            assert_eq!(format!("{a:?}"), format!("{b:?}"));
        };
        for seed in 11..=13u64 {
            let mut rng = Rng(seed);
            let room = 60usize;
            let mut trees = roomy(room);
            let mut copy = roomy(room);
            let bytes = copy.room_bytes();
            for step in 0..400 {
                let shape = rng.below(room as u64) as u32;
                let group = GROUPS[rng.below(2) as usize];
                let aabb = rng.aabb(50.0);
                let roll = rng.below(4);
                let change = |trees: &mut BoxTrees| match roll {
                    0 => trees.remove(shape),
                    1 => trees.insert(group, shape, aabb),
                    _ => trees.set_box(shape, aabb),
                };
                if step % 7 == 0 {
                    // The room is there, so asking for it takes nothing and changes nothing.
                    let before = format!("{copy:?}");
                    assert_eq!(copy.reserve_for_copy(&trees), Ok(()));
                    assert_eq!(format!("{copy:?}"), before);
                    copy.copy_from(&trees);
                    same(&copy, &trees);
                    assert_eq!(copy.used_bytes(), trees.used_bytes());
                    let wanted = rng.aabb(50.0);
                    for group in GROUPS {
                        assert_eq!(find(&copy, group, wanted), find(&trees, group, wanted));
                    }
                }
                change(&mut trees);
                if step % 7 < 4 {
                    // The copy follows for some steps, and is then left behind.
                    change(&mut copy);
                    same(&copy, &trees);
                }
                check(&trees);
                check(&copy);
            }
            assert_eq!(copy.room_bytes(), bytes, "no copy took memory");
            copy.copy_from(&BoxTrees::new());
            assert_eq!((check(&copy), copy.used_bytes()), ([0, 0], 0));
        }
    }

    /// Trees without room hold no memory. Room that was asked for is there before the copy
    /// or the shapes come, so neither takes any. Room that no machine has is refused, and
    /// the trees are what they were.
    #[test]
    fn room_is_asked_for_and_can_be_refused() {
        assert_eq!(BoxTrees::new().room_bytes(), 0);
        assert_eq!(roomy(0).room_bytes(), 0);
        let mut rng = Rng(21);
        for count in [1usize, 2, 17, 300] {
            let mut trees = roomy(count);
            let bytes = trees.room_bytes();
            assert!(bytes >= (2 * count - 1) * size_of::<Node>() + count * size_of::<u32>());
            for round in 0..3 {
                for k in 0..count as u32 {
                    trees.insert(GROUPS[(k as usize + round) % 2], k, rng.aabb(20.0));
                }
                for k in (0..count as u32).step_by(2) {
                    trees.remove(k);
                }
            }
            assert_eq!(trees.room_bytes(), bytes, "no change took memory");

            // A copy into trees without room: the room first, then the copy takes none.
            let mut copy = BoxTrees::new();
            assert_eq!(copy.reserve_for_copy(&trees), Ok(()));
            let room = copy.room_bytes();
            assert!(room >= trees.used_bytes());
            assert_eq!(copy.used_bytes(), 0);
            copy.copy_from(&trees);
            assert_eq!(copy.room_bytes(), room);
            assert_eq!(format!("{copy:?}"), format!("{trees:?}"));

            // More nodes than an address space holds.
            let before = format!("{trees:?}");
            for shapes in [usize::MAX, usize::MAX / 2, usize::MAX / size_of::<Node>()] {
                assert_eq!(trees.reserve(shapes), Err(NoMemory));
                assert_eq!(BoxTrees::with_room(shapes).err(), Some(NoMemory));
            }
            assert_eq!(format!("{trees:?}"), before);
            assert_eq!(trees.room_bytes(), bytes);
        }
    }

    /// The orders that make a tree without balancing a list: along a line, inwards from
    /// both ends, and every box at the same place.
    #[test]
    fn bad_orders_keep_the_height_low() {
        let count = 5000u32;
        let at = |x: f32| Aabb {
            min: Vec3::new(x, 0.0, 0.0),
            max: Vec3::new(x + 0.5, 1.0, 1.0),
        };
        type Place = fn(u32, u32) -> f32;
        let places: [Place; 3] = [
            |k, _| k as f32,
            |k, n| if k % 2 == 0 { k as f32 } else { (n - k) as f32 },
            |_, _| 0.0,
        ];
        for place in places {
            let mut trees = roomy(count as usize);
            for k in 0..count {
                trees.insert(Group::Moving, k, at(place(k, count)));
            }
            assert_eq!(check(&trees), [0, count as usize]);
            let root = trees.roots[Group::Moving as usize];
            let height = trees.nodes[root as usize].height;
            // log2(5000) is 12.3; 1.4405 times that is 17.7.
            assert!((13..=17).contains(&height), "{height}");
            // Every second one goes, in the same order.
            for k in (0..count).step_by(2) {
                trees.remove(k);
            }
            assert_eq!(check(&trees), [0, count as usize / 2]);
            assert_eq!(
                find(&trees, Group::Moving, at(0.0).join(&at(count as f32))).len(),
                count as usize / 2,
                "every leaf is found, once"
            );
        }
    }

    /// What the tree is for: a search for a small box in a spread-out scene looks at a
    /// small part of the nodes.
    #[test]
    fn a_search_enters_few_nodes() {
        let mut rng = Rng(5);
        let count = 4096u32;
        let mut trees = roomy(count as usize);
        let small = |rng: &mut Rng| {
            let min = rng.vec(100.0);
            Aabb {
                min,
                max: min + Vec3::new(1.0, 1.0, 1.0),
            }
        };
        for k in 0..count {
            let b = small(&mut rng);
            trees.insert(Group::Static, k, b);
        }
        let searches = 500;
        let mut entered = 0;
        for _ in 0..searches {
            let mut finder = Finder {
                wanted: small(&mut rng),
                found: Vec::new(),
                entered: 0,
            };
            trees.walk(Group::Static, &mut finder).expect("room");
            entered += finder.entered;
        }
        // All nodes would be 8,191 for each search.
        assert!(entered / searches < 400, "{}", entered / searches);
    }

    #[test]
    fn a_walk_without_room_says_so() {
        let mut trees = roomy(64);
        let mut rng = Rng(6);
        for k in 0..64 {
            let b = rng.aabb(10.0);
            trees.insert(Group::Moving, k, b);
        }
        let all = Aabb {
            min: Vec3::new(-100.0, -100.0, -100.0),
            max: Vec3::new(100.0, 100.0, 100.0),
        };
        let finder = || Finder {
            wanted: all,
            found: Vec::new(),
            entered: 0,
        };
        let mut short = finder();
        assert_eq!(
            trees.walk_in::<3, _>(Group::Moving, &mut short),
            Err(TooDeep)
        );
        let mut enough = finder();
        assert_eq!(trees.walk(Group::Moving, &mut enough), Ok(()));
        assert_eq!(enough.found.len(), 64);
        // An empty tree needs no room at all.
        assert_eq!(trees.walk_in::<0, _>(Group::Static, &mut finder()), Ok(()));
    }

    #[test]
    fn a_shape_changes_trees_and_an_absent_one_changes_nothing() {
        let mut rng = Rng(7);
        let mut trees = roomy(8);
        let (a, b) = (rng.aabb(5.0), rng.aabb(5.0));
        trees.insert(Group::Static, 3, a);
        trees.insert(Group::Moving, 3, b);
        assert_eq!(check(&trees), [0, 1]);
        assert_eq!(trees.box_of(3), Some(b));
        trees.remove(5);
        trees.set_box(5, a);
        trees.set_box(700, a);
        assert_eq!(check(&trees), [0, 1]);
        assert_eq!(trees.box_of(700), None);
        // Room is raised and never lowered; what is there stays.
        assert_eq!(trees.reserve(100), Ok(()));
        assert!(trees.nodes.capacity() >= 199 && trees.leaf_of.capacity() >= 100);
        assert_eq!(trees.reserve(1), Ok(()));
        assert!(trees.nodes.capacity() >= 199);
        assert_eq!(trees.box_of(3), Some(b));
        assert_eq!((node_room(0), node_room(1), node_room(10)), (0, 1, 19));
    }
}
