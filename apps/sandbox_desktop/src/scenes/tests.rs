//! What every scene promises in its "correct looks like", checked without a window. The
//! engine's own correctness is the acceptance tests' business; these tests hold that the
//! scenes show what their texts say.

use super::*;
use crate::camera::{dot, scale, sub, unit};
use phys_world::Aabb;

fn opened(key: &str) -> Stage {
    let scene = SCENES
        .iter()
        .find(|scene| scene.key == key)
        .expect("a scene");
    (scene.build)().expect("the scene builds")
}

fn press(stage: &mut Stage, key: &str) {
    let scene = SCENES
        .iter()
        .find(|scene| scene.key == key)
        .expect("a scene");
    let (_, button) = scene.button.expect("the scene has a button");
    button(stage);
}

fn wide(v: Vec3) -> V3 {
    [v.x, v.y, v.z].map(f64::from)
}

fn box_of(stage: &Stage, shape: ShapeHandle) -> Aabb {
    let entry = stage.boxes.iter().find(|entry| entry.shape == shape);
    entry.expect("every shape has a box").aabb
}

#[test]
fn the_scenes_have_texts_and_their_own_keys() {
    for (at, scene) in SCENES.iter().enumerate() {
        assert_eq!(scene.key, format!("s{}", at + 1));
        for text in [scene.title, scene.todo, scene.right, scene.wrong] {
            assert!(text.len() > 10, "{}", scene.key);
        }
    }
}

#[test]
fn every_scene_runs_for_ten_seconds_without_a_refused_command() {
    for scene in SCENES {
        let mut stage = (scene.build)().expect("the scene builds");
        for tick in 1..=600 {
            stage.one_tick_of_time();
            assert_eq!(stage.world.tick(), tick, "{}", scene.key);
            assert_eq!((stage.refused, stage.message.as_str()), (None, ""));
            assert_eq!(stage.dropped, 0);
        }
    }
}

/// S1: "the pairs are the ones the last tick began with". With no kinematic body a pair is
/// two boxes that overlap, one of them of a dynamic body, and here all are.
#[test]
fn s1_shows_the_pairs_of_the_boxes_before_the_tick() {
    let mut stage = opened("s1");
    stage.refresh();
    let mut seen = 0;
    for _ in 0..240 {
        let before = stage.boxes.clone();
        // The script may set a body back first, and its box with it.
        let start: Vec<f32> = heights(&stage);
        stage.one_tick_of_time();
        stage.refresh();
        let set_back = heights(&stage)
            .iter()
            .zip(&start)
            .any(|(now, then)| now > then);
        if set_back {
            continue;
        }
        let mut wanted = Vec::new();
        for (at, a) in before.iter().enumerate() {
            for b in &before[at + 1..] {
                if a.aabb.overlaps(&b.aabb) {
                    wanted.push(ShapePair {
                        a: a.shape,
                        b: b.shape,
                    });
                }
            }
        }
        assert_eq!(stage.pairs, wanted);
        seen += wanted.len();
    }
    assert!(seen > 1000, "there is something to see: {seen}");
}

fn heights(stage: &Stage) -> Vec<f32> {
    let height = |thing: &Thing| stage.world.body_state(thing.body).map(|s| s.position.y);
    stage.things.iter().filter_map(|t| height(t).ok()).collect()
}

/// S2: in every picture in which a cube has reached a ball's place, the pair is there. In
/// most of the first such pictures the two boxes were apart before the tick, so only the
/// cube's motion box can have found it (`MATH.md` 5.3).
#[test]
fn s2_has_the_pair_in_the_first_picture_in_which_a_cube_reaches_a_ball() {
    let mut stage = opened("s2");
    stage.refresh();
    let cubes: Vec<ShapeHandle> = stage
        .watched
        .iter()
        .map(|(_, body)| {
            let thing = stage.things.iter().find(|thing| thing.body == *body);
            thing.expect("a cube").shape
        })
        .collect();
    let balls: Vec<ShapeHandle> = stage
        .things
        .iter()
        .filter(|thing| matches!(thing.desc.kind, ShapeKind::Sphere { .. }))
        .map(|thing| thing.shape)
        .collect();
    let mut reached = 0;
    let mut only_by_the_motion = 0;
    for _ in 0..600 {
        let before = stage.boxes.clone();
        stage.one_tick_of_time();
        stage.refresh();
        for (cube, (_, body)) in cubes.iter().zip(&stage.watched) {
            let middle = stage.place_of(*body).expect("alive");
            for ball in &balls {
                let aabb = box_of(&stage, *ball);
                let off = sub(wide((aabb.min + aabb.max).scale(0.5)), middle);
                let half = f64::from(s2_sizes::CUBE + s2_sizes::BALL);
                if off.iter().any(|d| d.abs() > half) {
                    continue;
                }
                reached += 1;
                let is = |pair: &ShapePair| (pair.a, pair.b) == (*ball, *cube);
                assert!(stage.pairs.iter().any(is), "no pair on the ball");
                let was = |shape| before.iter().find(|entry| entry.shape == shape);
                let (a, b) = (was(*ball).expect("a box"), was(*cube).expect("a box"));
                if !a.aabb.overlaps(&b.aabb) {
                    only_by_the_motion += 1;
                }
            }
        }
    }
    assert!(reached > 100, "cubes pass balls: {reached}");
    assert!(only_by_the_motion > 50, "{only_by_the_motion}");
}

#[test]
fn s2_every_ball_by_the_ground_is_in_a_pair_with_it() {
    let mut stage = opened("s2");
    stage.one_tick_of_time();
    stage.refresh();
    let ground = stage.things[0].shape;
    let low = stage.things.iter().filter(|thing| {
        let place = stage.place_of(thing.body).expect("alive");
        thing.shape != ground && place[1] < 0.1
    });
    let mut count = 0;
    for thing in low {
        let pair = ShapePair {
            a: ground,
            b: thing.shape,
        };
        assert!(stage.pairs.contains(&pair));
        count += 1;
    }
    assert_eq!(count, 210);
}

/// S3: a ray through the gap goes through both boxes and hits neither capsule.
#[test]
fn s3_a_ray_through_the_gap_hits_neither_capsule() {
    let mut stage = opened("s3");
    stage.refresh();
    let ray = Stage::ray_from([0.0, 0.0, 9.0], [0.0, 0.0, -1.0], 1000.0);
    stage.probe_with(Some(ray));
    for thing in &stage.things[..2] {
        let aabb = box_of(&stage, thing.shape);
        assert!(aabb.min.x < 0.0 && aabb.max.x > 0.0);
        assert!(aabb.min.y < 0.0 && aabb.max.y > 0.0);
        assert!(stage.probe.hits.iter().all(|hit| hit.shape != thing.shape));
    }
    // And a ray at the middle of a capsule hits it, on its surface.
    let capsules = [stage.things[0], stage.things[1]];
    for thing in capsules {
        let place = stage.place_of(thing.body).expect("alive");
        let eye = [place[0], place[1], 9.0];
        stage.probe_with(Some(Stage::ray_from(eye, [0.0, 0.0, -1.0], 1000.0)));
        let hit = stage.probe.nearest.expect("a hit");
        assert_eq!(hit.shape, thing.shape);
        assert!((f64::from(hit.point.z) - 0.15).abs() < 1e-5, "{hit:?}");
        assert!(dot(wide(hit.normal), [0.0, 0.0, 1.0]) > 0.9999);
        assert_eq!(stage.probe.hits[0], hit);
    }
}

#[test]
fn s3_the_volumes_touch_what_they_stand_on_and_a_held_probe_stays() {
    let mut stage = opened("s3");
    for kind in [ProbeKind::Sphere, ProbeKind::Box] {
        stage.probe.kind = kind;
        stage.probe.held = false;
        stage.probe.size = 0.05;
        for thing in stage.things.clone() {
            let place = stage.place_of(thing.body).expect("alive");
            // The middle of the body, as far away as the probe is deep.
            let toward = unit([0.3, -0.2, -1.0]);
            let eye = sub(place, scale(toward, stage.probe.depth));
            stage.probe_with(Some(Stage::ray_from(eye, toward, 1000.0)));
            assert_eq!(stage.probe.error, None);
            let there: Vec<_> = stage
                .things
                .iter()
                .filter(|t| t.body == thing.body)
                .collect();
            assert!(there.iter().any(|t| stage.probe.touched.contains(&t.shape)));
        }
        stage.probe.held = true;
        let (at, touched) = (stage.probe.at, stage.probe.touched.clone());
        stage.probe_with(Some(Stage::ray_from([0.0; 3], [0.0, 1.0, 0.0], 5.0)));
        assert_eq!((stage.probe.at, &stage.probe.touched), (at, &touched));
    }
}

/// S4: 10 pairs, 15, and the seventh cube asks for 21; nothing moves until there is room.
#[test]
fn s4_refuses_the_step_at_the_seventh_cube_and_goes_on_after_the_reserve() {
    let mut stage = opened("s4");
    stage.one_tick_of_time();
    assert_eq!(stage.report.expect("a step").pairs, 10);
    press(&mut stage, "s4");
    stage.one_tick_of_time();
    assert_eq!(stage.report.expect("a step").pairs, 15);
    press(&mut stage, "s4");
    let hash = stage.world.state_hash();
    for _ in 0..30 {
        stage.one_tick_of_time();
        let refused = PhysError::CapacityExceeded {
            kind: CapacityKind::Pairs,
            needed: 21,
        };
        assert_eq!(stage.refused, Some(refused));
        assert_eq!((stage.world.tick(), stage.world.state_hash()), (2, hash));
    }
    stage.reserve();
    assert_eq!(stage.world.capacity(CapacityKind::Pairs), 21);
    stage.one_tick_of_time();
    assert_eq!((stage.refused, stage.world.tick()), (None, 3));
    assert_eq!(stage.report.expect("a step").pairs, 21);
}

/// S5: two runs from one save are the same, with both kinds of restore and with rebuilds.
#[test]
fn s5_a_second_run_from_the_save_is_the_first_one_again() {
    for from_image in [false, true] {
        let mut stage = opened("s5");
        for _ in 0..40 {
            stage.one_tick_of_time();
        }
        stage.save_now();
        for _ in 0..300 {
            stage.one_tick_of_time();
        }
        assert_eq!(stage.save.as_ref().expect("saved").compared, 0);
        stage.restore(from_image);
        assert!(stage.message.ends_with("the saved one"));
        assert!(!stage.message.contains("NOT"));
        assert_eq!(stage.world.tick(), 40);
        for tick in 0..350 {
            if tick % 50 == 7 {
                stage.rebuild();
                assert!(stage.message.contains("the same as before"));
            }
            stage.one_tick_of_time();
        }
        let save = stage.save.as_ref().expect("saved");
        assert_eq!((save.compared, save.different), (300, 0));
        let (tick, first, now) = save.last.expect("compared");
        assert_eq!((tick, first), (340, now));
        assert!(now.pairs > 0);
    }
}

/// The comparison is a real one: another run is not taken for the same.
#[test]
fn s5_a_changed_run_is_neither_kept_nor_called_the_same() {
    let mut stage = opened("s5");
    stage.save_now();
    for _ in 0..50 {
        stage.one_tick_of_time();
    }
    // A spawn after the restore: the comparison stops.
    stage.restore(false);
    stage.spawn(Kind::Box, [0.0; 3], 1);
    let shapes = stage.things.len();
    for _ in 0..20 {
        stage.one_tick_of_time();
    }
    assert_eq!(stage.save.as_ref().expect("saved").compared, 0);
    // It is gone after the next restore, from the world and from the list.
    stage.restore(true);
    assert_eq!(stage.things.len(), shapes - 1);
    assert_eq!(
        stage.world.in_use(CapacityKind::Shapes) as usize,
        shapes - 1
    );
    // A command the stage is not told of makes another run, and the panel says so.
    let body = stage.things[0].body;
    let impulse = Vec3::new(10.0, 0.0, 0.0);
    let state = stage.world.body_state(body).expect("alive");
    stage
        .world
        .apply_impulse(body, impulse, state.position)
        .expect("a dynamic body");
    for _ in 0..10 {
        stage.one_tick_of_time();
    }
    let save = stage.save.as_ref().expect("saved");
    assert_eq!((save.compared, save.different), (10, 10));
}

/// S6: the counter goes from 0 to 4, one at a time, at the times the text gives, and no
/// body is stopped.
#[test]
fn s6_counts_the_bodies_that_leave_and_lets_them_fly() {
    let mut stage = opened("s6");
    let mut counts = vec![(0, stage.world.out_of_range_bodies())];
    for tick in 1..=300 {
        stage.one_tick_of_time();
        let now = stage.world.out_of_range_bodies();
        let last = counts.last().expect("one").1;
        if now != last {
            assert_eq!(now, last + 1);
            counts.push((tick, now));
        }
    }
    assert_eq!(counts.len(), 5, "{counts:?}");
    // The text: after about 1.6, 2, 3 and 4 seconds.
    for ((tick, _), seconds) in counts[1..].iter().zip([1.6, 2.0, 3.0, 4.0]) {
        assert!(
            (f64::from(*tick) / 60.0 - seconds).abs() < 0.06,
            "{counts:?}"
        );
    }
    for (name, body) in &stage.watched[..3] {
        let state = stage.world.body_state(*body).expect("alive");
        assert!(state.position.x > s6_bound::BOUND, "{name}");
        assert_eq!(state.linear_velocity, Vec3::new(4.0, 0.0, 0.0));
    }
    let bodies = stage.world.in_use(CapacityKind::Bodies);
    press(&mut stage, "s6");
    assert!(stage.message.contains("InvalidArgument"));
    assert_eq!(stage.world.in_use(CapacityKind::Bodies), bodies);
}

/// S7: equal steps for the kinematic body at one height, longer and longer ones for the
/// dynamic body, none for the static one.
#[test]
fn s7_the_marks_are_where_the_text_says() {
    let mut stage = opened("s7");
    for _ in 0..240 {
        stage.one_tick_of_time();
    }
    assert_eq!(stage.trail.len(), 12 * 3);
    let marks = |body: usize| -> Vec<V3> {
        stage
            .trail
            .iter()
            .skip(body)
            .step_by(3)
            .map(|p| wide(*p))
            .collect()
    };
    let steps =
        |marks: &[V3]| -> Vec<V3> { marks.windows(2).map(|pair| sub(pair[1], pair[0])).collect() };
    let half_a_metre = f64::from(s7_kinematic::SPEED) / 3.0;
    for step in steps(&marks(0)) {
        assert!((step[0] - half_a_metre).abs() < 1e-5, "{step:?}");
        assert_eq!([step[1], step[2]], [0.0, 0.0]);
    }
    let falls = steps(&marks(1));
    for pair in falls.windows(2) {
        assert!(pair[1][1] < pair[0][1] && pair[0][1] < 0.0);
    }
    assert!(steps(&marks(2)).iter().all(|step| *step == [0.0; 3]));
    // The damping is on: without it the dynamic body would fall faster.
    let body = stage.watched[1].1;
    let speed = -stage
        .world
        .body_state(body)
        .expect("alive")
        .linear_velocity
        .y;
    let free = 9.81 * 4.0;
    let damped = 9.81 / s7_kinematic::DAMPING * (1.0 - (-s7_kinematic::DAMPING * 4.0).exp());
    assert!(
        (speed - damped).abs() < 0.2 && speed < 0.6 * free,
        "{speed} {damped}"
    );
}

/// The checklist's item 6: the panel's numbers.
#[test]
fn awake_and_asleep_are_counted_by_body() {
    let mut stage = opened("s3");
    let moving = stage.things.len() - 2 - 2; // two static capsules; three shapes, one body
    assert_eq!(stage.awake_and_asleep(), (moving as u32, 0));
    stage.selected = Some(stage.things[5].body);
    stage.toggle_sleep();
    assert_eq!(stage.awake_and_asleep(), (moving as u32 - 1, 1));
    stage.toggle_sleep();
    assert_eq!(stage.awake_and_asleep(), (moving as u32, 0));
}

#[test]
fn a_spawn_that_finds_no_room_says_how_many_were_made() {
    let mut stage = opened("s4");
    let room = stage.world.capacity(CapacityKind::Bodies);
    let free = room - stage.world.in_use(CapacityKind::Bodies);
    stage.spawn(Kind::Sphere, [0.0; 3], free + 10);
    assert!(
        stage
            .message
            .starts_with(&format!("{free} of {}", free + 10))
    );
    assert_eq!(stage.world.in_use(CapacityKind::Bodies), room);
    assert_eq!(stage.things.len(), room as usize);
}
