//! Cases of a pick for a session this machine only hears of
//! (wants/relayed.rs): which road it takes to the node, and what the
//! daemon makes of each of the node's three answers. In a file of
//! their own since `main_pressed_tests.rs` is near its length.

use super::*;

/// What another machine's node says of a pick it turns back.
const TURNED_BACK: &str = "this changed since you saw it, and ABCDEF no longer asks what this \
    pick answers: pick again from what it shows now";

/// What the node says of a pick it handed nowhere.
const OUT: &str = "kestrel is out of reach, so ABCDEF can't be told now";

/// What the daemon answers a pick of what ABCDEF asks, pressed on
/// the launcher, ABCDEF living on kestrel where `afar`: a stand-in
/// node answering the steer with `reply` on whichever road it came
/// by. With it what the node was said, its hello and the ask after it
/// where it opened with one, and each answer the loop was told to
/// keep.
fn picked(name: &str, afar: bool, reply: &Value) -> (Value, String, Vec<(String, Value)>) {
    let folder = std::env::temp_dir().join(format!("agents-relayed-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let reply = reply.to_string();
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the pick asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        // None where the case itself ended the wait, asked by nobody.
        let Some(Ok(first)) = asks.next() else {
            return String::new();
        };
        let ask = first.contains("hello").then(|| asks.next()).flatten();
        let asked = match ask {
            Some(Ok(ask)) => format!("{first}\n{ask}"),
            _ => first,
        };
        writeln!(answering, "{reply}").expect("the steer answered");
        asked
    });
    let mut want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which", "raised": 3, "own": false,
            "choices": [{"value": "this"}]}});
    if afar {
        want["relayedFrom"] = json!("kestrel");
    }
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
    let pick = json!({"ask": "answer", "address": "ABCDEF", "want": "which", "value": "this",
        "raised": 3, "keyed": true});
    let said = own(&pick, Some("launcher")).unwrap_or(Value::Null);
    // A daemon that asked the node nothing would leave the stand-in
    // waiting for good: this ends its wait.
    drop(UnixStream::connect(&at_node));
    let first = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    let kept = heard
        .try_iter()
        .filter_map(|said| match said {
            Heard::KeptAnswer(address, answer, _) => Some((address, answer)),
            _ => None,
        })
        .collect();
    (said, first, kept)
}

/// The interface's answer to a steer under `code`, in `words`.
fn refused(code: &str, words: &str) -> Value {
    json!({"id": 2, "error": {"code": code, "message": words}})
}

/// A pick for a session this machine only hears of goes by the
/// node's interface, whatever surface pressed it: only there does
/// the node say a pick handed nowhere apart from one another node
/// turned back. It names that surface on the interface's ask, since
/// the node that told of the session passes on no pick that bears
/// none. A pick for a session linked from here, pressed on
/// the launcher, goes by the node's own socket as before, naming its
/// surface.
#[test]
fn a_pick_for_a_row_from_another_machine_goes_by_the_nodes_interface() {
    let took = json!({"id": 2, "steered": {"machine": "kestrel"}});
    let (said, first, kept) = picked("road", true, &took);
    assert!(
        first.contains("hello"),
        "a pick for a row from another machine went by the node's own socket, where a \
         refusal has no code: {first}"
    );
    let ask: Value = first
        .lines()
        .nth(1)
        .and_then(|ask| serde_json::from_str(ask).ok())
        .unwrap_or(Value::Null);
    assert_eq!(
        (&ask["ask"], &ask["surface"], &ask["steer"]["value"]),
        (&json!("steer"), &json!("launcher"), &json!("this")),
        "the interface's ask for it doesn't name the surface that pressed it: {first}"
    );
    assert_eq!(
        (said, kept.len()),
        (json!({"steered": {"machine": "kestrel"}}), 0),
        "a pick the node took wasn't answered as steered, or was kept"
    );
    let own = json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}});
    let (_, first, _) = picked("road-here", false, &own);
    assert!(
        first.contains("\"Steer\"") && first.contains("launcher"),
        "a pick for a session linked from here no longer names its surface: {first}"
    );
}

/// Another machine's node turns a pick back in one line that says
/// where he answers instead: it is said to him as it came, under the
/// node's code, and kept nowhere, his row standing. Kept as a refusal
/// for reach is, he was told «kept» of a pick that was going nowhere,
/// for the six minutes the keep gives a session in reach.
#[test]
fn a_pick_another_machines_node_turns_back_is_said_to_him_and_kept_nowhere() {
    let (said, _, kept) = picked("refused", true, &refused("refused", TURNED_BACK));
    assert_eq!(
        (said, kept),
        (
            json!({"error": {"code": "refused", "message": TURNED_BACK}}),
            Vec::new()
        ),
        "a pick another machine's node turned back wasn't said to him in that node's \
         words, or was kept"
    );
}

/// A pick the node handed nowhere, its session's machine out of
/// reach by whichever link, is kept for its row and handed again, as
/// an answer for a session linked from here is: nothing of it was
/// written anywhere, and he is refused nothing.
#[test]
fn a_pick_the_node_handed_nowhere_is_kept_for_its_row() {
    let (said, _, kept) = picked("unreached", true, &refused("unreached", OUT));
    assert_eq!(
        (said, kept),
        (
            json!({"kept": "ABCDEF"}),
            vec![(
                "ABCDEF".to_owned(),
                json!({"want": "which", "value": "this", "raised": 3, "unreached": OUT})
            )]
        ),
        "a pick the node handed nowhere wasn't kept for its row, with the node's why"
    );
}

/// What the daemon answers a talk of words for the session at
/// `address`, the routes holding ABCDEF as living on kestrel and
/// SKIFFS as linked from here, and what the stand-in node was asked,
/// nothing where the daemon asked it nothing.
fn talked(name: &str, address: &str) -> (Value, String) {
    let folder =
        std::env::temp_dir().join(format!("agents-far-talk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the wait is ended by the case");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let Some(Ok(first)) = asks.next() else {
            return String::new();
        };
        let ask = first.contains("hello").then(|| asks.next()).flatten();
        let took = json!({"id": 2, "steered": {"machine": "skiff"}});
        writeln!(answering, "{took}").expect("the steer answered");
        ask.and_then(Result::ok).unwrap_or(first)
    });
    let sessions = [
        json!({"standing": "running", "machine": "kestrel", "presence": {
            "addresses": ["ABCDEF"], "relayedFrom": "kestrel"}}),
        json!({"standing": "running", "presence": {"addresses": ["SKIFFS"]}}),
    ];
    let routes = Routes::default();
    routes.hold(
        sessions.iter().map(agents::session::Session),
        [].iter(),
        [].iter(),
    );
    let (told, _heard) = mpsc::channel();
    let own = own(
        told,
        Some(at_node.clone()),
        routes,
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let talk = json!({"ask": "talk", "address": address, "text": "take the ebb"});
    let said = own(&talk, None).unwrap_or(Value::Null);
    drop(UnixStream::connect(&at_node));
    let asked = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    (said, asked)
}

/// Words for a session this machine only hears of are refused by the
/// daemon itself, before the node is asked, in the one line that says
/// where they are said: the shell lays them back where they were
/// typed on that code. Handed the node, they were refused there in
/// words naming no field, after the shell had let them go. Words for
/// a session linked from here go to the node as they did.
#[test]
fn words_for_a_session_only_heard_of_are_refused_before_the_node_is_asked() {
    let (said, asked) = talked("afar", "abcdef");
    assert_eq!(
        (said, asked.as_str()),
        (
            json!({"error": {"code": "refused", "message":
                "abcdef lives on kestrel, and only the choices it shows can be picked from \
                 here: say this on kestrel"}}),
            ""
        ),
        "words for a session on another machine weren't refused in the line that says \
         where they are said, or the node was asked"
    );
    let (said, asked) = talked("linked", "SKIFFS");
    assert!(
        said.get("error").is_none() && asked.contains("take the ebb"),
        "words for a session linked from here no longer reach the node: {said} {asked}"
    );
    assert_eq!(
        wants::relayed::kept_back("ABC\nDEF", "kestrel"),
        "agents: words of the person's for a session on another machine, ABC DEF on \
         kestrel: sent nowhere, refused and said",
        "the journal's line names the session and its machine, on one line, and no word typed"
    );
}
