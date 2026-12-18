//! A carry another machine says failed beside how its session
//! stands, passed on by the node asked of that machine's sessions:
//! as that machine said it where each word of it is one a node says,
//! and as none said where one isn't, the word it rode beside kept.

use super::*;

/// When the carry tern speaks of was ordered, as its line says it.
const ORDERED: &str = "2026-11-15T20:00:00Z";

/// A carry to `to` that failed at `step`, ordered at `at`, as a
/// machine says one beside how its session stands.
fn carry(to: &str, step: &str, at: &str) -> Value {
    json!({"to": to, "failed": step, "at": at})
}

// What comes back was chosen word by word on the other machine. A
// carry said in words no node says steers no terminal here and fails
// no answer others purge by: it is passed on as none said.
#[tokio::test]
async fn a_carry_said_in_words_no_node_says_is_passed_on_as_none_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let long = "w".repeat(129);
    let said = [
        carry("wren\u{1b}[2J", "start", ORDERED),
        carry("wren", "st\nart", ORDERED),
        carry("wren", "start", "2026\u{2028}11"),
        carry(&long, "start", ORDERED),
    ];
    for carry in said {
        for is in ["runs", "parked", "unknown"] {
            let said_there = json!({"0f64": {"is": is, "carry": carry}});
            let ask = on("tern", &["0f64"]);
            let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&said_there)).await;
            assert_eq!(
                answer,
                standing(&json!({"0f64": {"is": is}})),
                "{is} is passed on, and the carry {carry} is not"
            );
            assert!(handed.is_some(), "tern was asked");
        }
    }
}

// Whoever asked a carry of a session on another machine asks the
// one node whose socket it reaches how that session stands there.
// What that machine says of the session's failed carry is passed on
// beside the word, so the asker reads the failure where it reads
// how the session stands.
#[tokio::test]
async fn a_carry_another_machine_says_failed_is_passed_on_beside_how_its_session_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;

    let failed = carry("wren", "start", ORDERED);
    let said_there = json!({"0f61": {"is": "unknown", "carry": failed},
                            "0f62": {"is": "runs", "carry": failed},
                            "0f63": {"is": "parked", "carry": failed}});
    let ask = on("tern", &["0f61", "0f62", "0f63"]);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &standing(&said_there)).await;
    assert_eq!(
        answer,
        standing(&said_there),
        "each session as tern said it, its carry beside the word"
    );
    assert!(handed.is_some(), "tern was asked");
}
