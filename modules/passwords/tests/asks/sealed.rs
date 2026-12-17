//! An ask whose command runs on the machine it was asked on, as the
//! daemon answers it: its line says that machine and the tree there,
//! and that the tree's code is unseen from here; its yes reads the
//! listed reference and runs nothing on this machine; and its answer
//! says `sealed`, with the value readable only by the holder of the key
//! the ask named, for the command the line showed. One for a reference
//! that isn't listed is refused unseen, as any is.

use std::collections::BTreeMap;

use hpke::aead::ChaCha20Poly1305;
use hpke::kdf::HkdfSha256;
use hpke::kem::X25519HkdfSha256;
use hpke::{Deserializable, Kem, OpModeR};
use serde_json::{Value, json};

use super::{LISTED, NOT_LISTED, UNLISTED, answer, nowhere, released, row_of, yes};
use crate::common::{RELEASED_VALUE, Running, until};

/// The machine the asks here say they're from, and the tree there.
const MACHINE: &str = "room-8";
const TREE: &str = "/rooms/trees/core.nix";

/// The session's key pair, RFC 9180's recipient of A.2.1: the private
/// key in hex, and the public as an ask says it.
const PRIVATE: &str = "8057991eef8f1f1af18f4a9491d16a1ce333f695d4db8e38da75975c4478e0fb";
const SEALED_TO: &str = "QxDul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio";

/// A command no profile of this machine holds, which an ask run here
/// would be refused for.
const ARGV: [&str; 3] = ["npm-of-that-machine", "publish", "--tag next"];

/// The ask as the harness at home writes it for a session on `MACHINE`.
fn asking(id: &str, item: &str) -> Value {
    let asked_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    json!({
        "version": 1, "id": id, "asked_ms": u64::try_from(asked_ms).unwrap(),
        "session": "TESTER", "quest": null, "item": item,
        "why": "To try the line.", "argv": ARGV, "given": "GIVEN", "minutes": 1,
        "from": MACHINE, "tree": TREE, "sealed_to": SEALED_TO,
    })
}

/// Puts `ask` up as the harness does, written aside and renamed.
fn put_up(running: &Running, id: &str, ask: &Value) {
    let asks = running.asks();
    std::fs::create_dir_all(&asks).unwrap();
    let aside = asks.join(format!(".{id}.writing"));
    std::fs::write(&aside, ask.to_string()).unwrap();
    std::fs::rename(&aside, asks.join(format!("{id}.ask.json"))).unwrap();
}

/// The names of the facts a row's drawer says, with what each says.
fn facts(row: &Value) -> BTreeMap<&str, &Value> {
    let said = row["drawer"]["facts"].as_array().unwrap();
    said.iter()
        .map(|fact| (fact["name"].as_str().unwrap(), &fact["said"]))
        .collect()
}

/// base64url with no padding, as bytes.
fn decoded(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut bytes = Vec::new();
    let (mut bits, mut held) = (0_usize, 0_u32);
    for byte in text.bytes() {
        let six = ALPHABET
            .iter()
            .position(|letter| *letter == byte)
            .unwrap_or_else(|| panic!("{text} isn't base64url with no padding"));
        bits = (bits << 6) | six;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from(bits >> held).unwrap());
            bits &= (1 << held) - 1;
        }
    }
    bytes
}

/// What the session opens `sealed` to with its private key, for a
/// command of `argv` in `TREE` given `LISTED` as `GIVEN`: the info
/// written out here, apart from the daemon's own making of it.
fn opened(sealed: &str, argv: &[&str]) -> Result<Vec<u8>, hpke::HpkeError> {
    let mut info = b"secret-ask sealed v1".to_vec();
    for part in [LISTED, "GIVEN", TREE].iter().chain(argv) {
        info.extend(u32::try_from(part.len()).unwrap().to_be_bytes());
        info.extend(part.as_bytes());
    }
    let private: Vec<u8> = (0..PRIVATE.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&PRIVATE[at..at + 2], 16).unwrap())
        .collect();
    let bytes = decoded(sealed);
    let (encapsulated, ciphertext) = bytes.split_at(32);
    hpke::single_shot_open::<ChaCha20Poly1305, HkdfSha256, X25519HkdfSha256>(
        &OpModeR::Base,
        &<X25519HkdfSha256 as Kem>::PrivateKey::from_bytes(&private)?,
        &<X25519HkdfSha256 as Kem>::EncappedKey::from_bytes(encapsulated)?,
        &info,
        ciphertext,
        &[],
    )
}

#[test]
fn an_ask_to_run_on_its_own_machine_is_answered_sealed_and_runs_nothing_here() {
    let running = Running::releasing("asks-sealed", &[LISTED]);
    let id = "5ea1ed6789abcdef0123456789abcdef";
    put_up(&running, id, &asking(id, LISTED));
    let mut client = running.client();
    let row = row_of(&mut client, id);
    assert_eq!(
        row["drawer"]["eyebrow"],
        format!("from {MACHINE} \u{b7} TESTER"),
        "the line doesn't open with the machine: {row}"
    );
    assert_eq!(
        facts(&row).get("Runs"),
        Some(&&json!("npm-of-that-machine publish '--tag next'")),
        "what runs: {row}"
    );
    assert_eq!(
        facts(&row).get("In"),
        Some(&&json!(format!(
            "{TREE} on {MACHINE}, where the secret goes"
        ))),
        "where it runs: {row}"
    );
    assert_eq!(
        facts(&row).get("Also Runs"),
        Some(&&json!(format!(
            "core.nix's own code on {MACHINE}, unseen from here, so its hooks and scripts get \
             the secret too"
        ))),
        "whose code gets it: {row}"
    );
    assert!(
        !facts(&row).contains_key("Yes Lasts"),
        "a yes to it was said to last: {row}"
    );
    let said = client.ask(&yes(&row, 812));
    assert_eq!(said["releasing"], true, "the yes: {said}");
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "sealed", "the answer: {answered}");
    assert_eq!(answered["why"], "", "the answer: {answered}");
    assert!(
        answered["exit"].is_null() && answered["output"].is_null(),
        "the answer says a command ran: {answered}"
    );
    let sealed = answered["sealed"].as_str().unwrap_or_default();
    assert_eq!(
        opened(sealed, &ARGV).expect("it opens with the session's key"),
        RELEASED_VALUE.as_bytes(),
        "it opened as another value"
    );
    // What a session would run with a word moved opens nothing.
    assert!(
        opened(sealed, &["npm-of-that-machine", "publish --tag", "next"]).is_err(),
        "it opened for another command than the line showed"
    );
    let asked = running.asked_of("1password");
    assert!(
        asked.contains(&format!("\"reference\":\"{LISTED}\"")) && asked.contains("\"asked\":true"),
        "the manager wasn't asked for the listed reference as Joel: {asked}"
    );
    assert_eq!(running.bwrapped(), "", "a command ran on this machine");
    nowhere(&running);
    // His row says where the value went, and the answer is the last of
    // the ask in its folder.
    until("the row to say it was sent", || {
        let row = row_of(&mut running.client(), id);
        facts(&row).get("Outcome")
            == Some(&&json!(format!(
                "sent to {MACHINE}, for the session that asked alone"
            )))
            && row["side"][0]["said"] == "sent"
    });
    assert!(
        !running.asks().join(format!("{id}.ask.json")).exists(),
        "its file stayed once it was answered"
    );
}

#[test]
fn an_ask_to_run_on_its_own_machine_for_what_isnt_listed_is_refused_unseen() {
    let running = Running::releasing("asks-sealed-unlisted", &[LISTED]);
    let id = "5ea1ed6789abcdef0123456789abcde0";
    put_up(&running, id, &asking(id, UNLISTED));
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    assert_eq!(answered["why"], NOT_LISTED, "the answer: {answered}");
    assert!(!released(&running), "the manager was asked to release");
}

#[test]
fn an_ask_sealed_to_a_key_that_shares_no_secret_is_refused_unseen() {
    let running = Running::releasing("asks-sealed-dead-key", &[LISTED]);
    let id = "5ea1ed6789abcdef0123456789abcde2";
    // The point of all zeroes, which every private key meets at zero.
    let mut ask = asking(id, LISTED);
    ask["sealed_to"] = json!("A".repeat(43));
    put_up(&running, id, &ask);
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    let why = answered["why"].as_str().unwrap();
    assert!(
        why.starts_with("no value can be sealed to its sealed_to ("),
        "it was refused for: {why}"
    );
    assert!(!released(&running), "the manager was asked to release");
    assert_eq!(running.bwrapped(), "", "a command ran on this machine");
}

#[test]
fn a_tree_on_another_machine_with_no_key_to_seal_to_is_no_ask() {
    let running = Running::releasing("asks-sealed-keyless", &[LISTED]);
    let id = "5ea1ed6789abcdef0123456789abcde1";
    let mut keyless = asking(id, LISTED);
    keyless.as_object_mut().unwrap().remove("sealed_to");
    put_up(&running, id, &keyless);
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    assert_eq!(
        answered["why"], "not an ask: a tree named by an ask from another machine",
        "the answer: {answered}"
    );
    assert!(!released(&running), "the manager was asked to release");
}
