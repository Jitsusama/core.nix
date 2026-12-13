//! The watching side's cases: one for each shape a change on the wire
//! takes, how the node's saying a session again is told from a change,
//! and what a watch hears over a socket, its end and a refusal's words.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::thread;

use super::*;

#[test]
fn a_watch_holds_its_records_mended_by_each_change() {
    let mut held = Held::default();
    let whole = json!({"id": 2, "records": [
        {"key": "session:a", "title": "A", "step": "edit"},
        {"key": "session:b", "title": "B"}
    ]});
    let moved = held.took(&whole);
    assert_eq!(
        moved.changed,
        ["session:a", "session:b"],
        "the records whole"
    );
    let change = json!({"id": 2, "changed": [{"key": "session:a", "step": null, "told": "1"}],
        "gone": ["session:b", "session:never"]});
    let moved = held.took(&change);
    assert_eq!(moved.changed, ["session:a"], "the key a change names");
    assert_eq!(moved.gone, ["session:b"], "only a key it held is gone");
    let a = held.get("session:a").expect("a is held");
    assert_eq!(
        a,
        &json!({"key": "session:a", "title": "A", "told": "1"}),
        "a null takes its field away"
    );
}

#[test]
fn records_whole_again_stand_for_all_it_holds() {
    let mut held = Held::default();
    held.took(&json!({"records": [{"key": "a"}, {"key": "b"}]}));
    let moved = held.took(&json!({"records": [{"key": "b", "said": 1}]}));
    assert_eq!(moved.gone, ["a"], "one no longer named is gone");
    assert_eq!(held.records().count(), 1);
}

// A node says a session again at every presence it writes, the fields
// it says the same each time, so a holder taking every key named as
// moved made its rows again about four times a second (perf of the
// launcher's agents, 2026-12-02).
#[test]
fn an_answer_saying_records_as_they_already_read_moves_nothing() {
    let mut held = Held::default();
    held.took(&json!({"records": [{"key": "a", "said": 1}]}));
    assert!(
        held.took(&json!({"records": [{"key": "a", "said": 1}]}))
            .is_empty(),
        "the records whole as they're held"
    );
    assert!(
        held.took(&json!({"changed": [{"key": "a", "said": 1, "never": null}]}))
            .is_empty(),
        "a change to what a record reads, a field it never had taken away"
    );
    assert_eq!(
        held.took(&json!({"changed": [{"key": "a", "said": 2}]}))
            .changed,
        ["a"],
        "a change that moves a field"
    );
    assert_eq!(
        held.took(&json!({"records": [{"key": "a", "said": 2}, {"key": "b"}]}))
            .changed,
        ["b"],
        "the records whole, one of them new"
    );
}

// A session said again, about four times a second across them, made
// the launcher's agents and quests daemons make their rows each time.
#[test]
fn a_session_said_again_but_for_when_is_said_again() {
    let said = |at: &str, busy: bool| json!({"session": "a", "at": at, "busy": busy});
    let (first, again) = ("2026-12-02T07:00:00.000Z", "2026-12-02T07:00:05.000Z");
    let mut held = Held::default();
    held.took(
        &json!({"records": [{"key": "session:a", "standing": "running",
        "heard": 1, "at": first, "presence": said(first, false)}]}),
    );
    let change = |fields: Value| json!({"changed": [fields]});
    assert!(
        held.says_again(&change(json!({"key": "session:a", "heard": 2, "at": again,
            "presence": said(again, false)}))),
        "heard again, with only when it was said moved"
    );
    assert!(
        !held.says_again(&change(json!({"key": "session:a", "heard": 2, "at": again,
            "presence": said(again, true)}))),
        "a session gone busy"
    );
    assert!(
        !held.says_again(&change(json!({"key": "session:a", "at": again}))),
        "a time of its own, as a closed session's end is read"
    );
    assert!(
        !held.says_again(&change(json!({"key": "session:a", "standing": "parked"}))),
        "a session standing otherwise"
    );
    assert!(
        !held.says_again(&change(json!({"key": "session:b", "heard": 2}))),
        "a session not held"
    );
    assert!(
        !held.says_again(&json!({"records": [], "gone": ["session:a"]})),
        "records whole, or one gone"
    );
    assert!(
        !held.says_again(&json!({"id": 1, "version": 1})),
        "an answer to anything else"
    );
}

// Weighed after the answer is taken, every session said again reads as
// held already, so both daemons that make rows of sessions take an
// answer through one door that weighs it first.
#[test]
fn a_session_moves_only_by_more_than_being_said_again() {
    let said = |at: &str, busy: bool| json!({"session": "a", "at": at, "busy": busy});
    let (first, again) = ("2026-12-02T07:00:00.000Z", "2026-12-02T07:00:05.000Z");
    let mut held = Held::default();
    assert!(
        held.took_moving(&json!({"records": [
            {"key": "session:a", "standing": "running", "heard": 1, "at": first,
             "presence": said(first, false)},
            {"key": "session:b", "standing": "running", "heard": 1, "at": first,
             "presence": said(first, false)}]})),
        "two sessions first heard"
    );
    let quiet = said(again, false);
    let again_of = |key: &str| json!({"key": key, "heard": 2, "at": again, "presence": quiet});
    assert!(
        !held.took_moving(&json!({"changed": [again_of("session:a"), again_of("session:b")]})),
        "both said again at once, only when each was said new"
    );
    assert_eq!(
        held.get("session:b").map(|one| one["heard"].clone()),
        Some(json!(2)),
        "held as said again all the same"
    );
    assert!(
        held.took_moving(&json!({"changed": [again_of("session:a"),
            {"key": "session:b", "heard": 3, "at": again, "presence": said(again, true)}]})),
        "one said again beside one gone busy"
    );
    assert!(
        held.took_moving(
            &json!({"changed": [{"key": "session:a", "heard": 4, "at": again,
            "presence": {"session": "a", "at": again}}]})
        ),
        "a presence that lost a field"
    );
    assert!(
        held.took_moving(&json!({"changed": [{"key": "session:a", "standing": null}]})),
        "a field taken away by a null"
    );
    assert!(
        held.took_moving(&json!({"gone": ["session:b"]})),
        "a session gone alone"
    );
    assert!(
        !held.took_moving(&json!({"gone": ["session:b"]})),
        "one gone already"
    );
}

#[test]
fn an_answer_to_anything_else_moves_nothing() {
    let mut held = Held::default();
    assert!(
        held.took(&json!({"id": 1, "version": 1, "domain": "node"}))
            .is_empty(),
        "a hello's answer moved something"
    );
}

#[test]
fn it_counts_the_answers_that_moved_what_it_holds() {
    let mut held = Held::default();
    held.took(&json!({"records": [{"key": "a", "step": 1}]}));
    held.took(&json!({"id": 1, "version": 1, "domain": "node"}));
    held.took(&json!({"gone": ["b"]}));
    assert_eq!(held.taken(), 1, "only the records moved it");
    held.took(&json!({"changed": [{"key": "a", "step": 2}]}));
    assert_eq!(held.taken(), 2, "a change moved it again");
    held.took(&json!({"changed": [{"key": "a", "step": 2}]}));
    assert_eq!(held.taken(), 2, "a change restating a record moves nothing");
    held.took(&json!({"gone": ["a"]}));
    assert_eq!(held.taken(), 3, "a record taken away counts");
}

#[test]
fn over_its_socket_a_watch_hears_each_change_and_its_end() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-watch-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    let daemon = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the watch connects");
        let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
        let mut said = Vec::new();
        for _ in 0..2 {
            let mut line = String::new();
            asks.read_line(&mut line).expect("an ask");
            said.push(line);
        }
        let mut stream = stream;
        let answers = [
            json!({"id": 1, "version": 1, "domain": "node"}),
            json!({"id": 2, "records": [{"key": "session:a", "title": "A"}]}),
            json!({"id": 2, "changed": []}),
            json!({"id": 2, "changed": [{"key": "session:a", "title": "Again"}]}),
        ];
        for answer in answers {
            writeln!(stream, "{answer}").expect("an answer");
        }
        said
    });
    let mut watch = Watch::open(&socket, "session").expect("the watch opens");
    assert_eq!(watch.heard().expect("the records").changed, ["session:a"]);
    assert_eq!(
        watch.heard().expect("a change").changed,
        ["session:a"],
        "an answer moving nothing is passed over"
    );
    let title = watch
        .held
        .get("session:a")
        .and_then(|a| a.get("title"))
        .cloned();
    assert_eq!(title, Some(json!("Again")));
    let said = daemon.join().expect("the stand-in daemon ends");
    assert!(
        said[0].contains("\"hello\""),
        "it opens with hello: {}",
        said[0]
    );
    assert!(
        said[1].contains("\"watch\"") && said[1].contains("\"session\""),
        "then watches its kind: {}",
        said[1]
    );
    assert!(
        watch.heard().is_err(),
        "the daemon hanging up ends the watch"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn an_answer_outside_the_interface_ends_the_watch_in_its_words() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-foreign-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    // A node from before the interface answers each line in its own
    // shape, with no id, and keeps the connection open.
    let daemon = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the watch connects");
        let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
        let mut stream = stream;
        for _ in 0..2 {
            let mut line = String::new();
            asks.read_line(&mut line).expect("an ask");
            let refused = json!({"Err": "not a request: unknown variant `id`"});
            writeln!(stream, "{refused}").expect("an answer");
        }
        stream
    });
    let mut watch = Watch::open(&socket, "cell").expect("the watch opens");
    // A watch that waits on regardless fails here in seconds rather
    // than holding the build, as it held the sites' page at connecting.
    watch
        .lines
        .get_ref()
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a bound on the wait");
    let ended = watch
        .heard()
        .expect_err("an answer with no id ends the watch");
    assert!(
        ended.to_string().contains("not a request"),
        "it ends in the daemon's words: {ended}"
    );
    drop(daemon.join().expect("the stand-in daemon ends"));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_refused_watch_ends_in_the_refusals_own_message() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-refused-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    let daemon = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the watch connects");
        let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
        let mut stream = stream;
        for id in 1..=2 {
            let mut line = String::new();
            asks.read_line(&mut line).expect("an ask");
            let answer = if id == 1 {
                json!({"id": 1, "version": 1})
            } else {
                json!({"id": 2, "error": {
                    "code": "unknown-kind",
                    "message": "this node holds no \"forage\"",
                }})
            };
            writeln!(stream, "{answer}").expect("an answer");
        }
        stream
    });
    let mut watch = Watch::open(&socket, "forage").expect("the watch opens");
    watch
        .lines
        .get_ref()
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a bound on the wait");
    let ended = watch.heard().expect_err("a refusal ends the watch");
    assert_eq!(
        ended.to_string(),
        "the watch was refused: this node holds no \"forage\"",
        "a person reads the daemon's message, not its JSON"
    );
    drop(daemon.join().expect("the stand-in daemon ends"));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_line_outside_the_interface_ends_with_its_words_bounded_or_none() {
    assert_eq!(
        spoken("\n").expect("a blank line is nothing"),
        None,
        "a blank line is passed over"
    );
    assert_eq!(
        spoken(r#"{"id": 2, "records": []}"#).expect("an answer"),
        Some(json!({"id": 2, "records": []})),
        "an answer with an id is an answer"
    );
    for (line, said) in [
        (
            "plain text, not JSON",
            "the daemon doesn't speak the daemon interface",
        ),
        ("[1, 2]", "the daemon doesn't speak the daemon interface"),
        (
            r#"{"Sessions": [{"title": "private"}]}"#,
            "the daemon doesn't speak the daemon interface",
        ),
    ] {
        let ended = spoken(line).expect_err("a line outside the interface ends it");
        assert_eq!(ended.to_string(), said, "no words but an Err's: {line}");
    }
    let long = format!(r#"{{"Err": "{}"}}"#, "é".repeat(WORDS + 5));
    let ended = spoken(&long).expect_err("an old node's refusal ends it");
    assert_eq!(
        ended.to_string(),
        format!(
            "the daemon doesn't speak the daemon interface: {}...",
            "é".repeat(WORDS)
        ),
        "its words are cut at the most, between characters"
    );
}

#[test]
fn a_refusal_without_a_message_says_its_words_or_code_never_its_json() {
    for (error, said) in [
        (json!("the node is starting"), "the node is starting"),
        (json!({"code": "unknown-kind"}), "unknown-kind"),
        (json!({"detail": [1, 2]}), "it gave no reason"),
        (json!({"code": 4, "message": 5}), "it gave no reason"),
    ] {
        assert_eq!(reason(&error), said, "the reason for {error}");
    }
}

#[test]
fn a_watch_asks_for_what_its_given_but_its_own_id() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-asking-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("windows.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    let daemon = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the watch connects");
        let mut asks = BufReader::new(stream);
        let mut said = Vec::new();
        for _ in 0..2 {
            let mut line = String::new();
            asks.read_line(&mut line).expect("an ask");
            said.push(line);
        }
        said
    });
    let _watch = Watch::asking(
        &socket,
        &json!({"kind": "row", "place": "displays", "id": 9}),
    )
    .expect("the watch opens");
    let said = daemon.join().expect("the stand-in daemon ends");
    let watch: Value = serde_json::from_str(&said[1]).expect("the watch is JSON");
    assert_eq!(
        watch,
        json!({"id": 2, "ask": "watch", "kind": "row", "place": "displays"}),
        "its place asked for, its id kept as the watch's"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// What a followed watch handed its holder, in the test's own naming.
#[derive(Debug, PartialEq)]
enum Handed {
    Answer(Value),
    Stood(Stood),
}

/// A stand-in daemon's turn with one watch: it reads the hello and the
/// watch, answers both, and hangs up once told to, or once nobody is
/// left to tell it.
fn answered_once(listener: &UnixListener, until: &std::sync::mpsc::Receiver<()>) {
    let (stream, _) = listener.accept().expect("the watch connects");
    let mut asks = BufReader::new(stream.try_clone().expect("its stream"));
    for _ in 0..2 {
        asks.read_line(&mut String::new()).expect("an ask");
    }
    let mut stream = stream;
    let hello = json!({"id": 1, "version": 1, "domain": "node"});
    let records = json!({"id": 2, "records": [{"key": "session:a"}]});
    writeln!(stream, "{hello}\n{records}").expect("its answers");
    let _ = until.recv();
}

#[test]
fn a_followed_watch_tells_its_holder_and_the_journal_as_it_goes_and_answers_again() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-stood-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let _ = std::fs::remove_file(&socket);
    let (to, handed) = std::sync::mpsc::channel();
    let (lines, said) = std::sync::mpsc::channel();
    let hands = Hands {
        heard: Handed::Answer,
        stood: Some(Handed::Stood),
        to,
    };
    let at = socket.clone();
    let following = thread::spawn(move || {
        let asked = json!({"kind": "session"});
        let mut say = |line: &str| lines.send(line.to_owned()).expect("the journal is read");
        followed(&at, &asked, &hands, Duration::from_millis(1), &mut say);
    });
    let records = json!({"id": 2, "records": [{"key": "session:a"}]});
    let name = socket.display();
    // No daemon listens yet: the opening is refused, said and handed on.
    let shut = "can't be opened: No such file or directory (os error 2)";
    assert_eq!(
        handed.recv().ok(),
        Some(Handed::Stood(Stood::Away(shut.to_owned())))
    );
    assert_eq!(
        said.recv().ok(),
        Some(format!("the watch at {name} {shut}"))
    );
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    let (hang_up, until) = std::sync::mpsc::channel();
    let daemon = thread::spawn(move || {
        answered_once(&listener, &until);
        answered_once(&listener, &until);
    });
    // Its answering is handed ahead of the answer, and said.
    assert_eq!(handed.recv().ok(), Some(Handed::Stood(Stood::Answers)));
    assert_eq!(handed.recv().ok(), Some(Handed::Answer(records.clone())));
    let again = format!("the watch at {name} answers again");
    assert_eq!(said.recv().ok(), Some(again));
    hang_up.send(()).expect("the daemon hangs up");
    let away = Stood::Away("ended: the daemon hung up".to_owned());
    assert_eq!(handed.recv().ok(), Some(Handed::Stood(away)));
    // Its end is said in the watch's own words; what follows them, by
    // how long the watch answered, is Standing's to say.
    let ended = format!("the watch at {name} ended: the daemon hung up");
    let end = said.recv().expect("the end is said");
    assert!(end.starts_with(&ended), "the end said: {end}");
    assert_eq!(handed.recv().ok(), Some(Handed::Stood(Stood::Answers)));
    assert_eq!(handed.recv().ok(), Some(Handed::Answer(records)));
    // The holder gone, the following ends at the watch's next end.
    drop(handed);
    hang_up.send(()).expect("the daemon hangs up again");
    following.join().expect("the following ends");
    daemon.join().expect("the stand-in daemon ends");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_watch_followed_for_its_answers_alone_is_handed_no_standing() {
    let folder = std::env::temp_dir().join(format!("daemon-serve-plain-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket");
    let socket = folder.join("node.sock");
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("the stand-in daemon listens");
    let (hang_up, until) = std::sync::mpsc::channel();
    let daemon = thread::spawn(move || {
        for _ in 0..3 {
            answered_once(&listener, &until);
        }
    });
    let (to, handed) = std::sync::mpsc::channel();
    let hands = Hands {
        heard: Handed::Answer,
        stood: None,
        to,
    };
    let at = socket.clone();
    let following = thread::spawn(move || {
        let asked = json!({"kind": "session"});
        followed(&at, &asked, &hands, Duration::from_millis(1), &mut |_| ());
    });
    let records = json!({"id": 2, "records": [{"key": "session:a"}]});
    assert_eq!(handed.recv().ok(), Some(Handed::Answer(records.clone())));
    hang_up.send(()).expect("the daemon hangs up");
    assert_eq!(
        handed.recv().ok(),
        Some(Handed::Answer(records)),
        "its next answer comes with no standing between"
    );
    // The holder gone, the following ends at the watch's next answer.
    drop(handed);
    hang_up.send(()).expect("the daemon hangs up again");
    drop(hang_up);
    following.join().expect("the following ends");
    daemon.join().expect("the stand-in daemon ends");
    let _ = std::fs::remove_dir_all(&folder);
}
