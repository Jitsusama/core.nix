//! Proves that a link's log says one ask for a quest gone unsaid as
//! one, where it counts those past a minute's most and those unsaid
//! as the link ends; and that an ask for a quest the end doesn't
//! reach is said on the count of the asks refused.

use super::*;

// Our council on saying one ask let go as one: the two lines here
// that count asks unsaid read "1 more such asks went unsaid" and
// "1 asks for quests".
#[tokio::test(start_paused = true)]
async fn one_ask_unsaid_is_said_as_one_past_its_minute_and_as_its_link_ends() {
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let refused = "skiff answers no quest over this link";
    let lane = |lane: usize| format!("lane {lane}");
    let unheard = |lane: &str| ask(&answering, Err(refused), (GIVEN, None, lane), &replies);

    // Ten are said in a minute, so the eleventh goes unsaid.
    for refusal in 0..11 {
        unheard(&lane(refusal));
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    }
    assert_eq!(told().len(), 10, "ten lines a minute of asks refused");
    tokio::time::advance(Duration::from_secs(61)).await;
    unheard("lane 0");
    assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    assert_eq!(
        told().last(),
        Some(&format!(
            "mycelium: tern asked skiff for {GIVEN}'s record, for \"lane 0\", and was refused; \
             1 more such ask went unsaid before it, past 10 lines a minute"
        ))
    );
    // Nine more are said, and one more goes unsaid as the link ends.
    for refusal in 1..11 {
        unheard(&lane(refusal));
        assert_eq!(next(&mut answers).await, Err(refused.to_owned()));
    }
    drop(answering);
    assert_eq!(
        told().last().map(String::as_str),
        Some("mycelium: 1 ask for hyphae over a link went unsaid as it ended")
    );
}

// An ask for a quest the end doesn't reach costs its asker nothing,
// as one refused before the node heard of it does: its lines are
// said on that count, ten a minute, and never on the count of the
// asks the node answered.
#[tokio::test(start_paused = true)]
async fn a_quest_unreached_is_said_on_the_count_of_the_asks_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let _asks = answering_node(&socket, "words");
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    for lane in 0..12 {
        let (hands, by) = (Ok((socket.as_path(), &places)), format!("lane {lane}"));
        ask(&answering, hands, (STRANGER, None, &by), &replies);
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "a quest tern doesn't reach is refused, whoever asks for it"
        );
    }
    assert_eq!(
        told().len(),
        10,
        "wanted ten lines a minute of asks for a quest unreached, as of any ask refused"
    );
}
