//! The probe of the calling thread's float settings (`docs/spec/DETERMINISM.md` 2, rows 11
//! and 12; `docs/spec/FFI.md` 5 and 8, rule 6; AT-05-03).
//!
//! A game or an editor thread may have changed how its processor does arithmetic before it
//! calls in: results too small for a normal number become 0 ("flush to zero"), operands too
//! small count as 0 ("denormals are zero"), or sums are rounded up, down or towards zero.
//! Under any of these the engine would compute other bits than on a peer with the default
//! settings, and say nothing. So every call that steps or changes a world asks here first,
//! and is refused with `FpEnvironment` if the answer is no.
//!
//! **The engine never changes the settings itself** (row 11): they belong to the host's
//! thread, and a library that set them would change the host's own arithmetic.
//!
//! The probe is six operations on numbers the compiler does not know, so it is done by the
//! processor at the time of the call and not worked out beforehand. It reads no register:
//! what it measures is what the engine's own arithmetic would do, on every processor alike.

use core::hint::black_box;

/// Half of the smallest normal `f32`: a number too small to be normal, written as bits.
const SUBNORMAL: u32 = 0x0040_0000;
/// Twice the smallest normal `f32`.
const TWICE_SMALLEST: u32 = 0x0100_0000;

/// Whether arithmetic on this thread is the default one of IEEE 754: numbers too small to be
/// normal are kept, as results and as operands, and a sum is rounded to the nearest number.
///
/// `black_box` hides each operand from the compiler. The standard library promises that only
/// as far as it can; `p05_float_env` is what holds it, in debug and in release on each
/// platform: a probe that was worked out at compile time never fires, and that test fails.
pub(crate) fn is_default() -> bool {
    let smallest = black_box(f32::MIN_POSITIVE);
    let subnormal = black_box(f32::from_bits(SUBNORMAL));
    let (half, four) = (black_box(0.5f32), black_box(4.0f32));
    let (one, tiny) = (black_box(1.0f32), black_box(1.0e-30f32));

    // A result too small to be normal: exactly half of the smallest normal number. With
    // "flush to zero" it is 0.
    let result_kept = (smallest * half).to_bits() == SUBNORMAL;
    // An operand too small to be normal, with a result that is normal, so that only the
    // reading of the operand can go wrong. With "denormals are zero" it is 0.
    let operand_kept = (subnormal * four).to_bits() == TWICE_SMALLEST;
    // `tiny` is far less than half a step of `f32` at 1, so to the nearest number each sum is
    // its first term. Rounded up, the first and the second are larger; rounded down, the
    // third and the fourth are smaller; towards zero, the second and the third are nearer 0.
    let to_nearest = (one + tiny).to_bits() == 1.0f32.to_bits()
        && (-one + tiny).to_bits() == (-1.0f32).to_bits()
        && (one - tiny).to_bits() == 1.0f32.to_bits()
        && (-one - tiny).to_bits() == (-1.0f32).to_bits();

    result_kept && operand_kept && to_nearest
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers the probe is written with are what it says they are.
    #[test]
    fn the_numbers_of_the_probe() {
        let smallest = f32::MIN_POSITIVE;
        assert_eq!(smallest.to_bits(), 0x0080_0000);
        let subnormal = f32::from_bits(SUBNORMAL);
        assert!(subnormal > 0.0 && subnormal < smallest && !subnormal.is_normal());
        assert_eq!(f64::from(subnormal), f64::from(smallest) / 2.0);
        let twice = f32::from_bits(TWICE_SMALLEST);
        assert!(twice.is_normal());
        assert_eq!(f64::from(twice), f64::from(smallest) * 2.0);
        // `tiny` is less than half the distance from 1 to the next number on either side.
        let (above, below) = (f32::from_bits(0x3F80_0001), f32::from_bits(0x3F7F_FFFF));
        assert!(f64::from(1.0e-30f32) < (f64::from(above) - 1.0) / 2.0);
        assert!(f64::from(1.0e-30f32) < (1.0 - f64::from(below)) / 2.0);
    }

    /// A thread that changed nothing has the default, and asking does not change it. The
    /// other settings are made by `acceptance/tests/p05_float_env.rs`, in assembly, through
    /// the exported functions.
    #[test]
    fn a_thread_that_changed_nothing_has_the_default() {
        for _ in 0..10_000 {
            assert!(is_default());
        }
        let others: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(|| (0..1_000).all(|_| is_default())))
            .collect();
        for other in others {
            assert!(other.join().expect("the thread ended"), "a new thread");
        }
    }
}
