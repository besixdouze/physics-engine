//! AT-06-02 (gate item G6.2; `docs/spec/ACCEPTANCE.md`, Phase 6): the contact points of boxes and
//! hulls that lie face on face, edge on face and edge on edge, and of faces that lean against each
//! other; and whether a point keeps its ID when the pair moves a little.
//!
//! The functions are called directly; nothing is stepped.

#[path = "support/p03.rs"]
mod p03;
#[path = "support/p06.rs"]
mod p06;

use p03::num::*;
use p03::rng::{Draw, Rng, seeds};
use p06::distance::{gap as distance, segments, surface};
use p06::engine::{Pair, Point, points, v3};
use p06::on_all_processors;
use p06::overlap::{angle, overlap};
use p06::region::{Region, hull_area, outside, region, to_surface};
use p06::shapes::*;
use phys_collision::{LimitHits, SPECULATIVE_MARGIN};

/// AT-06-02: "convex hull covers at least 90% of the true contact polygon's area".
///
/// **Where four points can.** "Reason: four points cannot cover every polygon exactly", says
/// ACCEPTANCE.md, but for many polygons they cannot cover 90% either: at most 0.667 of a regular
/// hexagon, 0.707 of a regular octagon (`at_06_02_four_points_cannot_cover_every_polygon`). For
/// those the 90% is of the most that four corners can cover, one of them as deep as any. The test
/// prints how many they are (docs/phases/phase-06/PLAN.md, "Unclear").
const COVER: f64 = 0.90;
/// AT-06-02: "every point is within 1e-4 m of both surfaces' contact region". Reason: `f32`
/// rounding at these sizes.
const POINT: f64 = 1.0e-4;
/// AT-06-02: "the same feature IDs come back for at least 95% of the points". Reason: an ID may
/// change when a clip edge is crossed.
const COME_BACK: f64 = 0.95;
/// AT-06-02: "the pair is moved by less than 1 mm and 0.1 degree".
const SMALL_SHIFT: f64 = 1.0e-3;
const SMALL_TURN: f64 = 0.1 * std::f64::consts::PI / 180.0;
/// A region thinner than this is not used: `POINT` would be a large part of it.
const THINNEST: f64 = 2.0e-3;
/// `docs/spec/MATH.md` 6.4: a face is taken unless an edge direction is better by more than this.
/// The pairs that lie edge on edge are clear of it.
const FACE_SHARE: f64 = 0.05;
const FACE_LENGTH: f64 = 1.0e-4;

/// Pairs for each seed, each pair of kinds and each way of lying.
const EACH: usize = 1_000;

/// Both orders of a box and a hull: a function that has one piece of code for each can be right in
/// one of them only.
const KIND_PAIRS: [(Kind, Kind); 4] = [
    (Kind::Box, Kind::Box),
    (Kind::Box, Kind::Hull),
    (Kind::Hull, Kind::Hull),
    (Kind::Hull, Kind::Box),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    FaceOnFace,
    EdgeOnFace,
    EdgeOnEdge,
}

const LIES: [Lie; 3] = [Lie::FaceOnFace, Lie::EdgeOnFace, Lie::EdgeOnEdge];

/// Where two shapes touch, as the generator laid them and the oracle confirmed it.
struct Laid {
    a: Placed,
    b: Placed,
    /// From the first shape to the second.
    normal: V3,
    /// The gap along it; below zero, the depth.
    gap: f64,
    place: Place,
}

enum Place {
    /// The two faces.
    Faces(usize, usize),
    /// The part of the second shape's edge that is over the first one's face.
    Edge(V3, V3),
    /// Where the two edges cross, on the first and on the second.
    Crossing(V3, V3),
}

/// A turn that brings the direction `own` of a shape onto `target` (world), and then any turn about
/// it.
fn lay(rng: &mut Rng, own: V3, target: V3) -> Q4 {
    let spin = qexp(scale(target, rng.range(0.0, std::f64::consts::TAU)));
    qmul(spin, onto(own, target))
}

/// A point of a face: its corners with random weights.
fn inside(rng: &mut Rng, poly: &Poly, face: usize) -> V3 {
    let corners = &poly.faces[face].corners;
    let weights: Vec<f64> = corners.iter().map(|_| rng.unit()).collect();
    let sum: f64 = weights.iter().sum();
    corners.iter().zip(&weights).fold([0.0; 3], |p, (i, w)| {
        add(p, scale(poly.corners[*i], w / sum))
    })
}

/// A direction in which an edge is the outermost part of its shape, at least 10 degrees from the
/// normals of both its faces, and the direction of the edge. `None` for an edge too blunt for it:
/// what lies on such an edge nearly lies on a face.
fn out_of_edge(rng: &mut Rng, poly: &Poly, edge: usize) -> Option<(V3, V3)> {
    let [u, v] = poly.edges[edge];
    let along = unit(sub(poly.corners[v], poly.corners[u]));
    let normals: Vec<V3> = poly
        .faces
        .iter()
        .filter(|f| f.corners.contains(&u) && f.corners.contains(&v))
        .map(|f| f.normal)
        .collect();
    let half = angle(normals[0], normals[1]) / 2.0;
    let room = half - 10.0f64.to_radians();
    if room <= 0.0 {
        return None;
    }
    let turn = qexp(scale(along, rng.range(-room, room)));
    Some((qrot(turn, unit(add(normals[0], normals[1]))), along))
}

/// How deep, or how far apart: half of the pairs overlap by up to 2% of the smaller shape, and at
/// most 5 mm; the others are up to 5 mm apart, well inside the margin.
fn gap_of(rng: &mut Rng, least: f64, may_be_apart: bool) -> f64 {
    if may_be_apart && rng.int(0, 1) == 0 {
        rng.range(0.0, 5.0e-3)
    } else {
        -rng.log_range(1.0e-5, (0.02 * least).min(5.0e-3))
    }
}

/// Whether no other face of the shape leans by less than 5 degrees from this one. A hull with many
/// corners can have such neighbours, and what lies on one face then lies on the next one too.
fn alone(poly: &Poly, face: usize) -> bool {
    let own = poly.faces[face].normal;
    let others = poly.faces.iter().enumerate().filter(|(k, _)| *k != face);
    others
        .map(|(_, f)| angle(f.normal, own))
        .all(|off| off > 5.0f64.to_radians())
}

/// Whether every other face of both shapes would need a clearly longer move than the laid one: a
/// hull can have a face beside it that is nearly as good an answer.
fn clear(a: &Placed, b: &Placed, gap: f64, laid: [Option<usize>; 2]) -> bool {
    let room = 2.0 * (FACE_SHARE * gap.abs() + FACE_LENGTH);
    [(a, 1.0, laid[0]), (b, -1.0, laid[1])]
        .into_iter()
        .all(|(shape, sign, own)| {
            let faces = shape.shape.poly().map_or(&[][..], |poly| &poly.faces);
            faces.iter().enumerate().all(|(k, face)| {
                let n = scale(mat_vec(shape.rot, face.normal), sign);
                Some(k) == own || overlap_along(a, b, n) > -gap + room
            })
        })
}

/// Moves the second shape so that `on_b`, a point of it, is at `gap` from `on_a` along `normal`.
fn put(shape: &Shape, rot: Q4, on_b: V3, on_a: V3, normal: V3, gap: f64) -> Placed {
    let at_home = Placed::new(shape.clone(), [0.0; 3], rot);
    let to = sub(add(on_a, scale(normal, gap)), at_home.to_world(on_b));
    Placed::new(shape.clone(), to, rot)
}

/// One try to lay two random shapes as asked. `None` where they do not touch that way: the oracle
/// finds a shorter way out, or the region is too thin.
fn laid(rng: &mut Rng, kinds: (Kind, Kind), lie: Lie, index: usize) -> Option<Laid> {
    let mut draw = Draw::new(rng, index);
    let sizes = [
        draw.log_range(SMALLEST, LARGEST),
        draw.log_range(SMALLEST, LARGEST),
    ];
    let form = [
        Form::Plain,
        Form::Plain,
        Form::Plain,
        Form::Needle,
        Form::Plate,
    ][index % 5];
    let least = sizes[0].min(sizes[1]);
    let a = shape_of(rng, kinds.0, sizes[0], form);
    let b = shape_of(rng, kinds.1, sizes[1], form);
    let place = [
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    ];
    let turn = rng.quat();
    let a = Placed::new(a, place, turn);
    let (pa, pb) = (a.shape.poly()?.clone(), b.poly()?.clone());
    let any = |rng: &mut Rng, n: usize| rng.int(0, n as i64 - 1) as usize;
    if lie == Lie::EdgeOnEdge {
        let (ea, eb) = (any(rng, pa.edges.len()), any(rng, pb.edges.len()));
        let ((out_a, _), (out_b, _)) = (out_of_edge(rng, &pa, ea)?, out_of_edge(rng, &pb, eb)?);
        let normal = mat_vec(a.rot, out_a);
        let rot = lay(rng, out_b, scale(normal, -1.0));
        let on = |poly: &Poly, edge: usize, t: f64| {
            let [u, v] = poly.edges[edge];
            add(
                poly.corners[u],
                scale(sub(poly.corners[v], poly.corners[u]), t),
            )
        };
        let (s, t) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
        let gap = gap_of(rng, least, false);
        let b = put(
            &b,
            rot,
            on(&pb, eb, t),
            a.to_world(on(&pa, ea, s)),
            normal,
            gap,
        );
        // The way out must be along the common normal of the two edges, with every face clearly
        // worse; and they must cross at a clear angle.
        let o = overlap(&a, &b)?;
        let ends = |p: &Placed, poly: &Poly, edge: usize| {
            poly.edges[edge].map(|i| p.to_world(poly.corners[i]))
        };
        let ([u, v], [p, q]) = (ends(&a, &pa, ea), ends(&b, &pb, eb));
        let across = cross(unit(sub(v, u)), unit(sub(q, p)));
        if norm(across) < 0.2 || !o.unique {
            return None;
        }
        let n = unit(across);
        let n = if dot(n, o.normals[0]) < 0.0 {
            scale(n, -1.0)
        } else {
            n
        };
        if angle(n, o.normals[0]) > 1e-6 || !clear(&a, &b, -o.depth, [None, None]) {
            return None;
        }
        let (x, y) = segments(u, v, p, q);
        return Some(Laid {
            normal: n,
            gap: -o.depth,
            place: Place::Crossing(x, y),
            a,
            b,
        });
    }
    let fa = any(rng, pa.faces.len());
    if !alone(&pa, fa) {
        return None;
    }
    let normal = mat_vec(a.rot, pa.faces[fa].normal);
    let on_a = inside(rng, &pa, fa);
    let on_a = a.to_world(on_a);
    let gap = gap_of(rng, least, true);
    let (b, place) = if lie == Lie::FaceOnFace {
        let fb = any(rng, pb.faces.len());
        if !alone(&pb, fb) {
            return None;
        }
        // Half of them lie flat to rounding; the others lean by less than 0.06 degrees.
        let lean = if rng.int(0, 1) == 0 {
            0.0
        } else {
            rng.log_range(1e-6, 1e-3)
        };
        let lean = qexp(scale(rng.unit_vec(), lean));
        let rot = qmul(lean, lay(rng, pb.faces[fb].normal, scale(normal, -1.0)));
        let on_b = inside(rng, &pb, fb);
        let first = put(&b, rot, on_b, on_a, normal, gap);
        let now = -overlap_along(&a, &first, normal);
        let b = Placed::new(b, add(first.pos, scale(normal, gap - now)), rot);
        (b, Place::Faces(fa, fb))
    } else {
        let eb = any(rng, pb.edges.len());
        let (out, _) = out_of_edge(rng, &pb, eb)?;
        let rot = lay(rng, out, scale(normal, -1.0));
        let [u, v] = pb.edges[eb].map(|i| pb.corners[i]);
        let on_b = add(u, scale(sub(v, u), rng.unit()));
        let b = put(&b, rot, on_b, on_a, normal, gap);
        // The edge, cut off at the borders of the face.
        let (p, q) = (b.to_world(u), b.to_world(v));
        let (mut from, mut to) = (0.0f64, 1.0f64);
        let border = &pa.faces[fa].corners;
        for (k, i) in border.iter().enumerate() {
            let c = a.to_world(pa.corners[*i]);
            let d = a.to_world(pa.corners[border[(k + 1) % border.len()]]);
            let side = cross(sub(d, c), normal);
            let (hp, hq) = (dot(side, sub(p, c)), dot(side, sub(q, c)));
            if hp > 0.0 && hq > 0.0 {
                return None;
            }
            if hp > 0.0 {
                from = from.max(hp / (hp - hq));
            } else if hq > 0.0 {
                to = to.min(hp / (hp - hq));
            }
        }
        let at = |t: f64| add(p, scale(sub(q, p), t));
        if (to - from) * norm(sub(q, p)) < THINNEST {
            return None;
        }
        (b, Place::Edge(at(from), at(to)))
    };
    let own = match place {
        Place::Faces(fa, fb) => [Some(fa), Some(fb)],
        _ => [Some(fa), None],
    };
    lie_so(&a, &b, normal, gap, own).then_some(Laid {
        a,
        b,
        normal,
        gap,
        place,
    })
}

/// Whether the way out is along `normal`, and no other face is nearly as good.
fn lie_so(a: &Placed, b: &Placed, normal: V3, gap: f64, own: [Option<usize>; 2]) -> bool {
    if !clear(a, b, gap, own) {
        return false;
    }
    // Not beside each other, where they would be apart or farther apart than the gap, and another
    // direction would be the least.
    match overlap(a, b) {
        Some(o) => o.normals.iter().all(|n| angle(*n, normal) <= 2.0e-3),
        None => {
            let near = distance(a, b);
            let way = sub(near.on_b, near.on_a);
            (near.distance - gap).abs() <= 1.0e-4 && angle(unit(way), normal) <= 2.0e-3
        }
    }
}

/// Two shapes that lie face on face with a corner of the one just inside a side of the other's
/// face, and the second shape again after a small move that takes this corner just outside. One of
/// the points there is replaced by two; the others stay what they were.
fn over_a_side(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> (Placed, [Placed; 2]) {
    // The index sets the sizes, and the smallest are too small for this.
    for tried in 0..10_000 {
        let laid = next(rng, kinds, Lie::FaceOnFace, index + tried);
        let Place::Faces(fa, fb) = laid.place else {
            continue;
        };
        let (a, b) = (&laid.a, &laid.b);
        let corner_of_b = rng.int(0, 1) == 0;
        let (own, f, other, g) = if corner_of_b {
            (a, fa, b, fb)
        } else {
            (b, fb, a, fa)
        };
        let face = |p: &Placed, f: usize| -> Vec<V3> {
            let poly = p.shape.poly().expect("a polytope");
            poly.faces[f]
                .corners
                .iter()
                .map(|i| p.to_world(poly.corners[*i]))
                .collect()
        };
        let (sides, corners) = (face(own, f), face(other, g));
        let k = rng.int(0, sides.len() as i64 - 1) as usize;
        let (u, v) = (sides[k], sides[(k + 1) % sides.len()]);
        let corner = corners[rng.int(0, corners.len() as i64 - 1) as usize];
        // Out of the face `f`, and out of its side.
        let up = mat_vec(
            own.rot,
            own.shape.poly().expect("a polytope").faces[f].normal,
        );
        let out = unit(cross(sub(v, u), up));
        let on_side = add(u, scale(sub(v, u), rng.range(0.1, 0.9)));
        let to_side = sub(on_side, corner);
        let to_side = sub(to_side, scale(up, dot(to_side, up)));
        let moved = [-0.4 * SMALL_SHIFT, 0.4 * SMALL_SHIFT].map(|past| {
            let by = scale(
                add(to_side, scale(out, past)),
                if corner_of_b { 1.0 } else { -1.0 },
            );
            Placed::new(b.shape.clone(), add(b.pos, by), q4_of(b.rot32))
        });
        let fine = moved.iter().all(|b| {
            let gap = -overlap_along(a, b, laid.normal);
            let r = region((a, fa), (b, fb), SPECULATIVE_MARGIN);
            r.is_some_and(|r| r.area() > 100.0 * THINNEST * THINNEST)
                && lie_so(a, b, laid.normal, gap, [Some(fa), Some(fb)])
        });
        if fine {
            return (laid.a, moved);
        }
    }
    panic!("the generator finds no pair {kinds:?} with a corner over a side");
}

/// Tries until two shapes lie as asked.
fn next(rng: &mut Rng, kinds: (Kind, Kind), lie: Lie, index: usize) -> Laid {
    for _ in 0..10_000 {
        if let Some(laid) = laid(rng, kinds, lie, index) {
            return laid;
        }
    }
    panic!("the generator finds no pair {kinds:?} that lies {lie:?}");
}

fn ask(a: &Placed, b: &Placed) -> (V3, Vec<Point>) {
    let mut hits = LimitHits::default();
    let contact = Pair::new(a, b).contact(SPECULATIVE_MARGIN, &mut hits);
    (v3(contact.normal), points(&contact, a, b))
}

/// How much of a contact region the points cover.
struct Covered {
    /// Of the region; of the most that four points can cover, where that is below [`COVER`].
    share: f64,
    /// Whether four points can cover [`COVER`] of the region itself.
    possible: bool,
}

/// The pass rule, but for the last comparison. `None` if the region is too thin to say.
fn cover(laid: &Laid, normal: V3, points: &[Point]) -> Result<Option<Covered>, String> {
    let (a, b) = (&laid.a, &laid.b);
    for p in points {
        for (shape, on) in [(a, p.on_a), (b, p.on_b)] {
            let off = to_surface(shape, on);
            if !within(off, POINT) {
                return Err(format!("{p:?} is {off} from a surface"));
            }
        }
        let way = sub(sub(p.on_b, p.on_a), scale(normal, p.separation));
        if !within(norm(way), POINT) {
            return Err(format!("{p:?}: the two places are not opposite each other"));
        }
    }
    match laid.place {
        Place::Faces(fa, fb) => {
            let Some(r) = region((a, fa), (b, fb), SPECULATIVE_MARGIN) else {
                return Ok(None);
            };
            let wide = r
                .corners
                .iter()
                .flat_map(|p| r.corners.iter().map(move |q| (p, q)));
            let wide = wide
                .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]))
                .fold(0.0, f64::max);
            if r.area() < THINNEST * wide {
                return Ok(None);
            }
            // On each of the two surfaces the contact region is a part of the laid face; being
            // opposite each other, checked above, puts the points in both parts.
            for p in points {
                for (shape, face, on) in [(a, fa, p.on_a), (b, fb, p.on_b)] {
                    let faces = shape.shape.poly().map(|poly| surface(shape, poly));
                    let off = faces.map_or(f64::INFINITY, |f| norm(sub(f[face].closest(on), on)));
                    if !within(off, POINT) {
                        return Err(format!("{p:?} is {off} from the face it should be on"));
                    }
                }
            }
            if points.len() < 3 {
                return Err(format!("{} points on a face", points.len()));
            }
            let flat: Vec<[f64; 2]> = points.iter().map(|p| r.flat(p.on_a)).collect();
            let (whole, most) = (r.area(), r.best_four());
            // Clearly: four points rounded to `f32` change the area of the thinnest regions by up
            // to a thousandth.
            let possible = most >= 1.001 * COVER * whole;
            Ok(Some(Covered {
                share: hull_area(&flat) / if possible { whole } else { most },
                possible,
            }))
        }
        Place::Edge(p, q) => {
            // Points higher up on the two sides of the edge may be there too, inside the margin;
            // those as low as the edge, to the tolerance, must span it.
            let along = sub(q, p);
            let long = norm(along);
            let low = points
                .iter()
                .filter(|x| dot(laid.normal, sub(x.on_b, p)) <= POINT)
                .map(|x| (dot(sub(x.on_b, p), along) / (long * long)).clamp(0.0, 1.0));
            let (first, last) = low.fold((1.0f64, 0.0f64), |(u, v), t| (u.min(t), v.max(t)));
            Ok(Some(Covered {
                share: (last - first).max(0.0),
                possible: true,
            }))
        }
        Place::Crossing(x, y) => {
            let [only] = points else {
                return Err(format!("{} points where two edges cross", points.len()));
            };
            let off = norm(sub(only.on_a, x)).max(norm(sub(only.on_b, y)));
            if !within(off, POINT) {
                return Err(format!("{only:?} is {off} from where the edges cross"));
            }
            Ok(Some(Covered {
                share: 1.0,
                possible: true,
            }))
        }
    }
}

fn jobs() -> Vec<(u64, usize, usize)> {
    let mut all = Vec::new();
    for seed in seeds() {
        for kinds in 0..KIND_PAIRS.len() {
            for lie in 0..LIES.len() {
                all.push((seed, kinds, lie));
            }
        }
    }
    all
}

fn generator((seed, kinds, lie): (u64, usize, usize), part: u64) -> Rng {
    Rng::new(
        seed,
        0x0602 << 16 | part << 12 | (kinds as u64) << 8 | lie as u64,
    )
}

// The arithmetic behind the reading of "90%" above, so that it does not rest on a sentence.
// Catches: nothing in the engine.
#[test]
fn at_06_02_four_points_cannot_cover_every_polygon() {
    for (sides, want) in [(6u32, 2.0 / 3.0), (8, 0.5f64.sqrt())] {
        let corner = |k: u32| {
            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(sides);
            [angle.cos(), angle.sin()]
        };
        let c: Vec<[f64; 2]> = (0..sides).map(corner).collect();
        let mut best = 0.0f64;
        for i in 0..c.len() {
            for j in i + 1..c.len() {
                for k in j + 1..c.len() {
                    for l in k + 1..c.len() {
                        best = best.max(hull_area(&[c[i], c[j], c[k], c[l]]));
                    }
                }
            }
        }
        let share = best / hull_area(&c);
        assert!((share - want).abs() < 1e-12, "{sides} sides: {share}");
        assert!(share < COVER);
    }
}

// AT-06-02 (G6.2), the points.
// Catches: one point where several are needed (CLAUDE.md rule 1): a face on a face would tip over
// its one point; points beside the region where the shapes meet; more than four points.
// Negative check (N-oracle, besides the N-mutation of ACCEPTANCE.md): of the engine's own points
// only the deepest is kept, and then only the two that are farthest from each other. The rule
// must refuse both for every pair that lies face on face.
#[test]
fn at_06_02_the_points_cover_the_contact() {
    let jobs = jobs();
    let found = on_all_processors(jobs.len(), |k| {
        let (kinds, lie) = (KIND_PAIRS[jobs[k].1], LIES[jobs[k].2]);
        let mut rng = generator(jobs[k], 1);
        let (mut judged, mut not_possible) = (0usize, 0usize);
        let (mut least, mut sum) = (f64::INFINITY, 0.0);
        for index in 0..EACH {
            let laid = next(&mut rng, kinds, lie, index);
            let at = || {
                format!(
                    "seed {:#x}, {kinds:?}, {lie:?}, pair {index}, gap {}\n{:?}\n{:?}",
                    jobs[k].0, laid.gap, laid.a, laid.b
                )
            };
            let (normal, points) = ask(&laid.a, &laid.b);
            assert!(!points.is_empty(), "no contact point: {}", at());
            assert!(
                angle(normal, laid.normal) < 0.01,
                "the normal is {normal:?}: {}",
                at()
            );
            let covered = match cover(&laid, normal, &points) {
                Ok(covered) => covered,
                Err(wrong) => panic!("{wrong}; {points:?}; {}", at()),
            };
            let Some(Covered { share, possible }) = covered else {
                continue;
            };
            assert!(
                share >= COVER,
                "the points cover {share}: {points:?}; {}",
                at()
            );
            judged += 1;
            not_possible += usize::from(!possible);
            least = least.min(share);
            sum += share;
            if lie == Lie::FaceOnFace {
                let deepest = *points
                    .iter()
                    .min_by(|p, q| p.separation.total_cmp(&q.separation))
                    .expect("there are points");
                let two = farthest_two(&points);
                for kept in [&[deepest][..], &two[..]] {
                    let passes = |c: Option<Covered>| c.is_some_and(|c| c.share >= COVER);
                    let refused = !cover(&laid, normal, kept).is_ok_and(passes);
                    assert!(refused, "N-oracle: {} points pass: {}", kept.len(), at());
                }
            }
        }
        (judged, not_possible, least, sum)
    });
    for (k, (judged, not_possible, least, sum)) in found.iter().enumerate() {
        let (seed, kinds, lie) = jobs[k];
        println!(
            "AT-06-02, seed {seed:#x}, {:?} {:?}: {judged} pairs, cover: least {least:.3}, mean {:.3}; \
             four points cannot cover 90% of {not_possible}",
            KIND_PAIRS[kinds],
            LIES[lie],
            sum / *judged as f64
        );
        assert!(
            *judged * 10 >= EACH * 7,
            "too many regions are too thin: {judged} of {EACH}"
        );
    }
}

/// The angle between the faces, in degrees: from where the pairs that lie flat end to where
/// nobody would call it a face on a face. The user's decision (`docs/DECISIONS.md` D-058, F5).
const LEANS: [f64; 2] = [0.06, 10.0];
/// `docs/spec/MATH.md` 6.5: the points are the corners inside the margin. The test leaves this
/// much, in metres, to what "inside" is.
const AT_THE_MARGIN: f64 = 1.0e-4;

/// A small shape that stands on a large one with a face that leans.
struct Leaning {
    large: Placed,
    small: Placed,
    /// In degrees.
    lean: f64,
    /// Where the two faces are over each other, whatever the gap, in the plane of the large one's.
    whole: Region,
    /// Out of the large shape's face.
    up: V3,
}

/// One try. The face of the large shape is the only good answer for the direction: it reaches so far
/// beyond the small one that the direction of the leaning face is clearly worse.
fn leaning(rng: &mut Rng, kinds: (Kind, Kind), index: usize) -> Option<Leaning> {
    let lean = Draw::new(rng, index).log_range(LEANS[0], LEANS[1]);
    let size = rng.log_range(0.5, LARGEST);
    let large = shape_of(rng, kinds.0, size, Form::Plain);
    let half_as = rng.log_range(0.1, (size / 3.0).min(1.0));
    let small = shape_of(rng, kinds.1, half_as, Form::Plain);
    let (place, turn) = (scale(rng.unit_vec(), rng.range(0.0, 2.0)), rng.quat());
    let large = Placed::new(large, place, turn);
    let (pl, ps) = (large.shape.poly()?.clone(), small.poly()?.clone());
    let any = |rng: &mut Rng, n: usize| rng.int(0, n as i64 - 1) as usize;
    let (fl, fs) = (any(rng, pl.faces.len()), any(rng, ps.faces.len()));
    if !alone(&pl, fl) {
        return None;
    }
    let up = mat_vec(large.rot, pl.faces[fl].normal);
    let flat = lay(rng, ps.faces[fs].normal, scale(up, -1.0));
    // About one of its own sides, so that it stands on an edge, or about any line of the plane, so
    // that it stands on a corner.
    let axis = if rng.int(0, 2) == 0 {
        let corners = &ps.faces[fs].corners;
        let k = any(rng, corners.len());
        let side = sub(
            ps.corners[corners[(k + 1) % corners.len()]],
            ps.corners[corners[k]],
        );
        qrot(qnormalize(flat), unit(side))
    } else {
        unit(cross(up, rng.unit_vec()))
    };
    let sign = [1.0, -1.0][any(rng, 2)];
    let rot = qmul(qexp(scale(axis, sign * lean.to_radians())), flat);
    let gap = rng.range(-2.0e-3, 2.0e-3);
    let (on_l, on_s) = (inside(rng, &pl, fl), inside(rng, &ps, fs));
    let first = put(&small, rot, on_s, large.to_world(on_l), up, gap);
    let now = -overlap_along(&large, &first, up);
    let small = Placed::new(small, add(first.pos, scale(up, gap - now)), rot);
    // The leaning face looks more at the large one than any other face of its shape, by 5 degrees,
    // and it holds the lowest corner. Of the edges there, the flattest is one of its own: beside a
    // face that leans by 10 degrees a hull can have an edge that lies, and stand on that.
    let ps = small.shape.poly()?;
    let to = |k: usize| angle(mat_vec(small.rot, ps.faces[k].normal), scale(up, -1.0));
    let others = (0..ps.faces.len()).filter(|k| *k != fs).map(to);
    if others.fold(f64::INFINITY, f64::min) < to(fs) + 5.0f64.to_radians() {
        return None;
    }
    let at: Vec<V3> = ps.corners.iter().map(|c| small.to_world(*c)).collect();
    let low = (0..at.len()).min_by(|i, j| dot(at[*i], up).total_cmp(&dot(at[*j], up)))?;
    let own = &ps.faces[fs].corners;
    let rise = |own_ones: bool| {
        let edges = ps.edges.iter().filter(|e| e.contains(&low));
        edges
            .filter(|e| e.iter().all(|k| own.contains(k)) == own_ones)
            .map(|[u, v]| (dot(sub(at[*v], at[*u]), up) / norm(sub(at[*v], at[*u]))).abs())
            .fold(f64::INFINITY, f64::min)
    };
    if !own.contains(&low) || rise(true) + 1.0e-3 > rise(false) {
        return None;
    }
    // The way out is square to the large face, and nothing else is: near the border of that face two
    // edges that cross can be as good, a fraction of a degree beside it.
    let ways = match overlap(&large, &small) {
        Some(o) => o.normals,
        None => {
            let near = distance(&large, &small);
            vec![unit(sub(near.on_b, near.on_a))]
        }
    };
    let only_one = ways.iter().all(|n| angle(*n, up) <= 1.0e-5);
    if !only_one || !lie_so(&large, &small, up, gap, [Some(fl), None]) {
        return None;
    }
    // Seen along the normal, over any gap. The lowest corner is over the face.
    let whole = region((&large, fl), (&small, fs), 1.0e3)?;
    let least = whole.corners.iter().map(|c| whole.gap_at(*c));
    if (least.fold(f64::INFINITY, f64::min) - gap).abs() > 1.0e-5 {
        return None;
    }
    Some(Leaning {
        large,
        small,
        lean,
        whole,
        up,
    })
}

/// The corners of the two faces' common part that must be inside the hull of the points, and whether
/// four points can do that.
struct Wanted {
    corners: Region,
    possible: bool,
}

impl Leaning {
    fn wanted(&self) -> Wanted {
        let inside = |more: f64| self.whole.up_to(SPECULATIVE_MARGIN + more);
        Wanted {
            corners: inside(-AT_THE_MARGIN),
            // With a fifth corner so near the margin that it may count, four points are a choice.
            possible: inside(AT_THE_MARGIN).corners.len() <= 4,
        }
    }

    /// The pass rule. `points`: on the large shape, on the small one, and the gap.
    fn judge(&self, points: &[(V3, V3, f64)]) -> Result<(), String> {
        for (on_l, on_s, separation) in points {
            let off = to_surface(&self.large, *on_l).max(to_surface(&self.small, *on_s));
            let across = norm(sub(sub(*on_s, *on_l), scale(self.up, *separation)));
            if !within(off, POINT) || !within(across, POINT) {
                return Err(format!(
                    "a point is {off} from a surface, or its two places {across} from opposite"
                ));
            }
        }
        let flat: Vec<[f64; 2]> = points.iter().map(|p| self.whole.flat(p.0)).collect();
        let corners = &self.whole.corners;
        let gaps = corners.iter().map(|c| self.whole.gap_at(*c));
        let least = gaps.fold(f64::INFINITY, f64::min);
        // The deepest corner; one that is as deep to 0.1 mm will do.
        let there = corners.iter().any(|c| {
            self.whole.gap_at(*c) <= least + POINT
                && flat
                    .iter()
                    .any(|p| (p[0] - c[0]).hypot(p[1] - c[1]) <= POINT)
        });
        if !there {
            return Err("the deepest corner is not there".into());
        }
        let wanted = self.wanted();
        if wanted.possible {
            for c in &wanted.corners.corners {
                let off = outside(&flat, *c);
                if !within(off, POINT) {
                    return Err(format!(
                        "a corner with a gap of {} is {off} outside the points",
                        self.whole.gap_at(*c)
                    ));
                }
            }
        } else {
            // As for the flat ones: of the most that four corners can cover. If the shape stands on
            // an edge, both ends of it are among the four.
            let most = wanted.corners.best_four_on_an_edge();
            let share = hull_area(&flat);
            if share < COVER * most {
                return Err(format!("the points cover {share}, four corners {most}"));
            }
        }
        Ok(())
    }
}

// AT-06-02 (G6.2), faces that lean (the user's decision, `docs/DECISIONS.md` D-058, F5).
// Catches: a face that counts only if it is parallel to a fraction of a degree: a box that tips over
// its edge then stands on one point, which slides along the edge from tick to tick; points that
// leave out a corner that will touch within the tick; the deepest corner given up for a wide spread.
// Negative check (N-oracle): the engine's own points, but only the deepest, and then all but the
// highest, go through the same rule. It must refuse the first wherever two corners are asked for,
// and the second wherever the highest is one of them and four points can hold all.
#[test]
fn at_06_02_leaning_faces_keep_their_corners() {
    /// The limits of the four groups of leans that are counted, in degrees.
    const GROUPS: [f64; 5] = [0.06, 0.2, 1.0, 5.0, 10.1];
    let mut jobs = Vec::new();
    for seed in seeds() {
        jobs.extend((0..KIND_PAIRS.len()).map(|kinds| (seed, kinds)));
    }
    let found = on_all_processors(jobs.len(), |k| {
        let (seed, kinds) = (jobs[k].0, KIND_PAIRS[jobs[k].1]);
        let mut rng = generator((seed, jobs[k].1, 0), 4);
        let mut groups = [0usize; 4];
        // Pairs by the number of corners asked for (five: more than four points can hold), and the
        // two models: asked, refused.
        let (mut by_corners, mut models) = ([0usize; 6], [[0usize; 2]; 2]);
        for index in 0..EACH {
            // The large one is the first shape and the second in turns.
            let first = index.is_multiple_of(2);
            let own_kinds = if first { kinds } else { (kinds.1, kinds.0) };
            let l = (0..10_000)
                .find_map(|_| leaning(&mut rng, own_kinds, index))
                .unwrap_or_else(|| panic!("the generator finds no leaning pair {kinds:?}"));
            let (a, b) = if first {
                (&l.large, &l.small)
            } else {
                (&l.small, &l.large)
            };
            let at = || {
                format!(
                    "seed {seed:#x}, {kinds:?}, pair {index}, leaning by {} degrees\n{a:?}\n{b:?}",
                    l.lean
                )
            };
            let (normal, points) = ask(a, b);
            let towards = if first { l.up } else { scale(l.up, -1.0) };
            assert!(
                angle(normal, towards) < 1.0e-3,
                "the normal is {normal:?}, {} from the face's: {}",
                angle(normal, towards),
                at()
            );
            let mut points: Vec<(V3, V3, f64)> = points
                .iter()
                .map(|p| {
                    let (on_l, on_s) = if first {
                        (p.on_a, p.on_b)
                    } else {
                        (p.on_b, p.on_a)
                    };
                    (on_l, on_s, p.separation)
                })
                .collect();
            if let Err(wrong) = l.judge(&points) {
                let place = |c: &[f64; 2]| (*c, l.whole.gap_at(*c));
                let corners: Vec<_> = l.whole.corners.iter().map(place).collect();
                let points: Vec<_> = points.iter().map(|p| (l.whole.flat(p.0), p.2)).collect();
                panic!(
                    "{wrong}: in the plane, with their gaps, the points {points:?}, the corners \
                     {corners:?}; {}",
                    at()
                );
            }
            let wanted = l.wanted();
            let count = wanted.corners.corners.len();
            by_corners[if wanted.possible { count } else { 5 }] += 1;
            groups[(1..4).find(|g| l.lean < GROUPS[*g]).unwrap_or(4) - 1] += 1;

            points.sort_by(|p, q| p.2.total_cmp(&q.2));
            if count >= 2 {
                models[0][0] += 1;
                models[0][1] += usize::from(l.judge(&points[..1]).is_err());
            }
            let highest = points[points.len() - 1].2;
            if wanted.possible && count == points.len() && highest < SPECULATIVE_MARGIN - 2.0e-4 {
                models[1][0] += 1;
                models[1][1] += usize::from(l.judge(&points[..count - 1]).is_err());
            }
        }
        (groups, by_corners, models)
    });
    for (k, (groups, by_corners, models)) in found.iter().enumerate() {
        println!(
            "AT-06-02, seed {:#x}, {:?} leaning: {groups:?} pairs by their lean, {by_corners:?} by \
             the corners asked for; only the deepest, and all but the highest: [asked, refused] \
             {models:?}",
            jobs[k].0, KIND_PAIRS[jobs[k].1]
        );
        assert_eq!(groups.iter().sum::<usize>(), EACH, "pairs are missing");
        assert!(
            groups.iter().all(|n| *n * 10 > EACH) && by_corners[2..].iter().all(|n| *n > 0),
            "too few of one sort: {groups:?}, {by_corners:?}"
        );
        assert!(
            models
                .iter()
                .all(|m| m[0] * 4 > EACH && m[1] * 100 >= m[0] * 99),
            "N-oracle: too few points pass: {models:?}"
        );
    }
}

/// The two points that are farthest from each other.
fn farthest_two(points: &[Point]) -> [Point; 2] {
    let mut best = (-1.0, [points[0]; 2]);
    for (k, p) in points.iter().enumerate() {
        for q in &points[k..] {
            let far = norm(sub(p.on_a, q.on_a));
            if far > best.0 {
                best = (far, [*p, *q]);
            }
        }
    }
    best.1
}

/// Of the points of a contact, how many keep their ID after a small move, and how many of
/// those are also still the same point: no other new point is nearer to where it was.
#[derive(Clone, Copy, Debug, Default)]
struct Kept {
    points: usize,
    same_id: usize,
    same_place: usize,
}

// AT-06-02 (G6.2), the IDs.
// Catches: IDs that change with the last bit, that name the reference face or that go by depth: the
// numbers 0 to 3 always "come back", but on other points. So an ID counts as kept only if it is on
// the point that is still nearest to the old one, and no two points of a contact may have the same
// ID.
// Negative check (N-oracle): the engine's own points, numbered in the order of their depth, go
// through the same rule, and it must refuse them.
#[test]
fn at_06_02_ids_come_back_after_a_small_move() {
    let jobs = jobs();
    let found = on_all_processors(jobs.len(), |k| {
        let (kinds, lie) = (KIND_PAIRS[jobs[k].1], LIES[jobs[k].2]);
        let mut rng = generator(jobs[k], 2);
        let (mut kept, mut by_order) = (Kept::default(), Kept::default());
        for index in 0..EACH {
            let laid = next(&mut rng, kinds, lie, index);
            let shift = scale(rng.unit_vec(), rng.range(0.0, SMALL_SHIFT));
            let turn = qexp(scale(rng.unit_vec(), rng.range(0.0, SMALL_TURN)));
            let rot = qmul(turn, q4_of(laid.b.rot32));
            let moved = Placed::new(laid.b.shape.clone(), add(laid.b.pos, shift), rot);
            let (_, before) = ask(&laid.a, &laid.b);
            let (_, after) = ask(&laid.a, &moved);
            for all in [&before, &after] {
                for (i, p) in all.iter().enumerate() {
                    let twice = all[..i].iter().any(|q| q.feature == p.feature);
                    assert!(!twice, "two points with one ID: {all:?}");
                }
            }
            count(&mut kept, &before, &after);
            count(&mut by_order, &numbered(&before), &numbered(&after));
        }
        (kept, by_order)
    });
    let mut all_by_order = Kept::default();
    for (k, (kept, by_order)) in found.iter().enumerate() {
        let (seed, kinds, lie) = jobs[k];
        let name = format!("seed {seed:#x}, {:?} {:?}", KIND_PAIRS[kinds], LIES[lie]);
        println!("AT-06-02, {name}: {kept:?}, numbered by depth: {by_order:?}");
        if LIES[lie] == Lie::FaceOnFace {
            all_by_order.points += by_order.points;
            all_by_order.same_place += by_order.same_place;
        }
        assert!(
            kept.same_place as f64 >= COME_BACK * kept.points as f64,
            "{name}: too few IDs come back: {kept:?}"
        );
    }
    assert!(
        (all_by_order.same_place as f64) < COME_BACK * all_by_order.points as f64,
        "N-oracle: IDs from the order of the points pass: {all_by_order:?}"
    );
}

// AT-06-02 (G6.2), the IDs again, where the points themselves change.
// Catches: IDs from the place in an array. In a random small move the points come in the same order
// again nearly every time, and then their numbers look stable. Here a corner goes over a side
// during the move: a point goes, others come, and every number after it is on another point. An
// ID may go (AT-06-02: "an ID may change when a clip edge is crossed"), but one that comes back
// must be on the same point, or the solver would start with the impulse of another one.
// Negative check (N-oracle): the engine's own points, numbered by their place in its array, go
// through the same rule, and it must refuse them.
#[test]
fn at_06_02_an_id_that_comes_back_is_the_same_point() {
    let mut jobs = jobs();
    jobs.retain(|job| LIES[job.2] == Lie::FaceOnFace);
    let found = on_all_processors(jobs.len(), |k| {
        let mut rng = generator(jobs[k], 3);
        let (mut kept, mut by_place, mut changed) = (Kept::default(), Kept::default(), 0);
        for index in 0..EACH {
            let (a, [inside, outside]) = over_a_side(&mut rng, KIND_PAIRS[jobs[k].1], index);
            let (_, before) = ask(&a, &inside);
            let (_, after) = ask(&a, &outside);
            count(&mut kept, &before, &after);
            let in_array = |points: &[Point]| -> Vec<Point> {
                let one = |(k, p): (usize, &Point)| Point {
                    feature: k as u32,
                    ..*p
                };
                points.iter().enumerate().map(one).collect()
            };
            count(&mut by_place, &in_array(&before), &in_array(&after));
            let gone = |p: &Point| after.iter().all(|q| q.feature != p.feature);
            changed += usize::from(before.iter().any(gone));
        }
        (kept, by_place, changed)
    });
    let mut all_by_place = Kept::default();
    for (k, (kept, by_place, changed)) in found.iter().enumerate() {
        let (seed, kinds, _) = jobs[k];
        let name = format!("seed {seed:#x}, {:?}", KIND_PAIRS[kinds]);
        println!(
            "AT-06-02, {name}: points changed in {changed} of {EACH}: {kept:?}, numbered by place: {by_place:?}"
        );
        all_by_place.same_id += by_place.same_id;
        all_by_place.same_place += by_place.same_place;
        assert!(
            kept.same_place as f64 >= COME_BACK * kept.same_id as f64 && kept.same_id > EACH,
            "{name}: IDs come back on other points: {kept:?}"
        );
    }
    assert!(
        (all_by_place.same_place as f64) < COME_BACK * all_by_place.same_id as f64,
        "N-oracle: IDs from the place in the array pass: {all_by_place:?}"
    );
}

fn numbered(points: &[Point]) -> Vec<Point> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|p, q| p.separation.total_cmp(&q.separation));
    for (k, p) in sorted.iter_mut().enumerate() {
        p.feature = k as u32;
    }
    sorted
}

fn count(kept: &mut Kept, before: &[Point], after: &[Point]) {
    for p in before {
        kept.points += 1;
        let Some(same) = after.iter().find(|q| q.feature == p.feature) else {
            continue;
        };
        kept.same_id += 1;
        // Points that are all within a few moves of each other may trade places.
        let far = |q: &Point| norm(sub(q.on_a, p.on_a));
        let nearest = after.iter().map(far).fold(f64::INFINITY, f64::min);
        kept.same_place += usize::from(far(same) <= nearest + 4.0 * SMALL_SHIFT);
    }
}
