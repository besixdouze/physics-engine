//! A shape that is cast along an arrow, and what it meets first (scene S12).
//!
//! `World` has no shape cast yet (`docs/spec/ARCHITECTURE.md` 6: it comes later), so this asks
//! `phys_collision::cast` about every shape the viewer made and takes the first touch. A host would
//! do the same today. The arithmetic is the engine's; here is only the loop.

use super::{Stage, Thing};
use phys_collision::{
    Cast, CastStatus, Frame, Geometry, HullAsset, LimitHits, Posed, SPECULATIVE_MARGIN, cast,
    contact,
};
use phys_world::{Quat, ShapeHandle, ShapeKind, Vec3, World};

/// How far one press of an arrow key moves the start, metres.
const PRESS: f32 = 0.05;
/// The casts of the row are this far apart, and so many to each side of the middle.
pub const ROW_STEP: f32 = 0.05;
pub const ROW_HALF: i32 = 40;

pub struct Caster {
    /// The shapes the button goes through; the number of the variant says which one it is.
    pub kinds: &'static [ShapeKind],
    pub rotation: Quat,
    /// The tail of the arrow: where the middle of the shape starts.
    pub from: Vec3,
    pub motion: Vec3,
    /// What the shape meets first on its way.
    pub found: Option<Touch>,
    /// Where the middle of the shape is when it meets something, for a row of starts above and below
    /// each other. A start that meets nothing has no place here.
    pub row: Vec<Vec3>,
    /// Why there is no answer.
    pub error: Option<String>,
}

/// The first touch of a cast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub shape: ShapeHandle,
    /// Metres along the arrow.
    pub distance: f32,
    /// Where the middle of the moving shape is then.
    pub at: Vec3,
    /// From the moving shape to the other one.
    pub normal: Vec3,
    /// Where the two touch: the deepest contact point there, on the other shape.
    pub point: Option<Vec3>,
}

/// The same shape in the words of `phys_collision`. The scenes number their hulls from 1, in the
/// order of `Stage::hulls`.
fn geometry(kind: &ShapeKind) -> Geometry {
    match *kind {
        ShapeKind::Sphere { radius } => Geometry::Sphere { radius },
        ShapeKind::Box { half_extents } => Geometry::Box { half_extents },
        ShapeKind::Capsule {
            half_height,
            radius,
        } => Geometry::Capsule {
            half_height,
            radius,
        },
        ShapeKind::Hull { asset } => Geometry::Hull {
            slot: asset as u32 - 1,
        },
    }
}

/// Where a shape of the world is.
fn posed(world: &World, thing: &Thing) -> Option<Posed> {
    let state = world.body_state(thing.body).ok()?;
    let at = thing.desc.local_position;
    let body = Frame::new(state.position, state.rotation);
    Some(Posed {
        geometry: geometry(&thing.desc.kind),
        frame: body.place([at.x, at.y, at.z].map(f64::from), thing.desc.local_rotation),
    })
}

struct Still<'a> {
    shapes: Vec<(ShapeHandle, Posed)>,
    hulls: &'a [HullAsset],
}

impl Still<'_> {
    /// The first of all touches; of two at the same time that of the lower shape index.
    fn first(&self, moving: &Posed, motion: Vec3) -> Result<Option<(usize, Cast)>, String> {
        let mut first: Option<(usize, Cast)> = None;
        for (at, (_, shape)) in self.shapes.iter().enumerate() {
            let found = cast(moving, motion, shape, self.hulls, &mut LimitHits::default())
                .map_err(|why| format!("the cast was refused: {why:?}"))?;
            match found.status {
                CastStatus::Miss => {}
                CastStatus::Hit => {
                    if first.is_none_or(|(_, before)| found.fraction < before.fraction) {
                        first = Some((at, found));
                    }
                }
                CastStatus::IterationLimit => {
                    return Err("a cast stopped at its limit: what is after it is not known".into());
                }
            }
        }
        Ok(first)
    }
}

impl Caster {
    pub fn new(kinds: &'static [ShapeKind], rotation: Quat, from: Vec3, motion: Vec3) -> Caster {
        Caster {
            kinds,
            rotation,
            from,
            motion,
            found: None,
            row: Vec::new(),
            error: None,
        }
    }

    /// The shape that is cast in this variant of the scene.
    pub fn kind(&self, variant: u32) -> &'static ShapeKind {
        &self.kinds[variant as usize % self.kinds.len()]
    }

    fn ask(&mut self, stage: &Stage) {
        (self.found, self.row, self.error) = match self.answers(stage) {
            Ok((found, row)) => (found, row, None),
            Err(why) => (None, Vec::new(), Some(why)),
        };
    }

    fn answers(&self, stage: &Stage) -> Result<(Option<Touch>, Vec<Vec3>), String> {
        let shape = |thing: &Thing| Some((thing.shape, posed(&stage.world, thing)?));
        let mut still = Still {
            shapes: stage.things.iter().filter_map(shape).collect(),
            hulls: &stage.hulls,
        };
        still.shapes.sort_by_key(|(shape, _)| shape.index());
        let at = |position: Vec3| Posed {
            geometry: geometry(self.kind(stage.variant.number)),
            frame: Frame::new(position, self.rotation),
        };
        let mut touch = None;
        if let Some((which, found)) = still.first(&at(self.from), self.motion)? {
            let (shape, other) = &still.shapes[which];
            let place = self.from + self.motion.scale(found.fraction);
            let mut limits = LimitHits::default();
            let there = contact(
                &at(place),
                other,
                SPECULATIVE_MARGIN,
                still.hulls,
                &mut limits,
            )
            .map_err(|why| format!("the contact was refused: {why:?}"))?;
            let points = &there.points[..there.count as usize];
            let deepest = points
                .iter()
                .min_by(|a, b| a.separation.total_cmp(&b.separation));
            touch = Some(Touch {
                shape: *shape,
                distance: self.motion.length() * found.fraction,
                at: place,
                normal: found.normal,
                point: deepest.map(|point| {
                    let on_b = [point.on_b.x, point.on_b.y, point.on_b.z].map(f64::from);
                    super::narrow(other.frame.to_world(on_b))
                }),
            });
        }
        let mut row = Vec::new();
        for step in -ROW_HALF..=ROW_HALF {
            let from = Vec3::new(self.from.x, step as f32 * ROW_STEP, self.from.z);
            if let Some((_, found)) = still.first(&at(from), self.motion)? {
                row.push(from + self.motion.scale(found.fraction));
            }
        }
        Ok((touch, row))
    }
}

impl Stage {
    /// Asks the caster again: the world, the shape or the arrow may be others now.
    pub(super) fn cast_again(&mut self) {
        if let Some(mut caster) = self.caster.take() {
            caster.ask(self);
            self.caster = Some(caster);
        }
    }

    /// Moves the arrow by so many presses to the right and up.
    pub fn move_arrow(&mut self, right: f32, up: f32) {
        match &mut self.caster {
            Some(caster) => {
                caster.from = caster.from + Vec3::new(right * PRESS, up * PRESS, 0.0);
            }
            None => self.message = "nothing is cast in this scene".into(),
        }
    }
}
