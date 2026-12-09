//! The acceptance crate's own seeded generator (`docs/spec/ACCEPTANCE.md` section 1,
//! "Ranges"). It is not the engine's and uses nothing from it.
//!
//! Algorithm: SplitMix64 (Steele, Lea and Flood, "Fast splittable pseudorandom number
//! generators", OOPSLA 2014; the constants are the ones of that paper's `mix64`).

/// The three fixed seeds every test runs. Arbitrary numbers, fixed here.
pub const SEEDS: [u64; 3] = [
    0x0003_5EED_0000_0001,
    0x0003_5EED_0000_0002,
    0x0003_5EED_0000_0003,
];

/// The fixed seeds, plus one more from the environment variable `PHYS_ACCEPT_SEED` if it is
/// set (decimal, or hexadecimal with `0x`). The gate review sets it to a value that is in
/// no file. A value that is not a number is an error, never silently ignored.
pub fn seeds() -> Vec<u64> {
    let mut all = SEEDS.to_vec();
    if let Ok(text) = std::env::var("PHYS_ACCEPT_SEED") {
        let text = text.trim();
        let parsed = match text.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16),
            None => text.parse::<u64>(),
        };
        match parsed {
            Ok(seed) => all.push(seed),
            Err(_) => panic!("PHYS_ACCEPT_SEED is not a number: {text:?}"),
        }
    }
    all
}

/// One stream of numbers. `stream` keeps the tests of one seed apart.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64, stream: u64) -> Rng {
        let mut rng = Rng {
            state: seed ^ stream.wrapping_mul(0xD6E8_FEB8_6659_FD93),
        };
        rng.next_u64();
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// Uniform in the logarithm, for ranges that span decades. `0 < lo <= hi`.
    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        (lo.ln() + (hi.ln() - lo.ln()) * self.unit())
            .exp()
            .clamp(lo, hi)
    }

    /// Uniform integer in `[lo, hi]`, both ends included.
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next_u64() % ((hi - lo + 1) as u64)) as i64
    }

    /// An integer in `[lo, hi]`, uniform in the logarithm (small values are common).
    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
        let x = self.log_range(lo as f64 + 0.5, hi as f64 + 1.5) - 0.5;
        (x.floor() as i64).clamp(lo, hi)
    }

    /// `-1.0` or `1.0`.
    pub fn sign(&mut self) -> f64 {
        if self.next_u64() & 1 == 0 { -1.0 } else { 1.0 }
    }

    /// A direction, uniform on the sphere (rejection from the cube).
    pub fn unit_vec(&mut self) -> [f64; 3] {
        loop {
            let v = [
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            ];
            let n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
            if n2 > 1e-4 && n2 <= 1.0 {
                let n = n2.sqrt();
                return [v[0] / n, v[1] / n, v[2] / n];
            }
        }
    }

    /// A rotation, uniform over all rotations (rejection from the 4-cube), as `x, y, z, w`.
    pub fn quat(&mut self) -> [f64; 4] {
        loop {
            let q = [
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            ];
            let n2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
            if n2 > 1e-4 && n2 <= 1.0 {
                let n = n2.sqrt();
                return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
            }
        }
    }
}

/// Draws the parameters of case number `case`, with the corner values of every range
/// always included (`ACCEPTANCE.md` section 1): case 0 takes the low end of every range,
/// case 1 the high end, case `2 + 2 s` the low end of the range drawn `s`-th and case
/// `3 + 2 s` its high end, with every other range random.
pub struct Draw<'a> {
    rng: &'a mut Rng,
    case: usize,
    slot: usize,
}

impl<'a> Draw<'a> {
    pub fn new(rng: &'a mut Rng, case: usize) -> Draw<'a> {
        Draw { rng, case, slot: 0 }
    }

    fn corner(&mut self) -> Option<bool> {
        let slot = self.slot;
        self.slot += 1;
        match self.case {
            0 => Some(false),
            1 => Some(true),
            c if c == 2 + 2 * slot => Some(false),
            c if c == 3 + 2 * slot => Some(true),
            _ => None,
        }
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.range(lo, hi),
        }
    }

    pub fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.log_range(lo, hi),
        }
    }

    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.int(lo, hi),
        }
    }

    pub fn log_int(&mut self, lo: i64, hi: i64) -> i64 {
        match self.corner() {
            Some(false) => lo,
            Some(true) => hi,
            None => self.rng.log_int(lo, hi),
        }
    }

    /// The generator itself, for values that have no range with corners (directions,
    /// rotations, signs).
    pub fn rng(&mut self) -> &mut Rng {
        self.rng
    }
}
