//! The SHA-256 of some bytes (FIPS 180-4), written out here since
//! the portal's lock holds no crate that sums and one sum of each
//! picture sent is all it is asked for. It is held to NIST's own
//! examples below, and to `sha256sum` wherever a picture crosses.

use std::fmt::Write;

/// The first 32 bits of the fractional parts of the cube roots of
/// the first 64 primes, as the standard lists them.
const ROOTS: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// What a sum starts from: the like parts of the square roots of
/// the first eight primes.
const START: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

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
pub(super) fn sha256(bytes: &[u8]) -> String {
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
