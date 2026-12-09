//! The host loops of `docs/spec/ACCEPTANCE.md` KT-3 part A, the test's own accumulator,
//! and a model of bodies in free flight for AT-03-07's negative check. Nothing here comes
//! from the engine.

use super::num::fnv1a;
use super::rng::Rng;

/// KT-3 part A: "tick = 16,666,667 ns".
pub const TICK_NANOS: u64 = 16_666_667;
/// KT-3 part A: "at most 4 per frame".
pub const MAX_TICKS_PER_FRAME: u32 = 4;
/// AT-03-07 and KT-3 part A: "run to tick 600".
pub const LAST_TICK: u64 = 600;

/// The four host loops of KT-3 part A. The fifth run "just steps 600 times".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostLoop {
    /// Frames of 1/30 s.
    Hz30,
    /// Frames of 1/60 s.
    Hz60,
    /// Frames of 1/144 s.
    Hz144,
    /// "frame length in ms = 2 + (x mod 49), x from x' = (1103515245 x + 12345) mod 2^31,
    /// start 12345, plus one 250 ms frame at frame 100".
    Irregular,
}

pub const HOST_LOOPS: [HostLoop; 4] = [
    HostLoop::Hz30,
    HostLoop::Hz60,
    HostLoop::Hz144,
    HostLoop::Irregular,
];

/// Frame lengths in whole nanoseconds, one after another, without end.
pub struct Frames {
    kind: HostLoop,
    index: u64,
    x: u64,
}

pub fn frames(kind: HostLoop) -> Frames {
    Frames {
        kind,
        index: 0,
        x: 12345,
    }
}

impl Iterator for Frames {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let index = self.index;
        self.index += 1;
        Some(match self.kind {
            HostLoop::Hz30 => 33_333_333,
            HostLoop::Hz60 => 16_666_667,
            HostLoop::Hz144 => 6_944_444,
            // The long frame is extra: it takes no number from the sequence.
            HostLoop::Irregular if index == 100 => 250_000_000,
            HostLoop::Irregular => {
                self.x = (1_103_515_245 * self.x + 12_345) % (1 << 31);
                (2 + self.x % 49) * 1_000_000
            }
        })
    }
}

/// The rule of KT-3 part A, written here from its text: "adds frame time in whole
/// nanoseconds, runs whole ticks, at most 4 per frame, and drops the rest of a backlog".
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnAccumulator {
    nanos: u64,
}

impl OwnAccumulator {
    /// Returns the ticks to run now and the whole ticks dropped.
    pub fn advance(&mut self, frame_nanos: u64) -> (u32, u64) {
        self.nanos += frame_nanos;
        let owed = self.nanos / TICK_NANOS;
        self.nanos -= owed * TICK_NANOS;
        let run = owed.min(u64::from(MAX_TICKS_PER_FRAME));
        (run as u32, owed - run)
    }
}

/// The pass rule of AT-03-07: every hash of a run is the hash the plain run has at the
/// same tick number, and the run reaches the last tick. `plain[k]` is the hash at tick
/// `k`; `run` holds `(tick number, hash)` in the order the ticks were stepped.
pub fn loops_agree(plain: &[u64], run: &[(u64, u64)]) -> Result<(), String> {
    let mut expected_tick = 1;
    for &(tick, hash) in run {
        if tick != expected_tick {
            return Err(format!("tick {tick} follows tick {}", expected_tick - 1));
        }
        expected_tick += 1;
        if plain.get(tick as usize) != Some(&hash) {
            return Err(format!(
                "the hash at tick {tick} differs from the plain run's"
            ));
        }
    }
    if expected_tick as usize != plain.len() {
        return Err(format!(
            "the run ends at tick {}, the plain run at {}",
            expected_tick - 1,
            plain.len() - 1
        ));
    }
    Ok(())
}

/// Points in free flight under gravity with a scripted force that depends on the step
/// number alone, in `f32`. A model for the negative check, not a copy of any engine.
pub struct FlightModel {
    seed: u64,
    steps: u64,
    position: Vec<[f32; 3]>,
    velocity: Vec<[f32; 3]>,
}

impl FlightModel {
    pub fn new(seed: u64, bodies: usize) -> FlightModel {
        let mut rng = Rng::new(seed, 0x0307_0002);
        let mut triple = |size: f64| {
            let v = rng.unit_vec();
            [
                (v[0] * size) as f32,
                (v[1] * size) as f32,
                (v[2] * size) as f32,
            ]
        };
        let position = (0..bodies).map(|_| triple(20.0)).collect();
        let velocity = (0..bodies).map(|_| triple(5.0)).collect();
        FlightModel {
            seed,
            steps: 0,
            position,
            velocity,
        }
    }

    /// One step of `dt` seconds: a kick, then a drift (`MATH.md` 3.2).
    pub fn step(&mut self, dt: f32) {
        let mut rng = Rng::new(self.seed, 0x0307_2000_0000 + self.steps);
        let pushed = rng.int(0, self.position.len() as i64 - 1) as usize;
        let push = rng.unit_vec();
        for (i, (x, v)) in self.position.iter_mut().zip(&mut self.velocity).enumerate() {
            for k in 0..3 {
                let mut a = if k == 1 { -9.81f32 } else { 0.0 };
                if i == pushed {
                    a += 50.0 * push[k] as f32;
                }
                v[k] += dt * a;
                x[k] += dt * v[k];
            }
        }
        self.steps += 1;
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn hash(&self) -> u64 {
        let mut bytes = Vec::with_capacity(8 + 24 * self.position.len());
        bytes.extend_from_slice(&self.steps.to_le_bytes());
        for triple in self.position.iter().chain(&self.velocity) {
            for value in triple {
                bytes.extend_from_slice(&value.to_bits().to_le_bytes());
            }
        }
        fnv1a(&bytes)
    }
}

/// The model stepped `LAST_TICK` times with the fixed tick: hashes at step 0 to 600.
pub fn model_plain(seed: u64, bodies: usize) -> Vec<u64> {
    let mut model = FlightModel::new(seed, bodies);
    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
    let mut hashes = vec![model.hash()];
    for _ in 0..LAST_TICK {
        model.step(dt);
        hashes.push(model.hash());
    }
    hashes
}

/// The reference model: a host loop that runs whole fixed ticks through the accumulator.
pub fn model_fixed(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
    let mut model = FlightModel::new(seed, bodies);
    let dt = (TICK_NANOS as f64 / 1.0e9) as f32;
    let mut accumulator = OwnAccumulator::default();
    let mut run = Vec::new();
    for frame in frames(kind) {
        let (ticks, _) = accumulator.advance(frame);
        for _ in 0..ticks {
            if model.steps() < LAST_TICK {
                model.step(dt);
                run.push((model.steps(), model.hash()));
            }
        }
        if model.steps() >= LAST_TICK {
            break;
        }
    }
    run
}

/// The wrong model of AT-03-07's negative check: one step per frame, with the frame's
/// length as `dt`.
pub fn model_variable(seed: u64, bodies: usize, kind: HostLoop) -> Vec<(u64, u64)> {
    let mut model = FlightModel::new(seed, bodies);
    let mut run = Vec::new();
    for frame in frames(kind) {
        model.step((frame as f64 / 1.0e9) as f32);
        run.push((model.steps(), model.hash()));
        if model.steps() >= LAST_TICK {
            break;
        }
    }
    run
}
