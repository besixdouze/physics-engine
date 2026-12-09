//! Kill-test harness for Rapier (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
//!
//! NOT engine code and not part of the engine workspace. It is a thin shell around Rapier's
//! public API: it builds what the driver (`tools/comparison/kt/driver.py`) asks for, steps, and
//! prints body states as raw `f32` bit patterns. The scenes, the rounding, the host loops and
//! every pass rule live in the Python driver and judge, once, for all engines. Nothing here
//! applies a force or an impulse: a grabber is one of Rapier's own joints (KT-3, "What counts as
//! a grabber on an outside engine").
//!
//! Protocol: one command per line on stdin (see `tools/comparison/README.md`). Only `info`,
//! `world`, `get` and `force` answer with one line on stdout.

use rapier3d::prelude::*;
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

/// The tick of every kill test: 60 Hz. Rapier's own default `dt` is the same value.
const TICK: f32 = 1.0 / 60.0;
/// KT-3: "its force limited to 400 N".
const GRAB_MAX_FORCE: f32 = 400.0;
/// KT-3, "Spring settings as a stiffness": k = m (2 pi f)^2 and c = 2 z m (2 pi f) with m = 20 kg,
/// f = 5 Hz, z = 1. Rapier's motors take a stiffness and a damping, not a frequency.
const GRAB_MASS: f64 = 20.0;
const GRAB_HERTZ: f64 = 5.0;
const GRAB_RATIO: f64 = 1.0;

#[derive(Clone, Copy, PartialEq)]
enum Candidate {
    /// No grabber is used in this world (KT-2).
    None,
    /// `SpringJoint` with rest length 0: the three linear axes coupled into one, a force-based
    /// position motor on it, the motor's `max_force` set to 400 N.
    Spring,
    /// `GenericJoint` with no locked axis and one force-based position motor on each linear axis,
    /// each motor's `max_force` set to 400 N.
    Motors,
}

#[derive(Clone, Copy, PartialEq)]
enum TargetMode {
    /// The world end of the joint is an anchor on one fixed body at the origin; the driver moves
    /// the anchor.
    Anchor,
    /// The world end is a position-based kinematic body; the driver moves it with
    /// `set_next_kinematic_translation`.
    Kinematic,
}

struct Grab {
    joint: ImpulseJointHandle,
    mover: Option<RigidBodyHandle>,
}

struct Sim {
    world: PhysicsWorld,
    cubes: BTreeMap<u32, RigidBodyHandle>,
    grabs: BTreeMap<u32, Grab>,
    fixed: Option<RigidBodyHandle>,
    candidate: Candidate,
    mode: TargetMode,
    /// `Some(flag)`: set the body's CCD flag to it. `None`: leave the builder's default.
    body_ccd: Option<bool>,
}

fn fail(msg: &str) -> ! {
    eprintln!("kt_rapier: {msg}");
    std::process::exit(2);
}

fn num(words: &[&str], i: usize) -> f64 {
    words
        .get(i)
        .and_then(|w| w.parse::<f64>().ok())
        .unwrap_or_else(|| fail(&format!("bad number at word {i} of: {}", words.join(" "))))
}

fn vec3(words: &[&str], i: usize) -> Vector {
    Vector::new(num(words, i) as f32, num(words, i + 1) as f32, num(words, i + 2) as f32)
}

fn hex3(out: &mut String, v: Vector) {
    for c in [v.x, v.y, v.z] {
        out.push_str(&format!(" {:08x}", c.to_bits()));
    }
}

fn new_world(words: &[&str]) -> (Sim, String) {
    // world gx gy gz mult slop ccd candidate mode [iters=N]
    let mut world = PhysicsWorld::new();
    world.gravity = vec3(words, 1);
    let mult = num(words, 4) as usize;
    let d = IntegrationParameters::default();
    {
        let p = &mut world.integration_parameters;
        p.dt = TICK;
        // "Every solver count the engine has ... at twice its default; at four times."
        p.num_solver_iterations = d.num_solver_iterations * mult;
        p.num_internal_pgs_iterations = d.num_internal_pgs_iterations * mult;
        p.num_internal_stabilization_iterations = d.num_internal_stabilization_iterations * mult;
        if words[5] != "default" {
            p.normalized_allowed_linear_error = num(words, 5) as f32;
        }
        // Only for the extra run that is outside the kill test's grid (kt/extra.py): Rapier's
        // documentation advises 8 to 12 solver iterations for stacks, the other counts as they are.
        if let Some(n) = words.get(9).and_then(|w| w.strip_prefix("iters=")) {
            p.num_solver_iterations =
                n.parse().unwrap_or_else(|_| fail("bad iters= value"));
        }
    }
    let body_ccd = match words[6] {
        "default" => None,
        // `max_ccd_substeps = 0` is Rapier's documented switch for all CCD in the world.
        "off" => {
            world.integration_parameters.max_ccd_substeps = 0;
            Some(false)
        }
        "on" => Some(true),
        other => fail(&format!("unknown ccd setting {other}")),
    };
    let candidate = match words[7] {
        "none" => Candidate::None,
        "spring" => Candidate::Spring,
        "motors" => Candidate::Motors,
        other => fail(&format!("unknown candidate {other}")),
    };
    let mode = match words[8] {
        "anchor" => TargetMode::Anchor,
        "kinematic" => TargetMode::Kinematic,
        other => fail(&format!("unknown target mode {other}")),
    };
    let p = &world.integration_parameters;
    let reply = format!(
        "ok dt={} num_solver_iterations={} num_internal_pgs_iterations={} \
         num_internal_stabilization_iterations={} normalized_allowed_linear_error={} \
         length_unit={} max_ccd_substeps={} body_ccd_enabled={} \
         normalized_prediction_distance={} normalized_max_corrective_velocity={} \
         contact_softness_hz={} contact_softness_ratio={} static_contact_softness_hz={} \
         static_contact_softness_ratio={} warmstart_coefficient={} warmstart_joints={} \
         contact_clustering={} contact_recycling={} friction_in_bias_pass={} friction_model={:?}",
        p.dt,
        p.num_solver_iterations,
        p.num_internal_pgs_iterations,
        p.num_internal_stabilization_iterations,
        p.normalized_allowed_linear_error,
        p.length_unit,
        p.max_ccd_substeps,
        match body_ccd {
            None => "default(false)".to_string(),
            Some(f) => f.to_string(),
        },
        p.normalized_prediction_distance,
        p.normalized_max_corrective_velocity,
        p.contact_softness.natural_frequency,
        p.contact_softness.damping_ratio,
        p.static_contact_softness.natural_frequency,
        p.static_contact_softness.damping_ratio,
        p.warmstart_coefficient,
        p.warmstart_joints,
        p.contact_clustering,
        p.contact_recycling,
        p.friction_in_bias_pass,
        p.friction_model,
    );
    let sim = Sim {
        world,
        cubes: BTreeMap::new(),
        grabs: BTreeMap::new(),
        fixed: None,
        candidate,
        mode,
        body_ccd,
    };
    (sim, reply)
}

impl Sim {
    fn add_static(&mut self, words: &[&str]) {
        // static hx hy hz px py pz friction restitution
        let h = vec3(words, 1);
        let collider = ColliderBuilder::cuboid(h.x, h.y, h.z)
            .translation(vec3(words, 4))
            .friction(num(words, 7) as f32)
            .restitution(num(words, 8) as f32);
        // A collider with no parent body is Rapier's static geometry.
        self.world.colliders.insert(collider);
    }

    fn add_cube(&mut self, words: &[&str]) {
        // cube id side mass px py pz friction restitution
        let id = num(words, 1) as u32;
        let half = (num(words, 2) / 2.0) as f32;
        let mut body = RigidBodyBuilder::dynamic()
            .translation(vec3(words, 4))
            // "sleeping disabled": KT-2's text, and KT-3's since D-032. It matters in KT-3 too:
            // with sleeping allowed the cube falls asleep in several of its cases (gate review
            // of Phase 2, section 6.3).
            .can_sleep(false);
        if let Some(flag) = self.body_ccd {
            body = body.ccd_enabled(flag);
        }
        let handle = self.world.bodies.insert(body);
        // `mass` makes Rapier scale the cuboid's own inertia: m s^2 / 6 for a cube.
        let collider = ColliderBuilder::cuboid(half, half, half)
            .mass(num(words, 3) as f32)
            .friction(num(words, 7) as f32)
            .restitution(num(words, 8) as f32);
        self.world.colliders.insert_with_parent(collider, handle, &mut self.world.bodies);
        self.cubes.insert(id, handle);
    }

    fn get(&self) -> String {
        let mut out = String::from("s");
        for handle in self.cubes.values() {
            let b = &self.world.bodies[*handle];
            hex3(&mut out, b.translation());
            let q = b.rotation();
            for c in [q.x, q.y, q.z, q.w] {
                out.push_str(&format!(" {:08x}", c.to_bits()));
            }
            hex3(&mut out, b.linvel());
            hex3(&mut out, b.angvel());
        }
        out
    }

    fn set(&mut self, words: &[&str]) {
        // set id px py pz qx qy qz qw vx vy vz wx wy wz   (written back with wake_up = false)
        let id = num(words, 1) as u32;
        let handle = *self.cubes.get(&id).unwrap_or_else(|| fail("set: unknown cube"));
        let rot = Rotation::from_xyzw(
            num(words, 5) as f32,
            num(words, 6) as f32,
            num(words, 7) as f32,
            num(words, 8) as f32,
        );
        let b = &mut self.world.bodies[handle];
        b.set_position(Pose::from_parts(vec3(words, 2), rot), false);
        b.set_linvel(vec3(words, 9), false);
        b.set_angvel(vec3(words, 12), false);
    }

    fn grab(&mut self, words: &[&str]) {
        // grab gid cube ax ay az tx ty tz
        let gid = num(words, 1) as u32;
        let cube = *self
            .cubes
            .get(&(num(words, 2) as u32))
            .unwrap_or_else(|| fail("grab: unknown cube"));
        let anchor = vec3(words, 3);
        let target = vec3(words, 6);
        let (body1, anchor1, mover) = match self.mode {
            TargetMode::Anchor => {
                let fixed = match self.fixed {
                    Some(h) => h,
                    None => {
                        let h = self.world.bodies.insert(RigidBodyBuilder::fixed());
                        self.fixed = Some(h);
                        h
                    }
                };
                // The fixed body sits at the origin, so its local frame is the world frame.
                (fixed, target, None)
            }
            TargetMode::Kinematic => {
                let h = self
                    .world
                    .bodies
                    .insert(RigidBodyBuilder::kinematic_position_based().translation(target));
                (h, Vector::ZERO, Some(h))
            }
        };
        let w = 2.0 * std::f64::consts::PI * GRAB_HERTZ;
        let stiffness = (GRAB_MASS * w * w) as f32;
        let damping = (2.0 * GRAB_RATIO * GRAB_MASS * w) as f32;
        let data: GenericJoint = match self.candidate {
            Candidate::Spring => {
                let mut j = SpringJointBuilder::new(0.0, stiffness, damping)
                    .local_anchor1(anchor1)
                    .local_anchor2(anchor)
                    .build();
                j.data.set_motor_max_force(JointAxis::LinX, GRAB_MAX_FORCE);
                j.into()
            }
            Candidate::Motors => {
                let mut b = GenericJointBuilder::new(JointAxesMask::empty())
                    .local_anchor1(anchor1)
                    .local_anchor2(anchor);
                for axis in [JointAxis::LinX, JointAxis::LinY, JointAxis::LinZ] {
                    b = b
                        .motor_position(axis, 0.0, stiffness, damping)
                        .motor_model(axis, MotorModel::ForceBased)
                        .motor_max_force(axis, GRAB_MAX_FORCE);
                }
                b.build()
            }
            Candidate::None => fail("grab: this world has no grabber candidate"),
        };
        let joint = self.world.impulse_joints.insert(body1, cube, data, true);
        self.grabs.insert(gid, Grab { joint, mover });
    }

    fn target(&mut self, words: &[&str]) {
        // target gid tx ty tz
        let gid = num(words, 1) as u32;
        let t = vec3(words, 2);
        let g = self.grabs.get(&gid).unwrap_or_else(|| fail("target: unknown grabber"));
        match g.mover {
            None => {
                self.world
                    .impulse_joints
                    .get_mut(g.joint, true)
                    .unwrap_or_else(|| fail("target: joint is gone"))
                    .data
                    .set_local_anchor1(t);
            }
            Some(mover) => self.world.bodies[mover].set_next_kinematic_translation(t),
        }
    }

    fn release(&mut self, words: &[&str]) {
        let gid = num(words, 1) as u32;
        let g = self.grabs.remove(&gid).unwrap_or_else(|| fail("release: unknown grabber"));
        self.world.impulse_joints.remove(g.joint, true);
        if let Some(mover) = g.mover {
            self.world.remove_body(mover);
        }
    }

    fn force(&self, words: &[&str]) -> String {
        // Rapier stores the joint's impulses (`ImpulseJoint::impulses`), not a force. The first
        // three components are printed as stored.
        let gid = num(words, 1) as u32;
        let g = self.grabs.get(&gid).unwrap_or_else(|| fail("force: unknown grabber"));
        let j = self
            .world
            .impulse_joints
            .get(g.joint)
            .unwrap_or_else(|| fail("force: joint is gone"));
        format!(
            "f {:08x} {:08x} {:08x}",
            j.impulses[0].to_bits(),
            j.impulses[1].to_bits(),
            j.impulses[2].to_bits()
        )
    }
}

fn info() -> String {
    let d = IntegrationParameters::default();
    let b = RigidBodyBuilder::dynamic().build();
    let w = 2.0 * std::f64::consts::PI * GRAB_HERTZ;
    format!(
        "info engine=rapier3d version=0.36.1 features=default(dim3,f32,std) real=f32 \
         default_num_solver_iterations={} default_num_internal_pgs_iterations={} \
         default_num_internal_stabilization_iterations={} \
         default_normalized_allowed_linear_error={} default_max_ccd_substeps={} \
         body_linear_damping={} body_angular_damping={} body_gyroscopic_forces_enabled={} \
         body_ccd_enabled_default={} body_additional_solver_iterations={} \
         friction_combine_rule=Average restitution_combine_rule=Average \
         grab_spring_form=stiffness_and_damping grab_stiffness={} grab_damping={} \
         grab_max_force={} grab_motor_model=ForceBased joint_force_unit=impulse_as_stored \
         threads=1",
        d.num_solver_iterations,
        d.num_internal_pgs_iterations,
        d.num_internal_stabilization_iterations,
        d.normalized_allowed_linear_error,
        d.max_ccd_substeps,
        b.linear_damping(),
        b.angular_damping(),
        b.gyroscopic_forces_enabled(),
        b.is_ccd_enabled(),
        b.additional_solver_iterations(),
        (GRAB_MASS * w * w) as f32,
        (2.0 * GRAB_RATIO * GRAB_MASS * w) as f32,
        GRAB_MAX_FORCE,
    )
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut sim: Option<Sim> = None;
    for line in stdin.lock().lines() {
        let line = line.unwrap_or_else(|e| fail(&format!("read error: {e}")));
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(&cmd) = words.first() else { continue };
        let mut reply: Option<String> = None;
        match cmd {
            "info" => reply = Some(info()),
            "world" => {
                let (s, r) = new_world(&words);
                sim = Some(s);
                reply = Some(r);
            }
            "quit" => break,
            _ => {
                let s = sim.as_mut().unwrap_or_else(|| fail("no world yet"));
                match cmd {
                    "static" => s.add_static(&words),
                    "cube" => s.add_cube(&words),
                    "step" => s.world.step(),
                    "get" => reply = Some(s.get()),
                    "set" => s.set(&words),
                    "grab" => s.grab(&words),
                    "target" => s.target(&words),
                    "release" => s.release(&words),
                    "force" => reply = Some(s.force(&words)),
                    other => fail(&format!("unknown command {other}")),
                }
            }
        }
        if let Some(r) = reply {
            writeln!(out, "{r}").and_then(|()| out.flush()).unwrap_or_else(|e| fail(&format!("write error: {e}")));
        }
    }
}
