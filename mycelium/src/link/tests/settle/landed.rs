//! The scratch a carry left asked taken over a link: what skiff's
//! end does with the other end's ask.
//!
//! A carried session's scratch stays on the machine it left, which
//! is never told that what it sent was laid where the session
//! landed. The node there asks skiff's over their link, handing the
//! session's arrival file. These tests say the ask by its words, as
//! a build from before it would hear them, and hold the answering
//! end to four things: it hands the ask to its own node naming the
//! machine its link proved, only for an end something proved, only
//! where the ask names a session and hands an arrival within their
//! bounds, and it says so where its node is from before the ask.

// An ask to take a scratch crosses the link as one how sessions
// stand does, so skiff is asked it by the same hand.
use super::super::stands::stands_asked_of_skiff as taking_asked_of_skiff;
use super::super::*;

/// The arrival file tern hands of HARBOR's session.
fn arrival() -> Value {
    json!({"whole": true, "from": "skiff", "files": 12})
}

/// The line that asks, as the ask numbered `ask`, that the scratch
/// `session`'s carry left be taken, handing `arrival`.
fn asks_of(ask: u64, session: &str, arrival: &Value) -> String {
    let asked = json!({"ask": ask, "session": session, "arrival": arrival});
    format!("{}\n", json!({"SettleLanded": asked}))
}

/// Why skiff's end refuses an ask that says more than its bounds.
const SAID_LONG: &str = "skiff takes no ask to take a scratch that names no session or one \
                         past 128 bytes, or hands an arrival that is no object or is past \
                         262144 bytes";

// Only the node of the machine a session left can take the scratch
// its carry left, so the landing's node asks it over their link,
// and the end hands the ask to its node with the arrival as it was
// handed and the machine its link proved as who asks, whatever the
// frame says: for an end something proved to be the machine it
// says and for no other.
#[tokio::test]
async fn an_ask_to_take_a_scratch_is_handed_to_its_node_naming_the_end_something_proved() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let ends = [
        (Carrier::Sibling, "tern"),
        (Carrier::Maker, "kestrel"),
        (Carrier::Line, "kestrel"),
    ];
    for (carrier, from) in ends {
        let asked = json!({"SettleLanded": {
            "ask": 1, "session": "s-harbour", "arrival": arrival(), "from": "heron",
        }});
        let (answers, node_asked) =
            taking_asked_of_skiff(carrier, &format!("{asked}\n"), &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            node_asked,
            [json!({"SettleLanded": {
                "session": "s-harbour", "arrival": arrival(), "from": from,
            }})],
            "{carrier:?}: its node is asked of the session the frame names, handed the \
             arrival as it came, and told the machine its link proved whatever the frame says"
        );
    }
    let twice = format!(
        "{}{}",
        asks_of(1, "s-harbour", &arrival()),
        asks_of(2, "s-harbour", &arrival())
    );
    let (answers, node_asked) = taking_asked_of_skiff(Carrier::Unkeyed, &twice, &[1, 2]).await;
    let why = "skiff takes the scratch a carry left only when asked over a link whose other \
               end is proved, which this one isn't";
    assert_eq!(
        (answers, node_asked),
        (vec![json!({"Err": why}); 2], Vec::new()),
        "an end no key proved is refused, and its node is asked nothing"
    );
    let line = format!(
        "kestrel asked that the scratch a carry left here be taken and was refused, said \
         once a reason while this link stands: {why}"
    );
    assert_eq!(
        crate::lines::said_holding(why),
        [line],
        "and skiff's log says who was refused, and why, once for the two, and no arrival"
    );
}

// The other end chooses what it says, and the node writes a program
// what it is handed. A session is named in 128 bytes at the most
// and an arrival is an object of 256 KiB at the most as it is
// written, so an ask that says none, more or another shape is
// refused whole at this end in one fixed line, before its node is
// asked anything, and the log says so once while the link stands.
#[tokio::test]
async fn an_ask_to_take_a_scratch_that_says_past_its_bounds_is_refused_whole_at_the_end() {
    let mut heavy = arrival();
    heavy["pad"] = json!("p".repeat(256 * 1024));
    let asked = [
        asks_of(1, "", &arrival()),
        asks_of(2, &"s".repeat(129), &arrival()),
        asks_of(3, "s-harbour", &json!([arrival()])),
        asks_of(4, "s-harbour", &json!("whole")),
        asks_of(5, "s-harbour", &Value::Null),
        asks_of(6, "s-harbour", &heavy),
        format!(
            "{}\n",
            json!({"SettleLanded": {"ask": 7, "session": "s-harbour"}})
        ),
    ]
    .concat();
    let asks = [1, 2, 3, 4, 5, 6, 7];
    let (answers, node_asked) = taking_asked_of_skiff(Carrier::Maker, &asked, &asks).await;
    assert_eq!(
        (answers, node_asked),
        (vec![json!({"Err": SAID_LONG}); 7], Vec::new()),
        "each is refused in the one line, and its node is asked nothing"
    );
    let said = crate::lines::said_holding(SAID_LONG);
    assert_eq!(said.len(), 1, "said once for the seven: {said:?}");
    assert!(
        said.iter().all(|line| !line.contains("ppp")),
        "and the log says nothing of an arrival"
    );
    // At the bound each is handed on as it was.
    let mut most = serde_json::Map::new();
    most.insert("whole".to_owned(), json!(true));
    let spare = 256 * 1024 - json!({"whole": true, "pad": ""}).to_string().len();
    most.insert("pad".to_owned(), json!("p".repeat(spare)));
    let most = Value::Object(most);
    let asked = format!(
        "{}{}",
        asks_of(1, &"s".repeat(128), &arrival()),
        asks_of(2, "s-harbour", &most)
    );
    let (_, node_asked) = taking_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    assert_eq!(node_asked.len(), 2, "one that says no more is handed on");
}

/// A node at `socket` from before the ask: it tells of each line it
/// is asked, as JSON, and answers each that it reads no such
/// request, as a node answers a line it can't read.
fn older_node(socket: &std::path::Path) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let unread = json!({"Err": "not a request: unknown variant `SettleLanded`, expected \
                                    one of `Hello`, `Settle`, `SettleAsked` at line 1 column 15"});
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let _ = heard.send(serde_json::from_str(&line).expect("a request is JSON"));
            let _ = writing.write_all(format!("{unread}\n").as_bytes()).await;
        }
    });
    asks
}

// A node that went before it answered may have taken some of the
// scratch: its end says so, that it is asked again, and last what
// the asking of it came to.
#[tokio::test]
async fn an_end_whose_node_went_unheard_says_some_of_the_scratch_may_be_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let listener = tokio::net::UnixListener::bind(&starting.node).expect("the node listens");
    tokio::spawn(async move {
        // It takes each ask and goes, answering nothing.
        while let Ok((stream, _)) = listener.accept().await {
            drop(stream);
        }
    });
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let asked = asks_of(1, "s-harbour", &arrival());
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, &[1]).await;
    let answer = serde_json::to_value(answers.remove(&1).expect("answered"));
    let answer = answer.expect("a reply is JSON");
    let why = answer["Err"].as_str().unwrap_or_default();
    let opens = "skiff's node couldn't be asked, or went before it answered, so some of that \
                 scratch may be gone and the rest kept; it is asked again: ";
    assert!(
        why.starts_with(opens) && why.len() > opens.len(),
        "its end says what may have gone, that it is asked again, and the fault last: {answer}"
    );
}

// A link's end runs apart from its node and may be newer than it: a
// node from before the ask answers that it reads no such request,
// and did nothing of it. Its end says so in words the asker knows a
// machine from before the ask by, so it is asked again only once
// that node starts on a build that holds the ask.
#[tokio::test]
async fn an_end_whose_node_is_from_before_the_ask_says_it_took_no_scratch() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut node = older_node(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(Carrier::Maker, &kept, starting).await;
    let asked = asks_of(1, "s-harbour", &arrival());
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, &[1]).await;
    let answer = answers.remove(&1).expect("answered");
    assert_eq!(
        serde_json::to_value(answer).expect("a reply is JSON"),
        json!({"Err": "skiff's node is from before this ask, so it took no scratch; it is \
                       asked again once that node starts on a build that holds the ask"}),
        "its end says its node is from before the ask, and that nothing was taken"
    );
    assert!(
        node.try_recv().is_ok(),
        "the node was handed the ask, and did nothing of it"
    );
}
