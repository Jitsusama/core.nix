//! Cases of sprout.rs: what the launcher's ask is made into for the node,
//! what its answer is made into for the launcher, and how a node that
//! reads no surface is asked again.

use std::os::unix::net::UnixListener;
use std::thread;

use super::*;

mod made_as;
mod typed;

/// The surfaces a sprout is asked from, as asker.rs proves them.
const LAUNCHER: &str = "launcher";
const PORTAL: &str = "portal";

fn ask(more: &Value) -> Value {
    let mut said = json!({"ask": ASK, "text": "  https://github.com/o/r/issues/7  "});
    if let (Some(said), Some(more)) = (said.as_object_mut(), more.as_object()) {
        said.extend(more.clone());
    }
    said
}

#[test]
fn what_joel_said_is_the_sprout_the_node_takes() {
    assert_eq!(
        request_of(&ask(&json!({}))),
        Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
        "the words as one, trimmed, with no folder, no cwd"
    );
    assert_eq!(
        request_of(&ask(&json!({"folder": "/home/j/src/r",
            "from": "P9R1KI", "cwd": "/home/j/elsewhere"}))),
        Ok(
            json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
            "folder": "/home/j/src/r"}})
        ),
        "a folder goes as said; a cell and a cwd never do"
    );
    assert_eq!(
        request_of(&ask(&json!({"folder": "/home/j/src/r", "on": "skiff"}))),
        Ok(
            json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
            "folder": "/home/j/src/r", "on": "skiff"}})
        ),
        "a machine named goes as said"
    );
    for place in ["core.nix", "//shoals/reef"] {
        assert_eq!(
            request_of(&ask(&json!({"folder": place, "needs": ["cloud"]}))),
            Ok(
                json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
                "folder": place, "needs": ["cloud"]}})
            ),
            "work for the cloud names its place by name: {place}"
        );
    }
    assert_eq!(
        request_of(&ask(&json!({"needs": []}))),
        Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
        "no needs are none"
    );
    assert_eq!(
        request_of(&ask(&json!({"folder": ""}))),
        Ok(json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"]}})),
        "an empty one is none"
    );
}

#[test]
fn only_work_for_elsewhere_waits_for_a_machine_made() {
    let request = |more: &Value| request_of(&ask(more)).expect("a sprout");
    assert!(
        !elsewhere(&request(&json!({"folder": "/home/j/src/r"}))),
        "here"
    );
    assert!(
        elsewhere(&request(&json!({"on": "skiff"}))),
        "on a machine named"
    );
    assert!(
        elsewhere(&request(&json!({"needs": ["cloud"]}))),
        "in the cloud"
    );
}

#[test]
fn a_sprout_of_nothing_or_nowhere_asks_nothing() {
    for (said, why) in [
        (json!({"ask": ASK, "text": "  "}), "no words"),
        (json!({"ask": ASK}), "no text"),
        (json!({"ask": ASK, "text": 7}), "text that isn't words"),
        (
            ask(&json!({"folder": "src/r"})),
            "a folder that isn't a whole path",
        ),
        (ask(&json!({"folder": 7})), "a folder that isn't a path"),
        (
            ask(&json!({"folder": "core.nix"})),
            "a place's name for work started here",
        ),
        (
            ask(&json!({"folder": "src/r", "needs": ["cloud"]})),
            "a place that's neither a whole path nor a name",
        ),
        (
            ask(&json!({"needs": ["gpu"]})),
            "a need the launcher never asks",
        ),
        (ask(&json!({"needs": "cloud"})), "needs that aren't a list"),
        (ask(&json!({"on": "--all"})), "a machine named as a flag"),
        (ask(&json!({"on": "sk iff"})), "a machine of two words"),
        (
            ask(&json!({"folder": "..", "needs": ["cloud"]})),
            "a place named as the folder above",
        ),
    ] {
        assert!(
            request_of(&said).is_err_and(|refused| !refused.is_empty()),
            "{why} asks nothing, and says why"
        );
    }
}

/// A node standing in at a socket named for `name`, which answers
/// each ask it is sent with the next of `replies`, hanging up with
/// no word where that is empty, and gives back the lines it was sent
/// once they are spent.
fn nodes(
    name: &str,
    replies: Vec<&'static str>,
) -> (std::path::PathBuf, thread::JoinHandle<Vec<String>>) {
    let socket =
        std::env::temp_dir().join(format!("agents-sprout-{name}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
    let asked = thread::spawn(move || {
        let sent = replies.into_iter().map(|reply| {
            let (stream, _) = listener.accept().expect("the sprout asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut line = String::new();
            BufReader::new(stream).read_line(&mut line).expect("a line");
            if !reply.is_empty() {
                writeln!(answering, "{reply}").expect("the sprout answered");
            }
            line
        });
        sent.collect()
    });
    (socket, asked)
}

/// A node that answers one ask with `reply` and gives back its line.
fn node(name: &str, reply: &'static str) -> (std::path::PathBuf, thread::JoinHandle<String>) {
    let (socket, asked) = nodes(name, vec![reply]);
    let first = thread::spawn(move || asked.join().expect("the node stood in").remove(0));
    (socket, first)
}

#[test]
fn a_sprout_is_answered_with_where_the_node_started_it() {
    let (socket, asked) = node(
        "started",
        concat!(
            r#"{"Ok": {"Started": {"machine": "osprey", "held": "h1", "#,
            r#""folder": "/home/j/src/r", "attach": ["mycelium", "join", "h1"]}}}"#,
        ),
    );
    let answer = answer(
        &ask(&json!({"folder": "/home/j/src/r"})),
        Ok(LAUNCHER),
        Some(&socket),
    );
    // The answer is held to first, so one that never asked fails here
    // rather than waiting on a node nothing reaches.
    assert_eq!(
        answer,
        json!({"sprouted": {"machine": "osprey", "held": "h1", "folder": "/home/j/src/r",
            "attach": ["mycelium", "join", "h1"]}}),
        "where it started, as the node says"
    );
    let line = asked.join().expect("the node stood in");
    let _ = std::fs::remove_file(&socket);
    let line: Value = serde_json::from_str(&line).expect("one line of JSON");
    assert_eq!(
        line,
        json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
            "folder": "/home/j/src/r", "surface": "launcher"}}),
        "one Sprout line, with no hello, saying the surface the shell is"
    );
}

/// How a node from before the word answers a sprout that says its
/// surface, as serde words a key it doesn't know.
const BEFORE: &str = concat!(
    r#"{"Err": "not a request: unknown field `surface`, "#,
    r#"expected one of `words`, `folder`"}"#,
);

/// A start, as a node answers one.
const STARTED: &str = r#"{"Ok": {"Started": {"machine": "osprey", "held": "h1"}}}"#;

#[test]
fn a_node_from_before_surfaces_is_asked_again_without_one() {
    let (socket, asked) = nodes("before", vec![BEFORE, STARTED]);
    let answer = answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket));
    // Held to first, as above: one that asked once never joins below.
    assert_eq!(
        answer,
        json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
        "the same sprout starts once the word is left out"
    );
    let lines = asked.join().expect("the node stood in");
    let _ = std::fs::remove_file(&socket);
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect();
    let words = json!(["https://github.com/o/r/issues/7"]);
    assert_eq!(
        lines,
        [
            json!({"Sprout": {"words": words, "surface": "launcher"}}),
            json!({"Sprout": {"words": words}})
        ],
        "first with the surface, then the same without it, and nothing more"
    );
}

/// How such a node answers where the line's opening names a secret
/// (mycelium's node/secret.rs): in fixed words that name no key.
const BEFORE_NAMING_A_SECRET: &str = concat!(
    r#"{"Err": "not a request: a line that named a secret's value "#,
    r#"didn't read as one, and is quoted nowhere"}"#,
);

/// A line the node reads with the word or without it no better, as
/// it answers the first ask and then the second.
const NEVER_READ: [&str; 2] = [
    r#"{"Err": "not a request: unknown field `surface`, expected `words`"}"#,
    r#"{"Err": "not a request: unknown field `needs`, expected `words`"}"#,
];

/// Another machine's refusal as the node passes it on, its name ahead.
const QUOTED: &str =
    r#"{"Err": "skiff said: not a request: unknown field `surface`, expected `words`"}"#;

/// What the launcher's plain ask is answered by the node at `socket`,
/// and how often the journal was told its one line.
fn told_of(socket: &Path) -> (Value, usize) {
    let mut told = 0;
    let answer = answered(&ask(&json!({})), Ok(LAUNCHER), Some(socket), &mut |line| {
        assert_eq!(line, UNSURFACED, "the journal's one line");
        told += 1;
    });
    (answer, told)
}

/// The lines the node standing in at `socket` was sent, once it ends.
fn sent(socket: &Path, stood: thread::JoinHandle<Vec<String>>) -> Vec<Value> {
    let lines = stood.join().expect("the node stood in");
    let _ = std::fs::remove_file(socket);
    let read = |line: &String| serde_json::from_str(line).expect("a line of JSON");
    lines.iter().map(read).collect()
}

fn unsprouted(why: &str) -> Value {
    json!({"error": {"code": "unsprouted", "message": why}})
}

#[test]
fn a_node_that_reads_the_sprout_only_without_its_surface_is_told_of_and_asked_so_anew() {
    let started = json!({"sprouted": {"machine": "osprey", "held": "h1"}});
    for (name, before) in [("told", BEFORE), ("secret", BEFORE_NAMING_A_SECRET)] {
        let (socket, stood) = nodes(name, vec![before, STARTED, before, STARTED]);
        let twice = [told_of(&socket), told_of(&socket)];
        assert_eq!(
            twice,
            [(started.clone(), 1), (started.clone(), 1)],
            "{name}: the work starts each time, and the journal is told of each"
        );
        let surfaced: Vec<bool> = sent(&socket, stood)
            .iter()
            .map(|line| line["Sprout"]["surface"] == "launcher")
            .collect();
        assert_eq!(
            surfaced,
            [true, false, true, false],
            "{name}: each start says the word first, whatever the node made of the last"
        );
    }
}

#[test]
fn a_line_the_node_reads_neither_way_is_its_answer_and_told_of_nowhere() {
    let (socket, stood) = nodes("neither", NEVER_READ.to_vec());
    // Held to first: an answer in the first refusal's words asked once,
    // and the stand-in below would wait on an ask that never comes.
    let why = "not a request: unknown field `needs`, expected `words`";
    assert_eq!(
        told_of(&socket),
        (unsprouted(why), 0),
        "the second ask's words, and no line saying it reads no surface, which isn't known"
    );
    let _ = sent(&socket, stood);
}

#[test]
fn what_the_node_makes_of_the_sprout_without_its_surface_is_the_answer() {
    let judged = r#"{"Refused": {"code": "needs_folder", "why": "say where it works"}}"#;
    let mut refused = unsprouted("say where it works");
    refused["error"]["refusal"] = json!("needs_folder");
    refused["error"]["judged"] = json!({"code": "needs_folder", "why": "say where it works"});
    let (socket, stood) = nodes("judged", vec![BEFORE, judged]);
    assert_eq!(
        told_of(&socket),
        (refused, 1),
        "a refusal its judging made: the node read the line, so the journal is told"
    );
    let _ = sent(&socket, stood);
    // The start is there for a third ask that must not come.
    let (socket, stood) = nodes("then-hung", vec![BEFORE, "", STARTED]);
    assert_eq!(
        told_of(&socket),
        (silent(), 0),
        "a hang-up: nothing is known of what the node reads, and it isn't asked again"
    );
    assert!(
        asked(&socket, &json!("the case's own"), PATIENCE).is_ok(),
        "the stand-in answered the case's line"
    );
    assert_eq!(
        sent(&socket, stood).last(),
        Some(&json!("the case's own")),
        "the line after the two asks is the case's"
    );
}

#[test]
fn a_node_that_took_the_sprout_and_hung_up_is_not_asked_again() {
    // The start is there for an ask that must not come: one that did
    // would be answered it, and the answer below would be no silence.
    let (socket, stood) = nodes("hung", vec!["", STARTED]);
    assert_eq!(
        told_of(&socket),
        (silent(), 0),
        "silence is the answer, since the work may have begun"
    );
    // The case's own line ends the stand-in's wait.
    let ended = asked(&socket, &json!("the case's own"), PATIENCE);
    assert!(ended.is_ok(), "the stand-in answered the case's line");
    let lines = sent(&socket, stood);
    assert_eq!(
        (lines.len(), &lines[1]),
        (2, &json!("the case's own")),
        "the sprout was sent once, and the next line is the case's"
    );
}

#[test]
fn an_answer_the_node_made_of_a_sprout_it_read_is_asked_once() {
    let mut judged = unsprouted("say where it works");
    judged["error"]["refusal"] = json!("needs_folder");
    judged["error"]["judged"] = json!({"code": "needs_folder", "why": "say where it works"});
    let quoted = "skiff said: not a request: unknown field `surface`, expected `words`";
    let others = [
        (
            STARTED,
            json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
        ),
        (
            r#"{"Refused": {"code": "needs_folder", "why": "say where it works"}}"#,
            judged,
        ),
        (QUOTED, unsprouted(quoted)),
    ];
    for (at, (reply, wanted)) in others.into_iter().enumerate() {
        let (socket, stood) = nodes(&format!("other-{at}"), vec![reply]);
        // One asked again finds its node gone or silent, and says that
        // in place of the node's answer.
        assert_eq!(
            told_of(&socket),
            (wanted, 0),
            "reply {at} is the answer, and the journal is told nothing"
        );
        assert_eq!(sent(&socket, stood).len(), 1, "reply {at}: asked once");
    }
}

#[test]
fn the_journal_is_told_once_however_often_such_a_node_is_met() {
    let (told, mut said) = (AtomicBool::new(false), 0);
    for _ in 0..3 {
        once(&told, || said += 1);
    }
    assert_eq!(said, 1, "told the first time, and never after");
}

#[test]
fn the_second_ask_waits_what_the_first_left_of_the_whole() {
    let secs = Duration::from_secs;
    assert_eq!(
        [
            left(secs(50), secs(20)),
            left(secs(50), secs(50)),
            left(secs(50), secs(70))
        ],
        [secs(30), LEAST, LEAST],
        "what is left of the wait, and a moment where nothing is"
    );
}

#[test]
fn a_sprout_the_node_refuses_says_the_nodes_words() {
    let (socket, asked) = node(
        "refused",
        r#"{"Err": "/home/j isn't a repository's folder"}"#,
    );
    let answer = answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket));
    assert_eq!(
        answer,
        json!({"error": {"code": "unsprouted",
            "message": "/home/j isn't a repository's folder"}}),
        "the node's own reason"
    );
    let _ = asked.join();
    let _ = std::fs::remove_file(&socket);
}

#[test]
fn a_sprout_the_node_refuses_by_code_says_its_words_and_code() {
    for (name, reply) in [
        (
            "coded",
            r#"{"Refused": {"code": "needs_folder", "why": "say which", "more": 7}}"#,
        ),
        (
            "coded-ok",
            r#"{"Ok": {"Refused": {"code": "needs_folder", "why": "say which", "more": 7}}}"#,
        ),
    ] {
        let (socket, asked) = node(name, reply);
        assert_eq!(
            answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket)),
            json!({"error": {"code": "unsprouted", "message": "say which",
                "refusal": "needs_folder",
                "judged": {"code": "needs_folder", "why": "say which", "more": 7}}}),
            "{name}: the node's words, the code it refused by, and its refusal whole"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }
    for (name, reply, whole) in [
        (
            "odd-code",
            r#"{"Refused": {"code": "Needs Folder", "why": "say which"}}"#,
            json!({"code": "Needs Folder", "why": "say which"}),
        ),
        (
            "no-code",
            r#"{"Refused": {"why": "say which"}}"#,
            json!({"why": "say which"}),
        ),
    ] {
        let (socket, asked) = node(name, reply);
        assert_eq!(
            answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket)),
            json!({"error": {"code": "unsprouted", "message": "say which", "judged": whole}}),
            "{name}: its words and its refusal whole, with no code that isn't one"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }
    let (socket, asked) = node("no-words", r#"{"Refused": {"code": "needs_folder"}}"#);
    let answer = answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket));
    assert!(
        answer["error"]["message"]
            .as_str()
            .is_some_and(|why| why.starts_with("the node's answer couldn't be read")),
        "one with no words is unread: {answer}"
    );
    let _ = asked.join();
    let _ = std::fs::remove_file(&socket);
}

#[test]
fn a_node_that_took_the_ask_and_fell_silent_may_yet_start_it() {
    let socket =
        std::env::temp_dir().join(format!("agents-sprout-silent-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
    let held = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the sprout asks the node");
        // Held open, saying nothing, past the patience below.
        thread::sleep(Duration::from_millis(600));
        drop(stream);
    });
    let request = request_of(&ask(&json!({}))).expect("a sprout");
    let answered = asked(&socket, &request, Duration::from_millis(200));
    assert!(
        matches!(answered, Err(Unanswered::Silent)),
        "a node that took the ask and said nothing is silent, never unreached"
    );
    assert_eq!(
        silent(),
        json!({"error": {"code": "unanswered", "message": SILENT}}),
        "and is said as one that may still start it, coded apart from a refusal"
    );
    assert!(
        SILENT.contains("may still start it"),
        "it says so: {SILENT}"
    );
    let _ = held.join();
    let _ = std::fs::remove_file(&socket);
}

#[test]
fn a_node_gone_before_the_ask_was_written_was_asked_nothing() {
    let (ours, theirs) = UnixStream::pair().expect("two ends of one line");
    drop(theirs);
    let request = request_of(&ask(&json!({}))).expect("a sprout");
    let answered = asked_over(ours, &request, Duration::from_secs(5));
    assert!(
        matches!(answered, Err(Unanswered::Unreached(_))),
        "an ask that couldn't be written reached no node, so nothing may yet start: {}",
        match answered {
            Ok(reply) => format!("it was answered {reply}"),
            Err(Unanswered::Silent) => "it was said as a node fallen silent".to_owned(),
            Err(Unanswered::Unreached(why)) => format!("unreached, {why}"),
        }
    );
}

#[test]
fn a_node_answer_that_isnt_a_sprouts_is_unread() {
    for (name, reply) in [
        ("other", r#"{"Ok": {"Other": 1}}"#),
        ("garbled", "not json"),
    ] {
        let (socket, asked) = node(name, reply);
        let answer = answer(&ask(&json!({})), Ok(LAUNCHER), Some(&socket));
        assert!(
            answer["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node's answer couldn't be read")),
            "{name}: {answer}"
        );
        let _ = asked.join();
        let _ = std::fs::remove_file(&socket);
    }
}

#[test]
fn a_sprout_from_neither_surface_or_with_no_node_isnt_asked() {
    let gone = std::env::temp_dir().join("agents-sprout-no-node.sock");
    let neither = answer(
        &ask(&json!({})),
        Err("what asked is neither".to_owned()),
        Some(&gone),
    );
    assert_eq!(
        neither,
        json!({"error": {"code": "unproved", "message": "what asked is neither"}}),
        "what is neither surface is refused by a code of its own before the node is asked"
    );
    let nowhere = answer(&ask(&json!({"folder": "src"})), Ok(LAUNCHER), Some(&gone));
    assert!(
        nowhere["error"]["message"]
            .as_str()
            .is_some_and(|why| why.contains("whole path")),
        "a sprout it can't send says why: {nowhere}"
    );
    let unreached = answer(&ask(&json!({})), Ok(LAUNCHER), Some(&gone));
    assert!(
        unreached["error"]["message"]
            .as_str()
            .is_some_and(|why| why.starts_with("the node couldn't be reached: ")),
        "a node that isn't there wasn't reached, so nothing started: {unreached}"
    );
    let none = answer(&ask(&json!({})), Ok(LAUNCHER), None);
    assert_eq!(
        none,
        json!({"error": {"code": "no-node",
            "message": "this machine runs no node to start new work on"}}),
        "with no node, nothing could start it, by a code of its own"
    );
    let unproved = answer(&ask(&json!({})), Err("neither".to_owned()), None);
    assert_eq!(
        unproved["error"]["code"],
        json!("no-node"),
        "and that is said first, whoever asked: {unproved}"
    );
}

#[test]
fn a_portals_sprout_says_its_own_surface_whatever_its_line_says() {
    let (socket, asked) = node("portal", STARTED);
    let said = ask(&json!({"surface": "launcher", "Sprout": {"surface": "launcher"}}));
    assert_eq!(
        answer(&said, Ok(PORTAL), Some(&socket)),
        json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
        "a portal's is answered as the launcher's is"
    );
    let line = asked.join().expect("the node stood in");
    let _ = std::fs::remove_file(&socket);
    let line: Value = serde_json::from_str(&line).expect("one line of JSON");
    assert_eq!(
        line,
        json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"], "surface": "portal"}}),
        "the surface is the one proved of what asked, and nothing the ask says of one is sent"
    );
}

#[test]
fn the_shells_sprout_says_which_of_its_doors_asked_and_no_door_of_anothers() {
    // Each door the shell's ask may say, the surface proved of what asked,
    // and the word the node is then sent.
    let doors = [
        (json!("line"), LAUNCHER, "line"),
        (json!("launcher"), LAUNCHER, LAUNCHER),
        (json!("portal"), LAUNCHER, LAUNCHER),
        (json!("command"), LAUNCHER, LAUNCHER),
        (json!(["line"]), LAUNCHER, LAUNCHER),
        (json!("line"), PORTAL, PORTAL),
    ];
    for (nth, (door, proved, sent)) in doors.into_iter().enumerate() {
        let (socket, asked) = node(&format!("door-{nth}"), STARTED);
        let said = ask(&json!({"surface": door}));
        assert_eq!(
            answer(&said, Ok(proved), Some(&socket)),
            json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
            "a start that says {door} is answered as any is"
        );
        let line = asked.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        let line: Value = serde_json::from_str(&line).expect("one line of JSON");
        assert_eq!(
            line["Sprout"]["surface"],
            json!(sent),
            "an ask proved the {proved}'s that says {door} is sent as {sent}'s: only the \
             shell's own doors are its to say"
        );
    }
}

#[test]
fn a_sprout_for_this_nodes_own_realm_is_asked_and_one_for_another_is_not() {
    let (socket, asked) = node("realm", STARTED);
    let own = socket
        .file_stem()
        .and_then(|realm| realm.to_str())
        .expect("the socket's name")
        .to_owned();
    assert_eq!(
        answer(&ask(&json!({"realm": own})), Ok(PORTAL), Some(&socket)),
        json!({"sprouted": {"machine": "osprey", "held": "h1"}}),
        "its own realm, named, is asked as one that names none"
    );
    let line = asked.join().expect("the node stood in");
    let line: Value = serde_json::from_str(&line).expect("one line of JSON");
    assert_eq!(
        line["Sprout"].get("realm"),
        None,
        "and the node is told no realm, which it reads no key for: {line}"
    );
    // Nothing listens at the socket now, so an ask that reached for the
    // node would say it couldn't be reached.
    assert_eq!(
        answer(
            &ask(&json!({"realm": "personal"})),
            Ok(PORTAL),
            Some(&socket)
        ),
        json!({"error": {"code": "other-realm", "message": format!(
            "new work starts here in the realm {own} alone, and the ask named the realm \
             personal, so nothing was started: `mycelium --realm personal sprout` asks that \
             realm's node"
        )}}),
        "another realm's is refused by a code of its own, with the call that asks that realm"
    );
    for odd in [json!("a realm"), json!("-x"), json!(7), json!(["work"])] {
        assert_eq!(
            answer(&ask(&json!({"realm": odd})), Ok(PORTAL), Some(&socket)),
            unsprouted("that realm's name isn't one plain word"),
            "{odd}: a realm that is no plain word is no sprout"
        );
    }
    for none in [json!(null), json!("")] {
        let unreached = answer(&ask(&json!({"realm": none})), Ok(PORTAL), Some(&socket));
        assert!(
            unreached["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node couldn't be reached: ")),
            "{none}: a realm left out or empty names none, so the node is asked: {unreached}"
        );
    }
    let _ = std::fs::remove_file(&socket);
    let unnamed = Path::new("/run/user/1000/mycelium/..sock");
    assert_eq!(
        answer(&ask(&json!({"realm": "work"})), Ok(PORTAL), Some(unnamed))["error"]["message"],
        json!(
            "new work starts here in a realm it can't name alone, and the ask named the realm \
             work, so nothing was started: `mycelium --realm work sprout` asks that realm's node"
        ),
        "a node whose socket names no realm is of none an ask can name"
    );
}
