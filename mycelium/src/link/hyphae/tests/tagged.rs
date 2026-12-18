//! Proves what a link answers an end that asks for a quest by its
//! tag, the six letters or digits its id ends in: the end asks its
//! node which id the tag names, judges the reach by that id as it
//! does for one asked by id, and asks the node by it; a tag no quest
//! here ends in is refused as an id held nowhere here is; and what
//! the node says of a tag two ids end in is told only to a session
//! read as here. The id of a document a quest's record names is a
//! word of the same kind: the end asks its node which quest names
//! it, and judges and asks by that quest's id. A hypha asked for by
//! the id it had before it was renamed here is judged, and its node
//! asked, by the id it was given.

use super::*;
use crate::wire::ReadsAs;

/// The tag the id of the quest given to tern ends in.
const GIVEN_TAG: &str = "KESTRL";

/// The tag the id of a quest tern was never given ends in.
const STRANGER_TAG: &str = "STRNGR";

/// A tag two of the node's quests end in.
const TWICE_TAG: &str = "TWICE1";

/// A tag no quest of the node's ends in.
const ABSENT_TAG: &str = "ABSENT";

/// The id the quest given to tern is given by its rename.
const RENAMED: &str = "HYPH-20261116-KESTRL";

/// The ids the node's index holds.
const HELD: [&str; 4] = [
    GIVEN,
    STRANGER,
    "QEST-20261116-TWICE1",
    "QEST-20261201-TWICE1",
];

/// What the node says of the tag two of its quests end in.
const TWICE: &str = "skiff holds 2 hyphae whose ids end in -TWICE1: QEST-20261116-TWICE1, \
                     QEST-20261201-TWICE1. Ask for the one meant by its whole id";

/// A node serving `socket` whose book reads every hold as one here,
/// and which answers a quest asked for, and whether a document was
/// named with it, as `held` says.
pub(super) fn holding_node(
    socket: &Path,
    held: impl Fn(&str, bool) -> Reply + Send + Sync + 'static,
) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    node(socket, open, move |asked| match asked {
        Request::ReadsAsHere(_) => Ok(Response::ReadsAsHere(ReadsAs::Yes)),
        Request::Hypha(crate::wire::HyphaAsked {
            quest, document, ..
        }) => held(quest, document.is_some()),
        other => panic!("a link asks its node for a quest or of a hold: {other:?}"),
    })
}

/// A node serving `socket` whose index holds [`HELD`] and whose book
/// reads every hold as one here: it answers a quest asked by an id
/// it holds, or by a tag one of them alone ends in, with the record
/// that says the id and `words` where a document is named, and
/// refuses any other as its index does.
fn indexing_node(socket: &Path, words: &'static str) -> mpsc::UnboundedReceiver<Request> {
    holding_node(socket, move |quest, documented| {
        let ends = format!("-{quest}");
        let named: Vec<&str> = (HELD.iter().copied())
            .filter(|id| *id == quest || id.ends_with(&ends))
            .collect();
        match named.as_slice() {
            [id] => Ok(Response::Hypha(Box::new(Hypha {
                record: json!({"id": id}),
                document: documented.then(|| Document::Said(words.to_owned())),
            }))),
            [] => Err("this node holds no such hypha".to_owned()),
            _ => Err(TWICE.to_owned()),
        }
    })
}

/// Asks `answering` for `quest`, and its `document`, as tern does
/// for the session "5e551011" its node says runs in a hold, of
/// skiff's node at `socket`; the answer comes on `replies`.
pub(super) fn ask_held(
    answering: &Answering,
    (socket, places): (&Path, &Places),
    (quest, document): (&str, Option<&str>),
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
        document: document.map(str::to_owned),
        by: "5e551011".to_owned(),
    };
    let between = Between {
        here: "skiff".to_owned(),
        other: "tern".to_owned(),
    };
    answering.answer_held(
        Ok((socket.to_owned(), places.clone())),
        between,
        (asked, Ok(reader)),
        move |reply| {
            let _ = replies.send(reply);
        },
    );
}

/// The node's answer for the quest `id`, and `words` where a
/// document was asked.
pub(super) fn answer_of(id: &str, words: Option<&str>) -> Response {
    Response::Hypha(Box::new(Hypha {
        record: json!({"id": id}),
        document: words.map(|words| Document::Said(words.to_owned())),
    }))
}

// A tag doesn't say the day its quest began, and every mark a reach
// is judged by is kept under the whole id: an end that asked by a
// tag was refused as one asking by an id shaped as none's, so a
// session that knew only the tag read nothing of a quest another
// machine keeps.
#[tokio::test]
async fn a_quest_asked_by_its_tag_is_judged_and_answered_by_the_id_its_node_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = indexing_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    let asked = (GIVEN_TAG, Some(PLAN), "5e551011");
    ask(&answering, hands, asked, &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_of(GIVEN, Some("what the plan says"))),
        "the quest tern was given is answered by its tag, the record saying its whole id"
    );
    let heard = [asks.recv().await, asks.recv().await].map(|heard| json!(heard));
    assert_eq!(
        heard,
        [handed(GIVEN_TAG, None), handed(GIVEN, Some(PLAN))],
        "the node is asked the record by the tag, and then the document by the id it said"
    );

    // One tern doesn't reach is refused as it is by its id, and the
    // node is asked no more than which id the tag names.
    let asked = (STRANGER_TAG, Some(PLAN), "5e551011");
    ask(&answering, hands, asked, &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(UNREACHED.to_owned()),
        "a quest it doesn't reach is refused by its tag as by its id"
    );
    assert_eq!(
        (json!(asks.recv().await), asks.try_recv().is_err()),
        (handed(STRANGER_TAG, None), true),
        "and the node is asked nothing of that quest but its record by the tag"
    );
    assert_eq!(
        told(),
        [
            format!(
                "mycelium: tern asked skiff for a document of {GIVEN_TAG}, for \"5e551011\", \
                 which its node answered"
            ),
            named_none(&format!("a document of {STRANGER_TAG}"), "5e551011"),
        ],
        "the log names each quest by the tag it was asked for by"
    );
}

// Every mark a reach is judged by moves to the id a hypha is given
// as it is renamed, so an end that asked by the id the hypha had
// was judged by marks that were gone, and told it reached none of
// a hypha it was given.
#[tokio::test]
async fn a_hypha_asked_by_the_id_it_had_is_judged_and_answered_by_the_one_it_was_given() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    assert!(
        matches!(places.renames(GIVEN, RENAMED, false), Ok(Some(_))),
        "wanted the hypha renamed on this machine"
    );
    let (_opened, open) = watch::channel(true);
    let mut asks = node(&socket, open, |asked| match asked {
        Request::Hypha(crate::wire::HyphaAsked {
            quest, document, ..
        }) if quest.as_str() == RENAMED => {
            let words = document.as_ref().map(|_| "what the plan says");
            Ok(answer_of(RENAMED, words))
        }
        _ => Err("this node holds no such hypha".to_owned()),
    });
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    let asked = (GIVEN, Some(PLAN), "5e551011");
    ask(&answering, hands, asked, &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_of(RENAMED, Some("what the plan says"))),
        "the hypha tern was given is answered by the id it had, the record saying its own"
    );
    assert_eq!(
        (json!(asks.recv().await), asks.try_recv().is_err()),
        (handed(RENAMED, Some(PLAN)), true),
        "and the node is asked once, by the id the hypha was given"
    );
}

#[tokio::test]
async fn a_session_read_as_here_reads_any_quest_held_here_by_its_tag() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = indexing_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = (socket.as_path(), &places);

    ask_held(&answering, hands, (STRANGER_TAG, Some(PLAN)), &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_of(STRANGER, Some("what the plan says"))),
        "a quest tern was never given is read to a session read as here, by its tag"
    );

    // A tag no quest here ends in is a quest held nowhere here: the
    // words by which the asking node goes on to the machines beside.
    ask_held(&answering, hands, (ABSENT_TAG, None), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(format!(
            "skiff's node answers tern no document of {ABSENT_TAG}: it holds none of it, or \
             the hypha keeps its documents home. Its open view is answered to any cell: \
             `mycelium hyphae show {ABSENT_TAG} --open`"
        )),
        "a tag held nowhere here is refused as an id held nowhere here is"
    );
}

#[tokio::test]
async fn a_tag_two_quests_end_in_is_told_so_only_to_a_session_read_as_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = indexing_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();

    let hands = (socket.as_path(), &places);
    ask_held(&answering, hands, (TWICE_TAG, None), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(TWICE.to_owned()),
        "a session read as here is told what the node said, which names them"
    );
    // An ask that names no hold is judged by what tern was given
    // alone, and is told nothing of what is held here.
    let hands = Ok((socket.as_path(), &places));
    ask(&answering, hands, (TWICE_TAG, None, "5e551011"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(UNREACHED.to_owned()),
        "any other end is told what it is told of a quest it doesn't reach"
    );
}

/// The id of the plan the record of the quest given to tern names.
const GIVEN_PLAN: &str = "PLAN-20261116-HOVERS";

/// The id of a plan the record of a quest tern was never given names.
const STRANGER_PLAN: &str = "PLAN-20261116-STRAYS";

/// The id of a plan no quest of the node's names.
const ABSENT_PLAN: &str = "PLAN-20261116-ABSENT";

/// The record the node holds of the quest `id`, naming `plan`.
fn naming(id: &str, plan: &str) -> serde_json::Value {
    json!({"id": id, "documents": [{"name": format!("plans/{plan}.md"), "size": 12}]})
}

/// The node's answer for the quest `id` whose record names `plan`,
/// with `words` as the document asked.
fn answer_naming(id: &str, plan: &str, words: &str) -> Response {
    Response::Hypha(Box::new(Hypha {
        record: naming(id, plan),
        document: Some(Document::Said(words.to_owned())),
    }))
}

/// A node serving `socket` whose index holds the quest given to tern
/// and one it was never given, each naming a plan, and whose book
/// reads every hold as one here: it answers a quest asked by its id,
/// or by the id of the plan its record names, with that record and
/// `words` where a document is named, and refuses any other as its
/// index does.
fn documenting_node(socket: &Path, words: &'static str) -> mpsc::UnboundedReceiver<Request> {
    holding_node(socket, move |quest, documented| {
        let held = [(GIVEN, GIVEN_PLAN), (STRANGER, STRANGER_PLAN)];
        let named = (held.iter().copied()).find(|(id, plan)| *id == quest || *plan == quest);
        match named {
            Some((id, plan)) => Ok(Response::Hypha(Box::new(Hypha {
                record: naming(id, plan),
                document: documented.then(|| Document::Said(words.to_owned())),
            }))),
            None => Err("this node holds no such hypha".to_owned()),
        }
    })
}

// A builder handed only a plan's id read nothing of it from another
// machine: a document's id says neither its quest nor the day that
// quest began, so an end that asked by one was refused as one asking
// by an id shaped as none's.
#[tokio::test]
async fn a_quest_asked_by_a_documents_id_is_judged_and_answered_by_the_id_its_node_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = documenting_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    let asked = (GIVEN_PLAN, Some(PLAN), "5e551011");
    ask(&answering, hands, asked, &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_naming(GIVEN, GIVEN_PLAN, "what the plan says")),
        "the quest tern was given is answered by its plan's id, the record saying its own"
    );
    let heard = [asks.recv().await, asks.recv().await].map(|heard| json!(heard));
    assert_eq!(
        heard,
        [handed(GIVEN_PLAN, None), handed(GIVEN, Some(PLAN))],
        "the node is asked the record by the plan's id, and then the document by the quest's"
    );

    // One tern doesn't reach is refused as it is by its id, and the
    // node is asked no more than which quest names the document.
    let asked = (STRANGER_PLAN, Some(PLAN), "5e551011");
    ask(&answering, hands, asked, &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(UNREACHED.to_owned()),
        "a quest it doesn't reach is refused by its plan's id as by its own"
    );
    assert_eq!(
        (json!(asks.recv().await), asks.try_recv().is_err()),
        (handed(STRANGER_PLAN, None), true),
        "and the node is asked nothing of that quest but its record by the plan's id"
    );
}

#[tokio::test]
async fn a_session_read_as_here_reads_a_quest_held_here_by_a_documents_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = documenting_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = (socket.as_path(), &places);

    ask_held(&answering, hands, (STRANGER_PLAN, Some(PLAN)), &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(answer_naming(STRANGER, STRANGER_PLAN, "what the plan says")),
        "a quest tern was never given is read to a session read as here, by its plan's id"
    );

    // A document's id no quest here names is a quest held nowhere
    // here: the words by which the asking node goes on to the
    // machines beside.
    ask_held(&answering, hands, (ABSENT_PLAN, None), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(format!(
            "skiff's node answers tern no document of {ABSENT_PLAN}: it holds none of it, or \
             the hypha keeps its documents home. Its open view is answered to any cell: \
             `mycelium hyphae show {ABSENT_PLAN} --open`"
        )),
        "a document's id named nowhere here is refused as an id held nowhere here is"
    );
}
