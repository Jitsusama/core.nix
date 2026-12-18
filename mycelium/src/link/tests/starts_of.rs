//! A machine's starts asked stopped, resumed or listed over a link: the end
//! of a machine's link hands the ask to its node only for the machine that
//! made the machine, over a key a hand pinned, as it hands on a stop's
//! record ([`super::stops_kept`]).
//!
//! The person stops agents starting sessions at the node of the
//! machine they work at. An agents' machine's node took that word from
//! nobody, since no login of the person's is on one, so agents there went
//! on starting sessions.

use super::*;

/// What [`answering_node`] answers each ask, a line of its own.
const STOPPED: &str =
    "{\"Ok\":{\"StartsOf\":{\"machine\":\"skiff\",\"ended\":{\"stopped\":{\"newest\":[]}}}}}\n";

/// A node at `socket` that tells of each line it is asked, as JSON,
/// and answers each that its starts are stopped.
fn answering_node(socket: &std::path::Path) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let _ = heard.send(serde_json::from_str(&line).expect("a request is JSON"));
            let _ = writing.write_all(STOPPED.as_bytes()).await;
        }
    });
    asks
}

/// What skiff, a machine kestrel made, answers `carrier`'s asks that its
/// starts be stopped, listed and resumed, each as JSON, and what its
/// node was asked for them.
async fn starts_asked_of_skiff(carrier: Carrier) -> (Vec<Value>, Vec<Value>) {
    starts_asked_by(carrier, None).await
}

/// As [`starts_asked_of_skiff`], each ask naming the machine `named`
/// as the one whose starts they are, where it names one.
async fn starts_asked_by(carrier: Carrier, named: Option<&str>) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut asks = answering_node(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(carrier, &kept, starting).await;
    answered_and_asked(&mut lines, &mut far, &mut asks, named).await
}

/// What skiff answers the asks its far end writes to `far`, that
/// starts be stopped, listed and resumed, `named`'s where it names a
/// machine, each as JSON; and what skiff's node, heard at `asks`,
/// was asked for them.
async fn answered_and_asked(
    lines: &mut FarLines,
    far: &mut WriteHalf<DuplexStream>,
    asks: &mut mpsc::UnboundedReceiver<Value>,
    named: Option<&str>,
) -> (Vec<Value>, Vec<Value>) {
    let asked = [(1, "stop"), (2, "list"), (3, "resume")].map(|(ask, act)| {
        let mut frame = json!({"StartsOf": {"ask": ask, "act": act}});
        if let Some(named) = named {
            frame["StartsOf"]["machine"] = json!(named);
        }
        frame.to_string()
    });
    far.write_all(format!("{}\n", asked.join("\n")).as_bytes())
        .await
        .expect("it asks");
    let mut answers = started_for(lines, &[1, 2, 3]).await;
    let answers = [1, 2, 3].map(|ask| answers.remove(&ask).expect("answered"));
    let answers = answers.map(|reply| serde_json::to_value(reply).expect("a reply is JSON"));
    // Each ask is answered only once its node answered or its end
    // refused it, so all the node was asked is heard by now.
    let asked = std::iter::from_fn(|| asks.try_recv().ok()).collect();
    (answers.to_vec(), asked)
}

/// The answer that skiff takes its asker's word as no maker's, for
/// `why`.
fn not_its_maker(why: &str) -> Value {
    json!({"Ok": {"StartsOf": {"machine": "skiff", "ended": {"not-its-maker": {"why": why}}}}})
}

#[tokio::test]
async fn starts_the_machine_that_made_this_one_asks_of_are_handed_to_its_node_as_that_machines() {
    let before = crate::lines::said().len();
    let (answers, mut asked) = starts_asked_of_skiff(Carrier::Maker).await;
    let stopped: Value = serde_json::from_str(STOPPED).expect("what its node answers");
    assert_eq!(
        answers,
        [stopped.clone(), stopped.clone(), stopped],
        "what its node answered goes back as it answered"
    );
    // Each is handed on apart, so in any order.
    asked.sort_by_key(|asked| {
        ["stop", "list", "resume"]
            .iter()
            .position(|act| asked["StartsOf"]["act"] == *act)
    });
    let of_skiff =
        |act: &str| json!({"StartsOf": {"machine": "skiff", "from": "kestrel", "act": act}});
    assert_eq!(
        asked,
        [of_skiff("stop"), of_skiff("list"), of_skiff("resume")],
        "its node is asked for skiff alone, and told which machine asked"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    let handed: Vec<_> = said
        .iter()
        .filter(|line| line.ends_with(" agents' starts"))
        .collect();
    assert_eq!(
        handed,
        [
            "kestrel asked skiff to stop agents' starts",
            "kestrel asked skiff to list agents' starts",
            "kestrel asked skiff to resume agents' starts",
        ],
        "and skiff's log says who asked which"
    );
}

#[tokio::test]
async fn starts_are_handed_on_for_no_end_but_the_maker_over_a_key_a_hand_pinned() {
    let does = "skiff stops, resumes and lists agents' starts for another machine";
    let unproved =
        format!("{does} only when asked over a link its key proved, which this one isn't");
    let unmade = |far: &str| {
        format!(
            "{does} only at the word of the machine that made it, which its record doesn't \
             name {far} as"
        )
    };
    let a_ways = format!(
        "{does} only at the word of the machine that made it, over a key a hand pinned to \
         that machine's name: the key that let kestrel's link in was pinned from a way \
         passed on to skiff, which is the word of whichever machine passed it on"
    );
    let a_workers = "skiff stops, resumes and lists no agents' starts for a worker".to_owned();
    for (carrier, why) in [
        (Carrier::Unkeyed, unproved.clone()),
        (Carrier::Line, unproved),
        (Carrier::Sibling, a_workers.clone()),
        (Carrier::Claimant, a_workers),
        (Carrier::Peer, unmade("osprey")),
        (Carrier::Another, unmade("kestrel")),
        (Carrier::Unread, unmade("kestrel")),
        (Carrier::Unkept, unmade("kestrel")),
        (Carrier::WayPinned, a_ways),
    ] {
        let before = crate::lines::said().len();
        let (answers, asked) = starts_asked_of_skiff(carrier).await;
        let refused = not_its_maker(&why);
        assert_eq!(
            answers,
            [refused.clone(), refused.clone(), refused],
            "{carrier:?}: answered as a machine that takes the asker for no maker of its \
             own, a list among them"
        );
        assert_eq!(
            asked,
            [Value::Null; 0],
            "{carrier:?}: its node is asked nothing"
        );
        let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
        for word in ["stop", "list", "resume"] {
            let refused = format!(" asked skiff to {word} agents' starts, refused: {why}");
            let lines = said.iter().filter(|line| line.ends_with(&refused));
            assert_eq!(
                lines.count(),
                1,
                "{carrier:?}: its log says who was refused to {word} them, and why: {said:?}"
            );
        }
        let handed = said.iter().filter(|line| line.ends_with(" agents' starts"));
        assert_eq!(handed.count(), 0, "{carrier:?}: and none handed on");
    }
}

/// What skiff answers tern's asks that wren's starts be stopped,
/// listed and resumed, each as JSON, and what skiff's node was asked
/// for them: tern a worker machine skiff dialled where `dialled`,
/// and else a machine made to work that linked to skiff itself.
async fn wrens_starts_asked_by_tern(dialled: bool) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
    std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
    let (starting, shares) = (steering(&kept), places_in(&kept));
    let mut asks = answering_node(&starting.node);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let _end = tokio::spawn(async move {
        let end = Connection {
            worker: dialled,
            ..connection(reading, writing)
        };
        let keyed = Proven {
            by: member("skiff"),
            far: "tern".to_owned(),
        };
        let store = Memory::default();
        run(store, &keyed, end, Some(shares), Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut lines = BufReader::new(far_reading).lines();
    let mut opening = tern_opens_taking(true);
    opening.push(Frame::Machine(Box::new(tern_made_by(None))));
    says(&mut far_writing, &opening).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    answered_and_asked(&mut lines, &mut far_writing, &mut asks, Some("wren")).await
}

// A session on a worker machine has no node of its own account to
// ask a machine's starts of, so its node asks the machine that made
// it, naming the machine. That machine's end hands the ask to its
// node for a worker it dialled, and for no other end.
#[tokio::test]
async fn starts_a_worker_this_machine_dialled_asks_of_a_machine_it_names_are_handed_to_its_node() {
    let before = crate::lines::said().len();
    let (answers, mut asked) = wrens_starts_asked_by_tern(true).await;
    let stopped: Value = serde_json::from_str(STOPPED).expect("what its node answers");
    assert_eq!(
        answers,
        [stopped.clone(), stopped.clone(), stopped],
        "what its node answered goes back as it answered"
    );
    // Each is handed on apart, so in any order.
    asked.sort_by_key(|asked| {
        ["stop", "list", "resume"]
            .iter()
            .position(|act| asked["StartsOf"]["act"] == *act)
    });
    let of_wren = |act: &str| json!({"StartsOf": {"machine": "wren", "from": "tern", "act": act}});
    assert_eq!(
        asked,
        [of_wren("stop"), of_wren("list"), of_wren("resume")],
        "its node is asked of the machine named, and told which worker asked"
    );
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    for word in ["stop", "list", "resume"] {
        let handed = format!(
            "tern, a worker this machine dialled, asked skiff to {word} agents' starts on \"wren\""
        );
        assert!(
            said.contains(&handed),
            "skiff's log says which worker asked which of which machine: {said:?}"
        );
    }
}

// The frame says a machine only where one is named, so what the
// machine that made a worker asks of it is written as it always
// was, and an end from before the name reads it.
#[test]
fn a_frame_that_asks_of_starts_says_a_machine_only_where_one_is_named() {
    for said in [
        json!({"StartsOf": {"ask": 1, "act": "stop"}}),
        json!({"StartsOf": {"ask": 1, "act": "stop", "machine": "wren"}}),
    ] {
        let frame: Frame = serde_json::from_value(said.clone()).expect("the frame reads");
        assert_eq!(
            serde_json::to_value(&frame).ok(),
            Some(said.clone()),
            "{said} is written as it was read"
        );
    }
}

#[tokio::test]
async fn starts_of_a_machine_named_are_handed_on_for_no_end_but_a_worker_this_machine_dialled() {
    let (answers, asked) = wrens_starts_asked_by_tern(false).await;
    let a_workers = not_its_maker("skiff stops, resumes and lists no agents' starts for a worker");
    assert_eq!(
        answers,
        [a_workers.clone(), a_workers.clone(), a_workers],
        "a machine made to work that skiff didn't dial is refused as any worker is"
    );
    assert_eq!(asked, [Value::Null; 0], "and its node is asked nothing");
    // The machine that made skiff asks of skiff's own starts alone.
    let before = crate::lines::said().len();
    let (answers, asked) = starts_asked_by(Carrier::Maker, Some("wren")).await;
    let why = "skiff has another machine's starts stopped, resumed or listed only for a worker \
               it dialled, which kestrel isn't to it; ask from a session on a worker it made";
    let refused =
        json!({"Ok": {"StartsOf": {"machine": "wren", "ended": {"refused": {"why": why}}}}});
    assert_eq!(
        answers,
        [refused.clone(), refused.clone(), refused],
        "the machine that made skiff has no machine's starts but skiff's own"
    );
    assert_eq!(asked, [Value::Null; 0], "and its node is asked nothing");
    let said: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    for word in ["stop", "list", "resume"] {
        let line =
            format!("kestrel asked skiff to {word} agents' starts on \"wren\", refused: {why}");
        assert!(
            said.contains(&line),
            "skiff's log says who was refused to {word} them, and why: {said:?}"
        );
    }
}
