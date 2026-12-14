//! A room's starts asked stopped, resumed or listed over a link: the
//! end of a room's link hands the ask to its node only for the machine
//! that made the room, over a key a hand pinned, as it hands on a
//! stop's record ([`super::stops_kept`]).
//!
//! The person stops agents starting sessions at the node of the
//! machine they work at. A room's node took that word from nobody,
//! since no login of the person's is on a room, so agents there went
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

/// What skiff, a room kestrel made, answers `carrier`'s asks that its
/// starts be stopped, listed and resumed, each as JSON, and what its
/// node was asked for them.
async fn starts_asked_of_skiff(carrier: Carrier) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let mut asks = answering_node(&starting.node);
    let (mut lines, mut far) = skiff_opened_by(carrier, &kept, starting).await;
    let asked = [(1, "stop"), (2, "list"), (3, "resume")]
        .map(|(ask, act)| json!({"StartsOf": {"ask": ask, "act": act}}).to_string());
    far.write_all(format!("{}\n", asked.join("\n")).as_bytes())
        .await
        .expect("it asks");
    let mut answers = started_for(&mut lines, &[1, 2, 3]).await;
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
