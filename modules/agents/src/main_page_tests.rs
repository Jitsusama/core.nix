//! Cases of words that say they are a page's: what the daemon's socket
//! asks the node of them whoever sent them, and how an answer of the
//! person's kept for a session nothing hears is handed that session
//! later. Beside `main_pressed_tests.rs`, which is near its length.

use super::*;

/// No shell and no sites' server, as a stand-in says a connection is.
const BY_NEITHER: (Option<Proof>, Proof) =
    (Some(|_| Err(agents::asker::REFUSED.to_string())), |_| {
        Err(agents::asker::NOT_THE_SITES.to_string())
    });

/// A talk that says it is a page's, on the daemon's own socket from a
/// connection that is neither the shell's nor the sites' server's, is
/// asked of the node as its socket says a steer, naming the page: the
/// word only takes away what the words may do, so its sender's own say
/// is enough. The same talk saying no such thing goes through the
/// node's interface, naming no surface, as it did.
#[test]
fn the_daemons_socket_says_a_page_pressed_words_that_say_so_whoever_sent_them() {
    let asked_of_the_node = |name: &str, page: Option<bool>| {
        let Stood {
            folder,
            node,
            socket,
            ..
        } = stood(name, BY_NEITHER.0);
        let standing_in = thread::spawn(move || either_asked(&node));
        let mut talk = json!({"id": 2, "ask": "talk", "address": "ABCDEF", "text": "his words"});
        if let Some(page) = page {
            talk["page"] = json!(page);
        }
        let _ = asked_alone(&socket, &talk);
        let (first, _) = standing_in.join().expect("the node stood in");
        let _ = std::fs::remove_dir_all(&folder);
        first
    };
    let said = asked_of_the_node("page-said", Some(true));
    let ask: Value = serde_json::from_str(&said).unwrap_or(Value::Null);
    let steer = &ask["Steer"];
    assert_eq!(
        (
            &steer["address"],
            &steer["surface"],
            &steer["steer"]["text"]
        ),
        (&json!("ABCDEF"), &json!("page"), &json!("his words")),
        "the node wasn't asked a steer of words that say a page pressed them: {said}"
    );
    assert_eq!(
        (steer["steer"].get("page"), steer["steer"].get("surface")),
        (None, None),
        "the words say a page or a surface to their session: {said}"
    );
    for (name, page) in [("page-unsaid", None), ("page-denied", Some(false))] {
        let first = asked_of_the_node(name, page);
        assert!(
            first.contains(r#""hello""#),
            "a talk saying {page:?} of a page, from a program nothing proved, didn't go \
             through the interface, unmarked: {first}"
        );
    }
}

/// An answer a key of the person's gave in a portal, as a stand-in says
/// its connection is one, is asked of the node as its socket says a
/// steer, naming the portal, and says back the surface the node laid.
/// The same answer from a connection nothing proves a portal's goes
/// through the node's interface, naming no surface, as it did; and no
/// other press a portal says a key made names one.
#[test]
fn the_daemons_socket_says_a_portal_pressed_the_answer_its_key_gave_and_no_other_press() {
    let asked_of_the_node = |name: &str, portal: Proof, ask: &str| {
        let want = json!({"kind": wants::KIND, "address": "ABCDEF",
            "answers": {"want": "which"}});
        let wanted = Wants::default();
        let _ = wanted.hold([&want].into_iter(), 0);
        let by = (BY_NEITHER.0, BY_NEITHER.1, portal);
        let Stood {
            folder,
            node,
            socket,
            ..
        } = stood_by(name, by, wanted);
        let standing_in = thread::spawn(move || either_asked(&node));
        let press = json!({"id": 2, "ask": ask, "address": "ABCDEF", "want": "which",
            "value": "this", "keyed": true});
        let answer = asked_alone(&socket, &press);
        let (first, _) = standing_in.join().expect("the node stood in");
        let _ = std::fs::remove_dir_all(&folder);
        (serde_json::from_str(&first).unwrap_or(Value::Null), answer)
    };
    let (ask, answer): (Value, Value) = asked_of_the_node("portal-keyed", |_| Ok(()), "answer");
    assert_eq!(
        (&ask["Steer"]["address"], &ask["Steer"]["surface"]),
        (&json!("ABCDEF"), &json!("portal")),
        "a portal's keyed answer names its surface to the node: {ask}"
    );
    assert_eq!(
        ask["Steer"]["steer"]["act"], "answer",
        "as an answer: {ask}"
    );
    assert_eq!(
        answer["steered"]["machine"], "here",
        "and the portal is answered that it was steered: {answer}"
    );
    let unproved: Proof = |_| Err(agents::asker::UNPROVED.to_string());
    for (name, portal, press) in [
        ("portal-unproved", unproved, "answer"),
        ("portal-paused", |_| Ok(()), "pause"),
    ] {
        let (first, answer) = asked_of_the_node(name, portal, press);
        assert!(
            first["ask"] == "hello" && first.get("Steer").is_none(),
            "a keyed {press} went to the node's socket as a surface's: {first}"
        );
        assert_eq!(
            answer["steered"],
            json!({"machine": "here"}),
            "steered naming no surface, and refused nothing: {answer}"
        );
    }
}

/// An answer in the person's own words that says it is a page's, to a
/// session nothing hears, is kept with the page beside it and answered
/// so, whoever sent it; one that says no such thing is kept bare.
#[test]
fn the_daemons_socket_keeps_the_page_beside_an_answer_that_says_so() {
    let want = json!({"kind": wants::KIND, "address": "ABCDEF", "unheard": true,
        "answers": {"want": "which"}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let Stood {
        folder,
        socket,
        heard,
        ..
    } = stood_with("page-said-kept", BY_NEITHER, wanted);
    let mut answers = Vec::new();
    for page in [Some(true), None] {
        let mut ask = json!({"id": 2, "ask": "answer", "address": "ABCDEF", "want": "which",
            "other": "the blue key"});
        if let Some(page) = page {
            ask["page"] = json!(page);
        }
        let said = asked_alone(&socket, &ask);
        let kept: Vec<Value> = heard
            .try_iter()
            .filter_map(|told| match told {
                Heard::KeptAnswer(_, answer, _) => Some(answer),
                _ => None,
            })
            .collect();
        answers.push((said["kept"].clone(), said.get("surface").cloned(), kept));
    }
    let _ = std::fs::remove_dir_all(&folder);
    let words = json!({"want": "which", "other": "the blue key"});
    let mut paged = words.clone();
    paged["surface"] = json!("page");
    assert_eq!(
        answers,
        [
            (json!("ABCDEF"), Some(json!("page")), vec![paged]),
            (json!("ABCDEF"), None, vec![words]),
        ],
        "an answer that says it is a page's wasn't kept and answered with the page beside \
         it, or one that doesn't was"
    );
}

/// What the node is first asked as the daemon hands a session the
/// person's `answer` to it, kept while it was unheard, once it says
/// its ask again.
fn handed(name: &str, answer: &Value) -> String {
    const NOON: i64 = 1_797_336_000_000;
    let asked = json!({
        "key": "want:agents:SKIFF",
        "kind": wants::KIND,
        "address": "SKIFF",
        "wants": "question",
        "since": "2026-12-15T12:00:00.000Z",
        "sum": "aa",
        "known": "SKIFF question@2026-12-15T12:00:00.000Z raised:1",
        "rings": true,
        "answers": {"want": "which", "raised": 1,
            "choices": [{"value": "yes", "label": "Yes"}], "own": true},
        "also": [],
    });
    let unheard = |_: &str| wants::kept::Heard::Unheard;
    let mut kept = wants::kept::Kept::default();
    let _ = kept.heard(std::slice::from_ref(&asked), unheard, NOON);
    let _ = kept.heard(&[], unheard, NOON + 1);
    assert!(
        kept.answered("SKIFF", answer, NOON + 2),
        "his answer to an unheard session wasn't kept: {answer}"
    );
    let _ = kept.heard(&[], unheard, NOON + 4);
    let _ = kept.heard(std::slice::from_ref(&asked), unheard, NOON + 5);
    let inputs = Inputs {
        kept_wants: kept,
        ..Inputs::default()
    };
    let folder = std::env::temp_dir().join(format!("agents-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let standing_in = thread::spawn(move || either_asked(&node));
    let (to, gave) = mpsc::channel();
    give_kept(&inputs, Some(&at_node), &to, NOON + 5);
    let (first, _) = standing_in.join().expect("the node stood in");
    let went = gave.recv_timeout(std::time::Duration::from_secs(10));
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        matches!(went, Ok(Heard::WantGiven(..))),
        "the loop wasn't told how handing the node his answer went"
    );
    first
}

/// An answer kept with the page it was pressed on beside it is handed
/// its session later as the node's socket says a steer, naming the
/// page, so what reads the line there still reads a page's words; one
/// kept bare is handed through the node's interface, naming none, as
/// every kept answer was.
#[test]
fn a_pages_answer_kept_is_handed_its_session_later_as_a_pages() {
    let words = json!({"want": "which", "other": "the blue key"});
    let mut paged = words.clone();
    paged["surface"] = json!("page");
    let first = handed("page-handed", &paged);
    let ask: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
    assert_eq!(
        (&ask["Steer"]["address"], &ask["Steer"]["surface"]),
        (&json!("SKIFF"), &json!("page")),
        "a page's answer kept wasn't handed the node as a page pressed it: {first}"
    );
    assert_eq!(
        ask["Steer"]["steer"].get("surface"),
        None,
        "the answer says a surface to its session: {first}"
    );
    let bare = handed("bare-handed", &words);
    assert!(
        bare.contains(r#""hello""#),
        "an answer kept with no surface beside it didn't go through the interface, \
         unmarked: {bare}"
    );
}
