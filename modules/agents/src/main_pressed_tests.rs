//! Cases of a press of a row's: what the daemon's answers say the node
//! of the surface it was made on, and what its socket makes of who
//! asked. Beside `main_tests.rs`, which is near its length.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;

use agents::said::Said;

use super::*;

/// An answer and an act pressed on the launcher each say the node that
/// surface, the answer through wants.rs and the act through acts.rs, and
/// each says back the surface the node laid.
#[test]
fn a_pressed_answer_and_a_pressed_act_each_name_their_surface_to_the_node() {
    let folder = std::env::temp_dir().join(format!("agents-marked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let laid = r#"{"Ok":{"Steered":{"machine":"skiff","surface":"launcher"}}}"#;
    let standing_in = thread::spawn(move || {
        let asked = |_| {
            let (stream, _) = node.accept().expect("the press asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let ask = asks.next().expect("a steer").expect("a line");
            writeln!(answering, "{laid}").expect("the steer answered");
            serde_json::from_str::<Value>(&ask).unwrap_or(Value::Null)
        };
        (0..2).map(asked).collect::<Vec<Value>>()
    });
    let want = json!({"kind": wants::KIND, "address": "ABCDEF",
        "answers": {"want": "which"}});
    let wanted = Wants::default();
    let _ = wanted.hold([&want].into_iter(), 0);
    let (told, _heard) = mpsc::channel();
    let own = own(
        told,
        Some(at_node),
        Routes::default(),
        (Landings::default(), wanted),
        folder.join("feedback"),
    );
    let answer = json!({"ask": "answer", "address": "ABCDEF", "value": "this", "keyed": true});
    let answered = own(&answer, Some("launcher")).unwrap_or(Value::Null);
    let pause = json!({"ask": "pause", "address": "ABCDEF", "keyed": true});
    let paused = own(&pause, Some("launcher")).unwrap_or(Value::Null);
    let asks = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    for (ask, said, what) in [
        (&asks[0], &answered, "an answer"),
        (&asks[1], &paused, "an act"),
    ] {
        assert_eq!(
            (&ask["Steer"]["address"], &ask["Steer"]["surface"]),
            (&json!("ABCDEF"), &json!("launcher")),
            "{what} names its surface to the node: {ask}"
        );
        assert_eq!(
            said["steered"],
            json!({"machine": "skiff", "surface": "launcher"}),
            "{what} says back the surface the node laid: {said}"
        );
    }
}

/// A row's act on the daemon's own socket, from a connection a stand-in
/// says is the shell's, is asked of the node as its socket says a steer,
/// naming the launcher, and answered the surface the node laid: the
/// road a press takes from the socket to the node, which the cases of
/// `own` and of acts.rs each hold a part of.
#[test]
fn the_daemons_socket_says_the_launcher_pressed_what_its_shell_asks() {
    let folder = std::env::temp_dir().join(format!("agents-shell-pressed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, _heard) = mpsc::channel();
    let answers = own(
        told.clone(),
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    let presses = Presses {
        answers,
        shell: |_| Ok(()),
    };
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
        presses,
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the act asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let ask = asks.next().expect("a steer").expect("a line");
        let laid = r#"{"Ok":{"Steered":{"machine":"here","surface":"launcher"}}}"#;
        writeln!(answering, "{laid}").expect("the steer answered");
        serde_json::from_str::<Value>(&ask).unwrap_or(Value::Null)
    });
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "pause", "address": "P9R1KI", "keyed": true});
    writeln!(asking, "{ask}").expect("the act is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let ask = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(
        ask["Steer"],
        json!({"address": "P9R1KI", "surface": "launcher",
            "steer": {"act": "pause", "from": "joel"}}),
        "the node is asked a steer the launcher pressed: {ask}"
    );
    assert_eq!(
        answer["steered"],
        json!({"machine": "here", "surface": "launcher"}),
        "and the shell is answered the surface the node laid: {answer}"
    );
}

/// The same act from the same connection, which a stand-in says is the
/// shell's, with no word that a key of his made it, as the shell sends
/// one a walk from outside or a terminal's `launcher do` asked for: it
/// is steered through the node's interface, naming no surface.
#[test]
fn the_daemons_socket_marks_nothing_its_shell_sends_for_a_walk() {
    let folder = std::env::temp_dir().join(format!("agents-shell-walked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, _heard) = mpsc::channel();
    let answers = own(
        told.clone(),
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    let presses = Presses {
        answers,
        shell: |_| Ok(()),
    };
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
        presses,
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the act asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let first = asks.next().expect("a first line").expect("a line");
        // Whatever it was asked by, it answers both ways, so the case
        // ends on what it asserts and not on a wait.
        let both =
            r#"{"id": 2, "steered": {"machine": "here"}, "Ok": {"Steered": {"machine": "here"}}}"#;
        writeln!(answering, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
        writeln!(answering, "{both}").expect("the steer answered");
        first
    });
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "talk", "address": "P9R1KI", "text": "go on"});
    writeln!(asking, "{ask}").expect("the talk is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let first = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains(r#""hello""#),
        "a talk no key of his made goes through the interface, unmarked: {first}"
    );
}

/// A row's act on the daemon's own socket, from a connection that isn't
/// the shell's (this test's), is steered as every act was before a press
/// said its surface: through the node's interface, naming none, and
/// refused nothing.
#[test]
fn the_daemons_socket_steers_an_act_it_cant_prove_pressed_and_marks_none() {
    let folder = std::env::temp_dir().join(format!("agents-pressed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the sockets");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let (told, _heard) = mpsc::channel();
    let answers = own(
        told.clone(),
        Some(at_node.clone()),
        Routes::default(),
        (Landings::default(), Wants::default()),
        folder.join("feedback"),
    );
    let shared = Shared::new(DOMAIN, Box::new(|_| None));
    let keeping = Keeping::read(&folder.join(starts::FILE), clock::now_ms());
    let stood = Arc::new(starts_stopped::Told::new(told.clone()));
    sprouts_for_the_shell(
        &shared,
        Some(at_node),
        keeping,
        told,
        (stood, Said::default()),
        Presses::by_the_shell(answers),
    );
    let socket = folder.join("agents.sock");
    let listener = serve::listen(&socket).expect("the daemon's socket");
    serve::accept(shared, listener);
    let standing_in = thread::spawn(move || {
        let (stream, _) = node.accept().expect("the act asks the node");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut asks = BufReader::new(stream).lines();
        let first = asks.next().expect("a first line").expect("a line");
        writeln!(answering, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
        let steer = asks.next().expect("a steer").expect("a line");
        writeln!(
            answering,
            r#"{{"id": 2, "steered": {{"machine": "here"}}}}"#
        )
        .expect("the steer answered");
        (first, steer)
    });
    let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
    let ask = json!({"id": 1, "ask": "pause", "address": "P9R1KI", "keyed": true});
    writeln!(asking, "{ask}").expect("the act is asked");
    let mut line = String::new();
    BufReader::new(&asking)
        .read_line(&mut line)
        .expect("an answer");
    let answer: Value = serde_json::from_str(&line).expect("one line of JSON");
    let (first, steer) = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains(r#""hello""#),
        "asked through the node's interface, as an act was: {first}"
    );
    assert!(
        steer.contains(r#""pause""#) && !steer.contains("surface"),
        "the act, naming no surface: {steer}"
    );
    assert_eq!(
        answer["steered"],
        json!({"machine": "here"}),
        "steered, and refused nothing: {answer}"
    );
}
