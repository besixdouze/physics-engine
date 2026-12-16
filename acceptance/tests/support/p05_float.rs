//! Calls a function while the processor's float settings are not the default, as a game or an
//! editor thread may have them, and puts the settings back.
//!
//! The settings are changed, the function is called and the settings are put back inside one
//! block of assembly: Rust code of this file never runs with another environment. The
//! function that is called does run with it. That is what AT-05-03 is about: the library is
//! called by threads like that, and must notice.
//!
//! Sources: Intel 64 and IA-32 Architectures Software Developer's Manual, volume 1, 10.2.3
//! (MXCSR: bit 6 DAZ, bits 13 and 14 rounding control, bit 15 FTZ); Arm Architecture
//! Reference Manual, register FPCR (bits 22 and 23 RMode, bit 24 FZ). The bit numbers are from
//! memory (UNVERIFIED by a fetched page in this run); `check_the_settings` proves each by its
//! effect on arithmetic before any of them is used.

use std::ffi::c_void;
use std::hint::black_box;

/// One setting: a name and the control bits that are set.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub name: &'static str,
    bits: u32,
    effect: Effect,
}

/// What arithmetic does under a setting, seen by `effects`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Effect {
    /// A result too small for a normal number becomes 0.
    flushes_results: bool,
    /// An operand that is too small for a normal number counts as 0.
    flushes_operands: bool,
    /// `1 + tiny` is more than 1, and `-1 + tiny` is more than -1.
    rounds: [bool; 2],
}

const DEFAULT: Effect = Effect {
    flushes_results: false,
    flushes_operands: false,
    rounds: [false, false],
};
/// `Effect::rounds` towards plus infinity and towards zero. Towards minus infinity it is the
/// same as the default, because `tiny` is positive: `effects` tells that mode apart by a
/// subtraction.
const UP: [bool; 2] = [true, true];
const TO_ZERO: [bool; 2] = [false, true];

#[cfg(target_arch = "x86_64")]
const CONTROL: u32 = (1 << 6) | (3 << 13) | (1 << 15);
/// AT-05-03: "flush-to-zero on; denormals-are-zero on; each of the three other rounding
/// modes". And both flush settings at once, which is how programs usually set them.
#[cfg(target_arch = "x86_64")]
pub const SETTINGS: [Setting; 6] = [
    Setting {
        name: "flush to zero",
        bits: 1 << 15,
        effect: Effect {
            flushes_results: true,
            ..DEFAULT
        },
    },
    Setting {
        name: "denormals are zero",
        bits: 1 << 6,
        effect: Effect {
            flushes_operands: true,
            ..DEFAULT
        },
    },
    Setting {
        name: "flush to zero and denormals are zero",
        bits: (1 << 15) | (1 << 6),
        effect: Effect {
            flushes_results: true,
            flushes_operands: true,
            ..DEFAULT
        },
    },
    Setting {
        name: "round down",
        bits: 1 << 13,
        effect: DEFAULT,
    },
    Setting {
        name: "round up",
        bits: 2 << 13,
        effect: Effect {
            rounds: UP,
            ..DEFAULT
        },
    },
    Setting {
        name: "round towards zero",
        bits: 3 << 13,
        effect: Effect {
            rounds: TO_ZERO,
            ..DEFAULT
        },
    },
];

#[cfg(target_arch = "aarch64")]
const CONTROL: u32 = (3 << 22) | (1 << 24);
/// As above. This processor has one flush setting, for operands and results together.
#[cfg(target_arch = "aarch64")]
pub const SETTINGS: [Setting; 4] = [
    Setting {
        name: "flush to zero",
        bits: 1 << 24,
        effect: Effect {
            flushes_results: true,
            flushes_operands: true,
            ..DEFAULT
        },
    },
    Setting {
        name: "round up",
        bits: 1 << 22,
        effect: Effect {
            rounds: UP,
            ..DEFAULT
        },
    },
    Setting {
        name: "round down",
        bits: 2 << 22,
        effect: DEFAULT,
    },
    Setting {
        name: "round towards zero",
        bits: 3 << 22,
        effect: Effect {
            rounds: TO_ZERO,
            ..DEFAULT
        },
    },
];

type Plain = extern "C" fn(*mut c_void);

/// Calls `f(context)` with the control bits `bits` set and the other control bits clear.
/// Returns the control bits as `f` left them. `f` must not unwind.
#[cfg(target_arch = "x86_64")]
fn call_with(bits: u32, f: Plain, context: *mut c_void) -> u32 {
    // The settings found, the settings wanted, the settings left.
    let mut env = [0u32, bits, 0];
    // SAFETY: the block saves MXCSR, sets it, calls `f` by the C convention of the platform
    // (the argument is in the first register of both conventions; 32 bytes of shadow space
    // for the Windows one; the stack is aligned at the start of a block without `nostack`),
    // and puts MXCSR back. r12 and r13 survive the call; `clobber_abi` names what does not.
    // `f` gets a context of the type it expects: see `under`.
    unsafe {
        std::arch::asm!(
            "stmxcsr [r12]",
            "mov eax, [r12]",
            "and eax, {keep}",
            "or eax, [r12 + 4]",
            "mov [r12 + 4], eax",
            "ldmxcsr [r12 + 4]",
            "sub rsp, 32",
            "call r13",
            "add rsp, 32",
            "stmxcsr [r12 + 8]",
            "ldmxcsr [r12]",
            keep = const !CONTROL,
            in("r12") env.as_mut_ptr(),
            in("r13") f,
            in("rcx") context,
            in("rdi") context,
            clobber_abi("C"),
        );
    }
    assert_eq!(env[0] & CONTROL, 0, "a test thread starts with the default");
    env[2] & CONTROL
}

#[cfg(target_arch = "aarch64")]
fn call_with(bits: u32, f: Plain, context: *mut c_void) -> u32 {
    let mut env = [0u64, u64::from(bits), 0];
    // SAFETY: as above, with FPCR; x20 and x21 survive the call.
    unsafe {
        std::arch::asm!(
            "mrs x9, fpcr",
            "str x9, [x20]",
            "bic x9, x9, {clear}",
            "ldr x10, [x20, #8]",
            "orr x9, x9, x10",
            "msr fpcr, x9",
            "blr x21",
            "mrs x9, fpcr",
            "str x9, [x20, #16]",
            "ldr x9, [x20]",
            "msr fpcr, x9",
            clear = const CONTROL as u64,
            in("x20") env.as_mut_ptr(),
            in("x21") f,
            in("x0") context,
            clobber_abi("C"),
        );
    }
    assert_eq!(
        env[0] & u64::from(CONTROL),
        0,
        "a test thread starts with the default"
    );
    env[2] as u32 & CONTROL
}

/// Runs `call` under a setting, or under the default if there is none. Returns what `call`
/// returned and whether it left the settings as it found them. `call` must not panic.
pub fn under<T: Copy, F: FnMut() -> T>(setting: Option<&Setting>, call: F) -> (T, bool) {
    struct Context<F, T> {
        call: F,
        result: Option<T>,
    }
    extern "C" fn run<T: Copy, F: FnMut() -> T>(context: *mut c_void) {
        // SAFETY: `under` passes the context of this very `T` and `F`, and nothing else uses
        // it during the call.
        let context = unsafe { &mut *context.cast::<Context<F, T>>() };
        context.result = Some((context.call)());
    }
    let mut context: Context<F, T> = Context { call, result: None };
    let bits = setting.map_or(0, |s| s.bits);
    let left = call_with(bits, run::<T, F>, (&raw mut context).cast());
    let result = context.result.expect("the call was made");
    (result, left == bits)
}

/// What arithmetic does now. `black_box` keeps the compiler from doing it beforehand.
fn effects() -> (Effect, bool) {
    let b = |x: f32| black_box(x);
    let small = b(f32::MIN_POSITIVE);
    // Half of the smallest normal number, made of bits and not by arithmetic.
    let denormal = b(f32::from_bits(0x0040_0000));
    let tiny = b(1.0e-30f32);
    let effect = Effect {
        flushes_results: black_box(small * b(0.5)).to_bits() == 0,
        flushes_operands: black_box(denormal * b(4.0)).to_bits() == 0,
        rounds: [
            black_box(b(1.0) + tiny).to_bits() != 1.0f32.to_bits(),
            black_box(b(-1.0) + tiny).to_bits() != (-1.0f32).to_bits(),
        ],
    };
    // Towards minus infinity: the only mode in which `1 - tiny` is less than 1 and
    // `-1 - tiny` is less than -1.
    let down = black_box(b(-1.0) - tiny).to_bits() != (-1.0f32).to_bits();
    (effect, down)
}

/// N-oracle: each setting does to arithmetic what its name says, and the default does none
/// of it. So a library that notices nothing had something to notice.
pub fn check_the_settings() {
    let (seen, untouched) = under(None, effects);
    assert_eq!(
        (seen, untouched),
        ((DEFAULT, false), true),
        "the default float settings"
    );
    for setting in &SETTINGS {
        let (seen, untouched) = under(Some(setting), effects);
        let down = setting.name == "round down";
        assert_eq!(
            (seen, untouched),
            ((setting.effect, down), true),
            "N-oracle: what arithmetic does with \"{}\"",
            setting.name
        );
        assert_eq!(
            effects(),
            (DEFAULT, false),
            "\"{}\" was not put back",
            setting.name
        );
    }
}
