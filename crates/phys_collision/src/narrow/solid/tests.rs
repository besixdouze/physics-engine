//! Boxes and hulls laid on each other in every way, against the plainest way to find the corners of what
//! two faces share: every corner of the one that is over the other, and every place where two sides
//! cross.

use super::*;
use crate::bounds::Frame;
use crate::narrow::oracle::{contact_is_right, pair};
use crate::narrow::{Contact, Posed, contact, distance, penetration};
use crate::shape::Geometry;
use crate::testing::{Rng, Two};
use crate::vector::{ZERO, add, larger, length, smaller, unit, wide};
use phys_math::{Quat, Vec3};

/// The part of B that is laid at a face of A; for [`Lie::Across`] an edge at an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    Face,
    Edge,
    Across,
    Any,
}

const LIES: [Lie; 4] = [Lie::Face, Lie::Edge, Lie::Across, Lie::Any];
const KINDS: [[usize; 2]; 4] = [[2, 2], [2, 3], [3, 2], [3, 3]];

struct Laid {
    two: Two,
    /// The face of A and the face of B, for [`Lie::Face`].
    faces: [usize; 2],
    /// Out of the face of A, or square to the two edges; in the axes of A.
    normal: V3,
}

/// The contact of two shapes and the gap between them; below zero, their depth.
fn ask(two: &Two, margin: f64) -> (Contact, f64) {
    let mut hits = LimitHits::default();
    let (a, b, hulls) = (&two.a, &two.b, &two.hulls);
    let gap = match penetration(a, b, hulls, &mut hits).expect("numbers") {
        Some(found) => -f64::from(found.depth),
        None => distance(a, b, hulls, &mut hits)
            .expect("numbers")
            .distance
            .into(),
    };
    let found = contact(a, b, margin, hulls, &mut hits).expect("numbers");
    assert_eq!((hits.distance, hits.bad_input), (0, 0));
    assert!(!found.limit_hit);
    (found, gap)
}

/// Two more directions, so that the three are square to each other.
fn axes_at(first: V3, about: V3) -> [V3; 3] {
    let second = unit(cross(first, about)).expect("a direction");
    [first, second, cross(first, second)]
}

/// Turns B so that its direction `own` goes along `target`, which is in the axes of A.
fn turn_onto(rng: &mut Rng, two: &mut Two, own: V3, target: V3) {
    let from = axes_at(own, rng.unit());
    let to = axes_at(target, rng.unit()).map(|axis| two.a.frame.turn(axis));
    let row = |i: usize, j: usize| (0..3).map(|k| to[k][i] * from[k][j]).sum();
    two.b.frame.rows = [0, 1, 2].map(|i| [0, 1, 2].map(|j| row(i, j)));
}

fn laid(rng: &mut Rng, kinds: [usize; 2], lie: Lie, lean: f64) -> Laid {
    let sizes = [0, 1].map(|_| rng.size(0.05, 5.0));
    let thin = [0.3, 0.05][rng.below(2)];
    let mut two = rng.two(kinds, sizes, thin, ZERO);
    let [core_a, core_b] = {
        let pair = pair(&two);
        [pair.a.core, pair.b.core].map(|core| {
            let faces = core.faces().expect("a polytope").clone();
            let count = core.corner_count();
            let corners: Vec<V3> = (0..count).map(|k| core.corner(k)).collect();
            (faces, corners)
        })
    };
    let [f, g] = [&core_a, &core_b].map(|(faces, _)| rng.below(faces.normals().len()));
    // Out of an edge, between its two faces.
    let mut out_of = |(faces, _): &(Faces, Vec<V3>)| {
        let edge = faces.edges()[rng.below(faces.edges().len())];
        let [n, m] = edge.faces.map(|face| faces.normals()[usize::from(face)]);
        unit(along(n, sub(m, n), rng.range(0.3, 0.7))).expect("a direction")
    };
    let (normal, own) = match lie {
        Lie::Face => (core_a.0.normals()[f], core_b.0.normals()[g]),
        Lie::Edge => (core_a.0.normals()[f], out_of(&core_b)),
        Lie::Across => (out_of(&core_a), out_of(&core_b)),
        Lie::Any => (rng.unit(), rng.unit()),
    };
    let target = unit(along(negated(normal), rng.unit(), lean)).expect("a direction");
    turn_onto(rng, &mut two, own, target);
    let small = smaller(sizes[0], sizes[1]);
    let gap = match rng.below(4) {
        0 => rng.range(-1e-6, 1e-6),
        1 => -rng.size(1e-5, 0.3) * small,
        _ => rng.range(-0.01, 0.03),
    };
    // The middle of the one over a place of the other, not far from its middle.
    let side = cross(normal, rng.unit());
    let side = scaled(side, rng.range(0.0, 0.6) * larger(sizes[0], sizes[1]));
    let way = add(scaled(normal, pair(&two).overlap(normal) + gap), side);
    two.b.frame.origin = two.a.frame.turn(way);
    Laid {
        two,
        faces: [f, g],
        normal,
    }
}

/// A face as seen along the normal: its corners in the plane, and their heights.
fn seen(two: &Two, shape: usize, face: usize, [u, v, n]: [V3; 3]) -> Vec<(V2, f64)> {
    let pair = pair(two);
    let core = [&pair.a.core, &pair.b.core][shape];
    let sides = core.faces().expect("a polytope").sides(face);
    let corners = sides.iter().map(|k| {
        let own = core.corner(*k);
        let at = if shape == 0 {
            own
        } else {
            pair.between.place(own)
        };
        ([dot(at, u), dot(at, v)], dot(at, n))
    });
    corners.collect()
}

fn area2(p: V2, q: V2, r: V2) -> f64 {
    (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
}

/// How high a face is at a place, from the largest triangle of its corners.
fn height(face: &[(V2, f64)], at: V2) -> f64 {
    let (mut most, mut three) = (0.0, [0; 3]);
    for i in 0..face.len() {
        for j in i + 1..face.len() {
            for k in j + 1..face.len() {
                let area = area2(face[i].0, face[j].0, face[k].0).abs();
                if area > most {
                    (most, three) = (area, [i, j, k]);
                }
            }
        }
    }
    let [p, q, r] = three.map(|k| face[k]);
    let whole = area2(p.0, q.0, r.0);
    (area2(at, q.0, r.0) * p.1 + area2(p.0, at, r.0) * q.1 + area2(p.0, q.0, at) * r.1) / whole
}

/// How far a place is outside a convex polygon; below zero inside. Either way round.
fn outside(corners: &[(V2, f64)], at: V2) -> f64 {
    let turns: f64 = (1..corners.len() - 1)
        .map(|k| area2(corners[0].0, corners[k].0, corners[k + 1].0))
        .sum();
    let mut most = f64::NEG_INFINITY;
    for (k, (p, _)) in corners.iter().enumerate() {
        let q = corners[(k + 1) % corners.len()].0;
        most = larger(
            most,
            -area2(*p, q, at) * turns.signum() / far2(*p, q).sqrt(),
        );
    }
    most
}

/// Every corner of what the two faces share, with its gap.
fn all_shared(a: &[(V2, f64)], b: &[(V2, f64)]) -> Vec<(V2, f64)> {
    let mut all = Vec::new();
    all.extend(
        a.iter()
            .filter(|p| outside(b, p.0) <= 0.0)
            .map(|p| (p.0, height(b, p.0) - p.1)),
    );
    all.extend(
        b.iter()
            .filter(|p| outside(a, p.0) <= 0.0)
            .map(|p| (p.0, p.1 - height(a, p.0))),
    );
    for (i, p) in a.iter().enumerate() {
        let q = a[(i + 1) % a.len()];
        for (k, r) in b.iter().enumerate() {
            let s = b[(k + 1) % b.len()];
            let (from, to) = (area2(r.0, s.0, p.0), area2(r.0, s.0, q.0));
            let (first, last) = (area2(p.0, q.0, r.0), area2(p.0, q.0, s.0));
            if from * to < 0.0 && first * last < 0.0 {
                let at = between(p.0, q.0, from / (from - to));
                all.push((at, height(b, at) - height(a, at)));
            }
        }
    }
    all
}

/// The face of B that lies at A, seen along the normal (`MATH.md` 6.5): from the lowest corner the edge
/// that rises least, and of its two faces the one that looks more at A. `None` where that is a near
/// thing.
fn face_that_lies(two: &Two, normal: V3) -> Option<usize> {
    let pair = pair(two);
    let core = &pair.b.core;
    let faces = core.faces().expect("a polytope");
    let height = |k: u8| dot(pair.between.place(core.corner(k)), normal);
    let mut ends: Vec<u8> = faces.edges().iter().flat_map(|e| e.ends).collect();
    ends.sort_by(|p, q| height(*p).total_cmp(&height(*q)));
    let mut edges: Vec<(f64, [u8; 2])> = faces
        .edges()
        .iter()
        .filter(|e| e.ends.contains(&ends[0]))
        .map(|e| {
            let [p, q] = e.ends;
            let long = length(sub(core.corner(p), core.corner(q)));
            ((height(p) - height(q)).abs() / long, e.faces)
        })
        .collect();
    edges.sort_by(|e, f| e.0.total_cmp(&f.0));
    let looks = |f: u8| -dot(pair.between.turn(faces.normals()[usize::from(f)]), normal);
    let [f, g] = edges[0].1;
    let chosen = if looks(f) > looks(g) { f } else { g };
    // With another edge as flat, the face is sure only if it is one of both.
    let sure = |e: &(f64, [u8; 2])| {
        let [f, g] = e.1;
        let best = if looks(f) > looks(g) { f } else { g };
        e.0 > edges[0].0 + 1e-6 || best == chosen
    };
    let clear = (looks(f) - looks(g)).abs() > 1e-9 && edges.iter().all(sure);
    clear.then_some(usize::from(chosen))
}

/// The area of what the points span.
fn spanned(points: &[V2]) -> f64 {
    // Of at most four points: the largest sum of two triangles over one diagonal, or one triangle.
    let mut most = 0.0;
    let far = |i: usize, j: usize, k: usize| area2(points[i], points[j], points[k]);
    for i in 0..points.len() {
        for j in 0..points.len() {
            let (mut left, mut right) = (0.0, 0.0);
            for k in 0..points.len() {
                left = larger(left, far(i, j, k));
                right = larger(right, -far(i, j, k));
            }
            most = larger(most, (left + right) / 2.0);
        }
    }
    most
}

#[test]
fn every_corner_of_what_two_faces_share_is_covered() {
    let mut rng = Rng(651);
    let mut counts = [0usize; 5];
    let mut judged = 0;
    for case in 0..12_000 {
        let kinds = KINDS[case % 4];
        let lean = [0.0, rng.size(1e-7, 1e-3), rng.size(1e-3, 0.15)][case / 4 % 3];
        let Laid { two, faces, normal } = laid(&mut rng, kinds, Lie::Face, lean);
        let margin = [0.02, 0.35][rng.below(2)];
        let (found, gap) = ask(&two, margin);
        let got = two.a.frame.turn_back(wide(found.normal));
        if found.count == 0 || length(sub(got, normal)) > 1e-5 {
            continue;
        }
        let Some(lies) = face_that_lies(&two, normal) else {
            continue;
        };
        let [n, u, v] = axes_at(normal, rng.unit());
        let axes = [u, v, n];
        let [a, b] = [(0, faces[0]), (1, lies)].map(|(k, face)| seen(&two, k, face, axes));
        let shared = all_shared(&a, &b);
        // The two are the faces that lie at each other only if what is lowest is a part of them.
        let least = shared.iter().fold(f64::INFINITY, |l, p| smaller(l, p.1));
        let size = pair(&two).size;
        let small = 1e-5 + 2e-6 * size;
        if (least - gap).abs() > small {
            continue;
        }
        let points: Vec<V2> = found.points[..found.count as usize]
            .iter()
            .map(|p| wide(p.on_a))
            .map(|p| [dot(p, axes[0]), dot(p, axes[1])])
            .collect();
        let inside: Vec<V2> = shared
            .iter()
            .filter(|p| p.1 <= margin - small)
            .map(|p| p.0)
            .collect();
        judged += 1;
        counts[points.len()] += 1;
        // Four points cover at least what the best three do, and all there is if there are no more
        // than four corners. Which four is asked in `reduce.rs`.
        let (mut best, mut long) = (0.0, 0.0);
        for i in 0..inside.len() {
            for j in 0..i {
                long = larger(long, far2(inside[i], inside[j]).sqrt());
                for k in 0..j {
                    best = larger(best, spanned(&[inside[i], inside[j], inside[k]]));
                }
            }
        }
        if inside.len() <= 4 {
            best = spanned(&inside);
        }
        let covered = spanned(&points);
        let at = || {
            format!(
                "case {case}, {kinds:?}, lean {lean}, margin {margin}, gap {gap}\n{points:?}\n\
                 {shared:?}\n{found:?}\n{two:?}"
            )
        };
        assert!(
            covered >= best - 4.0 * small * long,
            "{covered} of {best}: {}",
            at()
        );
        // And no point is outside what the two faces share.
        for p in &points {
            let off = larger(outside(&a, *p), outside(&b, *p));
            assert!(off < small, "{p:?} is {off} outside: {}", at());
        }
    }
    println!("{judged} judged, by their number of points: {counts:?}");
    assert!(judged > 4_000, "{judged}");
    assert!(counts[3] > 500 && counts[4] > 2_000, "{counts:?}");
}

/// What the points of a contact span, seen along the normal. Without points there is nothing.
fn span_of(two: &Two, found: &Contact, first: bool) -> f64 {
    if found.count == 0 {
        return 0.0;
    }
    let frame = if first { two.a.frame } else { two.b.frame };
    let normal = unit(frame.turn_back(wide(found.normal))).expect("a direction");
    let [_, u, v] = axes_at(normal, [normal[1], -normal[2], normal[0]]);
    let own = found.points[..found.count as usize].iter();
    let own = own.map(|p| wide(if first { p.on_a } else { p.on_b }));
    let flat: Vec<V2> = own.map(|p| [dot(p, u), dot(p, v)]).collect();
    spanned(&flat)
}

#[test]
fn the_points_are_on_both_surfaces_and_span_the_same_in_both_orders() {
    let mut rng = Rng(652);
    let mut counts = [[0usize; 5]; LIES.len()];
    let mut compared = 0;
    for case in 0..16 * 1_500 {
        let (kinds, lie) = (KINDS[case % 4], case / 4 % 4);
        let lean = [0.0, rng.size(1e-7, 1e-2), rng.size(1e-2, 0.2)][rng.below(3)];
        let Laid { two, .. } = laid(&mut rng, kinds, LIES[lie], lean);
        let margin = [0.02, 0.35][rng.below(2)];
        let at = || {
            format!(
                "case {case}, {kinds:?}, {:?}, margin {margin}\n{two:?}",
                LIES[lie]
            )
        };
        let (found, gap) = ask(&two, margin);
        let size = pair(&two).size;
        let hull = kinds.contains(&3);
        // The preference for a face may cost that much of the depth (`MATH.md` 6.4).
        let room = 1e-5 + 1e-4 + 0.05 * larger(-gap, 0.0);
        let limits = (room, if hull { 1e-6 * size } else { 0.0 });
        if let Err(wrong) = contact_is_right(&two, margin, gap, &found, limits) {
            panic!("{wrong}\n{found:?}\n{}", at());
        }
        counts[lie][found.count as usize] += 1;

        let swapped = Two {
            a: two.b,
            b: two.a,
            hulls: two.hulls.clone(),
        };
        let (other, _) = ask(&swapped, margin);
        // Two directions can be as good as each other. And a corner at the margin is in or out.
        let turned = add(wide(found.normal), wide(other.normal));
        let own = span_of(&two, &found, true);
        let settled = [-2e-5, 2e-5].iter().all(|more| {
            let (near, _) = ask(&two, margin + more);
            near.count == found.count
                && (span_of(&two, &near, true) - own).abs() < 1e-9 + 1e-6 * own
        });
        if !settled {
            continue;
        }
        let none = [found.count == 0, other.count == 0];
        assert_eq!(none[0], none[1], "{found:?}\n{other:?}\n{}", at());
        if length(turned) > 1e-6 {
            continue;
        }
        compared += 1;
        let theirs = span_of(&swapped, &other, false);
        let small = (1e-5 + 2e-6 * size) * size;
        assert!(
            (own - theirs).abs() <= small && (found.count >= 3) == (other.count >= 3),
            "{own} and {theirs}\n{found:?}\n{other:?}\n{}",
            at()
        );
    }
    println!("points by the way they lie: {counts:?}; {compared} compared");
    assert!(compared > 15_000, "{compared}");
    let [face, edge, across, _] = counts;
    assert!(face[4] > 1_000 && edge[2] > 300 && across[1] > 1_000);
}

/// Boxes so thin that the edge at the back of a thin side is as good as level with the one in front. It is
/// nearer to the other shape's edge, and it is not the way out.
#[test]
fn the_edges_of_a_sliver_are_the_ones_in_front() {
    let mut rng = Rng(653);
    let mut across = 0;
    for case in 0..60_000 {
        let sizes = [0, 1].map(|_| rng.size(0.1, 10.0));
        let mut two = rng.two([2, 2], sizes, 1.0, ZERO);
        for shape in [&mut two.a, &mut two.b] {
            // Thin one way, or two ways.
            let long = rng.size(0.1, 10.0);
            let thin = long * rng.size(1e-6, 1e-4);
            let other = [thin, long][rng.below(2)];
            let mut half = [long, other, thin].map(|x| x as f32);
            half.rotate_left(rng.below(3));
            let [x, y, z] = half;
            let half_extents = Vec3::new(x, y, z);
            shape.geometry = Geometry::Box { half_extents };
        }
        let far = rng.range(0.0, 0.7) * (pair(&two).a.reach + pair(&two).b.reach);
        two.b.frame.origin = scaled(rng.unit(), far);
        let (found, gap) = ask(&two, 0.02);
        if gap > 0.0 {
            continue;
        }
        across += usize::from(found.count == 1 && found.points[0].feature >= CROSSING);
        let room = 1e-5 + 1e-4 + 0.05 * larger(-gap, 0.0);
        if let Err(wrong) = contact_is_right(&two, 0.02, gap, &found, (room, 1e-6)) {
            panic!("case {case}: {wrong}\n{found:?}\n{two:?}");
        }
    }
    println!("{across} pairs whose edges cross");
    assert!(across > 3_000, "{across}");
}

/// Box A at the origin and box B, both with their half extents; and the contact as names, places on
/// A and gaps.
fn boxes(
    a: [f32; 3],
    turn_a: Quat,
    b: [f32; 3],
    at: [f32; 3],
    turn_b: Quat,
) -> Vec<(u32, V3, f64)> {
    let posed = |[x, y, z]: [f32; 3], [px, py, pz]: [f32; 3], turn| Posed {
        geometry: Geometry::Box {
            half_extents: Vec3::new(x, y, z),
        },
        frame: Frame::new(Vec3::new(px, py, pz), turn),
    };
    let two = Two {
        a: posed(a, [0.0; 3], turn_a),
        b: posed(b, at, turn_b),
        hulls: Vec::new(),
    };
    let (found, _) = ask(&two, 0.02);
    found.points[..found.count as usize]
        .iter()
        .map(|p| (p.feature, wide(p.on_a), f64::from(p.separation)))
        .collect()
}

const LEVEL_TURN: Quat = Quat {
    x: 0.0,
    y: 0.0,
    z: 0.0,
    w: 1.0,
};

/// 45 degrees about X, or about Z: the box stands on an edge.
const ON_AN_EDGE: [Quat; 2] = [
    Quat {
        x: 0.382_683_43,
        y: 0.0,
        z: 0.0,
        w: 0.923_879_5,
    },
    Quat {
        x: 0.0,
        y: 0.0,
        z: 0.382_683_43,
        w: 0.923_879_5,
    },
];

/// Two equal boxes, one flush on the other, that rock by less than rounding: now the one face is the
/// reference and now the other, and the four names stay.
#[test]
fn a_flush_stack_keeps_its_names_whichever_face_is_the_reference() {
    let mut rng = Rng(653);
    let one = Vec3::new(1.0, 1.0, 1.0);
    let geometry = Geometry::Box { half_extents: one };
    let mut references = [0usize; 2];
    for _ in 0..2_000 {
        let mut near = |far: f64| [0; 3].map(|_: i32| rng.range(-far, far));
        let ([x, y, z], at) = (near(1e-7), near(3e-7));
        let mut frame = Frame::new(Vec3::ZERO, LEVEL_TURN);
        frame.rows = [[1.0, -z, y], [z, 1.0, -x], [-y, x, 1.0]];
        frame.origin = add([0.0, 2.0, 0.0], at);
        let two = Two {
            a: Posed {
                geometry,
                frame: Frame::new(Vec3::ZERO, LEVEL_TURN),
            },
            b: Posed { geometry, frame },
            hulls: Vec::new(),
        };
        // Along a normal that is a little nearer to the one face, and then to the other.
        let pair = pair(&two);
        let faces = [pair.a.core, pair.b.core].map(|core| core.faces().expect("a polytope"));
        let solids = Solids { pair: &pair, faces };
        for (k, normal) in [[0.0, 1.0, 0.0], frame.rows.map(|row| row[1])]
            .into_iter()
            .enumerate()
        {
            let contact = solids.on_faces(normal, 0.02, 1e-5).expect("two faces");
            let names: Vec<u32> = contact.spots().iter().map(|spot| spot.id).collect();
            assert_eq!(names, [2, 3, 6, 7].map(corner_of_a), "{normal:?}");
            let into_a = negated(pair.between.turn_back(normal));
            let lean = |core, faces, out| leaning_face(core, faces, out).map(|(_, lean)| lean);
            let of_a = lean(&pair.a.core, faces[0], normal) <= lean(&pair.b.core, faces[1], into_a);
            references[usize::from(of_a)] += 1;
            assert_eq!(of_a, k == 0);
        }
    }
    assert_eq!(references, [2_000; 2]);
}

fn assert_places(got: &[(u32, V3, f64)], want: &[(u32, V3, f64)]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, w) in got.iter().zip(want) {
        let near = length(sub(g.1, w.1)) < 1e-6 && (g.2 - w.2).abs() < 1e-6;
        assert!(g.0 == w.0 && near, "{got:?}, not {want:?}");
    }
}

#[test]
fn boxes_that_can_be_worked_out_by_hand() {
    let one = [1.0; 3];
    // B on top of A, moved to the side: a corner of A, a corner of B and two crossings. Corner `k` is
    // on the upper side of X, Y, Z if its bits 1, 2, 4 are set.
    let gap = -1.0 / 1024.0;
    let got = boxes(
        one,
        LEVEL_TURN,
        one,
        [0.5, 2.0 + gap as f32, 0.25],
        LEVEL_TURN,
    );
    let want = [
        (corner_of_a(7), [1.0, 1.0, 1.0], gap),
        (corner_of_b(0), [-0.5, 1.0, -0.75], gap),
        (crossing_of([3, 7], [0, 1]), [1.0, 1.0, -0.75], gap),
        (crossing_of([6, 7], [0, 4]), [-0.5, 1.0, 1.0], gap),
    ];
    assert_places(&got, &want);

    // Flush: every corner is one of both, and has the name of A's.
    let got = boxes(one, LEVEL_TURN, one, [0.0, 2.0, 0.0], LEVEL_TURN);
    let corner = |k: u8, x: f64, z: f64| (corner_of_a(k), [x, 1.0, z], 0.0);
    let want = [
        corner(2, -1.0, -1.0),
        corner(3, 1.0, -1.0),
        corner(6, -1.0, 1.0),
        corner(7, 1.0, 1.0),
    ];
    assert_places(&got, &want);

    // On an edge along X, shorter than A and then longer. After a turn of 45 degrees about X the
    // height of a corner is (y - z) / sqrt 2, so the lower edge of B is the one from corner 4 to 5, where
    // y is below zero and z above. Its sides are too steep to be inside the margin.
    let up = (1.0 + core::f64::consts::SQRT_2) as f32;
    let got = boxes(
        one,
        LEVEL_TURN,
        [0.5, 1.0, 1.0],
        [0.25, up, 0.0],
        ON_AN_EDGE[0],
    );
    let want = [
        (corner_of_b(4), [-0.25, 1.0, 0.0], 0.0),
        (corner_of_b(5), [0.75, 1.0, 0.0], 0.0),
    ];
    assert_places(&got, &want);
    let got = boxes(
        one,
        LEVEL_TURN,
        [3.0, 1.0, 1.0],
        [0.25, up, 0.0],
        ON_AN_EDGE[0],
    );
    let want = [
        (crossing_of([2, 6], [4, 5]), [-1.0, 1.0, 0.0], 0.0),
        (crossing_of([3, 7], [4, 5]), [1.0, 1.0, 0.0], 0.0),
    ];
    assert_places(&got, &want);

    // Two edges across each other. The upper edge of A, turned by 45 degrees about Z, is the one from
    // corner 3 to 7: X and Y are above zero there.
    let up = (2.0 * core::f64::consts::SQRT_2) as f32 - 0.125;
    let got = boxes(one, ON_AN_EDGE[1], one, [0.25, up, 0.5], ON_AN_EDGE[0]);
    let deep = f64::from(up) - 2.0 * core::f64::consts::SQRT_2;
    assert_places(
        &got,
        &[(crossing_of([3, 7], [4, 5]), [1.0, 1.0, 0.5], deep)],
    );
}
