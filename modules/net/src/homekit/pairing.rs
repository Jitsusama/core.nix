//! `HomeKit`'s two pairing exchanges, as the controller says them.
//!
//! Pair-setup runs once, with the eight-digit code the accessory shows:
//! SRP proves both sides know the code (srp.rs), and under the key it
//! leaves each side hands the other its long-term Ed25519 public key,
//! signed. The accessory keeps this machine's key from then on, and net
//! keeps the accessory's (kept.rs).
//!
//! Pair-verify runs at each connection: each side makes a fresh X25519 key,
//! signs both fresh keys with its long-term one, and checks the other's
//! signature against the key it kept at setup. The X25519 secret they
//! share then gives the session's two keys, one each way (session.rs).
//!
//! Every step is HAP's own (its sections 5.6 and 5.7): the labels below
//! are the salts, infos and nonces it names, byte for byte.

use std::fmt::{self, Write as _};
use std::io;

use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use ring::agreement::{self, EphemeralPrivateKey, X25519};
use ring::hkdf::{self, HKDF_SHA512, KeyType};
use ring::rand::SecureRandom;
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};

use super::srp;
use super::tlv::{Items, kind};

/// This machine as a `HomeKit` controller: the name it pairs under and its
/// long-term Ed25519 key, as PKCS#8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controller {
    pub id: String,
    pub key: Vec<u8>,
}

impl Controller {
    /// A new controller, its name a random UUID as Apple's are.
    pub fn new(random: &dyn SecureRandom) -> Result<Controller, Missed> {
        let key = Ed25519KeyPair::generate_pkcs8(random).map_err(|_| Missed::Unrandom)?;
        let mut id = [0; 16];
        random.fill(&mut id).map_err(|_| Missed::Unrandom)?;
        let hex = id.iter().fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02X}");
            hex
        });
        let id = format!(
            "{}-{}-{}-{}-{}",
            &hex[..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..]
        );
        Ok(Controller {
            id,
            key: key.as_ref().to_vec(),
        })
    }

    pub(crate) fn pair(&self) -> Result<Ed25519KeyPair, Missed> {
        Ed25519KeyPair::from_pkcs8(&self.key).map_err(|_| Missed::Unkept)
    }
}

/// The accessory as pair-setup left it: its pairing name and long-term
/// public key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accessory {
    pub id: String,
    pub key: Vec<u8>,
}

/// The two keys a verified session runs under: what this machine writes
/// with, and what it reads the accessory's answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
    pub write: [u8; 32],
    pub read: [u8; 32],
}

/// Why a pairing exchange didn't end.
#[derive(Debug)]
pub enum Missed {
    /// The accessory couldn't be reached, or broke off.
    Unreached(io::Error),
    /// The accessory answered with HAP's error `code` (its table 5-5).
    Said(u8),
    /// The accessory answered `path` with an HTTP status other than 200
    /// and none of HAP's errors in its body, which refuses what was asked
    /// as plainly as one of them, or, as `passing` says, puts it off.
    Answered { path: String, status: u16 },
    /// The accessory answered in a way HAP doesn't, as `why` says.
    Unlike(&'static str),
    /// The accessory couldn't prove it knew the code, or signed as
    /// another accessory: it isn't the one being paired.
    Forged,
    /// The accessory, having proved itself at verify's M2, refused this
    /// machine's proof at M4 with HAP's error 2: it no longer holds a
    /// pairing with it. An error said before M2's proof is only `Said`,
    /// since anything at its address can say it. M4 is still sent in the
    /// clear, as HAP lays it out, so one on the path between the two
    /// that passes M1 and M2 through could still say it: the cost is
    /// pairing anew with the code on the accessory's screen, and nothing
    /// is reached by it.
    Forgotten,
    /// No randomness could be had for a key.
    Unrandom,
    /// The controller's kept key doesn't open as one.
    Unkept,
    /// A key couldn't be drawn, or a message sealed: ring refuses either
    /// only far past any size HAP sends, so it's said rather than sent
    /// as zeros or in the clear.
    Unsealed,
}

impl Missed {
    /// HAP's error codes, by what they mean.
    pub const AUTHENTICATION: u8 = 0x02;
    pub const BACKOFF: u8 = 0x03;
    pub const MAX_PEERS: u8 = 0x04;
    pub const MAX_TRIES: u8 = 0x05;
    pub const UNAVAILABLE: u8 = 0x06;
    pub const BUSY: u8 = 0x07;

    /// Whether the accessory put the ask off rather than refusing it, so
    /// a second ask a little later may land: HAP's busy and back-off
    /// errors, and the HTTP statuses that say the same (429 for too many
    /// asks of a kind, as while pairing with another, and the server's
    /// own failings, the 5xx alone, as 500 out of resources and 503 busy
    /// are; a 501 that never mends is told of `forget here` beside a
    /// second ask). A status of 600 or more is no server's failing, so
    /// it's a refusal. HAP's too many tries isn't one: an accessory that
    /// says it takes no more tries until it's reset.
    #[must_use]
    pub fn passing(&self) -> bool {
        match self {
            Missed::Said(code) => matches!(*code, Missed::BUSY | Missed::BACKOFF),
            Missed::Answered { status, .. } => *status == 429 || (500..600).contains(status),
            _ => false,
        }
    }
}

/// An accessory's answer to `path` with an HTTP status other than 200,
/// and the body it came with, carried in an exchange's error so a step
/// tells it from a connection lost, and reads any HAP error in it.
#[derive(Debug)]
pub struct Refusal {
    pub path: String,
    pub status: u16,
    pub body: Vec<u8>,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "it answered {} with HTTP {}", self.path, self.status)
    }
}

impl std::error::Error for Refusal {}

/// What an exchange's `error` means for a step: the accessory's refusal,
/// where it answered with an HTTP status, said by the HAP error in its
/// body where it gave one; or else that it wasn't reached.
fn unreached(error: io::Error) -> Missed {
    let Some(refusal) = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Refusal>())
    else {
        return Missed::Unreached(error);
    };
    match Items::read(&refusal.body).and_then(|said| said.byte(kind::ERROR)) {
        Some(code) => Missed::Said(code),
        None => Missed::Answered {
            path: refusal.path.clone(),
            status: refusal.status,
        },
    }
}

/// One round trip to the accessory: a TLV8 body posted to `path`, and the
/// TLV8 body it answers with; an HTTP status other than 200 is a
/// `Refusal`.
pub trait Exchange {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>>;
}

/// Posts `items` to `path`, and reads the answer as the step `state`,
/// refusing an error the accessory says or an answer of another step.
fn step(
    exchange: &mut dyn Exchange,
    path: &str,
    items: &Items,
    state: u8,
) -> Result<Items, Missed> {
    let body = exchange.post(path, &items.bytes()).map_err(unreached)?;
    let answer = Items::read(&body).ok_or(Missed::Unlike("its answer isn't TLV8"))?;
    if let Some(code) = answer.byte(kind::ERROR) {
        return Err(Missed::Said(code));
    }
    if answer.byte(kind::STATE) != Some(state) {
        return Err(Missed::Unlike("it answered as another step"));
    }
    Ok(answer)
}

/// A 32-byte key drawn from `secret` by HKDF-SHA512 with `salt` and `info`.
pub fn derived(secret: &[u8], salt: &[u8], info: &[u8]) -> Result<[u8; 32], Missed> {
    struct Bytes32;
    impl KeyType for Bytes32 {
        fn len(&self) -> usize {
            32
        }
    }
    let mut out = [0; 32];
    hkdf::Salt::new(HKDF_SHA512, salt)
        .extract(secret)
        .expand(&[info], Bytes32)
        .and_then(|okm| okm.fill(&mut out))
        .map_err(|_| Missed::Unsealed)?;
    Ok(out)
}

/// The 12-byte nonce HAP builds from an 8-byte label: four zeros first.
pub fn labelled(label: [u8; 8]) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(&label);
    nonce
}

fn cipher(key: &[u8; 32]) -> LessSafeKey {
    // A 32-byte key is what ChaCha20-Poly1305 takes, so it's never refused.
    LessSafeKey::new(UnboundKey::new(&CHACHA20_POLY1305, key).unwrap_or_else(|_| unreachable!()))
}

/// `plain` sealed under `key` with `nonce`, its tag after it.
pub fn sealed(
    key: &[u8; 32],
    nonce: [u8; 12],
    aad: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, Missed> {
    let mut out = plain.to_vec();
    cipher(key)
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(aad),
            &mut out,
        )
        .map_err(|_| Missed::Unsealed)?;
    Ok(out)
}

/// What `cipher` holds under `key` and `nonce`, none where its tag fails.
pub fn opened(key: &[u8; 32], nonce: [u8; 12], aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
    let mut out = sealed.to_vec();
    let plain = cipher(key)
        .open_in_place(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(aad),
            &mut out,
        )
        .ok()?
        .len();
    out.truncate(plain);
    Some(out)
}

/// Whether `signature` is `key`'s Ed25519 signature of `message`.
pub fn signed(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    UnparsedPublicKey::new(&ED25519, key)
        .verify(message, signature)
        .is_ok()
}

/// Where pair-setup's every step is posted.
const SETUP: &str = "/pair-setup";

/// What pair-setup's first round trip left: the accessory's salt and its
/// SRP public number, which the code proves against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Begun {
    salt: Vec<u8>,
    public: Vec<u8>,
}

/// Pairs `controller` with the accessory behind `exchange`, by its setup
/// `code` in HAP's form, `123-45-678`, and answers the accessory as it
/// signed itself.
pub fn setup(
    exchange: &mut dyn Exchange,
    code: &str,
    controller: &Controller,
    random: &dyn SecureRandom,
) -> Result<Accessory, Missed> {
    let begun = begin(exchange)?;
    finish(exchange, &begun, code, controller, random)
}

/// Pair-setup's first round trip, which an Apple TV answers by showing
/// the code on its screen, so the code is only asked for after it.
pub fn begin(exchange: &mut dyn Exchange) -> Result<Begun, Missed> {
    let started = Items::new()
        .with(kind::STATE, &[1])
        .with(kind::METHOD, &[0]);
    let answer = step(exchange, SETUP, &started, 2)?;
    let salt = answer
        .get(kind::SALT)
        .ok_or(Missed::Unlike("it gave no salt"))?;
    let public = answer
        .get(kind::PUBLIC_KEY)
        .ok_or(Missed::Unlike("it gave no public number"))?;
    Ok(Begun {
        salt: salt.to_vec(),
        public: public.to_vec(),
    })
}

/// The rest of pair-setup once `begun`, proving `code` and swapping
/// long-term keys under the key it leaves.
pub fn finish(
    exchange: &mut dyn Exchange,
    begun: &Begun,
    code: &str,
    controller: &Controller,
    random: &dyn SecureRandom,
) -> Result<Accessory, Missed> {
    const PATH: &str = SETUP;
    let mut secret = [0; 32];
    random.fill(&mut secret).map_err(|_| Missed::Unrandom)?;
    let proven = srp::client(&begun.salt, &begun.public, code, &secret).ok_or(Missed::Forged)?;
    let proving = Items::new()
        .with(kind::STATE, &[3])
        .with(kind::PUBLIC_KEY, &proven.public)
        .with(kind::PROOF, &proven.proof);
    let answer = step(exchange, PATH, &proving, 4)?;
    if answer.get(kind::PROOF) != Some(proven.expected.as_slice()) {
        return Err(Missed::Forged);
    }
    let key = derived(
        &proven.key,
        b"Pair-Setup-Encrypt-Salt",
        b"Pair-Setup-Encrypt-Info",
    )?;
    let pair = controller.pair()?;
    let ours = derived(
        &proven.key,
        b"Pair-Setup-Controller-Sign-Salt",
        b"Pair-Setup-Controller-Sign-Info",
    )?;
    let public = pair.public_key().as_ref();
    let signature = pair.sign(&[&ours[..], controller.id.as_bytes(), public].concat());
    let inner = Items::new()
        .with(kind::IDENTIFIER, controller.id.as_bytes())
        .with(kind::PUBLIC_KEY, public)
        .with(kind::SIGNATURE, signature.as_ref());
    let exchanging = Items::new().with(kind::STATE, &[5]).with(
        kind::ENCRYPTED,
        &sealed(&key, labelled(*b"PS-Msg05"), &[], &inner.bytes())?,
    );
    let answer = step(exchange, PATH, &exchanging, 6)?;
    let inner = answer
        .get(kind::ENCRYPTED)
        .and_then(|sealed| opened(&key, labelled(*b"PS-Msg06"), &[], sealed))
        .and_then(|plain| Items::read(&plain))
        .ok_or(Missed::Forged)?;
    let (Some(id), Some(theirs), Some(signature)) = (
        inner.get(kind::IDENTIFIER),
        inner.get(kind::PUBLIC_KEY),
        inner.get(kind::SIGNATURE),
    ) else {
        return Err(Missed::Unlike("it didn't say who it is"));
    };
    let x = derived(
        &proven.key,
        b"Pair-Setup-Accessory-Sign-Salt",
        b"Pair-Setup-Accessory-Sign-Info",
    )?;
    if !signed(theirs, &[&x[..], id, theirs].concat(), signature) {
        return Err(Missed::Forged);
    }
    let id = String::from_utf8(id.to_vec()).map_err(|_| Missed::Unlike("its name isn't text"))?;
    Ok(Accessory {
        id,
        key: theirs.to_vec(),
    })
}

/// What a verified session's two keys are drawn under: HKDF's salt, and
/// its info for the key this machine writes with and the one it reads
/// with.
pub struct Labels {
    pub salt: &'static [u8],
    pub write: &'static [u8],
    pub read: &'static [u8],
}

impl Labels {
    /// HAP's, for an accessory's encrypted HTTP.
    pub const HAP: Labels = Labels {
        salt: b"Control-Salt",
        write: b"Control-Write-Encryption-Key",
        read: b"Control-Read-Encryption-Key",
    };
    /// Companion Link's, for an Apple TV's sealed frames, as pyatv draws
    /// them.
    pub const COMPANION: Labels = Labels {
        salt: b"",
        write: b"ClientEncrypt-main",
        read: b"ServerEncrypt-main",
    };
}

/// Proves to the accessory behind `exchange` that this is `controller`,
/// and that it is `accessory`, and answers the session's keys.
pub fn verify(
    exchange: &mut dyn Exchange,
    controller: &Controller,
    accessory: &Accessory,
    random: &dyn SecureRandom,
) -> Result<Keys, Missed> {
    verify_under(exchange, (controller, accessory), random, &Labels::HAP)
}

/// `verify`, its session's keys drawn under `labels`.
pub fn verify_under(
    exchange: &mut dyn Exchange,
    (controller, accessory): (&Controller, &Accessory),
    random: &dyn SecureRandom,
    labels: &Labels,
) -> Result<Keys, Missed> {
    const PATH: &str = "/pair-verify";
    let fresh = EphemeralPrivateKey::generate(&X25519, random).map_err(|_| Missed::Unrandom)?;
    let ours = fresh
        .compute_public_key()
        .map_err(|_| Missed::Unrandom)?
        .as_ref()
        .to_vec();
    let started = Items::new()
        .with(kind::STATE, &[1])
        .with(kind::PUBLIC_KEY, &ours);
    let answer = step(exchange, PATH, &started, 2)?;
    let theirs = answer
        .get(kind::PUBLIC_KEY)
        .filter(|key| key.len() == 32)
        .ok_or(Missed::Unlike("it gave no fresh key"))?
        .to_vec();
    let shared = agreement::agree_ephemeral(
        fresh,
        &agreement::UnparsedPublicKey::new(&X25519, &theirs),
        <[u8]>::to_vec,
    )
    .map_err(|_| Missed::Forged)?;
    let key = derived(
        &shared,
        b"Pair-Verify-Encrypt-Salt",
        b"Pair-Verify-Encrypt-Info",
    )?;
    let inner = answer
        .get(kind::ENCRYPTED)
        .and_then(|sealed| opened(&key, labelled(*b"PV-Msg02"), &[], sealed))
        .and_then(|plain| Items::read(&plain))
        .ok_or(Missed::Forged)?;
    let (Some(id), Some(signature)) = (inner.get(kind::IDENTIFIER), inner.get(kind::SIGNATURE))
    else {
        return Err(Missed::Unlike("it didn't say who it is"));
    };
    if id != accessory.id.as_bytes()
        || !signed(
            &accessory.key,
            &[&theirs[..], id, &ours].concat(),
            signature,
        )
    {
        return Err(Missed::Forged);
    }
    let pair = controller.pair()?;
    let signature = pair.sign(&[&ours[..], controller.id.as_bytes(), &theirs].concat());
    let inner = Items::new()
        .with(kind::IDENTIFIER, controller.id.as_bytes())
        .with(kind::SIGNATURE, signature.as_ref());
    let proving = Items::new().with(kind::STATE, &[3]).with(
        kind::ENCRYPTED,
        &sealed(&key, labelled(*b"PV-Msg03"), &[], &inner.bytes())?,
    );
    step(exchange, PATH, &proving, 4).map_err(|why| match why {
        Missed::Said(Missed::AUTHENTICATION) => Missed::Forgotten,
        other => other,
    })?;
    Ok(Keys {
        write: derived(&shared, labels.salt, labels.write)?,
        read: derived(&shared, labels.salt, labels.read)?,
    })
}

/// Asks the accessory behind `exchange`, a verified session, to forget
/// `controller`: HAP's remove-pairing, after which it takes a new one.
pub fn remove(exchange: &mut dyn Exchange, controller: &Controller) -> Result<(), Missed> {
    let removing = Items::new()
        .with(kind::STATE, &[1])
        .with(kind::METHOD, &[4])
        .with(kind::IDENTIFIER, controller.id.as_bytes());
    step(exchange, "/pairings", &removing, 2).map(drop)
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
pub(crate) mod tests;
