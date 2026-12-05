//! Proves which quests an end reaches by this machine's own marks, and
//! what a link answers of them through its node: one reached is the
//! node's to answer, any other is refused before the node is asked, as
//! many as two are answered at once, no line past the most crosses,
//! and the log says who asked for which and never what was answered.

use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, watch};

use super::*;
use crate::wire::Hypha;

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
/// it, and shares it, as a quest given to a worker is.
fn quest(places: &Places, id: &str, parent: Option<&str>) {
    let folder = places.quests.join(id);
    std::fs::create_dir_all(&folder).expect("the quest made");
    let parent = parent.unwrap_or("null");
    std::fs::write(
        folder.join("README.md"),
        format!("---\nparent: {parent}\n---\n# {id}\n"),
    )
    .expect("its README written");
    (places.ledgers().hold(id).expect("its ledger held"))
        .keep()
        .expect("the quest shared");
}

/// Skiff's quests: a top quest, one under it, and under that one the
/// quest given to tern to read, a sibling of it, and two under the
/// given one, each under the last; a quest apart from them all, and
/// one given to osprey.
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
    places.give("tern", GIVEN).expect("given to tern");
    places.give("osprey", OSPREYS).expect("given to osprey");
    places
}

// KP0L6A's ruling of 5 December 2026 (07601f76), on HBZALA's word that
// lanes on a room run unfenced: an end reads what it was given, what
// is above it and what hangs under it, by this machine's own record,
// never by an id it supplies alone.
#[test]
fn an_end_reaches_a_quest_it_was_given_those_under_it_and_those_above_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    for (id, how) in [
        (GIVEN, "the quest it was given"),
        (UNDER, "one under it"),
        (DEEPER, "one under that"),
        (ABOVE, "the one above it"),
        (TOP, "the one above that"),
    ] {
        assert!(reaches(&places, "tern", id), "tern reaches {how}");
    }
    for (id, how) in [
        (SIBLING, "a sibling of the quest it was given"),
        (STRANGER, "a quest apart from its own"),
        (OSPREYS, "a quest given to another end"),
        (ABSENT, "a quest this machine doesn't hold"),
        ("", "no id"),
        (
            "../QEST-20261116-KESTRL",
            "a path to the quest it was given",
        ),
    ] {
        assert!(!reaches(&places, "tern", id), "tern doesn't reach {how}");
    }
    assert!(
        reaches(&places, "osprey", OSPREYS) && !reaches(&places, "osprey", GIVEN),
        "each end reaches by its own marks"
    );
    assert!(
        !reaches(&places, "kestrel", GIVEN),
        "an end given nothing reaches nothing"
    );
}

// Found as this was built, 5 December 2026: an end given a quest to
// write writes its README, so it could name any quest its parent, let
// the share carry that home, and ask for the quest named and all above
// it. KP0L6A (dd3b2656): above is counted only through a quest the end
// may not write.
#[test]
fn nothing_is_reached_above_a_quest_the_end_may_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    quest(&places, VICTIM, Some(STRANGER));
    quest(&places, WRITTEN, Some(VICTIM));
    places
        .give_to_write("tern", WRITTEN)
        .expect("given to tern to write");
    assert!(
        reaches(&places, "tern", WRITTEN) && reaches(&places, "tern", ABOVE),
        "tern reaches the quest it writes, and what is above the one it only reads"
    );
    for id in [VICTIM, STRANGER] {
        assert!(
            !reaches(&places, "tern", id),
            "the parent a quest tern writes names is tern's own word, so {id} isn't reached"
        );
    }
    // The quest it only reads, once given to write, carries none above.
    places
        .give_to_write("tern", GIVEN)
        .expect("given to tern to write");
    assert!(
        reaches(&places, "tern", GIVEN) && reaches(&places, "tern", UNDER),
        "what it writes and what is under it are reached still"
    );
    assert!(
        !reaches(&places, "tern", ABOVE) && !reaches(&places, "tern", TOP),
        "and nothing above it"
    );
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
    let Request::Hypha { quest, document } = asked else {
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

/// The next answer on `replies`.
async fn next(replies: &mut Replies) -> Reply {
    tokio::time::timeout(PATIENCE, replies.recv())
        .await
        .expect("an answer comes")
        .expect("the link answers")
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
        next(&mut answers).await,
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": GIVEN}),
            document: Some(Document::Said("what the plan says".to_owned())),
        }))),
        "the node's answer crosses as the node gave it"
    );
    ask(&answering, hands, (UNDER, None, "5e551011"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": UNDER}),
            document: None,
        }))),
        "and so does a record asked alone"
    );
    let heard = [asks.recv().await, asks.recv().await];
    assert_eq!(
        heard,
        [
            Some(Request::Hypha {
                quest: GIVEN.to_owned(),
                document: Some(PLAN.to_owned()),
            }),
            Some(Request::Hypha {
                quest: UNDER.to_owned(),
                document: None,
            }),
        ],
        "the node is asked what the other end asked, and nothing of who"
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

#[tokio::test]
async fn a_quest_unreached_is_refused_in_words_naming_none_and_never_asked_of_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = answering_node(&socket, "what the plan says");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));
    let refusal = "skiff answers tern for a quest it was given, one under such a quest, and one \
                   above a quest it was given and may not write, and this is none of them: what \
                   a quest tern may write names above it is tern's own word. Ask for a share of \
                   it";

    let by = format!("OAR001\nmycelium: forged{}", "x".repeat(200));
    for (id, document) in [(STRANGER, Some(PLAN)), (ABSENT, None), ("../x\ny", None)] {
        ask(&answering, hands, (id, document, &by), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(refusal.to_owned()),
            "a quest held and one not held are refused alike, so the refusal tells which is \
             neither"
        );
    }
    // One reached asked after them is the first the node hears of.
    ask(&answering, hands, (GIVEN, None, "5e551011"), &replies);
    assert!(next(&mut answers).await.is_ok(), "one reached is answered");
    assert_eq!(
        asks.recv().await,
        Some(Request::Hypha {
            quest: GIVEN.to_owned(),
            document: None,
        }),
        "the node hears of no quest the other end doesn't reach"
    );
    let cut = format!("OAR001 mycelium: forged{}", "x".repeat(41));
    assert_eq!(
        told()[..3],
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
                "mycelium: tern asked skiff for a quest named as none is's record, for \
                 {cut:?}, which it doesn't reach, and was refused"
            ),
        ],
        "the log names a quest only by an id shaped as one, and who asked as one line cut \
         short"
    );
}

#[tokio::test]
async fn a_link_answers_two_quests_at_a_time_and_refuses_a_third_rather_than_keep_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let (opened, open) = watch::channel(false);
    let mut asks = node(&socket, open, |asked| Ok(hypha(asked, "words")));
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    ask(&answering, hands, (GIVEN, None, "one"), &replies);
    ask(&answering, hands, (UNDER, None, "two"), &replies);
    for _ in 0..AT_ONCE {
        let heard = tokio::time::timeout(PATIENCE, asks.recv()).await;
        assert!(
            heard.is_ok_and(|heard| heard.is_some()),
            "the node is asked"
        );
    }
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert_eq!(
        next(&mut answers).await,
        Err("skiff answers tern 2 quests at a time; ask again".to_owned()),
        "a third is refused at once, while the node still holds the two"
    );
    opened.send_replace(true);
    for _ in 0..AT_ONCE {
        assert!(
            next(&mut answers).await.is_ok(),
            "each of the two is answered"
        );
    }
    ask(&answering, hands, (DEEPER, None, "three"), &replies);
    assert!(
        next(&mut answers).await.is_ok(),
        "and one asked once they ended has a turn"
    );
    assert!(
        told().contains(&format!(
            "mycelium: tern asked skiff for {DEEPER}'s record, for \"three\", and was refused"
        )),
        "the log says the one refused: {:?}",
        told()
    );
}

#[tokio::test]
async fn an_answer_written_past_the_most_keeps_its_document_and_a_node_gone_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let (_opened, open) = watch::channel(true);
    // A document within what a node sends whole, which JSON writes at
    // twice its length; a plain one as long; and a record too long.
    let _asks = node(&socket, open, |asked| {
        let Request::Hypha { quest, document } = asked else {
            panic!("a link asks its node for a quest alone: {asked:?}");
        };
        let (record, said) = match (quest.as_str(), document) {
            (GIVEN, _) => (json!({"id": quest}), "\"".repeat(200 * 1024)),
            (UNDER, _) => (json!({"id": quest}), "a".repeat(200 * 1024)),
            (DEEPER, None) => (json!({"id": "a".repeat(400 * 1024)}), String::new()),
            _ => return Err("this node holds no such quest".to_owned()),
        };
        Ok(Response::Hypha(Box::new(Hypha {
            record,
            document: document.as_ref().map(|_| Document::Said(said)),
        })))
    });
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));
    let mut answered = async |quest: &str, document: Option<&str>| {
        ask(&answering, hands, (quest, document, "5e551011"), &replies);
        next(&mut answers).await
    };

    assert_eq!(
        answered(GIVEN, Some(PLAN)).await,
        Ok(Response::Hypha(Box::new(Hypha {
            record: json!({"id": GIVEN}),
            document: Some(Document::Kept(Kept::Long)),
        }))),
        "a document whose line would be past the most is kept, its record sent"
    );
    let whole = answered(UNDER, Some(PLAN)).await;
    assert!(
        matches!(&whole, Ok(Response::Hypha(hypha))
            if matches!(&hypha.document, Some(Document::Said(said)) if said.len() == 200 * 1024)),
        "one as long that writes as it is crosses whole"
    );
    assert_eq!(
        answered(DEEPER, None).await,
        Err("the quest's record is past what a link answers in one line".to_owned()),
        "a record past the most is refused, never cut"
    );
    // What the node refuses is said as the node said it.
    places.give("tern", STRANGER).expect("given to tern");
    assert_eq!(
        answered(STRANGER, None).await,
        Err("this node holds no such quest".to_owned())
    );
    // A node that isn't there is said so, as one to ask again.
    let gone = dir.path().join("gone.sock");
    ask(
        &answering,
        Ok((gone.as_path(), &places)),
        (TOP, None, "5e551011"),
        &replies,
    );
    let unanswered = next(&mut answers).await.expect_err("no node answers");
    assert!(
        unanswered.starts_with("skiff's node gave no answer for the quest: ")
            && unanswered.ends_with("; ask again"),
        "{unanswered}"
    );
    assert_eq!(
        told()[2..],
        [
            format!(
                "mycelium: tern asked skiff for {DEEPER}'s record, for \"5e551011\", which its \
                 node didn't answer"
            ),
            format!(
                "mycelium: tern asked skiff for {STRANGER}'s record, for \"5e551011\", which \
                 its node refused"
            ),
            format!(
                "mycelium: tern asked skiff for {TOP}'s record, for \"5e551011\", which its \
                 node didn't answer"
            ),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn the_log_says_an_ask_once_a_minute_and_no_more_lines_than_its_most() {
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let refused = "skiff answers no quest over this link";
    let mut asked = async |by: &str| {
        ask(&answering, Err(refused), (GIVEN, None, by), &replies);
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    };

    // The same ask again and again is one line; each for another is
    // one more, up to the most a minute.
    for _ in 0..3 {
        asked("lane 0").await;
    }
    assert_eq!(told().len(), 1, "an ask said again is said once");
    for lane in 1..SAID_A_MINUTE + 7 {
        asked(&format!("lane {lane}")).await;
    }
    assert_eq!(
        told().len(),
        SAID_A_MINUTE,
        "no more lines than the most are said within a minute"
    );
    // Past the minute the log says how many went unsaid, and goes on.
    tokio::time::advance(SAID_AGAIN + Duration::from_secs(1)).await;
    asked("lane 0").await;
    assert_eq!(
        told()[SAID_A_MINUTE..],
        [
            "mycelium: 7 more asks for quests over this link went unsaid, past 30 lines a \
             minute"
                .to_owned(),
            format!(
                "mycelium: tern asked skiff for {GIVEN}'s record, for \"lane 0\", and was \
                 refused"
            ),
        ],
        "what went unsaid is counted and said, and a line said a minute ago is said again"
    );
}
