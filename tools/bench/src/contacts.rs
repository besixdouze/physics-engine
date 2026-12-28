//! The mode `contacts`: row B8 of `docs/benchmarks/BENCHMARKS.md` and the three limits of
//! `docs/phases/phase-06/PLAN.md` section 6. It times `phys_collision::contact`, the function the step
//! will call from Phase 8 on, one thread, nothing kept from pair to pair.
//!
//! **The bodies are those of section 11 of `BENCHMARKS.md`,** from the same files that Rapier and Box3D
//! were timed on. `tools/comparison/contacts/blocks.py` writes them; `--blocks <folder>` says where
//! they are. Each block is 10 x 10 x 10 bodies of about 0.5 m, and its pairs are those whose boxes
//! overlap with 0.1 m to spare. A smaller number of bodies is the part of the block at its corner.
//!
//! The least time stands beside the median here, and not in the other modes: a PC with other programs
//! on it adds time and never takes any away, so the least time is nearest to a quiet PC.

use super::{RUNS, Report, nanos_since, percentile};
use phys_collision::{
    Contact, Frame, Geometry, HullAsset, LimitHits, Posed, SPECULATIVE_MARGIN, contact,
};
use phys_world::{Quat, Vec3};
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

/// Passes over the pairs that are not timed, and passes that are, in each of the [`RUNS`] runs.
const WARM_UP: usize = 5;
const PASSES: usize = 40;

const COLUMNS: &str = "bench,case,bodies,pairs,touching,points,fallbacks,run,passes,median_ns,\
p99_ns,least_ns,worst_ns,min_median_ns,max_median_ns,median_us_per_pair,least_us_per_pair";

/// The blocks that are timed whole.
const BLOCKS: [&str; 3] = ["boxes", "mixed", "hulls-64"];
/// Bodies along each side of the parts of the mixed block: 50, 200 and 1,000 of them.
const PARTS: [[usize; 3]; 3] = [[5, 5, 2], [5, 5, 8], [10, 10, 10]];

const KINDS: [&str; 4] = ["sphere", "box", "capsule", "hull"];

/// A block as the file has it, at its first frame.
struct Block {
    bodies: Vec<Posed>,
    /// What their frames are made of.
    poses: Vec<(Vec3, Quat)>,
    pairs: Vec<[u32; 2]>,
    hulls: Vec<HullAsset>,
}

/// Reads the little-endian numbers of a file one after the other.
struct Numbers<'a>(&'a [u8]);

impl Numbers<'_> {
    fn four(&mut self) -> Result<[u8; 4], String> {
        let (four, rest) = self
            .0
            .split_first_chunk::<4>()
            .ok_or("the file ends too early")?;
        self.0 = rest;
        Ok(*four)
    }

    fn int(&mut self) -> Result<u32, String> {
        self.four().map(u32::from_le_bytes)
    }

    fn float(&mut self) -> Result<f32, String> {
        self.four().map(f32::from_le_bytes)
    }

    fn vec3(&mut self) -> Result<Vec3, String> {
        Ok(Vec3::new(self.float()?, self.float()?, self.float()?))
    }
}

impl Block {
    fn open(folder: &Path, name: &str) -> Result<Block, String> {
        let path = folder.join(format!("{name}.slow.blk"));
        let told = |why: String| format!("{}: {why}", path.display());
        let bytes = std::fs::read(&path).map_err(|why| told(why.to_string()))?;
        Block::read(&bytes).map_err(told)
    }

    /// The format is in the head of `blocks.py`.
    fn read(bytes: &[u8]) -> Result<Block, String> {
        let mut file = Numbers(bytes);
        if file.four()? != *b"BLK1" {
            return Err("not a file of blocks.py".into());
        }
        let [shapes, bodies, pairs, _frames] = [file.int()?, file.int()?, file.int()?, file.int()?];
        let mut hulls = Vec::new();
        let mut kinds = Vec::new();
        for _ in 0..shapes {
            let (kind, size, points) = (file.int()?, file.vec3()?, file.int()?);
            let points: Vec<Vec3> = (0..points)
                .map(|_| file.vec3())
                .collect::<Result<_, String>>()?;
            kinds.push(match kind {
                0 => Geometry::Sphere { radius: size.x },
                1 => Geometry::Box { half_extents: size },
                2 => Geometry::Capsule {
                    half_height: size.x,
                    radius: size.y,
                },
                3 => {
                    let hull = HullAsset::build(&points);
                    hulls.push(hull.map_err(|why| format!("a hull was refused: {why:?}"))?);
                    Geometry::Hull {
                        slot: hulls.len() as u32 - 1,
                    }
                }
                other => return Err(format!("no kind {other}")),
            });
        }
        let shape_of: Vec<u32> = (0..bodies)
            .map(|_| file.int())
            .collect::<Result<_, String>>()?;
        let pairs: Vec<[u32; 2]> = (0..pairs)
            .map(|_| Ok([file.int()?, file.int()?]))
            .collect::<Result<_, String>>()?;
        if pairs.iter().flatten().any(|body| *body >= bodies) {
            return Err("a pair of a body that is not there".into());
        }
        let (mut bodies, mut poses) = (Vec::new(), Vec::new());
        for shape in shape_of {
            let position = file.vec3()?;
            let rotation = Quat {
                x: file.float()?,
                y: file.float()?,
                z: file.float()?,
                w: file.float()?,
            };
            let geometry = kinds.get(shape as usize).ok_or("no such shape")?;
            bodies.push(Posed {
                geometry: *geometry,
                frame: Frame::new(position, rotation),
            });
            poses.push((position, rotation));
        }
        Ok(Block {
            bodies,
            poses,
            pairs,
            hulls,
        })
    }

    /// The pairs of the bodies in one corner of the grid. Body `i` stands at `i % 10`, `i / 10 % 10`,
    /// `i / 100`.
    fn corner(&self, sides: [usize; 3]) -> Vec<[u32; 2]> {
        let inside = |body: u32| {
            let i = body as usize;
            i % 10 < sides[0] && i / 10 % 10 < sides[1] && i / 100 < sides[2]
        };
        let both = |pair: &&[u32; 2]| inside(pair[0]) && inside(pair[1]);
        self.pairs.iter().filter(both).copied().collect()
    }

    fn contact(&self, [a, b]: [u32; 2], hits: &mut LimitHits) -> Contact {
        let (a, b) = (&self.bodies[a as usize], &self.bodies[b as usize]);
        contact(a, b, SPECULATIVE_MARGIN, &self.hulls, hits).expect("a pair of the block")
    }

    fn kind(&self, body: u32) -> usize {
        self.bodies[body as usize].geometry.kind_code() as usize
    }

    /// Times passes over these pairs.
    fn time(&self, report: &mut Report, name: &str, bodies: usize, pairs: &[[u32; 2]]) {
        let (mut touching, mut points, mut hits) = (0u32, 0u32, LimitHits::default());
        for pair in pairs {
            let found = self.contact(*pair, &mut hits);
            touching += u32::from(found.count > 0);
            points += found.count;
        }
        let head = format!(
            "{name},{bodies},{},{touching},{points},{}",
            pairs.len(),
            hits.fallback
        );
        write_rows(report, &head, pairs.len(), || {
            let mut hits = LimitHits::default();
            let start = Instant::now();
            for pair in black_box(pairs) {
                black_box(self.contact(*pair, &mut hits));
            }
            nanos_since(start)
        });
    }

    /// Times what is done once for each body and not for each pair: its frame, from position and rotation.
    fn time_frames(&self, report: &mut Report) {
        let head = format!("frames,{},,,,", self.poses.len());
        write_rows(report, &head, self.poses.len(), || {
            let start = Instant::now();
            for (position, rotation) in black_box(&self.poses) {
                black_box(Frame::new(*position, *rotation));
            }
            nanos_since(start)
        });
    }
}

/// Calls `pass`, which gives its nanoseconds, and writes one line for each run and one for all. `count` is
/// the number of things in one pass.
fn write_rows(report: &mut Report, head: &str, count: usize, pass: impl Fn() -> u64) {
    let mut line = |run: String, sorted: &[u64], median: u64, spread: String| {
        let each = |nanos: u64| nanos as f64 / 1000.0 / count.max(1) as f64;
        let least = sorted[0];
        let (worst, p99) = (sorted[sorted.len() - 1], percentile(sorted, 99));
        report.line(format!(
            "contacts,{head},{run},{},{median},{p99},{least},{worst},{spread},{:.4},{:.4}",
            sorted.len(),
            each(median),
            each(least),
        ));
    };
    let (mut all, mut medians) = (Vec::new(), Vec::new());
    for run in 1..=RUNS {
        let mut samples: Vec<u64> = (0..WARM_UP + PASSES)
            .map(|_| pass())
            .skip(WARM_UP)
            .collect();
        samples.sort_unstable();
        let median = percentile(&samples, 50);
        line(run.to_string(), &samples, median, ",".into());
        medians.push(median);
        all.extend(samples);
    }
    medians.sort_unstable();
    all.sort_unstable();
    let spread = format!("{},{}", medians[0], medians[RUNS - 1]);
    let median = percentile(&medians, 50);
    line(format!("median-of-{RUNS}"), &all, median, spread);
}

pub fn bench(report: &mut Report, folder: &Path) -> Result<(), String> {
    report.line(
        "# contacts: one pass is one call of phys_collision::contact, with the margin of 2 cm, for \
         every pair of the row, one after the other; frames are made before the clock starts. The row \
         'frames' says what making them costs: there one pass is one frame for each of the 1,000 \
         bodies, and the times per pair are per body",
    );
    report.line(
        "# contacts: 'touching' are the pairs that get a point, and '<name>-touching' is a pass over \
         those alone. 'fallbacks' are the pairs of one pass whose depth came from the separating \
         axes because the expanding polytope gave up",
    );
    report.line(format!(
        "# contacts: the blocks are the first frames of the files <name>.slow.blk of \
         tools/comparison/contacts/blocks.py. {WARM_UP} passes that are not timed, then {PASSES} \
         timed one by one, {RUNS} runs"
    ));
    report.line(format!(
        "# contacts: the row with run = median-of-{RUNS}: median_ns is the median of the {RUNS} \
         medians, min_median_ns and max_median_ns are their spread, the other times are of all passes"
    ));
    report.line(COLUMNS);
    for name in BLOCKS {
        let block = Block::open(folder, name)?;
        let near = block.touching(&block.pairs);
        block.time(report, name, block.bodies.len(), &block.pairs);
        block.time(
            report,
            &format!("{name}-touching"),
            block.bodies.len(),
            &near,
        );
    }
    let mixed = Block::open(folder, "mixed")?;
    mixed.time_frames(report);
    for sides in PARTS {
        let count = sides.iter().product();
        mixed.time(report, "mixed-part", count, &mixed.corner(sides));
    }
    // Row B8: each two kinds of the mixed block, in random poses.
    for (one, first) in KINDS.iter().enumerate() {
        for (other, second) in KINDS.iter().enumerate().skip(one) {
            let of_these = |[a, b]: &&[u32; 2]| {
                let kinds = [mixed.kind(*a), mixed.kind(*b)];
                kinds == [one, other] || kinds == [other, one]
            };
            let pairs: Vec<[u32; 2]> = mixed.pairs.iter().filter(of_these).copied().collect();
            let name = format!("{first}-{second}");
            mixed.time(report, &name, mixed.bodies.len(), &pairs);
            let near = mixed.touching(&pairs);
            if !near.is_empty() {
                mixed.time(
                    report,
                    &format!("{name}-touching"),
                    mixed.bodies.len(),
                    &near,
                );
            }
        }
    }
    Ok(())
}

impl Block {
    /// The pairs that get a contact point.
    fn touching(&self, pairs: &[[u32; 2]]) -> Vec<[u32; 2]> {
        let mut hits = LimitHits::default();
        let has_points = |pair: &&[u32; 2]| self.contact(**pair, &mut hits).count > 0;
        pairs.iter().filter(has_points).copied().collect()
    }
}
