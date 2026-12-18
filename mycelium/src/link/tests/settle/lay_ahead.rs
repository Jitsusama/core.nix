//! A pass ahead asked laid over a link: what skiff's end does with
//! the other end's ask.
//!
//! A session's scratch is sent ahead of its carry to skiff, where
//! no session of that id runs yet, so only skiff's node can run
//! what lays it. The node of the machine the session runs on asks
//! skiff's over their link. These tests say the ask by its words,
//! as a build from before it would hear them, and hold the
//! answering end to three things: it hands the ask to its own node
//! naming the machine its link proved, only for an end something
//! proved, and only where it names a hypha and a session within
//! their bounds.

// An ask to lay a pass ahead crosses the link as one how sessions
// stand does, so skiff is asked it by the same hand.
use super::super::stands::stands_asked_of_skiff as laying_asked_of_skiff;
use super::super::*;

/// The hypha HARBOR's session works on.
const HARBOUR: &str = "QEST-20261115-HARBOR";

/// The line that asks, as the ask numbered `ask`, that the pass
/// ahead of `session`'s scratch of `quest` be laid.
fn asks_of(ask: u64, quest: &str, session: &str) -> String {
    let asked = json!({"ask": ask, "quest": quest, "session": session, "fence": "strict"});
    format!("{}\n", json!({"LayAhead": asked}))
}

// Only the landing's node can run what lays a pass, so the node of
// the machine a session runs on asks it over their link, and the
// end hands the ask to its node with the machine its link proved
// as who asks, for an end something proved to be the machine it
// says and for no other: a program runs here for no end that only
// says a name.
#[tokio::test]
async fn an_ask_to_lay_ahead_is_handed_to_its_node_naming_the_end_something_proved_alone() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let ends = [
        (Carrier::Sibling, "tern"),
        (Carrier::Maker, "kestrel"),
        (Carrier::Line, "kestrel"),
    ];
    for (carrier, from) in ends {
        let lays = asks_of(1, HARBOUR, "s-harbour");
        let (answers, node_asked) = laying_asked_of_skiff(carrier, &lays, &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            node_asked,
            [json!({"LayAheadAsked": {
                "quest": HARBOUR, "session": "s-harbour", "fence": "strict", "from": from,
            }})],
            "{carrier:?}: its node is asked of the hypha, the session and the fence the \
             frame names, and told the machine its link proved"
        );
        let drops = json!({"LayAhead": {
            "ask": 1, "quest": HARBOUR, "session": "s-harbour", "fence": "fence", "drop": true,
            "from": "heron",
        }});
        let (_, node_asked) = laying_asked_of_skiff(carrier, &format!("{drops}\n"), &[1]).await;
        assert_eq!(
            node_asked,
            [json!({"LayAheadAsked": {
                "quest": HARBOUR, "session": "s-harbour", "fence": "fence", "drop": true,
                "from": from,
            }})],
            "{carrier:?}: a drop is handed on as one, and its asker is the machine the \
             link proved whatever the frame says"
        );
    }
    let before = crate::lines::said().len();
    let twice = format!(
        "{}{}",
        asks_of(1, HARBOUR, "s-harbour"),
        asks_of(2, HARBOUR, "s-harbour")
    );
    let (answers, node_asked) = laying_asked_of_skiff(Carrier::Unkeyed, &twice, &[1, 2]).await;
    let why = "skiff lays a pass ahead as asked only over a link something proved the other \
               end of, which this one isn't";
    let refused = json!({"Err": why});
    assert_eq!(
        answers,
        [refused.clone(), refused],
        "an end no key proved is refused"
    );
    assert!(
        node_asked.is_empty(),
        "and its node is asked nothing: {node_asked:?}"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    let line = format!(
        "kestrel asked that a pass ahead be laid here, refused: {why}; said once a reason \
         while this link stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// The other end chooses what it names, and the node hands a program
// what it is handed. A hypha and a session are each named as a
// folder is, in 128 bytes at the most, so an ask that names none,
// more, or a word that reads as an option or leads out of a folder
// is refused at this end in one fixed line, its node asked nothing,
// and the log says so once while the link stands.
#[tokio::test]
async fn an_ask_to_lay_ahead_that_names_past_its_bounds_is_refused_at_the_end() {
    let long = "s".repeat(129);
    let asked = [
        asks_of(1, HARBOUR, ""),
        asks_of(2, HARBOUR, &long),
        asks_of(3, HARBOUR, "--dropped"),
        asks_of(4, "", "s-harbour"),
        asks_of(5, "../QEST", "s-harbour"),
        asks_of(6, &long, "s-harbour"),
    ]
    .concat();
    let before = crate::lines::said().len();
    let asks = [1, 2, 3, 4, 5, 6];
    let (answers, node_asked) = laying_asked_of_skiff(Carrier::Maker, &asked, &asks).await;
    let why = "skiff takes no ask to lay a pass ahead that names no hypha or session, or one \
               past 128 bytes or by a word a folder can't be named by: name both, each a \
               folder's name of 128 bytes at most";
    let refused = json!({"Err": why});
    assert_eq!(answers, vec![refused; 6], "each is refused in the one line");
    assert_eq!(
        node_asked,
        [Value::Null; 0],
        "and its node is asked nothing"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once for the six: {said:?}");
    // At the bound each is handed on as it was.
    let most = "s".repeat(128);
    let asked = format!(
        "{}{}",
        asks_of(1, &most, "s-harbour"),
        asks_of(2, HARBOUR, &most)
    );
    let (_, node_asked) = laying_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    assert_eq!(node_asked.len(), 2, "one that names no more is handed on");
}

// A pass's parts are taken only where the landing holds the
// session's ahead file, which crosses once the landing holds the
// hypha. The machine the session runs on asks that as it asks a
// lay, saying `bind`, and the end hands its node the word: dropped
// here, the node would run its harness to lay a pass nobody sent.
#[tokio::test]
async fn an_ask_to_hold_a_hypha_for_a_pass_is_handed_to_its_node_as_a_hold() {
    let holds = json!({"LayAhead": {
        "ask": 1, "quest": HARBOUR, "session": "s-harbour", "fence": "strict", "bind": true,
    }});
    let (_, node_asked) =
        laying_asked_of_skiff(Carrier::Sibling, &format!("{holds}\n"), &[1]).await;
    assert_eq!(
        node_asked,
        [json!({"LayAheadAsked": {
            "quest": HARBOUR, "session": "s-harbour", "fence": "strict", "bind": true,
            "from": "tern",
        }})],
        "its node is asked to hold the hypha, for the machine its link proved"
    );
}
