//! The contact of two polytopes, boxes or hulls (`docs/spec/MATH.md` 6.4 to 6.7): the direction, the
//! two faces that lie at each other, the corners of the polygon they share, or the one point where two
//! edges or corners meet.

use super::LimitHits;
use super::axes::Axis;
use super::clip::{MANY, Made, Outline, Point, Polygon, SLACK, TIPS, V2, between, far2};
use super::closest::Closest;
use super::cores::{Cores, cores_within};
use super::features::{Level, facing_face, leaning_face, nearest};
use super::manifold::{Manifold, Spot, deepest_room};
use super::pair::{Convex, Core, Pair};
use super::reduce::{Candidate, reduce};
use crate::faces::Faces;
use crate::vector::{V3, along, cross, dot, length, negated, scaled, square_to, sub, within};

/// A face is taken unless a pair of edges is better by more than this share of the depth and this
/// length in metres [PROPOSED] (`MATH.md` 6.4). So a box at rest does not change between the two.
const FACE_SHARE: f64 = 0.05;
const FACE_LENGTH: f64 = 1.0e-4;

/// Enough for two boxes, and for most hulls. A small buffer is quicker to make than to use.
const FEW: usize = 16;

/// Two edges that a move by the depth lays on each other to this share of the size of the pair are the way
/// out, and nothing else is looked at.
const EXACT: f64 = 1.0e-9;

/// The two faces, as numbers.
#[derive(Clone, Copy, Debug)]
struct Faced {
    a: usize,
    b: usize,
    /// The reference face, whose normal is nearest to the contact normal, is the one of A.
    by_a: bool,
}

/// The contact of two shapes with faces. Two that are farther apart than `enough` have none.
pub(super) fn solid_contact(
    pair: &Pair,
    faces: [&Faces; 2],
    margin: f64,
    enough: f64,
    hits: &mut LimitHits,
) -> Manifold {
    let solids = Solids { pair, faces };
    match cores_within(pair, enough, hits) {
        Cores::Apart(found) => {
            let normal = scaled(found.from_b, -1.0 / found.distance);
            if found.distance > margin {
                return Manifold::new(normal);
            }
            solids.along(normal, found.distance, margin, Some(&found))
        }
        Cores::Meet(axes) => {
            let least = axes.least();
            let limit = least.depth * (1.0 + FACE_SHARE) + FACE_LENGTH;
            // Two boxes have their least face already. Of the others only the least direction is known.
            let face = match (&pair.a.core, &pair.b.core) {
                (Core::Box(_), Core::Box(_)) => Some(axes.face).filter(|face| face.depth <= limit),
                _ => solids.least_face(least.normal, limit),
            };
            // A face is only as good if the shapes are as deep there as they are along the edges.
            // Beside a face they are not.
            if let Some(face) = face {
                let room = FACE_SHARE * least.depth + FACE_LENGTH;
                if let Some(contact) = solids.on_faces(face.normal, margin, room - least.depth) {
                    return contact;
                }
            }
            solids.along(least.normal, -least.depth, margin, None)
        }
    }
}

struct Solids<'a> {
    pair: &'a Pair<'a>,
    faces: [&'a Faces; 2],
}

impl Solids<'_> {
    /// The least of the axes that are the normals of faces, if it is not above `limit`. `normal` is the
    /// direction in which the two overlap least.
    fn least_face(&self, normal: V3, limit: f64) -> Option<Axis> {
        let pair = self.pair;
        let (a, b, between) = (&pair.a.core, &pair.b.core, &pair.between);
        let deepest = pair.support(normal);
        let in_a = between.place(b.corner(deepest.b));
        let in_b = between.turn_back(sub(a.corner(deepest.a), between.shift));
        let mut least: Option<Axis> = None;
        let mut limit = limit;
        // The overlap along a normal is at least how far this one corner is behind the face, and that
        // is quick to know. Nearly every face is out by that.
        for (f, own) in self.faces[0].normals().iter().enumerate() {
            let reach = a.face_reach(f);
            if reach - dot(*own, in_a) > limit {
                continue;
            }
            let near = between.place(b.corner(b.support(negated(between.turn_back(*own)))));
            let depth = reach - dot(*own, near);
            if depth < limit || depth <= limit && least.is_none() {
                limit = depth;
                least = Some(Axis {
                    normal: *own,
                    depth,
                });
            }
        }
        for (f, own) in self.faces[1].normals().iter().enumerate() {
            let reach = b.face_reach(f);
            if reach - dot(*own, in_b) > limit {
                continue;
            }
            let towards_a = between.turn(*own);
            let far = a.corner(a.support(negated(towards_a)));
            let depth = reach - dot(towards_a, sub(far, between.shift));
            if depth < limit || depth <= limit && least.is_none() {
                limit = depth;
                least = Some(Axis {
                    normal: negated(towards_a),
                    depth,
                });
            }
        }
        least
    }

    /// The contact along a direction in which the shapes are `gap` apart, below zero deep in each
    /// other: the corners of the two faces if one of them belongs to the normal, else one point.
    fn along(&self, normal: V3, gap: f64, margin: f64, found: Option<&Closest>) -> Manifold {
        let room = deepest_room(self.pair.size);
        if let Some(contact) = self.on_faces(normal, margin, gap + room) {
            return contact;
        }
        let mut contact = Manifold::new(normal);
        contact.push(match found {
            Some(found) => self.closest_point(found),
            None => self.edges_across(normal, -gap),
        });
        contact
    }

    /// The corners of the polygon that two faces share along this normal, up to the margin and at most
    /// four. `None` if the normal belongs to no face of the two, or if no corner of the polygon has a
    /// gap of `deep` or less: then this is not where the shapes meet.
    ///
    /// The reference face is the one that leans least from the normal. If it is not where the shapes
    /// meet, the one of the other shape is asked: a hull can have several faces that lean less than a
    /// degree, and the one that leans least of them may not reach the other shape at all.
    fn on_faces(&self, normal: V3, margin: f64, deep: f64) -> Option<Manifold> {
        let into_a = negated(self.pair.between.turn_back(normal));
        let own = leaning_face(&self.pair.a.core, self.faces[0], normal);
        let other = leaning_face(&self.pair.b.core, self.faces[1], into_a);
        let lean = |face: Option<(usize, f64)>| face.map_or(f64::INFINITY, |(_, lean)| lean);
        let a_first = lean(own) <= lean(other);
        for by_a in [a_first, !a_first] {
            let Some((reference, _)) = (if by_a { own } else { other }) else {
                continue;
            };
            let faced = if by_a {
                Faced {
                    a: reference,
                    b: facing_face(&self.pair.b.core, self.faces[1], into_a),
                    by_a,
                }
            } else {
                Faced {
                    a: facing_face(&self.pair.a.core, self.faces[0], normal),
                    b: reference,
                    by_a,
                }
            };
            let contact = self.between_faces(normal, faced, margin, deep);
            if contact.is_some() {
                return contact;
            }
        }
        None
    }

    /// The same for two faces that are known. The depth is asked of all corners of the polygon: the
    /// four that are kept may leave out the deepest one for another that is nearly as deep.
    fn between_faces(&self, normal: V3, faced: Faced, margin: f64, deep: f64) -> Option<Manifold> {
        let count = self.faces[0].sides(faced.a).len() + self.faces[1].sides(faced.b).len();
        if count + TIPS <= FEW {
            self.shared::<FEW>(normal, faced, margin, deep)
        } else {
            self.shared::<MANY>(normal, faced, margin, deep)
        }
    }

    fn shared<const N: usize>(
        &self,
        normal: V3,
        faced: Faced,
        margin: f64,
        deep: f64,
    ) -> Option<Manifold> {
        let u = square_to(normal)?;
        let axes = [u, cross(normal, u), normal];
        let seen_a: Seen<N> = Seen::new(self.pair, axes, true, faced.a, self.faces[0]);
        let seen_b: Seen<N> = Seen::new(self.pair, axes, false, faced.b, self.faces[1]);
        let (reference, incident) = if faced.by_a {
            (&seen_a, &seen_b)
        } else {
            (&seen_b, &seen_a)
        };
        if reference.outline.is_one_place() || incident.outline.is_one_place() {
            return None;
        }
        let polygon = Polygon::new(&reference.outline, &incident.outline);

        let mut candidates = [Candidate {
            at: [0.0; 2],
            gap: 0.0,
            id: 0,
            made: Made::Incident(0),
        }; N];
        let mut count = 0;
        for point in polygon.points(&reference.outline, &incident.outline, faced.by_a) {
            let Point { at, made, .. } = point;
            let (on_reference, on_incident) = match made {
                Made::Reference(k) => (
                    reference.height_of(k),
                    incident.height_at(point.on_incident),
                ),
                Made::Incident(k) => (reference.height_at(at), incident.height_of(k)),
                Made::Crossing {
                    incident: i,
                    reference: r,
                } => (reference.height_on(r, at), incident.height_on(i, at)),
            };
            let gap = if faced.by_a {
                on_incident - on_reference
            } else {
                on_reference - on_incident
            };
            // Not for a face that is upright, where a height can be no number.
            if gap <= margin {
                let id = name(made, reference, incident, faced.by_a);
                let new = Candidate { at, gap, id, made };
                count = add_place(&mut candidates, count, new);
            }
        }
        if !candidates[..count].iter().any(|p| p.gap <= deep) {
            return None;
        }
        let mut contact = Manifold::new(normal);
        for &place in reduce(&candidates[..count]).places() {
            contact.push(self.spot(normal, &candidates[place], reference, incident, faced.by_a));
        }
        contact.sort();
        Some(contact)
    }

    /// The two places of a point. One of them is a corner or a place on an edge, and the other is
    /// opposite, by the gap along the normal.
    fn spot<const N: usize>(
        &self,
        normal: V3,
        candidate: &Candidate,
        reference: &Seen<N>,
        incident: &Seen<N>,
        by_a: bool,
    ) -> Spot {
        let between = &self.pair.between;
        let gap = candidate.gap;
        let (own, of_a) = match candidate.made {
            Made::Reference(k) => (reference.corner(k), by_a),
            Made::Incident(k) => (incident.corner(k), !by_a),
            Made::Crossing { reference: r, .. } => (reference.place_on(r, candidate.at), by_a),
        };
        let (on_a, on_b) = if of_a {
            let opposite = along(own, normal, gap);
            (own, between.turn_back(sub(opposite, between.shift)))
        } else {
            (along(between.place(own), normal, -gap), own)
        };
        Spot {
            on_a,
            on_b,
            gap,
            id: candidate.id,
        }
    }

    /// The closest pair of points of two shapes that are apart, by the corners that make it.
    fn closest_point(&self, found: &Closest) -> Spot {
        let corners = &found.corners[..usize::from(found.corner_count)];
        let two = |shape: usize| {
            let first = corners[0][shape];
            let other = corners.iter().map(|c| c[shape]).find(|c| *c != first);
            (first, other)
        };
        let id = match (two(0), two(1)) {
            ((corner, None), _) => corner_of_a(corner),
            (_, (corner, None)) => corner_of_b(corner),
            ((a, Some(b)), (c, Some(d))) => crossing_of([a, b], [c, d]),
        };
        Spot {
            on_a: found.on_a,
            on_b: found.on_b,
            gap: found.distance,
            id,
        }
    }

    /// Where the two edges that are the way out cross: of the edges that are outermost along the normal
    /// the two that a move by the depth lays on each other, at their closest points. Where there are none,
    /// a corner.
    fn edges_across(&self, normal: V3, depth: f64) -> Spot {
        let Pair { a, b, between, .. } = self.pair;
        let into_a = negated(between.turn_back(normal));
        let level_a = Level::new(&a.core, normal, a.reach);
        let level_b = Level::new(&b.core, into_a, b.reach);
        let mut best: Option<(f64, Spot)> = None;
        for edge_b in self.faces[1].edges() {
            if !level_b.holds(edge_b.ends) {
                continue;
            }
            let placed = edge_b.ends.map(|k| between.place(b.core.corner(k)));
            for edge_a in self.faces[0].edges() {
                if !level_a.holds(edge_a.ends) {
                    continue;
                }
                let ends_a = edge_a.ends.map(|k| a.core.corner(k));
                // From the edge of A to that of B it is the depth, against the normal. The nearest two are
                // not always the ones: on a side that is very thin the edge at the back is level too, and
                // it is nearer.
                let near = nearest(ends_a, placed);
                let off = length(along(sub(near.on_second, near.on_first), normal, depth));
                if best.as_ref().is_none_or(|(least, _)| off < *least) {
                    let spot = Spot {
                        on_a: near.on_first,
                        on_b: between.turn_back(sub(near.on_second, between.shift)),
                        gap: -depth,
                        id: crossing_of(edge_a.ends, edge_b.ends),
                    };
                    best = Some((off, spot));
                }
            }
        }
        if let Some((off, spot)) = best
            && off <= EXACT * self.pair.size
        {
            return spot;
        }
        // No two edges are the way out. Then it is a corner, of a shape so small or so thin that its face
        // is no polygon, and the point is opposite it on the other shape.
        let (corner_a, corner_b) = (a.core.support(normal), b.core.support(into_a));
        let (in_a, in_b) = (a.core.corner(corner_a), b.core.corner(corner_b));
        let above_b = along(between.place(in_b), normal, depth);
        let below_a = between.turn_back(sub(along(in_a, normal, -depth), between.shift));
        let of_corners = [
            (above_b, in_b, corner_of_b(corner_b)),
            (in_a, below_a, corner_of_a(corner_a)),
        ];
        let off_a = a.core.off_the_surface(above_b);
        let off_b = b.core.off_the_surface(below_a);
        let (off, (on_a, on_b, id)) = if off_a <= off_b {
            (off_a, of_corners[0])
        } else {
            (off_b, of_corners[1])
        };
        match best {
            Some((least, spot)) if least <= off => spot,
            _ => Spot {
                on_a,
                on_b,
                gap: -depth,
                id,
            },
        }
    }
}

/// Puts a point behind the others, unless there is one at the same place already or one with the same
/// name. Of two at one place the lower name stays: a corner of A before a corner of B, and a corner
/// before a crossing. Gives the new number of points.
fn add_place(points: &mut [Candidate], count: usize, new: Candidate) -> usize {
    for old in points[..count].iter_mut() {
        if old.id == new.id || far2(old.at, new.at) <= SLACK * SLACK {
            if new.id < old.id {
                *old = new;
            }
            return count;
        }
    }
    points[count] = new;
    count + 1
}

/// The kinds of names (`MATH.md` 6.7), in the bits above those of four corners with six bits each.
const OF_B: u32 = 1 << 24;
const CROSSING: u32 = 2 << 24;

fn corner_of_a(corner: u8) -> u32 {
    u32::from(corner)
}

fn corner_of_b(corner: u8) -> u32 {
    OF_B | u32::from(corner)
}

fn crossing_of(a: [u8; 2], b: [u8; 2]) -> u32 {
    let edge = |[p, q]: [u8; 2]| {
        let (low, high) = if p < q { (p, q) } else { (q, p) };
        u32::from(low) << 6 | u32::from(high)
    };
    CROSSING | edge(a) << 12 | edge(b)
}

fn name<const N: usize>(made: Made, reference: &Seen<N>, incident: &Seen<N>, by_a: bool) -> u32 {
    let corner = |of_a: bool, corner: u8| {
        if of_a {
            corner_of_a(corner)
        } else {
            corner_of_b(corner)
        }
    };
    match made {
        Made::Reference(k) => corner(by_a, reference.index(k)),
        Made::Incident(k) => corner(!by_a, incident.index(k)),
        Made::Crossing {
            incident: i,
            reference: r,
        } => {
            let (i, r) = (incident.edge(i), reference.edge(r));
            if by_a {
                crossing_of(r, i)
            } else {
                crossing_of(i, r)
            }
        }
    }
}

/// The number in its shape of corner `k` of a face as it is seen: a face of B is seen from behind.
fn index_of(sides: &[u8], of_a: bool, k: usize) -> u8 {
    sides[if of_a { k } else { sides.len() - 1 - k }]
}

/// A face as it is seen along the contact normal.
struct Seen<'a, const N: usize> {
    shape: &'a Convex<'a>,
    /// Its corners, counter-clockwise if the shape is A. A face of B is seen from behind.
    sides: &'a [u8],
    of_a: bool,
    /// The height of the face over a place: a number, and how much each of the two directions adds.
    plane: V3,
    /// Where its corners are along the two directions, and how high each is along the normal.
    outline: Outline<N>,
    heights: [f64; N],
}

impl<'a, const N: usize> Seen<'a, N> {
    /// `axes`: two directions in the plane and the contact normal, in the axes of A.
    fn new(
        pair: &'a Pair<'a>,
        axes: [V3; 3],
        of_a: bool,
        face: usize,
        faces: &'a Faces,
    ) -> Seen<'a, N> {
        // The three in the frame of the shape, and where its origin is along them.
        let (shape, own, origin) = if of_a {
            (&pair.a, axes, [0.0; 3])
        } else {
            let shift = pair.between.shift;
            (
                &pair.b,
                axes.map(|axis| pair.between.turn_back(axis)),
                axes.map(|axis| dot(shift, axis)),
            )
        };
        let sides = faces.sides(face);
        let normal = faces.normals()[face];
        // `n . x = reach` for the points of the face, with `x` taken apart along the three axes.
        let parts = own.map(|axis| dot(normal, axis));
        let reach = shape.core.face_reach(face) + dot(parts, origin);
        let plane = [reach / parts[2], -parts[0] / parts[2], -parts[1] / parts[2]];
        let mut heights = [0.0; N];
        let corners = heights.iter_mut().enumerate().take(sides.len());
        let outline = Outline::new(corners.map(|(k, height)| {
            let corner = shape.core.corner(index_of(sides, of_a, k));
            *height = dot(corner, own[2]) + origin[2];
            [
                dot(corner, own[0]) + origin[0],
                dot(corner, own[1]) + origin[1],
            ]
        }));
        Seen {
            shape,
            sides,
            of_a,
            plane,
            outline,
            heights,
        }
    }

    /// The number of a corner of the outline in its shape.
    fn index(&self, k: u8) -> u8 {
        index_of(self.sides, self.of_a, k.into())
    }

    fn next(&self, k: u8) -> u8 {
        self.outline.next(usize::from(k)) as u8
    }

    fn edge(&self, side: u8) -> [u8; 2] {
        [self.index(side), self.index(self.next(side))]
    }

    /// In the frame of the shape.
    fn corner(&self, k: u8) -> V3 {
        self.shape.core.corner(self.index(k))
    }

    fn height_of(&self, k: u8) -> f64 {
        self.heights[usize::from(k)]
    }

    fn height_at(&self, at: V2) -> f64 {
        self.plane[0] + self.plane[1] * at[0] + self.plane[2] * at[1]
    }

    /// How far along a side a place of it is. One next to an end of the side is that end.
    fn part(&self, side: u8, at: V2) -> f64 {
        let corners = self.outline.corners();
        let (p, q) = (
            corners[usize::from(side)],
            corners[usize::from(self.next(side))],
        );
        let along = [q[0] - p[0], q[1] - p[1]];
        let part = ((at[0] - p[0]) * along[0] + (at[1] - p[1]) * along[1]) / far2(p, q);
        within(part, 0.0, 1.0)
    }

    fn height_on(&self, side: u8, at: V2) -> f64 {
        let ends = [self.height_of(side), self.height_of(self.next(side))];
        between([ends[0], 0.0], [ends[1], 0.0], self.part(side, at))[0]
    }

    /// In the frame of the shape.
    fn place_on(&self, side: u8, at: V2) -> V3 {
        let (p, q) = (self.corner(side), self.corner(self.next(side)));
        along(p, sub(q, p), self.part(side, at))
    }
}

#[cfg(test)]
mod tests;
