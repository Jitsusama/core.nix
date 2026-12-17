//! What sessions use on a machine, asked over its link: what
//! skiff's end does with the other end's ask.
//!
//! A node says what a hold's scope uses of its own sessions alone,
//! and nothing carried that between machines, so whatever draws
//! what each session costs had no figure of one elsewhere. These
//! tests say the ask by its words, as a build from before it would
//! hear them, and hold the answering end to what an ask how
//! sessions stand is held to: it hands the ask to its own node,
//! naming its own machine, only for an end something proved, and
//! only where it names no more than a node answers of.

use super::*;

/// The line that asks, as the ask numbered `ask`, what `sessions`
/// use.
fn uses_of(ask: u64, sessions: &[String]) -> String {
    format!("{}\n", json!({"Uses": {"ask": ask, "sessions": sessions}}))
}

// Only the node of the machine a session is held on reads its
// hold's scope, so a node asked what a session elsewhere uses asks
// over their link, and the end hands the ask to its node by its own
// machine's name, so that node answers from its own holds and asks
// no third machine. It does so for an end something proved to be
// the machine it says and for no other: what a session uses here is
// said to no end that only says a name.
#[tokio::test]
async fn an_ask_what_sessions_use_is_handed_to_its_node_for_an_end_something_proved_alone() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let sessions = ["s-harbour".to_owned(), "s-wren".to_owned()];
    for carrier in [Carrier::Sibling, Carrier::Maker, Carrier::Line] {
        let (answers, asked) = stands_asked_of_skiff(carrier, &uses_of(1, &sessions), &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            asked,
            [json!({"UsesOn": {"machine": "skiff", "sessions": ["s-harbour", "s-wren"]}})],
            "{carrier:?}: its node is asked of its own machine, by the ids"
        );
    }
    let before = crate::lines::said().len();
    let twice = format!("{}{}", uses_of(1, &sessions), uses_of(2, &sessions));
    let (answers, asked) = stands_asked_of_skiff(Carrier::Unkeyed, &twice, &[1, 2]).await;
    let why = "skiff says what sessions use here only over a link something proved the \
               other end of, which this one isn't";
    let refused = json!({"Err": why});
    assert_eq!(
        answers,
        [refused.clone(), refused],
        "an end no key proved is refused"
    );
    assert_eq!(asked, [Value::Null; 0], "and its node is asked nothing");
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    let line = format!(
        "kestrel asked what sessions use here, refused: {why}; said once a reason while \
         this link stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// The other end chooses what it names, and the node says what it is
// handed. A node answers of 256 sessions an ask at the most, and a
// session is named in 128 bytes at the most, so an ask that names
// more is refused at this end in one fixed line, its node asked
// nothing, and the log says so once while the link stands.
#[tokio::test]
async fn an_ask_what_sessions_use_that_names_more_than_its_bound_is_refused_at_the_end() {
    let many: Vec<String> = (0..257).map(|one| format!("s-{one}")).collect();
    let long = ["s".repeat(129)];
    let asked = format!("{}{}", uses_of(1, &many), uses_of(2, &long));
    let before = crate::lines::said().len();
    let (answers, node_asked) = stands_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    let why = "skiff takes no ask what sessions use that names more than 256 of them or \
               one past 128 bytes";
    let refused = json!({"Err": why});
    assert_eq!(
        answers,
        [refused.clone(), refused],
        "each is refused in the one line"
    );
    assert_eq!(
        node_asked,
        [Value::Null; 0],
        "and its node is asked nothing"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once for the two: {said:?}");
    // At the bound each is handed on as it was.
    let (many, long) = (&many[..256], ["s".repeat(128)]);
    let asked = format!("{}{}", uses_of(1, many), uses_of(2, &long));
    let (_, node_asked) = stands_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    assert_eq!(node_asked.len(), 2, "one that names no more is handed on");
}
