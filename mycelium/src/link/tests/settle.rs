//! The trees a carry left on a machine, asked let go over its link:
//! what skiff's end does with the other end's ask.
//!
//! A session carried from skiff runs on another machine, and only
//! skiff's node reads the carries skiff kept and runs what lets
//! their trees go. So the session's node asks skiff's over their
//! link. These tests say the ask by its words, as a build from
//! before it would hear them, and hold the answering end to three
//! things: it hands the ask to its own node naming the machine its
//! link proved, only for an end something proved, and only where it
//! names a session and a tree within their bounds.

// An ask to settle crosses the link as one how sessions stand does,
// so skiff is asked it by the same hand.
use super::stands::stands_asked_of_skiff as settling_asked_of_skiff;
use super::*;

mod landed;
mod lay_ahead;

/// The line that asks, as the ask numbered `ask`, that the trees a
/// carry left of `session` be let go, or the one `tree` alone.
fn asks_of(ask: u64, session: &str, tree: Option<&str>) -> String {
    let mut asked = json!({"ask": ask, "session": session});
    if let Some(tree) = tree {
        asked["tree"] = json!(tree);
    }
    format!("{}\n", json!({"Settle": asked}))
}

/// Holds that skiff's end refuses `twice`, one ask said as the asks
/// numbered 1 and 2 by an end no key proved, in `why` each, asks its
/// node nothing, and says once in its log that kestrel asked `what`
/// and was refused.
async fn an_end_no_key_proved_is_refused(twice: &str, what: &str, why: &str) {
    let before = crate::lines::said().len();
    let (answers, node_asked) = settling_asked_of_skiff(Carrier::Unkeyed, twice, &[1, 2]).await;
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
        "kestrel asked that {what} here, refused: {why}; said once a reason while this link \
         stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// Only the node of the machine a session left reads the carries it
// kept, so the session's node asks it over their link, and the end
// hands the ask to its node with the machine its link proved as who
// asks, whatever the frame says, for an end something proved to be
// the machine it says and for no other: trees here are let go for
// no end that only says a name.
#[tokio::test]
async fn an_ask_to_settle_is_handed_to_its_node_naming_the_end_something_proved_alone() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let ends = [
        (Carrier::Sibling, "tern"),
        (Carrier::Maker, "kestrel"),
        (Carrier::Line, "kestrel"),
    ];
    for (carrier, from) in ends {
        let whole = asks_of(1, "s-harbour", None);
        let (answers, node_asked) = settling_asked_of_skiff(carrier, &whole, &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            node_asked,
            [json!({"SettleAsked": {"session": "s-harbour", "from": from}})],
            "{carrier:?}: its node is asked of the session the frame names and of no \
             tree, and told the machine its link proved"
        );
        let one = asks_of(1, "s-harbour", Some("/trees/harbour"));
        let (_, node_asked) = settling_asked_of_skiff(carrier, &one, &[1]).await;
        assert_eq!(
            node_asked,
            [json!({"SettleAsked": {
                "session": "s-harbour", "tree": "/trees/harbour", "from": from,
            }})],
            "{carrier:?}: and of the one tree where the frame names one"
        );
    }
    let twice = format!(
        "{}{}",
        asks_of(1, "s-harbour", None),
        asks_of(2, "s-harbour", None)
    );
    let why = "skiff lets a carry's trees go as asked only over a link something proved the \
               other end of, which this one isn't";
    an_end_no_key_proved_is_refused(&twice, "a carry's trees be let go", why).await;
}

// The machine a proved end names as the one asking is the one its
// link proved, never a word of the frame: an end that says another
// machine asks is heard as itself.
#[tokio::test]
async fn an_ask_to_settle_names_its_asker_by_its_link_whatever_the_frame_says() {
    let asked = format!(
        "{}\n",
        json!({"Settle": {"ask": 1, "session": "s-harbour", "from": "heron"}})
    );
    let (_, node_asked) = settling_asked_of_skiff(Carrier::Maker, &asked, &[1]).await;
    assert_eq!(
        node_asked,
        [json!({"SettleAsked": {"session": "s-harbour", "from": "kestrel"}})],
        "its node is told the machine the link proved, kestrel"
    );
}

// The other end chooses what it names, and the node hands a program
// what it is handed. A session is named in 128 bytes at the most
// and a tree by its whole path in 4096, so an ask that names none,
// more, or a tree by no whole path is refused at this end in one
// fixed line, its node asked nothing, and the log says so once
// while the link stands.
#[tokio::test]
async fn an_ask_to_settle_that_names_past_its_bounds_is_refused_at_the_end() {
    let long_tree = format!("/{}", "t".repeat(4096));
    let asked = [
        asks_of(1, "", None),
        asks_of(2, &"s".repeat(129), None),
        asks_of(3, "s-harbour", Some("trees/harbour")),
        asks_of(4, "s-harbour", Some("--force")),
        asks_of(5, "s-harbour", Some(&long_tree)),
    ]
    .concat();
    let before = crate::lines::said().len();
    let asks = [1, 2, 3, 4, 5];
    let (answers, node_asked) = settling_asked_of_skiff(Carrier::Maker, &asked, &asks).await;
    let why = "skiff takes no ask to settle that names no session or one past 128 bytes, or \
               a tree by no whole path or one past 4096";
    let refused = json!({"Err": why});
    assert_eq!(answers, vec![refused; 5], "each is refused in the one line");
    assert_eq!(
        node_asked,
        [Value::Null; 0],
        "and its node is asked nothing"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once for the five: {said:?}");
    // At the bound each is handed on as it was.
    let whole_tree = format!("/{}", "t".repeat(4095));
    let asked = format!(
        "{}{}",
        asks_of(1, &"s".repeat(128), None),
        asks_of(2, "s-harbour", Some(&whole_tree))
    );
    let (_, node_asked) = settling_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    assert_eq!(node_asked.len(), 2, "one that names no more is handed on");
}
