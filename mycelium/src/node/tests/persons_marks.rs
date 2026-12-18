//! The marks a node keeps of what the person typed and steered, as
//! its sockets say them: the protocol's The Person's Marks. A line
//! is marked typed only for the pi the node proves owns its session,
//! and whether it was is told to whoever asks; a steer is marked
//! where the node saw the person's own login ask it, and its mark is
//! told once, to the session it was sent to; a start is marked where
//! the node began it here for the person's own login, and its mark
//! is told to the first session whose proved pi asks of it, and to
//! that session again; a node begun again answers of each as the
//! node that laid it would; and every refusal is one line that ends
//! on a way.
//!
//! Each case asks in the line a client writes and reads the line a
//! client reads, and names no type of the marks, so each is refused
//! as an unknown word by a node from before them. The kernel's
//! folder of processes is a stand-in under a temporary folder.

use super::*;

mod at_a_worker;
mod begun_again;
mod cleared;
mod passed;
mod started;
mod starts_share;
mod steered;
mod typed;
pub(super) mod words;

/// What `node` answers `ask`, read as its own socket reads a line a
/// client wrote, and as the line that client reads back.
pub(super) async fn said(node: &Shared<Memory>, ask: &Value) -> Value {
    let asked = super::super::secret::request_said(ask.to_string());
    let answer = tokio::time::timeout(PATIENCE, answered(node, asked))
        .await
        .expect("an ask of a mark is answered within the case's patience");
    serde_json::to_value(answer).expect("an answer is a line of JSON")
}

/// The sum a mark is named by: the SHA-256 of `bytes` in lowercase
/// hex, worked out here and by nothing the node sums with.
pub(super) fn sum_of(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let mut sum = String::with_capacity(64);
    for byte in sha2::Sha256::digest(bytes) {
        write!(sum, "{byte:02x}").expect("a string takes what is written to it");
    }
    sum
}

/// Now, in the milliseconds a mark says a time in.
fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// `node` as it answers the process `pid` that began at `started`,
/// keeping the marks `node` keeps.
fn asked_by(node: &Shared<Memory>, pid: i32, started: Option<u64>) -> Shared<Memory> {
    let mut asked = node.clone();
    (asked.client, asked.client_started) = (Some(pid), started);
    asked
}

/// The ask whether a line of `words` was typed, naming no session.
fn was_typed(words: &str) -> Value {
    json!({"WasTyped": {"sha": sum_of(words.as_bytes())}})
}

/// The answer that no mark is held, of the word `asked`.
fn none_of(asked: &str) -> Value {
    json!({"Ok": {asked: null}})
}

/// Holds `answer` to the refusal `why`, whole, in one line under 240
/// characters that opens as no unknown word's refusal does.
fn refused_as(answer: &Value, why: &str, of: &str) {
    assert_eq!(answer, &json!({"Err": why}), "wanted {of} refused so");
    assert!(
        why.len() < 240 && !why.contains('\n'),
        "wanted one line under 240 characters of {of}: {}",
        why.len()
    );
    assert!(
        !why.starts_with("not a"),
        "wanted {of} refused as no unknown word is: {why}"
    );
}
