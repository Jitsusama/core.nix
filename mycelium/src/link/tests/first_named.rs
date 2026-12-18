//! A held session's first presence on a link, which waits for its
//! node's first word of who started it.
//!
//! An end of a link begins knowing no starter and asks its node. One
//! machine's node, as a link to a machine of many held sessions began
//! again, wrote each of their records whole as the link said them
//! and most of them whole a second time as the starters followed,
//! and between the two its records named no starter for any. So a
//! held session is first said once its node has answered, or has
//! been given up on, and nothing else the link says waits on that.

use super::*;

/// How long the link is let run with its ask out before a case looks
/// at what it carried: inside the time an ask waits for its answer,
/// so none is given up on, and on a clock that moves only while
/// nothing can run, so every task has gone as far as it can.
const WHILE_ASKED: Duration = Duration::from_secs(1);

/// Whether `store` keeps a presence of the held session.
fn said(store: &Memory) -> bool {
    store
        .presences()
        .iter()
        .any(|presence| presence.session == "0e50")
}

/// Skiff's store on a link kestrel opens with one held session,
/// kestrel's node asked who started it and not let answer, and the
/// link run on with the ask out: with what lets the node answer and
/// the link's ends.
async fn linked_with_the_ask_out(
    dir: &std::path::Path,
) -> (
    Memory,
    watch::Sender<Naming>,
    [tokio::task::JoinHandle<io::Result<()>>; 2],
) {
    let node = dir.join("node.sock");
    let (naming, named_as) = watch::channel(Naming::Waiting);
    let (holding, mut held) = mpsc::unbounded_channel();
    naming_node(&node, named_as, holding);
    let (skiff, ends) = holding_kestrel(dir, node);
    held.recv().await.expect("the node hears the ask");
    tokio::time::sleep(WHILE_ASKED).await;
    (skiff, naming, ends)
}

// The first word skiff keeps of the session names its starter, so its
// record is written once and never names nobody.
#[tokio::test(start_paused = true)]
async fn a_held_sessions_first_word_on_a_link_names_its_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, naming, _ends) = linked_with_the_ask_out(dir.path()).await;
    assert!(
        !said(&skiff),
        "the session isn't said while its node's first answer is out"
    );
    naming.send(Naming::Named).expect("the node is let answer");
    until(&skiff, said).await;
    assert_eq!(
        starter_kept(&skiff, "0e50"),
        json!("OAR001"),
        "the first word kept of it names who started it"
    );
}

// A node that never answers holds a session back no longer than its
// ask waits: it is said then, with no starter.
#[tokio::test(start_paused = true)]
async fn a_held_session_is_said_with_no_starter_once_its_node_is_given_up_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _naming, _ends) = linked_with_the_ask_out(dir.path()).await;
    assert!(
        !said(&skiff),
        "the session waits while its node may still answer"
    );
    // The ask was out before this began, so it is given up on inside it.
    let given_up = tokio::time::timeout(started::ANSWERED_WITHIN, until(&skiff, said)).await;
    assert!(
        given_up.is_ok(),
        "the session waits no longer than its node's ask does"
    );
    assert_eq!(
        starter_kept(&skiff, "0e50"),
        Value::Null,
        "it goes with no starter once the ask is given up on"
    );
}
