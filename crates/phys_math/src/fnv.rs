//! FNV-1a, 64 bits: the hash of the state (`docs/spec/DETERMINISM.md` 5) and of an asset's
//! input data (`docs/spec/NETCODE.md` 4).
//!
//! The algorithm is Fowler, Noll and Vo's; the IETF document is "The FNV Non-Cryptographic
//! Hash Algorithm". The rule as `DETERMINISM.md` 5 writes it: start at
//! `0xcbf29ce484222325`; for each byte, XOR it in and multiply by `0x100000001b3`,
//! wrapping. It is here, in the lowest crate, because two crates above need the same one.
//! It is not a security feature (`NETCODE.md` 4).

/// A running FNV-1a hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fnv1a(u64);

impl Fnv1a {
    /// The hash of no bytes.
    pub const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    /// The multiplier.
    pub const PRIME: u64 = 0x0000_0100_0000_01b3;

    /// A hash that has seen no bytes.
    pub const fn new() -> Fnv1a {
        Fnv1a(Fnv1a::OFFSET_BASIS)
    }

    /// Takes the bytes in, in order.
    pub fn write(&mut self, bytes: &[u8]) {
        let mut hash = self.0;
        for &byte in bytes {
            hash = (hash ^ u64::from(byte)).wrapping_mul(Fnv1a::PRIME);
        }
        self.0 = hash;
    }

    /// Takes in the four bytes of `value`, little-endian.
    pub fn write_u32(&mut self, value: u32) {
        self.write(&value.to_le_bytes());
    }

    /// Takes in the eight bytes of `value`, little-endian.
    pub fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }

    /// The hash of every byte taken in so far.
    pub const fn finish(&self) -> u64 {
        self.0
    }
}

impl Default for Fnv1a {
    fn default() -> Fnv1a {
        Fnv1a::new()
    }
}

/// The hash of one run of bytes.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = Fnv1a::new();
    hash.write(bytes);
    hash.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_test_values() {
        // From the test vectors of the FNV authors (written here from memory of that list,
        // not from this code's output): the empty string, "a" and "foobar".
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
        assert_eq!(Fnv1a::default().finish(), Fnv1a::OFFSET_BASIS);
    }

    #[test]
    fn one_byte_by_the_rule() {
        // (basis XOR byte) * prime, wrapping, for every byte value.
        for byte in 0..=255u8 {
            let want = (Fnv1a::OFFSET_BASIS ^ u64::from(byte)).wrapping_mul(Fnv1a::PRIME);
            assert_eq!(fnv1a(&[byte]), want);
        }
    }

    #[test]
    fn pieces_hash_as_the_whole() {
        let bytes: Vec<u8> = (0..200u32).map(|k| (k * 37 % 251) as u8).collect();
        let whole = fnv1a(&bytes);
        for cut in 0..bytes.len() {
            let mut hash = Fnv1a::new();
            hash.write(&bytes[..cut]);
            hash.write(&bytes[cut..]);
            assert_eq!(hash.finish(), whole);
        }
        // The integer writers are the little-endian bytes.
        let mut by_words = Fnv1a::new();
        by_words.write_u32(0x0403_0201);
        by_words.write_u64(0x0c0b_0a09_0807_0605);
        assert_eq!(
            by_words.finish(),
            fnv1a(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])
        );
        // Order matters.
        assert_ne!(fnv1a(&[1, 2]), fnv1a(&[2, 1]));
    }
}
