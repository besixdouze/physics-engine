//! Calls into the engine for the Phase 6 tests, and nothing else: it turns a pair of the oracles'
//! shapes into the engine's, and the engine's answers into `f64` in world axes. It computes no
//! expected value.

use super::shapes::{Kind, Placed, Shape};
use crate::p03::num::*;
use phys_collision::{
    Contact, Distance, Frame, Geometry, HullAsset, LimitHits, Penetration, Posed,
};
use phys_math::{Quat, Vec3};
use std::borrow::Cow;

pub fn vec3(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0], v[1], v[2])
}

pub fn v3(v: Vec3) -> V3 {
    v3_of([v.x, v.y, v.z])
}

/// Two shapes as the engine takes them, with the table that holds their hulls.
pub struct Pair<'h> {
    pub a: Posed,
    pub b: Posed,
    pub hulls: Cow<'h, [HullAsset]>,
}

fn build(shape: &Shape) -> HullAsset {
    let points: Vec<Vec3> = shape.points.iter().map(|q| vec3(*q)).collect();
    HullAsset::build(&points).expect("the generator makes valid hulls")
}

/// Hulls built once for many pairs: building one takes much longer than testing a pair.
pub struct Table {
    shapes: Vec<Shape>,
    hulls: Vec<HullAsset>,
}

impl Table {
    pub fn new<'s>(shapes: impl Iterator<Item = &'s Shape>) -> Table {
        let shapes: Vec<Shape> = shapes.filter(|s| s.kind == Kind::Hull).cloned().collect();
        let hulls = shapes.iter().map(build).collect();
        Table { shapes, hulls }
    }

    /// A pair whose hulls are shapes of this table, or copies of them.
    pub fn pair(&self, a: &Placed, b: &Placed) -> Pair<'_> {
        let slot = |own: &Shape| {
            let same = |s: &Shape| match (s.poly(), own.poly()) {
                (Some(s), Some(own)) => std::ptr::eq(s, own),
                _ => false,
            };
            let slot = self.shapes.iter().position(same);
            slot.expect("the hull is in the table") as u32
        };
        Pair {
            a: posed(a, slot),
            b: posed(b, slot),
            hulls: Cow::Borrowed(&self.hulls),
        }
    }
}

fn posed(p: &Placed, slot: impl FnOnce(&Shape) -> u32) -> Posed {
    let s = p.shape.size;
    let geometry = match p.shape.kind {
        Kind::Sphere => Geometry::Sphere { radius: s[0] },
        Kind::Box => Geometry::Box {
            half_extents: vec3(s),
        },
        Kind::Capsule => Geometry::Capsule {
            half_height: s[0],
            radius: s[1],
        },
        Kind::Hull => Geometry::Hull {
            slot: slot(&p.shape),
        },
    };
    let [x, y, z, w] = p.rot32;
    Posed {
        geometry,
        frame: Frame::new(vec3(p.pos32), Quat { x, y, z, w }),
    }
}

impl Pair<'_> {
    pub fn new(a: &Placed, b: &Placed) -> Pair<'static> {
        let mut hulls = Vec::new();
        let mut slot = |shape: &Shape| {
            hulls.push(build(shape));
            hulls.len() as u32 - 1
        };
        Pair {
            a: posed(a, &mut slot),
            b: posed(b, &mut slot),
            hulls: Cow::Owned(hulls),
        }
    }

    pub fn distance(&self, hits: &mut LimitHits) -> Distance {
        phys_collision::distance(&self.a, &self.b, &self.hulls, hits).expect("the hulls are there")
    }

    pub fn penetration(&self, hits: &mut LimitHits) -> Option<Penetration> {
        phys_collision::penetration(&self.a, &self.b, &self.hulls, hits)
            .expect("the hulls are there")
    }

    pub fn contact(&self, margin: f64, hits: &mut LimitHits) -> Contact {
        phys_collision::contact(&self.a, &self.b, margin, &self.hulls, hits)
            .expect("the hulls are there")
    }

    pub fn cast(&self, motion: [f32; 3], hits: &mut LimitHits) -> phys_collision::Cast {
        phys_collision::cast(&self.a, vec3(motion), &self.b, &self.hulls, hits)
            .expect("the hulls are there")
    }
}

/// A contact point with both of its places in world axes.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub on_a: V3,
    pub on_b: V3,
    pub separation: f64,
    pub feature: u32,
}

/// The points a contact has, in the world. Panics if it says it has more than four.
pub fn points(contact: &Contact, a: &Placed, b: &Placed) -> Vec<Point> {
    let count = contact.count as usize;
    assert!(count <= 4, "a contact with {count} points");
    contact.points[..count]
        .iter()
        .map(|p| Point {
            on_a: a.to_world(v3(p.on_a)),
            on_b: b.to_world(v3(p.on_b)),
            separation: f64::from(p.separation),
            feature: p.feature,
        })
        .collect()
}
