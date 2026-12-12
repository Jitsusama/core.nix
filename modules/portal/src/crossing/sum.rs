//! The SHA-256 of some bytes (FIPS 180-4), written out here since
//! the portal's lock holds no crate that sums and one sum of each
//! picture sent, and of a look's words it writes out to open
//! (looks/whole.rs), is all it is asked for. It is held to NIST's own
//! examples below, and to `sha256sum` wherever a picture crosses.
//!
//! The standard's 72 constants are worked out as it says they are
//! made, when this is built, rather than listed: the prompt's
//! engine lists them for its own sum (modules/git-engine), and a
//! second list of them is a second place to get one wrong.

use std::fmt::Write;

/// Whether nothing but itself and one divides `of`.
const fn prime(of: u128) -> bool {
    let mut by = 2;
    while by * by <= of {
        if of.is_multiple_of(by) {
            return false;
        }
        by += 1;
    }
    true
}

/// The first 32 bits of the fractional part of a root of `prime`:
/// its square root where `power` is two, its cube root where three.
const fn part(prime: u128, power: u32) -> u32 {
    let mut whole = 1u128;
    while (whole + 1).pow(power) <= prime {
        whole += 1;
    }
    // The root with 32 more bits to it is the most whose power
    // isn't past the prime with as many more for each time it is
    // multiplied: each bit is kept where the power still isn't.
    let of = prime << (32 * power);
    let (mut wide, mut part, mut bit) = (whole << 32, 0u32, 32);
    while bit > 0 {
        bit -= 1;
        let tried = wide | (1 << bit);
        if tried.pow(power) <= of {
            wide = tried;
            part |= 1 << bit;
        }
    }
    part
}

/// That part of the root of each of the first `N` primes.
const fn parts<const N: usize>(power: u32) -> [u32; N] {
    let mut parts = [0; N];
    let (mut at, mut tried) = (0, 2);
    while at < N {
        if prime(tried) {
            parts[at] = part(tried, power);
            at += 1;
        }
        tried += 1;
    }
    parts
}

/// The first 32 bits of the fractional parts of the cube roots of
/// the first 64 primes, one mixed in each round.
const ROOTS: [u32; 64] = parts(3);

/// What a sum starts from: the like parts of the square roots of
/// the first eight primes.
const START: [u32; 8] = parts(2);

/// Mixes one block of 64 bytes into the sum so far.
fn mixed(sum: &mut [u32; 8], block: &[u8; 64]) {
    let mut words = [0u32; 64];
    for (word, four) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*four);
    }
    for at in 16..64 {
        let (near, far) = (words[at - 15], words[at - 2]);
        let near = near.rotate_right(7) ^ near.rotate_right(18) ^ (near >> 3);
        let far = far.rotate_right(17) ^ far.rotate_right(19) ^ (far >> 10);
        words[at] = words[at - 16]
            .wrapping_add(near)
            .wrapping_add(words[at - 7])
            .wrapping_add(far);
    }
    // The eight the standard names a to h, turned one place a round.
    let mut now = *sum;
    for (root, word) in ROOTS.iter().zip(words) {
        let turned = now[4].rotate_right(6) ^ now[4].rotate_right(11) ^ now[4].rotate_right(25);
        let chosen = (now[4] & now[5]) ^ (!now[4] & now[6]);
        let first = now[7]
            .wrapping_add(turned)
            .wrapping_add(chosen)
            .wrapping_add(*root)
            .wrapping_add(word);
        let turned = now[0].rotate_right(2) ^ now[0].rotate_right(13) ^ now[0].rotate_right(22);
        let most = (now[0] & now[1]) ^ (now[0] & now[2]) ^ (now[1] & now[2]);
        now.rotate_right(1);
        now[4] = now[4].wrapping_add(first);
        now[0] = first.wrapping_add(turned).wrapping_add(most);
    }
    for (kept, new) in sum.iter_mut().zip(now) {
        *kept = kept.wrapping_add(new);
    }
}

/// The SHA-256 of `bytes`, in the small hex letters `sha256sum`
/// says one in.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    let mut sum = START;
    let (blocks, rest) = bytes.as_chunks::<64>();
    for block in blocks {
        mixed(&mut sum, block);
    }
    // The end: what no whole block took, a set bit, nothing up to
    // the last eight bytes of a block, and how many bits it all was.
    let mut end = rest.to_vec();
    let bits = u64::try_from(bytes.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    end.push(0x80);
    while end.len() % 64 != 56 {
        end.push(0);
    }
    end.extend_from_slice(&bits.to_be_bytes());
    for block in end.as_chunks::<64>().0 {
        mixed(&mut sum, block);
    }
    sum.iter().fold(String::new(), |mut said, word| {
        // Writing to a string fails for nothing.
        let _ = write!(said, "{word:08x}");
        said
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_worked_out_are_the_ones_the_standard_lists() {
        // FIPS 180-4, 4.2.2 and 5.3.3: the first and last of each.
        assert_eq!(ROOTS[0], 0x428a_2f98, "the first round's");
        assert_eq!(ROOTS[63], 0xc671_78f2, "the last round's");
        assert_eq!(START[0], 0x6a09_e667, "what a sum starts from");
        assert_eq!(START[7], 0x5be0_cd19, "and its last");
    }

    #[test]
    fn a_sum_is_the_one_nist_gives_for_each_of_its_examples() {
        // FIPS 180-4's examples for SHA-256, and its long one.
        let long = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        for (of, sum) in [
            (
                "",
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                "abc",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                long,
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(sha256(of.as_bytes()), sum, "the sum of {of:?}");
        }
        let million = "a".repeat(1_000_000);
        assert_eq!(
            sha256(million.as_bytes()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
            "the sum of a million letters"
        );
        // An end of 55 bytes fills its block, and one of 56 needs
        // a block more: both as `sha256sum` sums them.
        assert_eq!(
            sha256(&[b'a'; 55]),
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            "an end that fills its block"
        );
        assert_eq!(
            sha256(&[b'a'; 56]),
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
            "an end that needs a block more"
        );
    }
}
