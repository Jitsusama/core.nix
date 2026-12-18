//! A stop's record asked kept or dropped over a link: the end of a
//! room's link hands the ask to its node only for the machine that
//! made the room, over a key a hand pinned, and says apart every way
//! it ends that whoever asked acts on.
//!
//! A lead's line, 10 December 2026: a stop the person said where they
//! work reached no room. The machine they work at asks a room's node
//! over their link now, as it lays a room's brake, and whatever asked
//! holds the stop itself, so each ending is told by a word of its own
//! and never by a refusal's wording.

use super::*;
use crate::stop_kept::Act;

/// What [`stopping_node`] answers each ask, a line of its own.
const KEPT: &str = "{\"Ok\":{\"Stops\":{\"machine\":\"skiff\",\"ended\":\"kept\"}}}\n";

/// A node at `socket` that tells of each line it is asked, as JSON,
/// and answers each that the record is kept.
fn stopping_node(socket: &std::path::Path) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let _ = heard.send(serde_json::from_str(&line).expect("a request is JSON"));
            let _ = writing.write_all(KEPT.as_bytes()).await;
        }
    });
    asks
}

/// The words of the stop these tests keep, which no log holds.
const WORDS: &str = "halt every agent at once";

/// What skiff, a machine kestrel made, answers `carrier`'s asks that a
/// stop's record be kept and then dropped, each as JSON, and what its
/// node was asked for them.
async fn stop_asked_of_skiff(carrier: Carrier) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut asks = stopping_node(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(carrier, &kept, starting).await;
    let keep = json!({"Stops": {"ask": 1, "act": {"keep": {
        "id": "stop-1", "shadow": false, "words": WORDS,
    }}}});
    let dropped = json!({"Stops": {"ask": 2, "act": {"drop": "stop-1"}}});
    far.write_all(format!("{keep}\n{dropped}\n").as_bytes())
        .await
        .expect("it asks");
    let mut answers = started_for(&mut lines, &[1, 2]).await;
    let answers = [1, 2].map(|ask| answers.remove(&ask).expect("answered"));
    let answers = answers.map(|reply| serde_json::to_value(reply).expect("a reply is JSON"));
    // Each ask is answered only once its node answered or its end
    // refused it, so all the node was asked is heard by now.
    let asked = std::iter::from_fn(|| asks.try_recv().ok()).collect();
    (answers.to_vec(), asked)
}

/// The answer that skiff takes its asker's word as no maker's, for
/// `why`.
fn not_its_maker(why: &str) -> Value {
    json!({"Ok": {"Stops": {"machine": "skiff", "ended": {"not-its-maker": {"why": why}}}}})
}

#[tokio::test]
async fn a_stop_the_machine_that_made_this_one_asks_is_handed_to_its_node_as_that_machines() {
    let before = crate::lines::said().len();
    let (answers, mut asked) = stop_asked_of_skiff(Carrier::Maker).await;
    let kept: Value = serde_json::from_str(KEPT).expect("what its node answers");
    assert_eq!(
        answers,
        [kept.clone(), kept],
        "what its node answered goes back as it answered"
    );
    // The two are handed on apart, so in either order.
    asked.sort_by_key(|asked| asked["Stops"]["act"]["drop"].is_string());
    assert_eq!(
        asked,
        [
            json!({"Stops": {"machine": "skiff", "from": "kestrel", "act": {"keep": {
                "id": "stop-1", "shadow": false, "words": WORDS,
            }}}}),
            json!({"Stops": {"machine": "skiff", "from": "kestrel", "act": {"drop": "stop-1"}}}),
        ],
        "its node is asked for skiff alone, and told which machine asked"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    let handed: Vec<_> = said
        .iter()
        .filter(|line| line.contains(" a stop's record"))
        .collect();
    assert_eq!(
        handed,
        [
            "kestrel asked skiff to keep a stop's record, stop-1",
            "kestrel asked skiff to drop a stop's record, stop-1",
        ],
        "and skiff's log says who asked which, by its id"
    );
    assert!(
        !said.iter().any(|line| line.contains(WORDS)),
        "and never what the person said"
    );
}

#[tokio::test]
async fn a_stop_is_handed_on_for_no_end_but_the_maker_over_a_key_a_hand_pinned() {
    let unproved = "skiff keeps and drops a stop's record only when asked over a link its \
                    key proved, which this one isn't";
    let unmade = |far: &str| {
        format!(
            "skiff keeps and drops a stop's record only at the word of the machine that \
             made it, which its record doesn't name {far} as"
        )
    };
    let a_ways = "skiff keeps and drops a stop's record only at the word of the machine that \
                  made it, over a key a hand pinned to that machine's name: the key that let \
                  kestrel's link in was pinned from a way passed on to skiff, which is the \
                  word of whichever machine passed it on";
    let a_workers = "skiff keeps and drops no stop's record for a worker".to_owned();
    for (carrier, why) in [
        (Carrier::Unkeyed, unproved.to_owned()),
        (Carrier::Line, unproved.to_owned()),
        (Carrier::Sibling, a_workers.clone()),
        (Carrier::Claimant, a_workers),
        (Carrier::Peer, unmade("osprey")),
        (Carrier::Another, unmade("kestrel")),
        (Carrier::Unread, unmade("kestrel")),
        (Carrier::Unkept, unmade("kestrel")),
        (Carrier::WayPinned, a_ways.to_owned()),
    ] {
        let before = crate::lines::said().len();
        let (answers, asked) = stop_asked_of_skiff(carrier).await;
        let refused = not_its_maker(&why);
        assert_eq!(
            answers,
            [refused.clone(), refused],
            "{carrier:?}: answered as a machine that takes the asker for no maker of its \
             own, to keep and to drop, so whoever asked goes on by another road"
        );
        assert_eq!(
            asked,
            [Value::Null; 0],
            "{carrier:?}: its node is asked nothing"
        );
        let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
        for word in ["keep", "drop"] {
            let refused = format!(" asked skiff to {word} a stop's record, stop-1, refused: {why}");
            let lines = said.iter().filter(|line| line.ends_with(&refused));
            assert_eq!(
                lines.count(),
                1,
                "{carrier:?}: its log says who was refused to {word} it, and why: {said:?}"
            );
        }
        let handed = said.iter().filter(|line| line.ends_with(", stop-1"));
        assert_eq!(handed.count(), 0, "{carrier:?}: and none handed on");
    }
}

// The id is the other end's word until a node reads it: an end's log
// says one only where it names a file.
#[tokio::test]
async fn an_ends_log_says_no_id_that_names_no_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut asks = stopping_node(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let before = crate::lines::said().len();
    let asked = json!({"Stops": {"ask": 1, "act": {"drop": "../made-by\nkestrel asked"}}});
    far.write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("it asks");
    let _ = started_for(&mut lines, &[1]).await;
    let heard = tokio::time::timeout(PATIENCE, asks.recv()).await;
    assert!(
        heard.is_ok_and(|heard| heard.is_some()),
        "its node, which refuses such an id, is the one asked"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        said.contains(
            &"kestrel asked skiff to drop a stop's record, of an id that names no file".to_owned()
        ),
        "{said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("made-by")),
        "{said:?}"
    );
}

#[tokio::test]
async fn a_stop_whose_node_went_once_asked_is_unknown_and_one_never_asked_is_unreached() {
    let unknown = "its node was asked and went before it answered, so its record may be kept \
                   or dropped or as it was: ";
    let untouched = "its node couldn't be asked, so its record is as it was: ";
    for (goes_once_asked, ended, opens) in
        [(true, "unknown", unknown), (false, "unreached", untouched)]
    {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("worker");
        std::fs::create_dir_all(&kept).expect("its folder");
        let starting = steering(&kept);
        if goes_once_asked {
            let node = tokio::net::UnixListener::bind(&starting.node).expect("it listens");
            tokio::spawn(async move {
                while let Ok((stream, _)) = node.accept().await {
                    // It reads the ask whole, and goes.
                    let _ = BufReader::new(stream).lines().next_line().await;
                }
            });
        }
        let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
        let asked = "{\"Stops\":{\"ask\":1,\"act\":{\"drop\":\"stop-1\"}}}\n";
        far.write_all(asked.as_bytes()).await.expect("it asks");
        let answer = started_for(&mut lines, &[1]).await.remove(&1);
        let answer = serde_json::to_value(answer.expect("answered")).expect("a reply is JSON");
        let how = &answer["Ok"]["Stops"];
        assert_eq!(how["machine"], "skiff");
        let why = how["ended"][ended]["why"].as_str();
        assert!(
            why.is_some_and(|why| why.starts_with(opens)),
            "a node that read the ask ({goes_once_asked}) and went is said as {ended}: {answer}"
        );
    }
}

// An end that runs apart from its node is handed the ask by that
// node as a line, and frames it for the other machine: what crosses
// is the act as the node's line held it, and what the machine answered is
// handed back to its node as it answered.
#[tokio::test]
async fn a_stop_crosses_as_its_node_handed_it_and_its_answer_comes_back_whole() {
    let acts = [
        json!({"keep": {"id": "stop-1", "shadow": false, "reaches": ["everything"]}}),
        json!({"drop": "stop-1"}),
    ];
    for act in acts {
        let handed = json!({"ask": 7, "asked": {"Stops": act}}).to_string();
        let handed: &'static str = Box::leak(handed.into_boxed_str());
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("worker");
        std::fs::create_dir_all(&kept).expect("its folder");
        // As the end of a link the other machine dialled, which asks
        // its node what it has to ask of that machine.
        let starting = Starting {
            asking: Some(Asking::Dialled),
            ..steering(&kept)
        };
        let mut answers = handing_node(&starting.node, handed);
        let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
        let crossed = tokio::time::timeout(PATIENCE, async {
            loop {
                let line = lines.next_line().await.expect("the pipe reads");
                let frame: Value =
                    serde_json::from_str(&line.expect("skiff says on")).expect("a frame");
                if let Some(stops) = frame.get("Stops") {
                    return stops.clone();
                }
            }
        })
        .await
        .expect("the other machine is asked");
        assert_eq!(
            crossed["act"], act,
            "the frame holds the act as the node's line did"
        );
        let ended: Value = serde_json::from_str(KEPT).expect("what a room answers");
        let reply = json!({"Started": {"ask": crossed["ask"], "reply": ended}});
        far.write_all(format!("{reply}\n").as_bytes())
            .await
            .expect("it answers");
        let heard = tokio::time::timeout(PATIENCE, answers.recv()).await;
        assert_eq!(
            heard.expect("its node is answered"),
            Some(json!({"ask": 7, "reply": ended})),
            "what the room answered is handed to its node"
        );
    }
}

// An end older than the frame skips it as one it can't read, and its
// asker would wait on an answer that never comes.
#[tokio::test]
async fn a_stop_is_asked_only_of_an_end_that_says_it_keeps_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let older = Hello {
        stops: false,
        ..realm("tern").hello()
    };
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    assert_eq!(
        asks.stops("tern", Act::Drop("stop-1".to_owned())).await,
        Ok(Err(
            "tern's mycelium is too old to keep or drop a stop's record".to_owned()
        )),
        "an end that doesn't say it keeps one is asked none, in the words a node reads \
         as an end from before the ask"
    );
    // A steer it does carry is the next ask it hears: no stop's went.
    let steer = steer::Steer {
        address: "20KSI7".to_owned(),
        body: serde_json::Map::new(),
        checked: false,
    };
    let steering = tokio::spawn({
        let asks = asks.clone();
        async move { asks.steer("tern", steer).await }
    });
    let heard = heard_until(&mut lines, |frame| {
        matches!(frame, Frame::Steer { .. } | Frame::Stops { .. })
    })
    .await;
    assert!(
        matches!(heard.last(), Some(Frame::Steer { .. })),
        "nothing of the stop crossed: {heard:?}"
    );
    steering.abort();
    drop(far_writing.shutdown().await);
}

#[tokio::test]
async fn a_stop_is_asked_of_an_end_that_says_it_keeps_one_and_answered_as_it_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = realm("tern").hello();
    assert!(hello.stops, "an end of this build says it keeps one");
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.stops("tern", Act::Drop("stop-1".to_owned())).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Stops { .. })).await;
    let Some(Frame::Stops { ask, act }) = heard.last() else {
        panic!("tern is asked: {heard:?}");
    };
    assert_eq!(act, &Act::Drop("stop-1".to_owned()));
    let dropped: Reply = serde_json::from_value(json!({
        "Ok": {"Stops": {"machine": "tern", "ended": "dropped"}}
    }))
    .expect("what a room answers");
    let answer = Frame::Started {
        ask: *ask,
        reply: dropped.clone(),
    };
    says(&mut far_writing, &[answer]).await;
    let answered = tokio::time::timeout(PATIENCE, asking).await;
    assert_eq!(
        answered.expect("answered in time").expect("the ask ends"),
        Ok(dropped)
    );
}
