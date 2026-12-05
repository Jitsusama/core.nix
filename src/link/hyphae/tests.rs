//! Proves which quests an end reaches by this machine's own marks, and
//! what a link answers of them through its node: one reached is the
//! node's to answer, any other is refused before the node is asked, as
//! many as two are answered at once, each keeping its turn until its
//! line is written, no reply past the most crosses, and the log says
//! who asked for which and never what was answered.

use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, watch};

use super::*;
use crate::share::exchange::Begun;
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

// KP0L6A's rulings of 5 December 2026 (07601f76, b40fb479), on HBZALA's
// word that lanes on a room run unfenced: an end reads what it was
// given and what hangs under it, by this machine's own record, never
// by an id it supplies alone; nothing above, until the store keeps a
// record of whose word a README is; and nothing of a quest a person
// stopped sharing, whatever mark stands.
#[test]
fn an_end_reaches_a_quest_it_was_given_and_those_under_it_and_none_above() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    for (id, how) in [
        (GIVEN, "the quest it was given"),
        (UNDER, "one under it, which skiff shares with nobody"),
        (DEEPER, "one under that"),
    ] {
        assert!(reaches(&places, "tern", id), "tern reaches {how}");
    }
    // Folders that are no quest's, each naming the given quest above it.
    for stray in ["notes", "QEST-20261116-under2"] {
        quest(&places, stray, Some(GIVEN));
    }
    for (id, how) in [
        (ABOVE, "the quest above the one it was given"),
        (TOP, "the one above that"),
        (SIBLING, "a sibling of the quest it was given"),
        (STRANGER, "a quest apart from its own"),
        (OSPREYS, "a quest given to another end"),
        (ABSENT, "a quest this machine doesn't hold"),
        ("", "no id"),
        (
            "../QEST-20261116-KESTRL",
            "a path to the quest it was given",
        ),
        ("notes", "a folder that is no quest's, whatever it names"),
        ("QEST-20261116-under2", "an id shaped as no quest's is"),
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
    // A quest under the given one that a person stopped sharing is
    // answered nothing, and nor is what hangs under it.
    shared(&places, UNDER);
    (places.ledgers().stop(UNDER)).expect("stopped by a person");
    assert!(
        reaches(&places, "tern", GIVEN)
            && !reaches(&places, "tern", UNDER)
            && !reaches(&places, "tern", DEEPER),
        "a quest a person stopped sharing is answered to nobody, with what is under it"
    );
    // And the given quest itself, whatever mark stands.
    (places.ledgers().stop(GIVEN)).expect("stopped by a person");
    assert!(places.given("tern", GIVEN), "its mark stands");
    assert!(
        !reaches(&places, "tern", GIVEN),
        "a quest given and shared no longer is answered nothing"
    );
}

// Our council's round of 5 December 2026 broke the first rule three
// ways, each through a README a worker may have written: a quest's
// parent is its README's word. So nothing above a quest is reached,
// and the walk up from one reads no README of a quest the asking end
// was given or any worker began.
#[test]
fn a_readme_a_worker_may_have_written_leads_to_no_quest() {
    const FORGED: &str = "QEST-20261116-FORGED";
    const CHILD: &str = "QEST-20261116-CHILD1";
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    const OSPREY_BEGAN: &str = "QEST-20261116-OBEGUN";
    const NAMES_OSPREYS: &str = "QEST-20261116-ONAMES";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let reached = |id: &str| reaches(&places, "tern", id);

    // A quest tern writes names any quest above it.
    quest(&places, VICTIM, Some(STRANGER));
    quest(&places, WRITTEN, Some(VICTIM));
    shared(&places, WRITTEN);
    (places.give_to_write("tern", WRITTEN)).expect("given to tern to write");
    assert!(reached(WRITTEN), "tern reaches the quest it writes");
    for id in [VICTIM, STRANGER] {
        assert!(
            !reached(id),
            "the parent a quest tern writes names is tern's own word, so {id} isn't reached"
        );
    }

    // A quest tern wrote names the quest tern was given above it, and a
    // person then stops sharing it: its README is tern's word still.
    quest(&places, FORGED, Some(GIVEN));
    quest(&places, CHILD, Some(FORGED));
    shared(&places, FORGED);
    (places.give_to_write("tern", FORGED)).expect("given to tern to write");
    assert!(
        reached(FORGED) && reached(CHILD),
        "while it is shared, it and what is under it are reached"
    );
    (places.ledgers().stop(FORGED)).expect("stopped by a person");
    assert!(
        !reached(FORGED) && !reached(CHILD),
        "once a person stopped sharing it, what its README names above it leads nowhere"
    );

    // A quest tern began is here by tern's word alone, at an id tern
    // chose: it is tern's to read, and anchors nothing that names it.
    assert!(matches!(places.begin_for("tern", BEGUN), Ok(Begun::Taken)));
    quest(&places, BEGUN, Some(GIVEN));
    quest(&places, NAMES, Some(BEGUN));
    assert!(reached(BEGUN), "the quest it began is its own");
    assert!(
        !reached(NAMES),
        "a quest naming one tern began above it is under no quest skiff gave tern"
    );
    // Nor does one another worker began lead to the quest tern was given.
    assert!(matches!(
        places.begin_for("osprey", OSPREY_BEGAN),
        Ok(Begun::Taken)
    ));
    quest(&places, OSPREY_BEGAN, Some(GIVEN));
    quest(&places, NAMES_OSPREYS, Some(OSPREY_BEGAN));
    assert!(
        !reached(OSPREY_BEGAN) && !reached(NAMES_OSPREYS),
        "the README of a quest any worker began is never walked"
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
        asks.recv().await,
        Some(Request::Hypha {
            quest: GIVEN.to_owned(),
            document: None,
        }),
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

#[tokio::test]
async fn a_reply_written_past_the_most_keeps_its_document_and_a_node_gone_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    for id in [SIBLING, STRANGER] {
        shared(&places, id);
        places.give("tern", id).expect("given to tern");
    }
    let (_opened, open) = watch::channel(true);
    // A reply's length with a document of `plain` letters that JSON
    // writes as they are.
    let sized = |quest: &str, plain: usize| {
        Response::Hypha(Box::new(Hypha {
            record: json!({"id": quest}),
            document: Some(Document::Said("a".repeat(plain))),
        }))
    };
    let empty = serde_json::to_vec(&sized(UNDER, 0)).expect("a reply");
    // The most a reply is written at, 320 KiB, in a document's letters.
    let most = 320 * 1024 - empty.len();
    let _asks = node(&socket, open, move |asked| {
        let Request::Hypha { quest, document } = asked else {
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
    });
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
