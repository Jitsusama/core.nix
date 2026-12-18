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

/// The carry of HARBOR's session, with one tree, as an ask whether
/// it would land says it.
fn carry_of_harbour() -> Value {
    json!({"session": "s-harbour", "quest": "QEST-20261115-HARBOR", "trees": [{
        "path": "~/w/harbour", "origin": "git@forge.example:quay/harbour.git",
        "branch": "harbour", "head": "0123456789abcdef0123456789abcdef01234567",
    }]})
}

/// The line that asks, as the ask numbered `ask`, whether the carry
/// `of` says would land.
fn asks_whether(ask: u64, of: &Value) -> String {
    let mut asked = of.clone();
    asked["ask"] = json!(ask);
    format!("{}\n", json!({ "Lands": asked }))
}

/// What skiff's node is asked of `of`, for the machine `from`.
fn lands_asked(of: &Value, from: &str) -> Value {
    let mut asked = of.clone();
    asked["from"] = json!(from);
    json!({ "LandsAsked": asked })
}

// A carry is refused where it lands, by what stands there, and only
// that machine reads its own trees. So the node of the machine a
// session runs on asks, before the session quits, the node of the
// one its carry is bound for, and the end hands the ask to its node
// with the machine its link proved as who asks, whatever the frame
// says, for an end something proved and for no other: a machine
// learns of trees here only where it is the one it says.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_is_handed_to_its_node_naming_the_end_proved() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let of = carry_of_harbour();
    let ends = [
        (Carrier::Sibling, "tern"),
        (Carrier::Maker, "kestrel"),
        (Carrier::Line, "kestrel"),
    ];
    for (carrier, from) in ends {
        let (answers, node_asked) =
            settling_asked_of_skiff(carrier, &asks_whether(1, &of), &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            node_asked,
            [lands_asked(&of, from)],
            "{carrier:?}: its node is asked of the carry as the frame said it, and told \
             the machine its link proved"
        );
    }
    let mut fenced = of.clone();
    fenced["fence"] = json!("fence");
    fenced["from"] = json!("heron");
    let (_, node_asked) =
        settling_asked_of_skiff(Carrier::Maker, &asks_whether(1, &fenced), &[1]).await;
    assert_eq!(
        node_asked,
        [lands_asked(&fenced, "kestrel")],
        "the fence crosses as it was said, and a machine the frame says asks is heard as \
         the one the link proved"
    );
    let before = crate::lines::said().len();
    let twice = format!("{}{}", asks_whether(1, &of), asks_whether(2, &of));
    let (answers, node_asked) = settling_asked_of_skiff(Carrier::Unkeyed, &twice, &[1, 2]).await;
    let why = "skiff can't say whether this carry would land: it answers only over a link \
               something proved the other end of, which this one isn't";
    let refused = json!({ "Err": why });
    assert_eq!(
        answers,
        [refused.clone(), refused],
        "an end no key proved is told skiff can't say"
    );
    assert!(
        node_asked.is_empty(),
        "and its node is asked nothing: {node_asked:?}"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    let line = format!(
        "kestrel asked whether a carry would land here, and wasn't answered: {why}; said \
         once a reason while this link stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who wasn't answered, and why, once for the two"
    );
}

// The other end chooses each word, and the node hands a program
// what it is handed. So an ask that names more than its bounds is
// answered at this end in one fixed line, its node asked nothing,
// and the log says so once while the link stands.
#[tokio::test]
async fn an_ask_whether_a_carry_would_land_that_names_past_its_bounds_stops_at_the_end() {
    let with = |key: &str, value: Value| {
        let mut asked = carry_of_harbour();
        asked[key] = value;
        asked
    };
    let tree = |key: &str, value: Value| {
        let mut asked = carry_of_harbour();
        asked["trees"][0][key] = value;
        asked
    };
    let asked = [
        asks_whether(1, &with("session", json!(""))),
        asks_whether(2, &with("quest", json!("Q".repeat(129)))),
        asks_whether(3, &tree("path", json!("/etc/harbour"))),
        asks_whether(4, &tree("origin", json!("--upload-pack=sh"))),
        asks_whether(5, &tree("head", json!("abc"))),
    ]
    .concat();
    let before = crate::lines::said().len();
    let asks = [1, 2, 3, 4, 5];
    let (answers, node_asked) = settling_asked_of_skiff(Carrier::Maker, &asked, &asks).await;
    let why = "skiff can't say whether this carry would land: the ask names no session or \
               hypha, or names more than its bounds";
    let refused = json!({ "Err": why });
    assert_eq!(answers, vec![refused; 5], "each is answered the one line");
    assert_eq!(
        node_asked,
        [Value::Null; 0],
        "and its node is asked nothing"
    );
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once for the five: {said:?}");
    // At its bounds it is handed on as it was.
    let most = with("session", json!("s".repeat(128)));
    let (_, node_asked) =
        settling_asked_of_skiff(Carrier::Maker, &asks_whether(1, &most), &[1]).await;
    assert_eq!(
        node_asked,
        [lands_asked(&most, "kestrel")],
        "one that names no more is handed on"
    );
}
