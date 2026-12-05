//! Proves what a link's log says of a quest this machine can't say an
//! end reaches, since a mark of its own on the way couldn't be read:
//! the end is refused as for any quest it doesn't reach, the node is
//! asked nothing, and the log says which mark and why.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use super::*;

/// The log's line for tern's ask for `quest`'s record, as far as why
/// this machine can't say tern reaches it.
fn cant_say(quest: &str) -> String {
    format!(
        "mycelium: tern asked skiff for {quest}'s record, for \"5e551011\", which it can't say \
         it reaches ("
    )
}

// KP0L6A 3671d782, on our council's round of 5 December 2026: a ledger
// this machine couldn't read reached nothing, and a README it couldn't
// open ended the walk up, and the log said of each only that the end
// doesn't reach the quest. So a fault of this machine's own disk read,
// to whoever keeps it, as a quest never given.
#[tokio::test]
async fn a_reach_this_machine_cant_read_is_refused_alike_and_the_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    // A README on the way up that this machine may not open. An
    // account that opens anything proves nothing of it.
    let readme = places.record(UNDER).join("README.md");
    fs::set_permissions(&readme, fs::Permissions::from_mode(0o000)).expect("closed");
    let closed = fs::read(&readme).is_err();
    if closed {
        ask(&answering, hands, (DEEPER, None, "5e551011"), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "a walk up a README stops is refused as any quest unreached"
        );
    }
    fs::set_permissions(&readme, fs::Permissions::from_mode(0o644)).expect("opened");

    // The ledger of the quest tern was given holds no ledger.
    let ledger = (places.state.join("shared")).join(format!("{GIVEN}.json"));
    fs::write(&ledger, "no ledger\n").expect("its ledger written over");
    for id in [GIVEN, UNDER] {
        ask(&answering, hands, (id, None, "5e551011"), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "and so is one whose ledger, or the ledger above it, can't be read: {id}"
        );
    }
    assert!(
        asks.try_recv().is_err(),
        "the node is asked for none of them"
    );

    let lines = told();
    let unread = format!("{GIVEN}'s ledger can't be read: ");
    let mut expected = vec![
        (cant_say(GIVEN), unread.clone()),
        (cant_say(UNDER), unread),
    ];
    if closed {
        let stopped = format!("{UNDER}'s README can't be opened: ");
        expected.insert(0, (cant_say(DEEPER), stopped));
    }
    assert_eq!(lines.len(), expected.len(), "a line an ask: {lines:?}");
    for (line, (opens, why)) in lines.iter().zip(&expected) {
        assert!(
            line.starts_with(&format!("{opens}{why}")) && line.ends_with("), and was refused"),
            "the log says which mark this machine couldn't read and why: {line:?}"
        );
    }

    // A quest tern plainly doesn't reach is still said as that.
    ask(&answering, hands, (STRANGER, None, "5e551011"), &replies);
    assert_eq!(next(&mut answers).await, Err(UNREACHED.to_owned()));
    assert!(
        told()
            .last()
            .is_some_and(|line| line.ends_with("which it doesn't reach, and was refused")),
        "one unreached by marks that were read is said as before"
    );
}
