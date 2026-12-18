//! Whether a held session is a rehearsal, as its machine's node says
//! it and its end of a link says it on: when the end asks, what it
//! waits for and what crosses.
//!
//! A want crosses with its session's presence, and the machine that
//! hears it hides a rehearsal's want only where the row says the
//! word too. So a held session is first said once its node has said
//! what it says of it, or has been given up on, and the word goes in
//! its presence's body under the row's name from the first. These
//! tests hear it where an end runs apart from its node, as one
//! another machine dialled does.

use super::*;

/// The name the holds before are kept under in a presence's body,
/// spelt here so these tests name nothing that came with what they
/// hold.
const BEFORE_AS: &str = "heldBeforeAs";

/// How long the link is let run with its ask out before a case looks
/// at what it carried: inside the time an ask waits for its answer,
/// so none is given up on, and on a clock that moves only while
/// nothing can run, so every task has gone as far as it can.
const WHILE_ASKED: Duration = Duration::from_secs(1);

/// What a stand-in node says of `0e50` to an ask of its sessions'
/// returns, as the test lets it.
#[derive(Debug, Clone, PartialEq)]
enum Says {
    /// It takes the ask and waits to be let answer.
    Waiting,
    /// These words, as a node's line says them.
    Of(Value),
}

/// A node on `node` answering each ask of its sessions' returns as
/// `says` lets it, and telling `asked` of each such ask as it takes
/// it. It names no starter at once, and refuses all else, as the end
/// asks its node other things too.
fn rehearsing_node(
    node: &std::path::Path,
    says: watch::Receiver<Says>,
    asked: mpsc::UnboundedSender<()>,
) {
    let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let mut says = says.clone();
            let asked = asked.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let mut lines = BufReader::new(reading).lines();
                let Ok(Some(ask)) = lines.next_line().await else {
                    return;
                };
                let answer = if ask.starts_with("{\"Returns\"") {
                    // A case that went by now has nobody to tell.
                    let _ = asked.send(());
                    let let_say = says.wait_for(|says| *says != Says::Waiting).await;
                    let words = match let_say.as_deref() {
                        Ok(Says::Of(words)) => words.clone(),
                        _ => return,
                    };
                    json!({"Ok": {"Returns": {"0e50": words}}})
                } else if ask.starts_with("{\"StartedBy\"") {
                    json!({"Ok": {"StartedBy": {}}})
                } else {
                    json!({"Err": format!("no ask this stand-in answers: {ask}")})
                };
                let mut written = answer.to_string();
                written.push('\n');
                let _ = writing.write_all(written.as_bytes()).await;
            });
        }
    });
}

/// The word `store` keeps as `name` in what it holds of `0e50`, and
/// null where it holds nothing of the session or no such word.
fn kept(store: &Memory, name: &str) -> Value {
    let presences = store.presences();
    let held = presences.iter().find(|held| held.session == "0e50");
    held.map_or(Value::Null, |held| held.body[name].clone())
}

/// Whether `store` keeps a presence of the held session.
fn said(store: &Memory) -> bool {
    (store.presences().iter()).any(|presence| presence.session == "0e50")
}

/// Skiff's store on a link kestrel opens with one held session,
/// kestrel's node asked of its return and not let answer, and the
/// link run on with the ask out: with what lets the node answer and
/// the link's ends.
async fn linked_with_the_ask_out(
    dir: &std::path::Path,
) -> (
    Memory,
    watch::Sender<Says>,
    [tokio::task::JoinHandle<io::Result<()>>; 2],
) {
    let node = dir.join("node.sock");
    let (says, saying) = watch::channel(Says::Waiting);
    let (asking, mut asked) = mpsc::unbounded_channel();
    rehearsing_node(&node, saying, asking);
    let (skiff, ends) = holding_kestrel(dir, node);
    asked.recv().await.expect("the node hears the ask");
    tokio::time::sleep(WHILE_ASKED).await;
    (skiff, says, ends)
}

// The first word skiff keeps of the session says it is a rehearsal,
// so no want of its crosses ahead of the word that hides it.
#[tokio::test(start_paused = true)]
async fn a_held_rehearsals_first_word_on_a_link_says_it_is_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, says, _ends) = linked_with_the_ask_out(dir.path()).await;
    assert!(
        !said(&skiff),
        "the session isn't said while its node's first word of it is out"
    );
    let rehearsal = Says::Of(json!({WORD: true}));
    says.send(rehearsal).expect("the node is let answer");
    until(&skiff, said).await;
    assert_eq!(
        kept(&skiff, WRITTEN_AS),
        json!(true),
        "the first word kept of it says it is a rehearsal"
    );
}

// A node that never answers holds a session back no longer than its
// ask waits: it is said then, without the word. The word is its
// node's to say and only as true, so a later answer that says it in
// another shape lays none, beside a word of that answer that reads;
// and the next that says it true lays it, though nothing of the
// presence changed.
#[tokio::test(start_paused = true)]
async fn a_rehearsal_given_up_on_is_said_without_the_word_until_its_node_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, says, _ends) = linked_with_the_ask_out(dir.path()).await;
    assert!(
        !said(&skiff),
        "the session is held back while its node may still say the word"
    );
    // The ask went out before this, so it is given up on within it.
    let waits_out = tokio::time::timeout(started::ANSWERED_WITHIN, until(&skiff, said));
    assert!(
        waits_out.await.is_ok(),
        "the session is held back no longer than its node's ask waits"
    );
    assert_eq!(
        kept(&skiff, WRITTEN_AS),
        Value::Null,
        "it goes without the word once the ask is given up on"
    );

    let misshapen = Says::Of(json!({WORD: "yes", "held_before": ["hold01"]}));
    says.send(misshapen).expect("the node says it in no shape");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| kept(store, BEFORE_AS) == json!(["hold01"])).await;
    assert_eq!(
        kept(&skiff, WRITTEN_AS),
        Value::Null,
        "a word that is not true lays none, beside the holds its answer said"
    );

    let rehearsal = Says::Of(json!({WORD: true, "held_before": ["hold01"]}));
    says.send(rehearsal).expect("the node says it is one");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| kept(store, WRITTEN_AS) == json!(true)).await;
}
