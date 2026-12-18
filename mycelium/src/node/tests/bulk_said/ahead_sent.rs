//! What skiff's node does asked, at its own socket, to take one pass
//! of a session's scratch ahead to tern: whom it takes one for, what
//! it runs of the session's harness and in which fence, what it
//! answers where the harness says a pass stands, none is due or
//! none was packed, and that it takes one pass of a session at a
//! time and keeps the one that stands for the session's order.
//!
//! Each ask is said as the JSON a client writes, and a `pi-carry`
//! the test writes stands in for the harness's, saying what it was
//! given and in which fence, and answering as each case needs.

use super::super::entries_said::{Said, next, skiff_unserved};
use super::super::recalled::socket_in;
use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The hypha HARBOR's session works on.
const HARBOUR: &str = "QEST-20261115-HARBOR";

/// The session skiff's pi [`P7001`] runs, strictly fenced.
const SESSION: &str = "s-harbour";

/// Why skiff takes no pass that an ask names past its bounds.
const NAMED_LONG: &str = "skiff takes no pass ahead of a hypha, session or machine named by no \
                          plain name or one past its bound; name the hypha, its session and \
                          the machine it will land on";

/// Why skiff takes no pass to itself.
const ITSELF: &str = "skiff is the machine that session runs on, so it takes no pass ahead to \
                      itself; name the machine the session will land on";

/// Why skiff takes a pass for no session but the asker's own.
const ANOTHERS: &str = "skiff takes a pass ahead for the person, its node's own programs, or \
                        the session whose scratch it is, and this asker is none of them; ask \
                        as the session whose scratch goes ahead";

/// Why skiff takes no pass of a session that doesn't stand on it.
const NOT_HERE: &str = "skiff doesn't hold that session as standing here, so it takes no pass \
                        ahead of it; ask the node of the machine where that session runs";

/// Why skiff takes no second pass of a session while one is in hand.
const IN_HAND: &str = "skiff has a pass of s-harbour in hand already and takes one at a time; \
                       ask for it again, or carry the session with no pass";

/// What a stand-in answers where pass 3 stands whole on tern and
/// nothing changed since.
const STANDS_THREE: &str = r#"echo '{"kind":"ahead","session":"s-harbour","stands":3}'"#;

/// What a stand-in answers where no pass is due.
const NOT_DUE: &str =
    r#"echo '{"kind":"ahead","session":"s-harbour","not":"its scratch holds no file"}'"#;

/// What a stand-in answers where it packed no pass though one was
/// due.
const UNPACKED: &str = "echo '{\"kind\":\"failed\",\"why\":\"its parts could not be \
                        written\"}'; exit 1";

/// The ask for a pass of [`SESSION`]'s scratch to tern.
fn of_harbour() -> Value {
    json!({"quest": HARBOUR, "session": SESSION, "to": "tern"})
}

/// Puts in `dir` a `pi-carry` that writes down the fence it runs in
/// and what it was given, a line each time, in `dir`'s `given`, and
/// then runs `answer`.
fn stands_in(dir: &Path, answer: &str) {
    let text = dir.join("pi-carry.sh");
    let given = dir.join("given").display().to_string();
    let script =
        format!("#!/bin/sh\necho \"${{FENCED:-unfenced}}: $*\" >> {given}\n{answer}\n");
    fs::write(&text, script).expect("the stand-in is written");
    // Put in place by a child process: a fork of another test's that
    // held the file open for writing would keep it from running.
    let put = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join("pi-carry"))
        .status()
        .expect("install runs");
    assert!(put.success(), "the stand-in is put in place");
}

/// What the stand-in in `dir` was given, a line each time it ran.
fn given(dir: &Path) -> Vec<String> {
    // One that never ran wrote nothing, which reads as no line.
    let given = fs::read_to_string(dir.join("given")).unwrap_or_default();
    given.lines().map(str::to_owned).collect()
}

/// Skiff's node over `dir`, keeping its hyphae's scratch there and
/// running the `pi-carry` there ([`stands_in`]), which runs
/// `answer`, with [`SESSION`] standing on it, strictly fenced.
fn skiff_sending(dir: &Path, answer: &str) -> Shared<Memory> {
    let mut node = skiff_unserved(dir);
    stands_in(dir, answer);
    node.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "work".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    node.scratch = Some(dir.join("scratch"));
    stands_here(&node, SESSION, P7001);
    node
}

/// Stands `session` on skiff, strictly fenced, as its node's record
/// holds it.
fn stands_here(node: &Shared<Memory>, session: &str, owner: i32) {
    let owner = json!({"pid": owner, "startTicks": started_at(owner)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "listening", "fence": "strict", "at": at,
                      "quest": HARBOUR, "owner": owner});
    node.store.start_here(session, says, true);
    node.read_sessions();
}

/// Has this process ask below the pi [`P7001`] from here on, which
/// runs [`SESSION`] and holds its log open: the node then proves
/// its asker that session.
fn asks_as_harbour(dir: &Path) {
    let socket = socket_in(dir);
    asks_below(&socket, P7001);
    holds_log(&socket, P7001, SESSION);
}

/// Hands `node` an ask to take a pass ahead that says `asked`, on a
/// connection of its own as a client writes it, and answers what
/// the node says there.
async fn asks(node: &Shared<Memory>, asked: &Value) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    let line = format!("{}\n", json!({ "SendAhead": asked }));
    (asking.write_all(line.as_bytes()).await).expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// What `node` answers an ask to take a pass ahead that says
/// `asked`.
async fn answers(node: &Shared<Memory>, asked: &Value) -> Value {
    next(&mut asks(node, asked).await).await
}

// A program that orders a move had four asks to make and a file to
// read before a pass stood where its session would land. It asks
// the node once: the node runs the session's harness as that
// session, in the fence it runs in, and where the harness says a
// pass stands whole there and nothing changed since, answers that
// pass with nothing sent, and keeps it for the session's order.
#[tokio::test]
async fn a_node_asked_a_pass_ahead_runs_the_harness_in_the_sessions_fence_and_keeps_what_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), STANDS_THREE);

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 3}}}),
        "the pass the harness says stands on tern is answered"
    );
    assert_eq!(
        given(dir.path()),
        [format!(
            "FENCED=strict: ahead {HARBOUR} --session {SESSION} --to tern"
        )],
        "the harness is run once, as the session, for the pass alone"
    );
    assert_eq!(
        node.run.ahead.at(SESSION, "tern"),
        Some(3),
        "the pass that stands is kept for the session's order to tern"
    );
    assert_eq!(
        node.run.ahead.at(SESSION, "osprey"),
        None,
        "and for no other machine"
    );
}

// A pass that isn't due is no failure: the carry brings the scratch
// whole, and the asker reads why. One that was due and wasn't
// packed is refused, in a line that names skiff first and ends on
// what to do. Neither is kept, and what stood before is forgotten,
// since the session's files moved on from it.
#[tokio::test]
async fn a_pass_not_due_is_answered_with_its_why_and_one_unpacked_is_refused_and_none_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), NOT_DUE);
    node.run.ahead.keep(SESSION, "tern", 2);

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"why": "its scratch holds no file"}}}),
        "why no pass is due is answered as the harness said it"
    );
    assert_eq!(
        node.run.ahead.at(SESSION, "tern"),
        None,
        "a pass that stood before one not due is kept on"
    );

    stands_in(dir.path(), UNPACKED);
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Err": "skiff packed no pass ahead of s-harbour: its parts could not be \
                       written; ask for it again, or carry the session with no pass"}),
        "a pass the harness didn't pack is refused in other words"
    );
    assert_eq!(
        node.run.ahead.at(SESSION, "tern"),
        None,
        "a pass that failed is kept"
    );
}

// Two passes of one session at once would each move the landing's
// folder under the other. So a second ask made while the first is
// in hand is refused with nothing run for it, and one made once the
// first has ended is taken.
#[tokio::test]
async fn a_second_pass_of_a_session_asked_while_one_is_in_hand_is_refused_and_nothing_is_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (began, hold) = (dir.path().join("began"), dir.path().join("hold"));
    for pipe in [&began, &hold] {
        let made = std::process::Command::new("mkfifo").arg(pipe).status();
        assert!(made.expect("mkfifo runs").success(), "a pipe is made");
    }
    // It says it began and then waits to be let go, each through a
    // pipe, so the test waits on the harness and never on a clock.
    let held = format!(
        "echo began > {}\nread _ < {}\n{STANDS_THREE}",
        began.display(),
        hold.display()
    );
    let node = skiff_sending(dir.path(), &held);

    let mut first = asks(&node, &of_harbour()).await;
    let running = tokio::task::spawn_blocking(move || fs::read(began));
    (running.await.expect("the pipe is read")).expect("the harness says it began");
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Err": IN_HAND}),
        "a second pass is taken while the first is in hand"
    );
    assert_eq!(
        given(dir.path()).len(),
        1,
        "the harness is run for a pass that was refused"
    );

    let let_go = tokio::task::spawn_blocking(move || fs::write(hold, "go\n"));
    (let_go.await.expect("the pipe is written")).expect("the harness is let go");
    assert_eq!(
        next(&mut first).await,
        json!({"Ok": {"SentAhead": {"pass": 3}}}),
        "the first pass goes on to its end"
    );
    stands_in(dir.path(), STANDS_THREE);
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 3}}}),
        "a pass asked once the first has ended is refused"
    );
}

// Who may have a pass taken: the person and the node's own programs
// for any session that stands here, and a session for itself alone,
// so one session sends no other's scratch anywhere. And only of a
// session this node holds as standing here, whose harness it can
// run. The harness is run for none of those refused.
#[tokio::test]
async fn a_node_takes_a_pass_of_a_session_that_stands_on_it_and_a_session_asks_for_itself_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), STANDS_THREE);
    stands_here(&node, "s-wren", P7002);
    let mut elsewhere = of_harbour();
    elsewhere["session"] = json!("s-heron");
    assert_eq!(
        answers(&node, &elsewhere).await,
        json!({"Err": NOT_HERE}),
        "the person asks a pass of a session that doesn't stand here"
    );

    asks_as_harbour(dir.path());
    let mut anothers = of_harbour();
    anothers["session"] = json!("s-wren");
    assert_eq!(
        answers(&node, &anothers).await,
        json!({"Err": ANOTHERS}),
        "a session asks a pass of another that stands here"
    );
    assert_eq!(given(dir.path()), [""; 0], "the harness is run for one refused");
    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 3}}}),
        "a session is refused a pass of its own scratch"
    );
}

// Each name goes into a refusal, a file's path or the harness's
// words, so none is taken that is no plain name or past its bound,
// and none is read as naming nothing; and no pass goes ahead to the
// machine its session runs on. Each is refused in a line that says
// what to name, and the harness is run for none.
#[tokio::test]
async fn an_ask_for_a_pass_that_names_no_landing_or_more_than_its_bounds_takes_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), STANDS_THREE);
    let named =
        |quest: &str, session: &str, to: &str| json!({"quest": quest, "session": session, "to": to});
    let past = "s".repeat(65);
    for asked in [
        named(HARBOUR, SESSION, ""),
        named(HARBOUR, SESSION, "te rn"),
        named(HARBOUR, SESSION, "tern\n"),
        named(HARBOUR, SESSION, &past),
        named(HARBOUR, &past, "tern"),
        named(HARBOUR, "--whole", "tern"),
        named(&past, SESSION, "tern"),
        named("../QEST", SESSION, "tern"),
        named("", SESSION, "tern"),
    ] {
        assert_eq!(
            answers(&node, &asked).await,
            json!({"Err": NAMED_LONG}),
            "refused in the one line: {}",
            asked.to_string().chars().take(80).collect::<String>()
        );
    }
    assert_eq!(
        answers(&node, &named(HARBOUR, SESSION, "skiff")).await,
        json!({"Err": ITSELF}),
        "skiff takes a pass ahead to itself"
    );
    assert_eq!(given(dir.path()), [""; 0], "the harness is run for one refused");
}
