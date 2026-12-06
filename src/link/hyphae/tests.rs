//! Proves what a link answers of the quests an end reaches, through
//! its node: one reached is the node's to answer, any other is refused
//! before the node is asked, as many as two are answered at once, each
//! keeping its turn until its line is written, no reply past the most
//! crosses, and the log says who asked for which and never what was
//! answered. Which quests an end reaches is proved in [`reach`], over
//! the quests made here.

use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, watch};

use super::*;
use crate::wire::Hypha;

mod reach;
mod unread;
mod unsaid;

/// How long a test waits on what must come.
const PATIENCE: Duration = Duration::from_secs(30);

const GIVEN: &str = "QEST-20261116-KESTRL";
const ABOVE: &str = "QEST-20261116-ABOVE1";
const TOP: &str = "QEST-20261116-TOPMST";
const UNDER: &str = "QEST-20261116-UNDER1";
const DEEPER: &str = "QEST-20261116-DEEPER";
const SIBLING: &str = "QEST-20261116-SIBLNG";
const STRANGER: &str = "QEST-20261116-STRNGR";
const OSPREYS: &str = "QEST-20261116-OSPREY";
const WRITTEN: &str = "QEST-20261116-WRITTN";
const VICTIM: &str = "QEST-20261116-VICTIM";
const ABSENT: &str = "QEST-20261116-ABSENT";
const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

/// What an end is told of a quest it doesn't reach, held here or not.
const UNREACHED: &str = "skiff answers tern for a quest it was given that is shared still, and \
                         for one under such a quest, and this is neither. Nothing above a quest \
                         is answered yet. Ask for a share of it";

/// What an ask past the two a link answers at once is told.
const TWO_AT_A_TIME: &str = "skiff answers tern 2 quests at a time; ask again";

/// Where skiff keeps its quests, under `dir`.
fn places(dir: &Path) -> Places {
    Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    }
}

/// Makes the quest `id` in `places`, its README naming `parent` above
/// it: one this machine holds and shares with nobody.
fn quest(places: &Places, id: &str, parent: Option<&str>) {
    let folder = places.quests.join(id);
    std::fs::create_dir_all(&folder).expect("the quest made");
    let parent = parent.unwrap_or("null");
    std::fs::write(
        folder.join("README.md"),
        format!("---\nparent: {parent}\n---\n# {id}\n"),
    )
    .expect("its README written");
}

/// Shares the quest `id` from `places`, as one given to a worker is.
fn shared(places: &Places, id: &str) {
    (places.ledgers().hold(id).expect("its ledger held"))
        .keep()
        .expect("the quest shared");
}

/// Skiff's quests: a top quest, one under it, and under that one the
/// quest given to tern to read, a sibling of it, and two under the
/// given one, each under the last; a quest apart from them all, and
/// one given to osprey. Only the given ones, and those above tern's,
/// are shared.
fn kept(dir: &Path) -> Places {
    let places = places(dir);
    for (id, parent) in [
        (TOP, None),
        (ABOVE, Some(TOP)),
        (GIVEN, Some(ABOVE)),
        (SIBLING, Some(ABOVE)),
        (UNDER, Some(GIVEN)),
        (DEEPER, Some(UNDER)),
        (STRANGER, None),
        (OSPREYS, None),
    ] {
        quest(&places, id, parent);
    }
    for id in [TOP, ABOVE, GIVEN, OSPREYS] {
        shared(&places, id);
    }
    places.give("tern", GIVEN).expect("given to tern");
    places.give("osprey", OSPREYS).expect("given to osprey");
    places
}

/// Whether `other` reaches `quest` by the marks in `places`: the
/// link's own word, less why not.
fn reaches(places: &Places, other: &str, quest: &str) -> bool {
    super::reaches(places, other, quest).is_ok()
}

/// The answers a link gives, as they come.
type Replies = mpsc::UnboundedReceiver<Reply>;

/// A node serving `socket`, which tells of each ask it hears and
/// answers it with `answer` once `open` says it may.
fn node(
    socket: &Path,
    open: watch::Receiver<bool>,
    answer: impl Fn(&Request) -> Reply + Send + Sync + 'static,
) -> mpsc::UnboundedReceiver<Request> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let answer = Arc::new(answer);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (heard, mut open, answer) = (heard.clone(), open.clone(), Arc::clone(&answer));
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let asked: Request = serde_json::from_str(&line).expect("a request");
                let reply = answer(&asked);
                let _ = heard.send(asked);
                let _ = open.wait_for(|open| *open).await;
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
            });
        }
    });
    asks
}

/// A node serving `socket` that answers every ask at once with the
/// quest's record and, where a document is named, `words`.
fn answering_node(socket: &Path, words: &'static str) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    node(socket, open, move |asked| Ok(hypha(asked, words)))
}

/// What a node answers `asked` with: the quest's record, and `words`
/// where it names a document.
fn hypha(asked: &Request, words: &str) -> Response {
    let Request::Hypha {
        quest, document, ..
    } = asked
    else {
        panic!("a link asks its node for a quest alone: {asked:?}");
    };
    Response::Hypha(Box::new(Hypha {
        record: json!({"id": quest}),
        document: document.as_ref().map(|_| Document::Said(words.to_owned())),
    }))
}

/// Asks `answering` for `quest`, and its `document`, as tern does for
/// `by`, of skiff's node at `socket`; the answer comes on `replies`.
fn ask(
    answering: &Answering,
    hands: Result<(&Path, &Places), &str>,
    (quest, document, by): (&str, Option<&str>, &str),
    replies: &mpsc::UnboundedSender<Reply>,
) {
    let replies = replies.clone();
    answering.answer(
        hands
            .map(|(socket, places)| (socket.to_owned(), places.clone()))
            .map_err(str::to_owned),
        Between {
            here: "skiff".to_owned(),
            other: "tern".to_owned(),
        },
        Asked {
            quest: quest.to_owned(),
            document: document.map(str::to_owned),
            by: by.to_owned(),
        },
        move |reply| {
            let _ = replies.send(reply);
        },
    );
}

/// The next answer on `replies`, as the link holds it to write.
async fn next(replies: &mut Replies) -> Reply {
    tokio::time::timeout(PATIENCE, replies.recv())
        .await
        .expect("an answer comes")
        .expect("the link answers")
}

/// The next answer on `replies`, written as the link writes it: one
/// the node gave lets go of its turn.
async fn written(answering: &Answering, replies: &mut Replies) -> Reply {
    let reply = next(replies).await;
    if reply.is_ok() {
        answering.crossed();
    }
    reply
}

/// The line skiff's node hears as tern's end hands it an ask for
/// `quest`, and its `document`, that "5e551011" asked of tern's node.
fn handed(quest: &str, document: Option<&str>) -> serde_json::Value {
    let mut named = json!({"quest": quest, "asked_by": {"machine": "tern", "by": "5e551011"}});
    if let Some(document) = document {
        named["document"] = json!(document);
    }
    json!({"Hypha": named})
}

/// `heard`, what a node was asked, as the line it read.
fn line(heard: Option<Request>) -> Option<serde_json::Value> {
    heard.map(|asked| serde_json::to_value(asked).expect("a request is JSON"))
}

/// The lines the log said of quests asked, in order.
fn told() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("asked skiff for") || line.contains("went unsaid"))
        .collect()
}

#[tokio::test]
async fn a_quest_reached_is_answered_by_the_node_and_the_log_says_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    ask(&answering, hands, (GIVEN, Some(PLAN), "5e551011"), &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": GIVEN}),
            document: Some(Document::Said("what the plan says".to_owned())),
        }))),
        "the node's answer crosses as the node gave it"
    );
    ask(&answering, hands, (UNDER, None, "5e551011"), &replies);
    assert_eq!(
        written(&answering, &mut answers).await,
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": UNDER}),
            document: None,
        }))),
        "and so does a record asked alone"
    );
    let heard = [asks.recv().await, asks.recv().await].map(line);
    assert_eq!(
        heard,
        [Some(handed(GIVEN, Some(PLAN))), Some(handed(UNDER, None))],
        "the node is asked what the other end asked, and told who asked, for its own log"
    );
    assert_eq!(
        told(),
        [
            format!(
                "mycelium: tern asked skiff for a document of {GIVEN}, for \"5e551011\", which \
                 its node answered"
            ),
            format!(
                "mycelium: tern asked skiff for {UNDER}'s record, for \"5e551011\", which its \
                 node answered"
            ),
        ],
        "the log says which end asked for which quest and for whom, never the document's \
         name or what it holds"
    );
}

// HBZALA's word on the record asked alone (b3a9b5e8): the record of a
// quest that keeps its documents home names them, so it crosses a link
// only where the share already sends that end the quest's record: for
// a quest it was given, never for one it reaches as under another. Such
// a quest is unreached before the node is asked, by the mark in the
// README on this machine's own disk.
#[tokio::test]
async fn a_quest_that_keeps_its_documents_home_is_answered_only_where_it_was_given() {
    const HOME: &str = "QEST-20261116-HOME01";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    for (id, parent) in [(GIVEN, ABOVE), (HOME, GIVEN)] {
        std::fs::create_dir_all(places.record(id)).expect("the quest made");
        let readme = format!("---\nparent: {parent}\ndocuments: home\n---\n# {id}\n");
        std::fs::write(places.record(id).join("README.md"), readme).expect("its README written");
    }
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    for document in [None, Some(PLAN)] {
        ask(&answering, hands, (GIVEN, document, "5e551011"), &replies);
        assert!(
            written(&answering, &mut answers).await.is_ok(),
            "the quest it was given is the node's to answer, on the node's terms"
        );
        ask(&answering, hands, (HOME, document, "5e551011"), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "one it reaches only as under another is one it doesn't reach"
        );
    }
    for document in [None, Some(PLAN)] {
        let heard = tokio::time::timeout(PATIENCE, asks.recv()).await;
        assert_eq!(heard.map(line), Ok(Some(handed(GIVEN, document))));
    }
    assert!(
        asks.try_recv().is_err(),
        "the node never hears of a quest kept home that the end wasn't given"
    );
    assert_eq!(
        told()[1],
        format!(
            "mycelium: tern asked skiff for {HOME}'s record, for \"5e551011\", which it doesn't \
             reach, and was refused"
        ),
        "and the log says it as any quest unreached"
    );
}

// KP0L6A's read of the answering half (d3508d41): a turn was kept for
// any answer the node gave, and let go only as a quest's answer was
// written, so a node that answered a quest's ask as it answers another
// would have spent a turn for good.
#[tokio::test]
async fn a_node_that_answers_as_no_quest_is_answered_is_said_gone_and_keeps_no_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let (_opened, open) = watch::channel(true);
    let _asks = node(&socket, open, |asked| match asked {
        Request::Hypha { quest, .. } if quest == UNDER => Ok(Response::Sessions(Vec::new())),
        asked => Ok(hypha(asked, "")),
    });
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    ask(&answering, hands, (GIVEN, None, "5e551011"), &replies);
    assert!(written(&answering, &mut answers).await.is_ok());
    for _ in 0..=AT_ONCE {
        ask(&answering, hands, (UNDER, None, "5e551011"), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err("skiff's node gave no answer for the quest; ask again".to_owned()),
            "an answer that is no quest's never crosses, and keeps no turn"
        );
    }
    assert_eq!(
        told()[1],
        format!(
            "mycelium: tern asked skiff for {UNDER}'s record, for \"5e551011\", which its node \
             didn't answer: what it said is no answer to a quest's ask"
        )
    );
}

#[tokio::test]
async fn a_quest_unreached_is_refused_in_words_naming_none_and_never_asked_of_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    let by = format!("OAR001\nmycelium: forged{}", "x".repeat(200));
    for (id, document) in [
        (STRANGER, Some(PLAN)),
        (ABSENT, None),
        (ABOVE, None),
        ("../x\ny", None),
    ] {
        ask(&answering, hands, (id, document, &by), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "a quest held and one not held are refused alike, so the refusal tells which is \
             neither: {id:?}"
        );
    }
    // One reached asked after them is the first the node hears of.
    ask(&answering, hands, (GIVEN, None, "5e551011"), &replies);
    assert!(next(&mut answers).await.is_ok(), "one reached is answered");
    assert_eq!(
        line(asks.recv().await),
        Some(handed(GIVEN, None)),
        "the node hears of no quest the other end doesn't reach"
    );
    let cut = format!("OAR001 mycelium: forged{}", "x".repeat(41));
    assert_eq!(
        told()[..4],
        [
            format!(
                "mycelium: tern asked skiff for a document of {STRANGER}, for {cut:?}, which \
                 it doesn't reach, and was refused"
            ),
            format!(
                "mycelium: tern asked skiff for {ABSENT}'s record, for {cut:?}, which it \
                 doesn't reach, and was refused"
            ),
            format!(
                "mycelium: tern asked skiff for {ABOVE}'s record, for {cut:?}, which it \
                 doesn't reach, and was refused"
            ),
            format!(
                "mycelium: tern asked skiff for a quest named as none is's record, for \
                 {cut:?}, which it doesn't reach, and was refused"
            ),
        ],
        "the log names a quest only by an id shaped as one, and who asked as one line cut \
         short"
    );
}

// Our council's round of 5 December 2026: a turn was let go as its
// answer was handed to the link, so two at a time bounded the asks at
// the node and not the replies a link held to write.
#[tokio::test]
async fn a_link_answers_two_quests_at_a_time_each_until_its_line_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let (opened, open) = watch::channel(false);
    let mut asks = node(&socket, open, |asked| Ok(hypha(asked, "words")));
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    ask(&answering, hands, (GIVEN, None, "one"), &replies);
    ask(&answering, hands, (UNDER, None, "two"), &replies);
    for _ in 0..2 {
        let heard = tokio::time::timeout(PATIENCE, asks.recv()).await;
        assert!(
            heard.is_ok_and(|heard| heard.is_some()),
            "the node is asked"
        );
    }
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(TWO_AT_A_TIME.to_owned()),
        "a third is refused at once, while the node still holds the two"
    );
    opened.send_replace(true);
    for _ in 0..2 {
        assert!(
            next(&mut answers).await.is_ok(),
            "each of the two is answered"
        );
    }
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(TWO_AT_A_TIME.to_owned()),
        "and a third is refused still while the link has yet to write their lines"
    );
    answering.crossed();
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert!(
        next(&mut answers).await.is_ok(),
        "one asked once a line is written has its turn"
    );
    assert!(
        told().contains(&format!(
            "mycelium: tern asked skiff for {DEEPER}'s record, for \"three\", and was refused"
        )),
        "the log says the one refused: {:?}",
        told()
    );
}

// Our council's round of 5 December 2026: the wait on the node bounded
// each read and write and never the answer, and nothing held it.
#[tokio::test]
async fn a_node_slow_to_answer_is_waited_on_no_longer_and_keeps_its_turn_until_it_lets_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let (opened, open) = watch::channel(false);
    let mut asks = node(&socket, open, |asked| Ok(hypha(asked, "words")));
    let answering = Answering::new().within(Duration::from_millis(50));
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    ask(&answering, hands, (GIVEN, None, "one"), &replies);
    ask(&answering, hands, (UNDER, None, "two"), &replies);
    for _ in 0..2 {
        assert_eq!(
            next(&mut answers).await,
            Err("skiff's node gave no answer for the quest in time; ask again".to_owned()),
            "an ask the node holds past the wait is answered so, as one to ask again"
        );
        let heard = tokio::time::timeout(PATIENCE, asks.recv()).await;
        assert!(heard.is_ok_and(|heard| heard.is_some()), "the node heard");
    }
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err(TWO_AT_A_TIME.to_owned()),
        "the node holds both asks still, so a node that hangs is asked no third"
    );
    // Once the node lets go of them, their turns are there again.
    opened.send_replace(true);
    let answer = loop {
        ask(&answering, hands, (DEEPER, None, "three"), &replies);
        match next(&mut answers).await {
            Err(why) if why == TWO_AT_A_TIME => tokio::task::yield_now().await,
            answer => break answer,
        }
    };
    assert!(answer.is_ok(), "{answer:?}");
    assert!(
        told().contains(&format!(
            "mycelium: tern asked skiff for {GIVEN}'s record, for \"one\", which its node \
             didn't answer in time"
        )),
        "the log says the node was slow: {:?}",
        told()
    );
}

/// A quest's answer with a document of `plain` letters that JSON writes
/// as they are.
fn sized(quest: &str, plain: usize) -> Response {
    Response::Hypha(Box::new(Hypha {
        record: json!({"id": quest}),
        document: Some(Document::Said("a".repeat(plain))),
    }))
}

/// A node at `socket` whose answers are long: for the given quest's
/// document one written at twice its length, for the one under it one
/// of `most` letters and for the one under that a letter more, and a
/// record past any reply for that one asked alone and for the sibling's
/// document. Any other quest it refuses.
fn long_winded(socket: &Path, most: usize) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    node(socket, open, move |asked| {
        let Request::Hypha {
            quest, document, ..
        } = asked
        else {
            panic!("a link asks its node for a quest alone: {asked:?}");
        };
        let long = json!({"id": "a".repeat(400 * 1024)});
        Ok(match (quest.as_str(), document) {
            // Within what a node sends whole, and written at twice it.
            (GIVEN, Some(_)) => Response::Hypha(Box::new(Hypha {
                record: json!({"id": quest}),
                document: Some(Document::Said("\"".repeat(200 * 1024))),
            })),
            (UNDER, Some(_)) => sized(UNDER, most),
            (DEEPER, Some(_)) => sized(DEEPER, most + 1),
            (DEEPER, None) => Response::Hypha(Box::new(Hypha {
                record: long,
                document: None,
            })),
            (SIBLING, Some(_)) => Response::Hypha(Box::new(Hypha {
                record: long,
                document: Some(Document::Said("words".to_owned())),
            })),
            _ => return Err("this node holds no such quest".to_owned()),
        })
    })
}

#[tokio::test]
async fn a_reply_written_past_the_most_keeps_its_document_and_a_node_gone_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    for id in [SIBLING, STRANGER] {
        shared(&places, id);
        places.give("tern", id).expect("given to tern");
    }
    let empty = serde_json::to_vec(&sized(UNDER, 0)).expect("a reply");
    // The most a reply is written at, 320 KiB, in a document's letters.
    let most = 320 * 1024 - empty.len();
    let _asks = long_winded(&socket, most);
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));
    let mut answered = async |quest: &str, document: Option<&str>| {
        ask(&answering, hands, (quest, document, "5e551011"), &replies);
        written(&answering, &mut answers).await
    };
    let kept_long = |quest: &str| {
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": quest}),
            document: Some(Document::Kept(Kept::Long)),
        })))
    };

    assert_eq!(
        answered(GIVEN, Some(PLAN)).await,
        kept_long(GIVEN),
        "a document whose reply would be past the most is kept, its record sent"
    );
    assert_eq!(
        answered(UNDER, Some(PLAN)).await,
        Ok(sized(UNDER, most)),
        "a reply written at the most crosses whole"
    );
    assert_eq!(
        answered(DEEPER, Some(PLAN)).await,
        kept_long(DEEPER),
        "and one a byte past it keeps its document"
    );
    let long = Err("the quest's record is past what a link answers in one line".to_owned());
    assert_eq!(
        answered(DEEPER, None).await,
        long,
        "a record past the most is refused, never cut"
    );
    assert_eq!(
        answered(SIBLING, Some(PLAN)).await,
        long,
        "and so is one past it with its document kept"
    );
    // What the node refuses is said as the node said it.
    assert_eq!(
        answered(STRANGER, None).await,
        Err("this node holds no such quest".to_owned())
    );
    // A node that isn't there is said so, as one to ask again, in words
    // that say nothing of where the node is.
    let gone = dir.path().join("gone.sock");
    ask(
        &answering,
        Ok((gone.as_path(), &places)),
        (GIVEN, None, "5e551011"),
        &replies,
    );
    assert_eq!(
        next(&mut answers).await,
        Err("skiff's node gave no answer for the quest; ask again".to_owned())
    );
    let said = told();
    assert_eq!(
        said[3..6],
        [
            format!(
                "mycelium: tern asked skiff for {DEEPER}'s record, for \"5e551011\", which its \
                 node answered past what a link writes"
            ),
            format!(
                "mycelium: tern asked skiff for a document of {SIBLING}, for \"5e551011\", \
                 which its node answered past what a link writes"
            ),
            format!(
                "mycelium: tern asked skiff for {STRANGER}'s record, for \"5e551011\", which \
                 its node refused"
            ),
        ]
    );
    let why = format!(
        "mycelium: tern asked skiff for {GIVEN}'s record, for \"5e551011\", which its node \
         didn't answer: no node answers at {}: ",
        gone.display()
    );
    assert!(
        said[6].starts_with(&why),
        "the log says why, which the other end is not told: {:?}",
        said[6]
    );
}

// Our council's round of 5 December 2026: one count of lines held
// every ask, so an end could spend it on refusals, which cost it
// nothing, and have its answered asks go unsaid; and what went unsaid
// was lost with the link.
#[tokio::test(start_paused = true)]
async fn the_log_says_an_ask_once_a_minute_and_each_kind_no_more_than_its_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = answering_node(&socket, "words");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let refused = "skiff answers no quest over this link";
    // An ask for `lane` that is refused before skiff's node hears it,
    // and one its node answers.
    let lane = |lane: usize| format!("lane {lane}");
    let unheard = |lane: &str| ask(&answering, Err(refused), (GIVEN, None, lane), &replies);
    let heard = |lane: &str| {
        let hands = Ok((socket.as_path(), &places));
        ask(&answering, hands, (GIVEN, None, lane), &replies);
    };

    // The same ask again and again is one line; each for another is
    // one more, up to the most a minute.
    for _ in 0..3 {
        unheard("lane 0");
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    }
    assert_eq!(told().len(), 1, "an ask said again is said once");
    for refusal in 1..13 {
        unheard(&lane(refusal));
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    }
    assert_eq!(
        told().len(),
        10,
        "no more than ten lines a minute are said of asks refused before the node heard them"
    );
    // The asks its node answers have a count of their own.
    for answer in 0..33 {
        heard(&lane(answer));
        assert!(written(&answering, &mut answers).await.is_ok());
    }
    let said = told();
    assert_eq!(
        said.len(),
        10 + 30,
        "and no more than thirty of the asks its node heard, whatever was refused"
    );
    assert_eq!(
        said[10],
        format!(
            "mycelium: tern asked skiff for {GIVEN}'s record, for \"lane 0\", which its node \
             answered"
        )
    );
    // Past the minute each kind says how many went unsaid, and goes on.
    tokio::time::advance(Duration::from_secs(61)).await;
    unheard("lane 0");
    assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    heard("lane 0");
    assert!(written(&answering, &mut answers).await.is_ok());
    assert_eq!(
        told()[40..],
        [
            format!(
                "mycelium: tern asked skiff for {GIVEN}'s record, for \"lane 0\", and was \
                 refused; 3 more such asks went unsaid before it, past 10 lines a minute"
            ),
            format!(
                "mycelium: tern asked skiff for {GIVEN}'s record, for \"lane 0\", which its \
                 node answered; 3 more such asks went unsaid before it, past 30 lines a minute"
            ),
        ],
        "what went unsaid is counted and said, and a line said a minute ago is said again"
    );
    // A link that ends with asks unsaid says how many.
    for refusal in 1..12 {
        unheard(&lane(refusal));
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    }
    drop(answering);
    assert_eq!(
        told().last().map(String::as_str),
        Some("mycelium: 2 asks for quests over a link went unsaid as it ended")
    );
}

/// The slowest a link's wire is taken to carry a line at, in bytes a
/// second (20JEF4 22906402).
const SLOWEST: usize = 26_000;

// Our council's rounds on the asking half (000025, 000027), 5 December
// 2026: the asking end's wait was sized for one answer's crossing, and
// the answering end may hold two to write at once, so the second asker
// was told nothing answered while its answer crossed. And this end
// hears no ask while it writes a line, so an ask may wait out as many
// lines before its turn and its node's time begin. The wait is the
// asking half's and the bounds it must cover are this half's, so a
// change to either that parts them fails here.
#[tokio::test(start_paused = true)]
async fn an_asking_end_waits_out_the_node_and_each_answer_this_end_may_hold_to_write() {
    let asks = crate::link::starts::Asks::default();
    let (mut asked, _reaching) = asks.reach("skiff", asks.way("skiff"));
    let asked_at = Instant::now();
    let mut asking = std::pin::pin!(asks.hypha("skiff", GIVEN, Some(PLAN), "5e551011"));
    // Skiff takes the ask and says nothing.
    let kept = tokio::select! {
        biased;
        kept = asked.recv() => kept,
        answered = &mut asking => panic!("skiff was asked nothing: {answered:?}"),
    };
    assert!(kept.is_some(), "skiff is asked");
    let answered = asking.await;
    let waited = asked_at.elapsed();
    // Each line this end may hold to write, written before the ask is
    // heard and again before its own answer has crossed.
    let lines = u64::try_from(AT_ONCE * MOST_WRITTEN / SLOWEST).expect("a few seconds");
    let longest = NODE_WITHIN + Duration::from_secs(2 * lines + 1);
    assert!(
        waited >= longest,
        "an answer may come {longest:?} after its ask, and its asker went after {waited:?}: \
         {answered:?}"
    );
}
