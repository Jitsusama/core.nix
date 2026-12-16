//! Proves that a link's log says why this machine's node refused a
//! quest asked over it, in the node's own words on one line, while
//! the asker is told those words as the node said them.

use super::*;

// A refusal logged only as one, with no why, leaves whoever reads
// the log to look for the node's own line of it. The why is the
// node's words, which may break a line, so the log's line takes
// each break out of them as it does of who asked.
#[tokio::test]
async fn a_quest_its_node_refuses_is_logged_with_why_on_one_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let why = "this node holds no such quest\nmycelium: a line of its own";
    let (_opened, open) = watch::channel(true);
    let _asks = node(&socket, open, move |_| Err(why.to_owned()));
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));
    ask(&answering, hands, (GIVEN, None, "5e551011"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(why.to_owned()),
        "the asker is told what the node said, as it said it"
    );
    assert_eq!(
        told(),
        [format!(
            "mycelium: tern asked skiff for {GIVEN}'s record, for \"5e551011\", which its \
             node refused: this node holds no such quest mycelium: a line of its own"
        )],
        "the log says why, and on one line"
    );
}
