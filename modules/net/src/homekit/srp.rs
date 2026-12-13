//! SRP-6a as `HomeKit`'s pair-setup asks it: the 3072-bit group of RFC 5054
//! with SHA-512, the user `Pair-Setup` and the accessory's setup code as
//! the password. Both sides prove they know the code without saying it,
//! and end holding one shared key that nobody listening can work out.
//!
//! Numbers are padded to the group's 384 bytes wherever RFC 5054 pads
//! them (k, u and the shared secret), as Apple's own accessory kit does;
//! g alone is hashed as its one byte in the proof, as RFC 2945 says.

use num_bigint::BigUint;
use ring::digest::{Context, SHA512};

/// The group's prime, RFC 5054's 3072-bit one.
const N_HEX: &str = "\
FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74\
020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F1437\
4FE1356D6D51C245E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED\
EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE45B3DC2007CB8A163BF05\
98DA48361C55D39A69163FA8FD24CF5F83655D23DCA3AD961C62F356208552BB\
9ED529077096966D670C354E4ABC9804F1746C08CA18217C32905E462E36CE3B\
E39E772C180E86039B2783A2EC07A28FB5C55DF06F4C52C9DE2BCBF695581718\
3995497CEA956AE515D2261898FA051015728E5A8AAAC42DAD33170D04507A33\
A85521ABDF1CBA64ECFB850458DBEF0A8AEA71575D060C7DB3970F85A6E1E4C7\
ABF5AE8CDB0933D71E8C94E04A25619DCEE3D2261AD2EE6BF12FFA06D98A0864\
D87602733EC86A64521F2B18177B200CBBE117577A615D6C770988C0BAD946E2\
08E24FA074E5AB3143DB5BFCE0FD108E4B82D120A93AD2CAFFFFFFFFFFFFFFFF";

/// The group's generator.
const G: u32 = 5;

/// The group's size in bytes, which padded numbers fill.
pub const LENGTH: usize = 384;

/// The user every `HomeKit` pair-setup proves the code as.
pub const USER: &[u8] = b"Pair-Setup";

pub fn n() -> BigUint {
    BigUint::parse_bytes(N_HEX.as_bytes(), 16).unwrap_or_default()
}

pub fn g() -> BigUint {
    BigUint::from(G)
}

/// The SHA-512 of `parts` one after another.
pub fn hash(parts: &[&[u8]]) -> Vec<u8> {
    let mut context = Context::new(&SHA512);
    for part in parts {
        context.update(part);
    }
    context.finish().as_ref().to_vec()
}

/// `number` as big-endian bytes, filling `LENGTH` from the left with
/// zeros; one too long to fit is given as it is.
pub fn padded(number: &BigUint) -> Vec<u8> {
    let bytes = number.to_bytes_be();
    let mut out = vec![0; LENGTH.saturating_sub(bytes.len())];
    out.extend(bytes);
    out
}

/// The multiplier k = H(N | PAD(g)).
pub fn k() -> BigUint {
    BigUint::from_bytes_be(&hash(&[&padded(&n()), &padded(&g())]))
}

/// The password's part, x = H(s | H(I ":" P)).
pub fn x(salt: &[u8], code: &str) -> BigUint {
    let inner = hash(&[USER, b":", code.as_bytes()]);
    BigUint::from_bytes_be(&hash(&[salt, &inner]))
}

/// The scrambler u = H(PAD(A) | PAD(B)).
pub fn u(a: &BigUint, b: &BigUint) -> BigUint {
    BigUint::from_bytes_be(&hash(&[&padded(a), &padded(b)]))
}

/// What the client ends holding: the shared key and the proofs both ways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proven {
    /// The client's public number A, padded, which it sends.
    pub public: Vec<u8>,
    /// The client's proof M1, which it sends.
    pub proof: Vec<u8>,
    /// The proof M2 the accessory must answer with.
    pub expected: Vec<u8>,
    /// The shared key K = H(PAD(S)).
    pub key: Vec<u8>,
}

/// The client's side from the accessory's salt and public number B, the
/// setup code and the client's secret `a`; none where B is a multiple of
/// N, which an honest accessory never sends and which would make the key
/// knowable by anyone.
pub fn client(salt: &[u8], accessory: &[u8], code: &str, secret: &[u8]) -> Option<Proven> {
    let prime = n();
    let generator = g();
    // B, the accessory's public number.
    let theirs = BigUint::from_bytes_be(accessory);
    if (&theirs % &prime) == BigUint::default() {
        return None;
    }
    // a, and A = g^a.
    let own_secret = BigUint::from_bytes_be(secret);
    let ours = generator.modpow(&own_secret, &prime);
    let scrambler = u(&ours, &theirs);
    let password = x(salt, code);
    // S = (B - k * g^x) ^ (a + u * x) mod N, kept positive by adding a
    // multiple of N before taking away.
    // k * v, the verifier v = g^x as B carries it.
    let carried = (k() * generator.modpow(&password, &prime)) % &prime;
    let base = ((&theirs % &prime) + &prime - carried) % &prime;
    let shared = base.modpow(&(own_secret + scrambler * password), &prime);
    let key = hash(&[&padded(&shared)]);
    let public = padded(&ours);
    let proof = proof(salt, &public, accessory, &key);
    let expected = hash(&[&public, &proof, &key]);
    Some(Proven {
        public,
        proof,
        expected,
        key,
    })
}

/// The client's proof M1 = H(H(N) xor H(g) | H(I) | s | A | B | K), with A
/// and B as they went over the wire.
pub fn proof(salt: &[u8], a: &[u8], b: &[u8], key: &[u8]) -> Vec<u8> {
    let hn = hash(&[&n().to_bytes_be()]);
    let hg = hash(&[&g().to_bytes_be()]);
    let mixed: Vec<u8> = hn.iter().zip(&hg).map(|(n, g)| n ^ g).collect();
    hash(&[&mixed, &hash(&[USER]), salt, a, b, key])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The accessory's side, as `HomeKit`'s accessories work it: its
    /// verifier v = g^x, B = k*v + g^b, and S = (A * v^u)^b.
    fn accessory(salt: &[u8], code: &str, secret: &[u8], client: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let (prime, generator) = (n(), g());
        // v, b, B, then A as the client sent it.
        let verifier = generator.modpow(&x(salt, code), &prime);
        let own_secret = BigUint::from_bytes_be(secret);
        let ours = (k() * &verifier + generator.modpow(&own_secret, &prime)) % &prime;
        let theirs = BigUint::from_bytes_be(client);
        let scrambler = u(&theirs, &ours);
        let shared = (theirs * verifier.modpow(&scrambler, &prime)).modpow(&own_secret, &prime);
        (padded(&ours), hash(&[&padded(&shared)]))
    }

    #[test]
    fn the_prime_is_rfc_5054s_3072_bit_one() {
        assert_eq!(n().bits(), 3072, "N is 3072 bits");
        assert_eq!(padded(&n()).len(), LENGTH, "N fills its 384 bytes");
    }

    #[test]
    fn both_sides_end_with_one_key_when_the_code_matches() {
        let salt = [9; 16];
        let a_secret = [0x31; 32];
        let a = padded(&g().modpow(&BigUint::from_bytes_be(&a_secret), &n()));
        let (b, accessorys) = accessory(&salt, "123-45-678", &[0x52; 32], &a);
        let client = client(&salt, &b, "123-45-678", &a_secret).expect("B is fine");
        assert_eq!(client.public, a, "A is g^a, padded");
        assert_eq!(client.key, accessorys, "both sides hold one key");
        assert_eq!(client.key.len(), 64, "the key is a SHA-512");
        assert_eq!(
            client.expected,
            hash(&[&a, &client.proof, &accessorys]),
            "M2 is H(A | M1 | K)"
        );
    }

    #[test]
    fn a_wrong_code_gives_another_key() {
        let salt = [9; 16];
        let a_secret = [0x31; 32];
        let a = padded(&g().modpow(&BigUint::from_bytes_be(&a_secret), &n()));
        let (b, accessorys) = accessory(&salt, "123-45-678", &[0x52; 32], &a);
        let client = client(&salt, &b, "123-45-679", &a_secret).expect("B is fine");
        assert_ne!(client.key, accessorys, "the keys differ");
    }

    #[test]
    fn a_public_number_that_is_a_multiple_of_the_prime_is_refused() {
        for b in [vec![0; LENGTH], padded(&n())] {
            assert_eq!(
                client(&[1; 16], &b, "123-45-678", &[2; 32]),
                None,
                "a B that is 0 mod N is refused"
            );
        }
    }
}
