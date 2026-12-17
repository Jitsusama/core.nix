//! A value sealed to the session that asked for it on another machine,
//! whose command runs there: nothing runs here on its yes, and the value
//! leaves this machine readable by the holder of one key alone.
//!
//! The construction is HPKE (RFC 9180) in base mode, one single-shot
//! seal, done whole by the `hpke` crate: DHKEM(X25519, HKDF-SHA256),
//! HKDF-SHA256 and `ChaCha20Poly1305`. The ask's `sealed_to` is the asking
//! session's one-use X25519 public key, its 32 bytes as base64url with
//! no padding. The plaintext is the value's bytes with nothing added,
//! and there is no associated data.
//!
//! The `info` binds what is sealed to what the line showed: the words
//! `secret-ask sealed v1`, then the item, the variable, the tree and
//! each word of the command in order, each as its length in bytes, four
//! of them, the highest first, and then its bytes. So a value opens
//! only for the command the yes was to, in the tree it was to, and what
//! opens it elsewhere fails.
//!
//! What is answered is base64url, with no padding, of the sender's
//! encapsulated key, 32 bytes, and then the ciphertext with its tag of
//! 16 bytes.

use hpke::aead::ChaCha20Poly1305;
use hpke::kdf::HkdfSha256;
use hpke::kem::X25519HkdfSha256;
use hpke::{Deserializable, Kem, OpModeS, Serializable};

use crate::ask::Ask;
use crate::releaser::Secret;

/// How the `info` opens, before the ask's own parts.
const SEALED_AS: &[u8] = b"secret-ask sealed v1";

/// The most the `info` may come to, in bytes. The crate takes fewer
/// than 65,531 and panics past that, where an ask's file may hold 64
/// KiB and each empty word of a command is four bytes here and three
/// there. No command a session means comes near half of it.
pub const MOST_INFO: usize = 32 * 1024;

/// How many characters a key's 32 bytes are as base64url, unpadded.
const KEY_CHARACTERS: usize = 43;

/// base64url's alphabet (RFC 4648, section 5).
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The recipient's key as the crate holds one.
type Key = <X25519HkdfSha256 as Kem>::PublicKey;

/// Bytes as base64url with no padding.
fn encoded(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0_usize, |word, (at, byte)| {
            word | (usize::from(*byte) << (16 - 8 * at))
        });
        for at in 0..=chunk.len() {
            text.push(char::from(ALPHABET[(word >> (18 - 6 * at)) & 63]));
        }
    }
    text
}

/// The 32 bytes a `sealed_to` names, where it is a key's one text:
/// 43 characters of base64url, unpadded, whose last carries no bit
/// past the key's, so one key is never written two ways and a yes to
/// one text is a yes to its key.
pub fn key_of(text: &str) -> Option<[u8; 32]> {
    if text.len() != KEY_CHARACTERS {
        return None;
    }
    let mut key = [0_u8; 32];
    let (mut bits, mut held, mut at) = (0_usize, 0_u32, 0_usize);
    for byte in text.bytes() {
        let six = ALPHABET.iter().position(|letter| *letter == byte)?;
        bits = (bits << 6) | six;
        held += 6;
        if held >= 8 {
            held -= 8;
            *key.get_mut(at)? = u8::try_from(bits >> held).ok()?;
            at += 1;
            bits &= (1 << held) - 1;
        }
    }
    (bits == 0).then_some(key)
}

/// What a value sealed for `ask` is bound to, as the module says it.
pub fn info(ask: &Ask) -> Vec<u8> {
    let mut info = SEALED_AS.to_vec();
    let parts = [&ask.item, &ask.given, &ask.tree];
    for part in parts.into_iter().chain(&ask.argv) {
        // An ask's file holds 64 KiB at most, so each length fits.
        let length = u32::try_from(part.len()).unwrap_or(u32::MAX);
        info.extend(length.to_be_bytes());
        info.extend(part.as_bytes());
    }
    info
}

/// The key `sealed_to` names as the crate holds it, or why it is none.
fn key(sealed_to: &str) -> Result<Key, String> {
    let bytes = key_of(sealed_to).ok_or("its sealed_to is no key")?;
    Key::from_bytes(&bytes).map_err(|why| format!("its sealed_to is no key: {why}"))
}

/// Why no value can be sealed for `ask` to the key `sealed_to` names,
/// where none can, in words for its session, known before any line is
/// drawn: what it is bound to is too long, or the key is one that
/// shares no secret, as a point of low order is. A yes to such an ask
/// could only fail, so it is refused unseen.
pub fn unsealable(ask: &Ask, sealed_to: &str) -> Option<String> {
    let info = info(ask);
    if info.len() > MOST_INFO {
        return Some(format!(
            "its item, variable, tree and command come to {} bytes, past the {MOST_INFO} a \
             value is sealed over; ask again with a shorter command",
            info.len()
        ));
    }
    let tried = key(sealed_to).and_then(|key| {
        hpke::setup_sender::<ChaCha20Poly1305, HkdfSha256, X25519HkdfSha256>(
            &OpModeS::Base,
            &key,
            &info,
        )
        .map(|_| ())
        .map_err(|why| why.to_string())
    });
    tried.err().map(|why| {
        format!("no value can be sealed to its sealed_to ({why}); ask again with a new key")
    })
}

/// The value sealed for `ask` to the key `sealed_to` names, as an
/// answer carries it.
///
/// # Errors
///
/// Where it can't be sealed, saying why to the session, with nothing
/// of the value.
pub fn sealed(ask: &Ask, sealed_to: &str, value: &Secret) -> Result<String, String> {
    let info = info(ask);
    if info.len() > MOST_INFO {
        return Err("what it is bound to is too long to seal over".to_owned());
    }
    let (encapsulated, ciphertext) =
        hpke::single_shot_seal::<ChaCha20Poly1305, HkdfSha256, X25519HkdfSha256>(
            &OpModeS::Base,
            &key(sealed_to)?,
            &info,
            value.reveal().as_bytes(),
            &[],
        )
        .map_err(|why| format!("couldn't seal its value: {why}"))?;
    let mut bytes = encapsulated.to_bytes().to_vec();
    bytes.extend(ciphertext);
    Ok(encoded(&bytes))
}

#[cfg(test)]
mod tests {
    use hpke::OpModeR;

    use super::*;

    /// The private key of RFC 9180's vector A.2.1, its recipient's, and
    /// the public key that goes with it, as base64url.
    const RECIPIENT: &str = "8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb";
    const PUBLIC: &str = "4310ee97d88cc1f088a5576c77ab0cf5c3ac797f3d95139c6c84b5429c59662a";
    const SEALED_TO: &str = "QxDul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio";

    fn unhexed(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
            .collect()
    }

    /// base64url, unpadded, read back to bytes, whatever its length.
    fn decoded(text: &str) -> Vec<u8> {
        let mut bytes = Vec::new();
        let (mut bits, mut held) = (0_usize, 0_u32);
        for byte in text.bytes() {
            let six = ALPHABET
                .iter()
                .position(|letter| *letter == byte)
                .expect("base64url");
            bits = (bits << 6) | six;
            held += 6;
            if held >= 8 {
                held -= 8;
                bytes.push(u8::try_from(bits >> held).expect("a byte"));
                bits &= (1 << held) - 1;
            }
        }
        bytes
    }

    fn ask() -> Ask {
        Ask {
            id: "3f0c9e2a7b5d41e8a6c2f9d01b7e4a35".to_owned(),
            asked_ms: 1_000,
            session: "S1".to_owned(),
            quest: None,
            item: "op://Private/Release Test/password".to_owned(),
            why: "To try the line.".to_owned(),
            argv: vec!["npm".to_owned(), "publish".to_owned(), String::new()],
            tree: "/world/trees/core".to_owned(),
            given: "NPM_TOKEN".to_owned(),
            minutes: 1,
            from: Some("room-8".to_owned()),
            sealed_to: Some(SEALED_TO.to_owned()),
        }
    }

    /// What `sealed` opens to with the recipient's private key, for
    /// `ask`, as the asking session opens it.
    fn opened(ask: &Ask, sealed: &str) -> Result<Vec<u8>, hpke::HpkeError> {
        let bytes = decoded(sealed);
        let (encapsulated, ciphertext) = bytes.split_at(32);
        hpke::single_shot_open::<ChaCha20Poly1305, HkdfSha256, X25519HkdfSha256>(
            &OpModeR::Base,
            &<X25519HkdfSha256 as Kem>::PrivateKey::from_bytes(&unhexed(RECIPIENT))?,
            &<X25519HkdfSha256 as Kem>::EncappedKey::from_bytes(encapsulated)?,
            &info(ask),
            ciphertext,
            &[],
        )
    }

    #[test]
    fn bytes_are_said_as_base64url_with_no_padding() {
        // RFC 4648's own, section 10, and two bytes only base64url
        // says with - and _.
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg"),
            (b"fo", "Zm8"),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg"),
            (b"fooba", "Zm9vYmE"),
            (b"foobar", "Zm9vYmFy"),
            (&[0xfb, 0xff], "-_8"),
        ] {
            assert_eq!(encoded(bytes), text, "{bytes:?} was said otherwise");
            assert_eq!(decoded(text), bytes, "{text} read back otherwise");
        }
    }

    #[test]
    fn a_key_is_read_from_its_one_text_alone() {
        let public = unhexed(PUBLIC);
        assert_eq!(encoded(&public), SEALED_TO, "the key's text is another");
        assert_eq!(
            key_of(SEALED_TO).map(|key| key.to_vec()),
            Some(public.clone()),
            "the key's text read as other bytes"
        );
        // The pair is the RFC's: the private key comes to the public.
        let private = <X25519HkdfSha256 as Kem>::PrivateKey::from_bytes(&unhexed(RECIPIENT))
            .expect("a private key");
        assert_eq!(
            X25519HkdfSha256::sk_to_pk(&private).to_bytes().to_vec(),
            public,
            "the private key isn't the public key's"
        );
        // The last character carries four of the key's bits and two
        // that are no key's: set, the same key would have a second text.
        let mut twin = SEALED_TO.to_owned();
        twin.pop();
        twin.push('p');
        for none in [
            "",
            &SEALED_TO[..42],
            &format!("{SEALED_TO}A"),
            &format!("{SEALED_TO}="),
            &SEALED_TO.replace('Q', "/"),
            &SEALED_TO.replace('Q', "+"),
            &SEALED_TO.replace('Q', " "),
            &twin,
        ] {
            assert_eq!(key_of(none), None, "{none:?} was read as a key");
        }
    }

    #[test]
    fn what_is_sealed_is_bound_to_the_item_the_variable_the_tree_and_each_word() {
        let mut bound = b"secret-ask sealed v1".to_vec();
        bound.extend(b"\0\0\0\x22op://Private/Release Test/password");
        bound.extend(b"\0\0\0\x09NPM_TOKEN");
        bound.extend(b"\0\0\0\x11/world/trees/core");
        bound.extend(b"\0\0\0\x03npm\0\0\0\x07publish\0\0\0\0");
        assert_eq!(info(&ask()), bound, "the info is other bytes");
    }

    #[test]
    fn a_sealed_value_opens_with_the_key_it_was_sealed_to_for_the_same_ask_alone() {
        let value = Secret::new("a v\u{e4}lue, whole".to_owned());
        let sealed = sealed(&ask(), SEALED_TO, &value).expect("it seals");
        assert!(
            sealed.bytes().all(|byte| ALPHABET.contains(&byte)),
            "it isn't base64url with no padding: {sealed}"
        );
        assert_eq!(
            decoded(&sealed).len(),
            32 + value.reveal().len() + 16,
            "it isn't a key, the value's length and a tag"
        );
        assert_eq!(
            opened(&ask(), &sealed).expect("it opens"),
            value.reveal().as_bytes(),
            "it opened as another value"
        );
        // Sealed twice, the sender's key is new each time.
        let again = super::sealed(&ask(), SEALED_TO, &value).expect("it seals");
        assert_ne!(sealed, again, "two seals were alike");
        // What moved a word between the command's parts, ran in another
        // tree, or was given under another name, opens nothing.
        let mut moved = ask();
        moved.argv = vec!["npm".to_owned(), "publis".to_owned(), "h".to_owned()];
        let mut elsewhere = ask();
        elsewhere.tree = "/world/trees/other".to_owned();
        let mut renamed = ask();
        renamed.given = "NPM_TOKEN2".to_owned();
        let mut another = ask();
        another.item = "op://Private/Another/password".to_owned();
        for (other, how) in [
            (moved, "a word moved"),
            (elsewhere, "another tree"),
            (renamed, "another variable"),
            (another, "another item"),
        ] {
            assert!(
                opened(&other, &sealed).is_err(),
                "it opened for {how} than it was sealed for"
            );
        }
    }

    #[test]
    fn an_ask_no_value_can_be_sealed_for_is_known_before_its_line() {
        assert_eq!(
            unsealable(&ask(), SEALED_TO),
            None,
            "a plain ask was refused"
        );
        // The point of order one, which shares the same secret with
        // every key, so the crate refuses it.
        let low = encoded(&[0_u8; 32]);
        let why = unsealable(&ask(), &low).expect("a point of low order was sealed to");
        assert!(
            why.starts_with("no value can be sealed to its sealed_to (")
                && why.ends_with("); ask again with a new key"),
            "it was refused for: {why}"
        );
        assert!(
            sealed(&ask(), &low, &Secret::new("v".to_owned())).is_err(),
            "a value was sealed to a point of low order"
        );
        // Each empty word is four bytes of what it is bound to.
        let mut long = ask();
        long.argv = vec![String::new(); MOST_INFO / 4];
        let why = unsealable(&long, SEALED_TO).expect("a long command was sealed for");
        assert!(
            why.ends_with("ask again with a shorter command"),
            "it was refused for: {why}"
        );
        assert!(
            sealed(&long, SEALED_TO, &Secret::new("v".to_owned())).is_err(),
            "a value was sealed over more than the crate takes"
        );
        // At the most it binds, a value is sealed and opens: the bound
        // is within what the crate takes, so no seal at it panics.
        let mut most = ask();
        most.argv = vec![String::new()];
        let spare = MOST_INFO - info(&most).len();
        most.argv = vec!["a".repeat(spare)];
        assert_eq!(info(&most).len(), MOST_INFO, "the ask is at the bound");
        assert_eq!(unsealable(&most, SEALED_TO), None, "the bound itself");
        let at_most = sealed(&most, SEALED_TO, &Secret::new("v".to_owned()))
            .expect("a value is sealed at the bound");
        assert_eq!(
            opened(&most, &at_most).ok().as_deref(),
            Some(b"v".as_slice()),
            "what was sealed at the bound"
        );
        most.argv[0].push('a');
        assert!(unsealable(&most, SEALED_TO).is_some(), "a byte past it");
    }
}
