//! Proves what a link answers of a quest its machine holds no folder
//! of and its node kept a copy of, read from the machine that node
//! hangs from: a session this machine's book reads as one here is
//! read it, judged by the README the copy keeps; one whose kept
//! README keeps its documents home is refused as a quest held
//! nowhere here is; an end proved alone is read it only where that
//! README names this machine's realm; and an ask that names no hold
//! reaches none of it.

use std::fs;

use super::tagged::{answer_of, ask_held, holding_node};
use super::*;

/// A README that bears no mark and names no realm.
const PLAIN: &str = "---\nstatus: active\n---\n# Kept of Osprey\n";

/// One that keeps its quest's documents home.
const HOME: &str = "---\ndocuments: home\n---\n# Kept Home\n";

/// One that names the realm skiff is of.
const OF_WORK: &str = "---\nrealm: work\n---\n# Kept of Work\n";

/// What tern is told of `quest`, of which skiff has nothing to give.
fn none_of(quest: &str) -> String {
    format!(
        "skiff's node answers tern no document of {quest}: it holds none of it, or the hypha \
         keeps its documents home. Its open view is answered to any cell: `mycelium hyphae show \
         {quest} --open`"
    )
}

/// Lays `readme` as the README skiff's node kept of the quest `id`,
/// read from `lender`, under the folder of its own in `places`.
fn kept_copy(places: &Places, lender: &str, id: &str, readme: &str) {
    let folder = places.state.join("kept-of").join(lender).join(id);
    fs::create_dir_all(&folder).expect("the copy's folder made");
    fs::write(folder.join("README.md"), readme).expect("its README written");
}

/// A node serving `socket` whose book reads every hold as one here
/// and which answers any quest asked for.
fn keeping_node(socket: &Path) -> mpsc::UnboundedReceiver<Request> {
    holding_node(socket, |quest, documented| {
        Ok(answer_of(quest, documented.then_some("what the plan says")))
    })
}

/// Asks `answering` for the plan of `quest` as tern does, an end
/// proved alone, for the session "5e551011" its node says runs in
/// a hold.
fn ask_proved(
    answering: &Answering,
    (socket, places): (&Path, &Places),
    quest: &str,
    replies: &mpsc::UnboundedSender<Reply>,
) {
    let replies = replies.clone();
    let reader = Reader {
        held: Some("hold-1".to_owned()),
        session: Some("5e551011".to_owned()),
        ..Reader::default()
    };
    let asked = Asked {
        quest: quest.to_owned(),
        document: Some(PLAN.to_owned()),
        by: "5e551011".to_owned(),
    };
    let between = Between {
        here: "skiff".to_owned(),
        other: "tern".to_owned(),
    };
    let hands = Ok((socket.to_owned(), places.clone()));
    answering.answer_by(Reach::Proved(reader), hands, between, asked, move |reply| {
        let _ = replies.send(reply);
    });
}

// A worker's node keeps what the machine it hangs from answered it,
// and a worker beside it holds none of that: with that machine out
// of reach, a session there asked this one and was told it held
// none, since the link judged the quest by this machine's own
// folder of it, and it has none.
#[tokio::test]
async fn a_session_read_as_here_reads_a_quest_this_machines_node_kept_a_copy_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    kept_copy(&places, "osprey", ABSENT, PLAIN);
    kept_copy(&places, "osprey", VICTIM, HOME);
    let mut asks = keeping_node(&socket);
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = (socket.as_path(), &places);

    ask_held(&answering, hands, (ABSENT, Some(PLAN)), &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_of(ABSENT, Some("what the plan says"))),
        "a quest held in no folder here is read of what the node kept of it"
    );
    let heard = [asks.recv().await, asks.recv().await].map(|heard| json!(heard));
    assert_eq!(
        heard[1],
        handed(ABSENT, Some(PLAN)),
        "the node is asked for it once its book read the hold as one here: {heard:?}"
    );

    ask_held(&answering, hands, (VICTIM, Some(PLAN)), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(none_of(VICTIM)),
        "a copy whose README keeps its documents home is read to nobody"
    );

    // A second machine the node once hung from kept the quest too,
    // and its README bears the mark: whichever the node reads, the
    // link answers none of it.
    kept_copy(&places, "wren", ABSENT, HOME);
    ask_held(&answering, hands, (ABSENT, Some(PLAN)), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(none_of(ABSENT)),
        "nor is one any kept README of it marks so"
    );

    // An ask that names no hold is judged by what tern was given.
    kept_copy(&places, "osprey", WRITTEN, PLAIN);
    let unheld = (WRITTEN, Some(PLAN), "5e551011");
    ask(&answering, Ok(hands), unheld, &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(UNREACHED.to_owned()),
        "and an ask that names no hold reaches no copy"
    );
}

// An end proved alone was given nothing here, so it is read a quest
// only where the quest's own README names this machine's realm: of
// a copy, the README the node kept.
#[tokio::test]
async fn an_end_proved_alone_reads_a_kept_copy_only_where_its_readme_names_the_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    fs::create_dir_all(&places.state).expect("skiff's own folder made");
    fs::write(places.state.join("realm"), "work\n").expect("its realm recorded");
    kept_copy(&places, "osprey", ABSENT, OF_WORK);
    kept_copy(&places, "osprey", VICTIM, PLAIN);
    let _asks = keeping_node(&socket);
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = (socket.as_path(), &places);

    ask_proved(&answering, hands, ABSENT, &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_of(ABSENT, Some("what the plan says"))),
        "a copy whose README names skiff's realm is read to it"
    );
    ask_proved(&answering, hands, VICTIM, &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(none_of(VICTIM)),
        "and one that names no realm is not"
    );
}
