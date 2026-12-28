//! What is drawn, as lists of instances: one list for each mesh, and one draw call for each
//! list that is not empty. Nothing here needs a window or a graphics device.

use crate::camera::{V3, sub};
use crate::scenes::{ProbeKind, Stage, Thing, seen};
use phys_world::{BodyType, Quat, ShapeHandle, ShapeKind, Vec3};

/// One copy of a mesh: where its three unit axes go, where its origin is **relative to the
/// eye**, and its colour with alpha. The axes are at right angles to each other; their
/// lengths are the sizes.
pub type Instance = [f32; 16];

/// The meshes of the scene pass in the order they are drawn. Hull assets follow after these
/// four, in the order of their IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshId {
    Sphere,
    Box,
    /// The middle of a capsule.
    Side,
    /// One end of a capsule.
    Dome,
    Hull(usize),
}

impl MeshId {
    pub const FIXED: usize = 4;

    fn index(self) -> usize {
        match self {
            MeshId::Sphere => 0,
            MeshId::Box => 1,
            MeshId::Side => 2,
            MeshId::Dome => 3,
            MeshId::Hull(number) => MeshId::FIXED + number,
        }
    }
}

/// What the switches of the panel say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    pub boxes: bool,
    pub pairs: bool,
    pub contacts: bool,
}

#[derive(Debug, Default)]
pub struct Lists {
    /// By [`MeshId`].
    pub solid: Vec<Vec<Instance>>,
    /// What one can look through: the volume of the probe, and the shapes of the scenes about contacts.
    pub glass: Vec<Vec<Instance>>,
    pub wire_boxes: Vec<Instance>,
    pub lines: Vec<Instance>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Solid,
    /// One sees through it, and it hides nothing behind it.
    Glass,
    Lines,
}

/// What a call draws many times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A mesh by its place, see [`MeshId`].
    Mesh(usize),
    WireBox,
    Segment,
}

/// One instanced draw call.
pub struct Call<'a> {
    pub look: Look,
    pub part: Part,
    pub copies: &'a [Instance],
}

impl Lists {
    /// The draw calls of the scene pass, in their order: what one can look through comes
    /// last. The painter makes exactly these.
    pub fn calls(&self) -> impl Iterator<Item = Call<'_>> {
        fn meshes(look: Look, lists: &[Vec<Instance>]) -> impl Iterator<Item = Call<'_>> {
            lists.iter().enumerate().map(move |(at, list)| Call {
                look,
                part: Part::Mesh(at),
                copies: list,
            })
        }
        let lines = |part, copies| Call {
            look: Look::Lines,
            part,
            copies,
        };
        meshes(Look::Solid, &self.solid)
            .chain([
                lines(Part::WireBox, &self.wire_boxes),
                lines(Part::Segment, &self.lines),
            ])
            .chain(meshes(Look::Glass, &self.glass))
            .filter(|call| !call.copies.is_empty())
    }
}

const TOUCHED: [f32; 3] = [1.0, 0.35, 0.75];
const IN_A_PAIR: [f32; 3] = [1.0, 0.55, 0.1];
const ALONE: [f32; 3] = [0.25, 0.6, 0.6];
const PAIR_LINE: [f32; 3] = [1.0, 0.95, 0.2];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// How much of a shape of glass one sees.
const GLASS: f32 = 0.32;

/// The colour of a contact point: the same ID always has the same one. Two IDs may look alike, but
/// numbers that follow each other lie far apart on the circle of colours (they are multiplied by
/// 2^32 over the golden ratio).
fn colour_of_id(id: u32) -> [f32; 3] {
    let turn = (id.wrapping_mul(0x9e37_79b9) >> 8) as f32 / (1u32 << 24) as f32;
    [0.0, 1.0 / 3.0, 2.0 / 3.0].map(|shift| {
        let part = (((turn + shift).fract() * 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
        0.2 + 0.8 * part
    })
}

/// Static bodies are grey, kinematic ones blue, dynamic ones have a colour for each kind.
fn colour_of(thing: &Thing) -> [f32; 3] {
    match (thing.body_type, thing.desc.kind) {
        (BodyType::Static, _) => [0.46, 0.48, 0.52],
        (BodyType::Kinematic, _) => [0.25, 0.5, 0.95],
        (_, ShapeKind::Sphere { .. }) => [0.85, 0.45, 0.35],
        (_, ShapeKind::Box { .. }) => [0.85, 0.7, 0.35],
        (_, ShapeKind::Capsule { .. }) => [0.45, 0.75, 0.45],
        (_, ShapeKind::Hull { .. }) => [0.7, 0.5, 0.8],
    }
}

fn wide(v: Vec3) -> V3 {
    [v.x, v.y, v.z].map(f64::from)
}

/// Where something stands that is drawn.
#[derive(Clone, Copy)]
struct Place {
    at: V3,
    rotation: Quat,
}

struct Writer<'a> {
    lists: &'a mut Lists,
    eye: V3,
    /// See `Stage::far`.
    far: V3,
}

/// An instance from its axes, as the columns of a matrix, and its origin.
fn instance(axes: [Vec3; 3], from_eye: V3, colour: [f32; 4]) -> Instance {
    let [a, b, c] = axes;
    let o = from_eye.map(|x| x as f32);
    let [red, green, blue, alpha] = colour;
    [
        a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, o[0], o[1], o[2], red, green, blue, alpha,
    ]
}

impl Writer<'_> {
    fn turned(&self, place: Place, sizes: [f32; 3], colour: [f32; 4]) -> Instance {
        let m = place.rotation.to_mat3();
        let axes = [0, 1, 2].map(|k| m.cols[k].scale(sizes[k]));
        instance(axes, sub(seen(place.at, self.far), self.eye), colour)
    }

    fn ball(&mut self, at: Vec3, radius: f32, colour: [f32; 3]) {
        let place = Place {
            at: wide(at),
            rotation: Quat::IDENTITY,
        };
        let [r, g, b] = colour;
        self.shape(&ShapeKind::Sphere { radius }, place, [r, g, b, 1.0]);
    }

    /// The instances of one shape that stands at `place`.
    fn shape(&mut self, kind: &ShapeKind, place: Place, colour: [f32; 4]) {
        let up = |metres: f32| {
            let o = place.rotation.rotate(Vec3::new(0.0, metres, 0.0));
            Place {
                at: [0, 1, 2].map(|k| place.at[k] + wide(o)[k]),
                rotation: place.rotation,
            }
        };
        let mut put = |id: MeshId, place: Place, sizes: [f32; 3]| {
            let one = self.turned(place, sizes, colour);
            let lists = if colour[3] < 1.0 {
                &mut self.lists.glass
            } else {
                &mut self.lists.solid
            };
            if lists.len() <= id.index() {
                lists.resize(id.index() + 1, Vec::new());
            }
            lists[id.index()].push(one);
        };
        match *kind {
            ShapeKind::Sphere { radius } => put(MeshId::Sphere, place, [radius; 3]),
            ShapeKind::Box { half_extents: h } => put(MeshId::Box, place, [h.x, h.y, h.z]),
            ShapeKind::Capsule {
                half_height,
                radius,
            } => {
                put(MeshId::Side, place, [radius, half_height, radius]);
                put(MeshId::Dome, up(half_height), [radius; 3]);
                // The lower end is the upper one turned by half a turn about X.
                let half_turn = Quat {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                    w: 0.0,
                };
                let below = Place {
                    rotation: place.rotation * half_turn,
                    ..up(-half_height)
                };
                put(MeshId::Dome, below, [radius; 3]);
            }
            ShapeKind::Hull { asset } => {
                // The scenes number their assets from 1.
                put(MeshId::Hull(asset as usize - 1), place, [1.0; 3]);
            }
        }
    }

    fn line(&mut self, from: Vec3, to: Vec3, colour: [f32; 3]) {
        let [r, g, b] = colour;
        let along = [to - from, Vec3::ZERO, Vec3::ZERO];
        let start = sub(seen(wide(from), self.far), self.eye);
        self.lists
            .lines
            .push(instance(along, start, [r, g, b, 1.0]));
    }
}

/// Fills the lists with what the stage shows, seen from `eye`.
pub fn fill(lists: &mut Lists, stage: &Stage, show: Show, eye: V3) {
    let meshes = MeshId::FIXED + stage.hulls.len();
    for list in lists.solid.iter_mut().chain(&mut lists.glass) {
        list.clear();
    }
    lists.solid.resize(meshes, Vec::new());
    lists.glass.resize(meshes, Vec::new());
    lists.wire_boxes.clear();
    lists.lines.clear();
    let mut writer = Writer {
        lists,
        eye,
        far: stage.far,
    };
    let alpha = if stage.see_through { GLASS } else { 1.0 };

    for thing in &stage.things {
        // A body that a restore took away has no state.
        let Ok(state) = stage.world.body_state(thing.body) else {
            continue;
        };
        let local = wide(state.rotation.rotate(thing.desc.local_position));
        let place = Place {
            at: [0, 1, 2].map(|k| wide(state.position)[k] + local[k]),
            rotation: state.rotation * thing.desc.local_rotation,
        };
        let mut colour = colour_of(thing);
        if stage.probe.touched.contains(&thing.shape) {
            colour = TOUCHED;
        }
        if state.asleep {
            colour = colour.map(|part| part * 0.45);
        }
        if stage.selected == Some(thing.body) {
            colour = colour.map(|part| 0.5 + part * 0.5);
        }
        let [r, g, b] = colour;
        writer.shape(&thing.desc.kind, place, [r, g, b, alpha]);
    }

    let middle = |aabb: &phys_world::Aabb| (aabb.min + aabb.max).scale(0.5);
    if show.boxes {
        for entry in &stage.boxes {
            let [r, g, b] = if stage.in_a_pair(entry.shape) {
                IN_A_PAIR
            } else {
                ALONE
            };
            let half = (entry.aabb.max - entry.aabb.min).scale(0.5);
            let place = Place {
                at: wide(middle(&entry.aabb)),
                rotation: Quat::IDENTITY,
            };
            let one = writer.turned(place, [half.x, half.y, half.z], [r, g, b, 1.0]);
            writer.lists.wire_boxes.push(one);
        }
    }
    if show.pairs {
        let box_of = |shape: ShapeHandle| {
            // `debug_aabbs` gives them in ascending shape index, and one for each slot.
            let index = |entry: &phys_world::ShapeAabb| entry.shape.index();
            let at = stage.boxes.binary_search_by_key(&shape.index(), index);
            at.ok().map(|at| middle(&stage.boxes[at].aabb))
        };
        for pair in &stage.pairs {
            if let (Some(a), Some(b)) = (box_of(pair.a), box_of(pair.b)) {
                writer.line(a, b, PAIR_LINE);
            }
        }
    }
    for guide in &stage.guides {
        writer.line(guide.from, guide.to, guide.colour);
    }
    for mark in &stage.trail {
        writer.ball(*mark, 0.06, [0.95, 0.95, 0.95]);
    }
    if show.contacts {
        draw_contacts(&mut writer, stage);
    }
    draw_caster(&mut writer, stage);
    draw_probe(&mut writer, stage);
}

/// A ball at each contact point, on the first shape of the pair, and the normal as a line from it.
fn draw_contacts(writer: &mut Writer, stage: &Stage) {
    for found in &stage.contacts {
        let normal = found.contact.normal.scale(stage.variant.normal);
        let points = &found.contact.points[..found.contact.count as usize];
        for (point, at) in points.iter().zip(found.places) {
            let colour = colour_of_id(point.feature);
            writer.ball(at, stage.variant.dot, colour);
            writer.line(at, at + normal, colour);
        }
    }
}

/// The shape that is cast at the tail of its arrow, the arrow, a pale copy at the first touch, and
/// a small ball for each cast of the row that met something.
fn draw_caster(writer: &mut Writer, stage: &Stage) {
    let Some(caster) = &stage.caster else { return };
    let kind = caster.kind(stage.variant.number);
    let place = |at: Vec3| Place {
        at: wide(at),
        rotation: caster.rotation,
    };
    writer.shape(kind, place(caster.from), [0.4, 0.75, 0.95, 1.0]);
    let tip = caster.from + caster.motion;
    writer.line(caster.from, tip, WHITE);
    let back = caster.motion.scale(-0.03);
    for side in [Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, -0.1, 0.0)] {
        writer.line(tip, tip + back + side, WHITE);
    }
    if let Some(touch) = &caster.found {
        writer.shape(kind, place(touch.at), [0.75, 0.92, 1.0, 0.55]);
        let at = touch.point.unwrap_or(touch.at);
        writer.ball(at, 0.03, PAIR_LINE);
        writer.line(at, at + touch.normal.scale(0.5), PAIR_LINE);
    }
    for at in &caster.row {
        writer.ball(*at, 0.012, WHITE);
    }
}

fn draw_probe(writer: &mut Writer, stage: &Stage) {
    let probe = &stage.probe;
    match probe.kind {
        ProbeKind::Off => {}
        ProbeKind::Ray => {
            let Some(ray) = probe.ray else { return };
            let end = probe.nearest.map_or_else(
                || ray.origin + ray.direction.scale(ray.max_distance),
                |hit| hit.point,
            );
            // Seen from its own eye the ray is a point; held, one can go round it.
            if probe.held {
                writer.line(ray.origin, end, WHITE);
            }
            if let Some(hit) = probe.nearest {
                writer.ball(hit.point, 0.04, WHITE);
                writer.line(hit.point, hit.point + hit.normal.scale(0.6), WHITE);
            }
        }
        ProbeKind::Sphere | ProbeKind::Box => {
            let place = Place {
                at: wide(probe.at),
                rotation: probe.rotation,
            };
            writer.shape(&probe.volume(), place, [1.0, 1.0, 1.0, 0.3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::{Kind, SCENES};

    const ALL: Show = Show {
        boxes: true,
        pairs: true,
        contacts: true,
    };

    fn opened(key: &str) -> Stage {
        let scene = SCENES
            .iter()
            .find(|scene| scene.key == key)
            .expect("a scene");
        (scene.build)().expect("the scene builds")
    }

    /// The corners of the box from -1 to 1 as an instance puts them.
    fn corners(one: &Instance, eye: V3) -> Vec<V3> {
        let mut all = Vec::new();
        for corner in 0..8 {
            let side = |bit: usize| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
            all.push([0, 1, 2].map(|row| {
                let turned: f64 = (0..3).map(|k| side(k) * f64::from(one[3 * k + row])).sum();
                eye[row] + turned + f64::from(one[9 + row])
            }));
        }
        all
    }

    /// Item 7 of the checklist of G4.4: the number of draw calls does not grow with the
    /// number of copies.
    #[test]
    fn ten_and_two_thousand_balls_take_the_same_draw_calls() {
        let mut calls = Vec::new();
        for count in [10, 2000] {
            let mut stage = opened("s4");
            stage.spawn(Kind::Sphere, [30.0, 0.0, 0.0], count);
            stage.refresh();
            let mut lists = Lists::default();
            let show = Show {
                boxes: true,
                pairs: false,
                contacts: false,
            };
            fill(&mut lists, &stage, show, [0.0; 3]);
            assert_eq!(lists.solid[0].len(), count as usize);
            assert_eq!(lists.wire_boxes.len(), count as usize + 5);
            calls.push(lists.calls().count());
        }
        // Balls, the five cubes, the wire boxes.
        assert_eq!(calls, [3, 3]);
    }

    #[test]
    fn a_box_and_its_wire_box_are_drawn_where_the_world_says() {
        let mut stage = opened("s4");
        for _ in 0..7 {
            stage.one_tick_of_time();
        }
        stage.refresh();
        let eye = [3.0, -2.0, 11.0];
        let mut lists = Lists::default();
        fill(&mut lists, &stage, ALL, eye);
        assert_eq!(lists.solid[1].len(), stage.things.len());
        for (one, thing) in lists.solid[1].iter().zip(&stage.things) {
            let state = stage.world.body_state(thing.body).expect("alive");
            let ShapeKind::Box { half_extents: h } = thing.desc.kind else {
                panic!("a cube");
            };
            let drawn = corners(one, eye);
            for (number, corner) in drawn.iter().enumerate() {
                let side = |bit: usize| if number >> bit & 1 == 1 { 1.0 } else { -1.0 };
                let local = Vec3::new(h.x * side(0), h.y * side(1), h.z * side(2));
                let exact = wide(state.position + state.rotation.rotate(local));
                for k in 0..3 {
                    assert!((corner[k] - exact[k]).abs() < 1e-5);
                }
            }
            // And the wire box holds every corner that is drawn.
            let entry = stage
                .boxes
                .iter()
                .position(|entry| entry.shape == thing.shape)
                .expect("a box");
            let wire = corners(&lists.wire_boxes[entry], eye);
            for k in 0..3 {
                let low = wire.iter().map(|c| c[k]).fold(f64::INFINITY, f64::min);
                let high = wire.iter().map(|c| c[k]).fold(f64::NEG_INFINITY, f64::max);
                for corner in &drawn {
                    assert!(corner[k] > low && corner[k] < high, "a corner sticks out");
                }
            }
        }
    }

    #[test]
    fn there_is_one_line_for_each_pair() {
        let mut stage = opened("s1");
        for _ in 0..30 {
            stage.one_tick_of_time();
        }
        stage.refresh();
        assert!(!stage.pairs.is_empty());
        let mut lists = Lists::default();
        fill(&mut lists, &stage, ALL, [0.0; 3]);
        assert_eq!(lists.lines.len(), stage.pairs.len());
        assert_eq!(lists.wire_boxes.len(), stage.things.len());
        let orange = lists
            .wire_boxes
            .iter()
            .filter(|one| one[12..15] == IN_A_PAIR);
        let in_pairs = stage.things.iter().filter(|t| stage.in_a_pair(t.shape));
        assert_eq!(orange.count(), in_pairs.count());
    }

    #[test]
    fn a_capsule_is_a_side_and_two_ends() {
        let mut lists = Lists::default();
        let mut writer = Writer {
            lists: &mut lists,
            eye: [0.0; 3],
            far: [0.0; 3],
        };
        let kind = ShapeKind::Capsule {
            half_height: 2.0,
            radius: 0.5,
        };
        let place = Place {
            at: [10.0, 0.0, 0.0],
            rotation: Quat::IDENTITY,
        };
        writer.shape(&kind, place, [1.0; 4]);
        let side = lists.solid[MeshId::Side.index()][0];
        assert_eq!([side[0], side[4], side[8]], [0.5, 2.0, 0.5]);
        let ends = &lists.solid[MeshId::Dome.index()];
        assert_eq!(ends.len(), 2);
        // The ends sit on the side, and their Y axes point away from each other.
        assert_eq!([ends[0][10], ends[0][4]], [2.0, 0.5]);
        assert_eq!([ends[1][10], ends[1][4]], [-2.0, -0.5]);
    }

    #[test]
    fn every_scene_fills_only_lists_that_have_a_mesh() {
        for scene in SCENES {
            let mut stage = (scene.build)().expect("the scene builds");
            stage.one_tick_of_time();
            stage.refresh();
            stage.read_contacts();
            let mut lists = Lists::default();
            fill(&mut lists, &stage, ALL, [0.0; 3]);
            let meshes = MeshId::FIXED + stage.hulls.len();
            assert_eq!((lists.solid.len(), lists.glass.len()), (meshes, meshes));
            let mut numbers = lists.calls().flat_map(|call| call.copies.as_flattened());
            let finite = numbers.all(|x| x.is_finite());
            assert!(finite, "{}", scene.key);
        }
    }
}
