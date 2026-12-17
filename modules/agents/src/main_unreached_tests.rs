//! Cases of an answer the node refuses to hand its session: kept and
//! owed, never handed back to the person as a refusal (unreached.rs).
//! In a file of their own since `main_pressed_tests.rs` is near its
//! length.

use super::*;

/// What the node said of a machine it lost, as its `steered_to` words
/// it.
const OUT: &str = "skiff is out of reach, so ABCDEF can't be told now";

/// What the daemon answers an answer to what ABCDEF asks, its session
/// heard, asked on `surface`, a stand-in node answering the steer
/// with `reply`, or hanging up where that is empty; with each answer
/// the loop was told to keep.
fn answered(
    name: &str,
    surface: Option<&'static str>,
    reply: String,
) -> (Value, Vec<(String, Value)>) {
    let folder =
        std::env::temp_dir().join(format!("agents-unreached-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the answer asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        // The interface's road says hello before its steer; the node's
        // own socket is said the steer alone.
        // None where the case itself ended the wait, asked by nobody.
        let Some(Ok(first)) = asks.next() else {
            return;
        };
        if first.contains("hello") {
            let _ = asks.next();
        }
        if !reply.is_empty() {
            writeln!(answering, "{reply}").expect("the steer answered");
        }
    });
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which"}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let (told, heard) = mpsc::channel();
    let own = own(
        told,
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), wanted),
        folder.join("feedback"),
    );
    let answer = json!({"ask": "answer", "address": "ABCDEF", "value": "this", "keyed": true});
    let said = own(&answer, surface).unwrap_or(Value::Null);
    // A daemon that asked the node nothing would leave the stand-in
    // waiting for good: this ends its wait, so the case fails on what
    // was answered and never hangs.
    drop(UnixStream::connect(&at_node));
    standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    let kept = heard
        .try_iter()
        .filter_map(|said| match said {
            Heard::KeptAnswer(address, answer, _) => Some((address, answer)),
            _ => None,
        })
        .collect();
    (said, kept)
}

/// A row read heard, its machine out of reach at the press: the node
/// refuses to hand his answer on, and the daemon keeps it and answers
/// `kept`, by the launcher's road and by the interface's alike, the
/// interface saying a machine out of reach under a code of its own
/// (`unreached`) and a node from before that code under `refused`. He
/// is refused nothing, and the loop is told the answer once, with why
/// the node wouldn't take it. An answer pressed in the seconds before
/// the daemon had the node's word that a machine went was refused him
/// and kept nowhere, its row standing on his list.
#[test]
fn an_answer_the_node_wont_hand_on_is_kept_and_refuses_him_nothing() {
    let by_interface =
        |code: &str| json!({"id": 2, "error": {"code": code, "message": OUT}}).to_string();
    for (road, surface, reply) in [
        ("pressed", Some("launcher"), json!({"Err": OUT}).to_string()),
        ("asked", None, by_interface("refused")),
        ("asked-unreached", None, by_interface("unreached")),
    ] {
        let (said, kept) = answered(road, surface, reply);
        assert_eq!(
            said,
            json!({"kept": "ABCDEF"}),
            "{road}: an answer the node wouldn't hand on wasn't answered as kept"
        );
        assert_eq!(
            kept,
            vec![(
                "ABCDEF".to_owned(),
                json!({"want": "which", "value": "this", "unreached": OUT})
            )],
            "{road}: the loop wasn't told his answer to keep, once, with the node's why"
        );
    }
}

/// What is wrong with a steer stays a refusal, said as the node said
/// it, and one the node never answered stays one that may have gone:
/// neither is kept, since neither says its session can't be told now.
#[test]
fn a_steer_refused_for_what_it_says_or_never_answered_is_kept_nowhere() {
    let unread = json!({"id": 2, "error": {"code": "not-a-steer",
        "message": "a steer names its act"}});
    let (said, kept) = answered("unread", None, unread.to_string());
    assert_eq!(
        (
            &said["error"]["code"],
            &said["error"]["message"],
            kept.len()
        ),
        (&json!("not-a-steer"), &json!("a steer names its act"), 0),
        "a steer the node couldn't read wasn't refused in the node's words, or was kept"
    );
    let (said, kept) = answered("silent", Some("launcher"), String::new());
    assert_eq!(
        (&said["error"]["code"], kept.len()),
        (&json!("unanswered"), 0),
        "an answer the node never answered wasn't said unanswered, or was kept"
    );
}

/// The answer told to be kept bears the raising it was pressed on:
/// the count the press named, else the one its ask stood at as the
/// steer was made, though that steer went naming none. Without
/// it the keep held the answer for the ask at whatever raising it
/// stood by the time the loop laid it (a council on the kept answer,
/// 2026-12-17).
#[test]
fn an_answer_told_to_be_kept_bears_the_raising_it_was_pressed_on() {
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which", "raised": 3}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let pressed = |raised: Value| {
        let answer = json!({"ask": "answer", "address": "ABCDEF", "want": "which",
            "value": "this", "raised": raised});
        wanted.answer_told(&answer, 0)
    };
    let kept = Some((
        "ABCDEF".to_owned(),
        json!({"want": "which", "value": "this", "raised": 3}),
    ));
    assert_eq!(
        (pressed(json!(3)), pressed(Value::Null)),
        (kept.clone(), kept),
        "an answer told to be kept, as (one naming its raising, one naming none), doesn't \
         bear the raising its ask stood at as it went to the node"
    );
}

/// His own words to a line that lists no choice name the count that
/// line says for them (`ownRaised`, `own_words::offered`), and the keep
/// holds an answer by its ask's `raised`, which such a line doesn't
/// say. So told to be kept they bear no raising, whatever count they
/// named, and are kept as they were before they named one. Bearing
/// it, every such answer read as pressed on another raising than its
/// ask stands at and was let go, his words turned back for a count
/// (kept/unreached.rs's `laid`; VV0WMB's ruling, 2026-12-17).
#[test]
fn his_words_told_to_be_kept_bear_no_raising_the_keep_cant_read() {
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which", "choices": [], "own": true, "ownRaised": 3}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let typed = |raised: Value| {
        let answer = json!({"ask": "answer", "address": "ABCDEF", "want": "which",
            "other": "the blue key", "raised": raised});
        wanted.answer_told(&answer, 0)
    };
    let kept = Some((
        "ABCDEF".to_owned(),
        json!({"want": "which", "other": "the blue key"}),
    ));
    assert_eq!(
        [typed(json!(3)), typed(json!(2)), typed(Value::Null)],
        [kept.clone(), kept.clone(), kept],
        "his words told to be kept, as (naming the count their line says, an earlier one, \
         none), bear a raising the keep holds no ask by"
    );
}
