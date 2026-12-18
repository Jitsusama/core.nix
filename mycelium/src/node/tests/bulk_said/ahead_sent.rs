//! What skiff's node does asked, at its own socket, to take one pass
//! of a session's scratch ahead to tern: whom it takes one for, what
//! it runs of the session's harness and in which fence, what it
//! answers where the harness says a pass stands, none is due or
//! none was packed, and that it takes one pass of a session at a
//! time and keeps the one that stands for the session's order.
//!
//! Each ask is said as the JSON a client writes, a `pi-carry` the
//! test writes stands in for the harness's, saying what it was
//! given and in which fence and answering as each case needs, and
//! tern's link is a connection the test holds that answers each lay
//! asked of it ([`tern_lays`]).

use super::super::entries_said::{Said, next, skiff_unserved};
use super::super::recalled::socket_in;
use super::*;
use crate::share::exchange::HANDOVER;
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

/// Why skiff takes no pass a session asks of another hypha's scratch.
const ANOTHER_HYPHA: &str = "skiff reads HARBOR as extending another hypha than the one \
                             named, so it takes no pass ahead of that scratch; name the hypha \
                             that session extends";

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

/// What a stand-in answers that packs pass 4, whose file names
/// what left the scratch and no part, and is told it landed.
const PACKS_FOUR: &str = "case \"$*\" in\n*--landed*) echo \
                          '{\"kind\":\"ahead\",\"session\":\"s-harbour\",\"landed\":4}' ;;\n*) \
                          echo '{\"kind\":\"ahead\",\"session\":\"s-harbour\",\"pass\":4,\
                          \"after\":3,\"parts\":0,\"files\":0,\"bytes\":0,\"gone\":2}' ;;\nesac";

/// The ask skiff's node makes of tern that HARBOR's hypha be held
/// for a pass, and the one that a pass be laid.
fn asks_of_tern() -> (Value, Value) {
    let lay = json!({"quest": HARBOUR, "session": SESSION, "fence": "strict"});
    let mut hold = lay.clone();
    hold["bind"] = json!(true);
    (json!({ "LayAhead": hold }), json!({ "LayAhead": lay }))
}

/// Has skiff share HARBOR's hypha with tern, its handover named,
/// and writes [`SESSION`]'s ahead file whole in skiff's own folder
/// of it, as the harness does as it packs a pass.
fn passed(node: &Shared<Memory>) {
    let places = node.shares.clone().expect("it shares");
    shares_quest(&places, HARBOUR, &["tern"]);
    let own = places.scratch.join(HARBOUR).join(HANDOVER).join("skiff");
    fs::create_dir_all(&own).expect("skiff's folder of the handover");
    (places.name_scratch(HARBOUR, HANDOVER)).expect("the handover is named");
    let file = br#"{"session":"s-harbour","ahead":{"pass":4},"scratch":{"parts":[]}}"#;
    fs::write(own.join(format!("{SESSION}.ahead.json")), file).expect("the ahead file");
}

/// The lines of the mark that binds [`SESSION`]'s ahead file, as it
/// stands in skiff's own folder of HARBOR's handover: none where
/// none stands.
fn mark(node: &Shared<Memory>) -> Vec<String> {
    let places = node.shares.clone().expect("it shares");
    let own = places.scratch.join(HARBOUR).join(HANDOVER).join("skiff");
    let mark = fs::read_to_string(own.join(format!("{SESSION}.ahead.bound")));
    mark.unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Each ask handed to tern so far, in the order it was.
fn asked_of_tern(asks: &mut mpsc::UnboundedReceiver<Value>) -> Vec<Value> {
    std::iter::from_fn(|| asks.try_recv().ok()).collect()
}

/// The ask for a pass of [`SESSION`]'s scratch to tern.
fn of_harbour() -> Value {
    json!({"quest": HARBOUR, "session": SESSION, "to": "tern"})
}

/// Puts in `dir` a `pi-carry` that writes down the fence it runs in
/// and what it was given, a line each time, in `dir`'s `given`, and
/// then runs `answer`.
pub(super) fn stands_in(dir: &Path, answer: &str) {
    let text = dir.join("pi-carry.sh");
    let given = dir.join("given").display().to_string();
    let script = format!("#!/bin/sh\necho \"${{FENCED:-unfenced}}: $*\" >> {given}\n{answer}\n");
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
pub(super) fn given(dir: &Path) -> Vec<String> {
    // One that never ran wrote nothing, which reads as no line.
    let given = fs::read_to_string(dir.join("given")).unwrap_or_default();
    given.lines().map(str::to_owned).collect()
}

/// Skiff's node over `dir`, sharing hyphae kept there, keeping
/// their scratch there and running the `pi-carry` there
/// ([`stands_in`]), which runs `answer`, with [`SESSION`] standing
/// on it, strictly fenced. It declares the launcher a strictly
/// fenced session's command goes through, keeps no machine as
/// having made it, and its harness's list of hyphae holds none, so
/// a session extends the hypha it says it does.
fn skiff_sending(dir: &Path, answer: &str) -> Shared<Memory> {
    let socket = socket_in(dir);
    fs::create_dir_all(dir.join("skiff")).expect("skiff's folder");
    let listed = json!({"quests": []}).to_string();
    fs::write(socket.with_file_name("quests.json"), listed).expect("its list of hyphae");
    let mut node = skiff_unserved(dir);
    declares_runs(&socket, true);
    node.declared = socket.with_file_name("declared.json");
    node.runs = Arc::new(runs_of(&socket));
    stands_in(dir, answer);
    node.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "work".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    node.scratch = Some(dir.join("scratch"));
    node.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    }));
    stands_here(&node, (SESSION, "HARBOR"), P7001);
    node
}

/// Stands `session` on skiff by `address`, strictly fenced, as its
/// node's record holds it.
fn stands_here(node: &Shared<Memory>, (session, address): (&str, &str), owner: i32) {
    let owner = json!({"pid": owner, "startTicks": started_at(owner)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": session, "addresses": [address], "groups": [],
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
// pass stands whole there and nothing changed since, asks tern to
// lay it with nothing sent, answers the pass tern says stands, and
// keeps it for the session's order.
#[tokio::test]
async fn a_node_asked_a_pass_ahead_runs_the_harness_in_the_sessions_fence_and_keeps_what_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), STANDS_THREE);
    let mut lays = tern_lays(&node, vec![laid(3)]).await;

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 3}}}),
        "the pass the harness says stands on tern, and tern says so too, is answered"
    );
    assert_eq!(
        lays.try_recv().ok(),
        Some(json!({"LayAhead": {"quest": HARBOUR, "session": SESSION, "fence": "strict"}})),
        "tern is asked to lay the pass, of the session in the fence skiff reads it in"
    );
    assert_eq!(
        given(dir.path()),
        [format!(
            "strict: ahead {HARBOUR} --session {SESSION} --to tern"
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

// The harness says a pass stands by what it kept, and tern takes
// away a pass no lay named for a day. Where tern holds it no more
// and says only a whole pass can stand next, the node has the
// harness pack one whole, binds and lays it, tells the harness it
// landed, and answers and keeps that pass: the order that follows
// numbers a pass tern holds.
#[tokio::test]
async fn a_pass_that_stands_by_the_harness_and_is_gone_from_the_landing_is_taken_again_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answers_each = format!(
        "case \"$*\" in\n*--landed*) echo '{{\"kind\":\"ahead\",\"session\":\"s-harbour\",\
         \"landed\":4}}' ;;\n*--whole*) echo '{{\"kind\":\"ahead\",\"session\":\"s-harbour\",\
         \"pass\":4,\"after\":0,\"parts\":0,\"files\":2,\"bytes\":9,\"gone\":0}}' ;;\n*) \
         {STANDS_THREE} ;;\nesac"
    );
    let node = skiff_sending(dir.path(), &answers_each);
    passed(&node);
    let gone = json!({"Ok": {"LaidAhead": {
        "why": "no pass of it stands here", "whole_next": true,
    }}});
    let _lays = tern_lays(&node, vec![gone, laid(4)]).await;

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 4}}}),
        "the whole pass taken in the place of one tern holds no more is answered"
    );
    let asked = format!("strict: ahead {HARBOUR} --session {SESSION} --to tern");
    assert_eq!(
        given(dir.path()),
        [
            asked.clone(),
            format!("{asked} --whole"),
            format!("{asked} --landed 4")
        ],
        "the harness is asked a pass, then a whole one, then told the one that landed"
    );
    assert_eq!(
        node.run.ahead.at(SESSION, "tern"),
        Some(4),
        "the pass kept for the session's order is one tern holds no more"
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
    let waits = format!(
        "echo began > {}\nread _ < {}\n{STANDS_THREE}",
        began.display(),
        hold.display()
    );
    let node = skiff_sending(dir.path(), &waits);
    let _lays = tern_lays(&node, vec![laid(3)]).await;

    let mut first = asks(&node, &of_harbour()).await;
    harness_began(&node, began).await;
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
// for any session that stands here, and a session for itself alone
// and of the hypha its node reads it as extending, so one session sends no
// other's scratch anywhere. And only of a
// session this node holds as standing here, whose harness it can
// run. The harness is run for none of those refused.
#[tokio::test]
async fn a_node_takes_a_pass_of_a_session_that_stands_on_it_and_a_session_asks_for_itself_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), STANDS_THREE);
    let _lays = tern_lays(&node, vec![laid(3)]).await;
    stands_here(&node, ("s-wren", "WREN"), P7002);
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
    let mut another = of_harbour();
    another["quest"] = json!("QEST-20261115-WREN");
    assert_eq!(
        answers(&node, &another).await,
        json!({"Err": ANOTHER_HYPHA}),
        "a session asks a pass of a hypha its node doesn't read it as extending"
    );
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "the harness is run for one refused"
    );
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
    let named = |quest: &str, session: &str, to: &str| json!({"quest": quest, "session": session, "to": to});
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
    assert_eq!(
        given(dir.path()),
        [""; 0],
        "the harness is run for one refused"
    );
}

// The harm: a pass's parts were taken at the landing only where it
// held the session's ahead file, and nothing bound that file to the
// landing, so a pass packed by these hands crossed no part. The
// node now asks the landing to hold the hypha, and on its yes
// writes the mark that binds the file there, before it asks the
// pass laid.
#[tokio::test]
async fn a_pass_packed_is_bound_to_its_landing_once_the_landing_holds_its_hypha() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);
    let mut asks = tern_lays(&node, vec![laid(4)]).await;

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Ok": {"SentAhead": {"pass": 4}}}),
        "the pass stands, bound and laid"
    );
    let (hold, lay) = asks_of_tern();
    assert_eq!(
        asked_of_tern(&mut asks),
        [hold, lay],
        "tern is asked to hold the hypha for the pass, and only then to lay it"
    );
    let mark = mark(&node);
    assert_eq!(
        mark.iter().take(2).collect::<Vec<_>>(),
        [SESSION, "tern"],
        "the mark beside the ahead file binds it to tern: {mark:?}"
    );
    assert!(
        mark.get(2).is_some_and(|hash| hash.len() == 64),
        "under the hash of the file as it stands: {mark:?}"
    );
}

// A landing that doesn't come to hold the hypha takes no ahead file
// of it, so a mark laid all the same would bind a file that never
// crosses, and every part sent after it would be refused there. The
// pass fails in the landing's words with no mark laid, nothing
// asked laid, and the harness never told a pass landed.
#[tokio::test]
async fn a_pass_whose_landing_does_not_hold_its_hypha_is_bound_nowhere_and_is_not_laid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);
    let carries = json!({"machine": "tern", "weighs": true, "lays_ahead": true,
                         "binds_ahead": true});
    let unheld = "tern doesn't come to hold that hypha on the word of the machine that asks, \
                  so no pass ahead crosses to it; carry the session with no pass";
    let mut asks = tern_lays_as(&node, &carries, json!({ "Err": unheld }), vec![laid(4)]).await;

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({ "Err": unheld }),
        "the pass fails in tern's words"
    );
    assert_eq!(
        asked_of_tern(&mut asks),
        [asks_of_tern().0],
        "tern is asked to hold the hypha, and no pass is asked laid after its no"
    );
    assert_eq!(mark(&node), [""; 0], "no mark binds the ahead file");
    assert_eq!(
        given(dir.path()),
        [format!(
            "strict: ahead {HARBOUR} --session {SESSION} --to tern"
        )],
        "and the harness is told of no pass landed"
    );
}

// A link runs apart from its node and may be from before a hold
// could be asked: it would read the ask with no `bind` and hand it
// on as a lay, and the landing would run its harness for a pass
// nobody sent. So a link that never said it carries a hold is
// handed none, and the pass fails with nothing asked of tern.
#[tokio::test]
async fn a_pass_is_bound_through_no_link_from_before_a_hold_could_be_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);
    let before = json!({"machine": "tern", "weighs": true, "lays_ahead": true});
    let held = json!({"Ok": {"LaidAhead": {"bound": true}}});
    let mut asks = tern_lays_as(&node, &before, held, vec![laid(4)]).await;

    assert_eq!(
        answers(&node, &of_harbour()).await,
        json!({"Err": "tern's link here is from before a hypha could be held for a pass \
                       ahead, so tern was asked nothing and holds none; carry the session \
                       with no pass"}),
        "the pass fails, saying tern was asked nothing"
    );
    assert_eq!(
        asked_of_tern(&mut asks),
        Vec::<Value>::new(),
        "tern is asked nothing"
    );
    assert_eq!(mark(&node), [""; 0], "and no mark binds the ahead file");
}

// The mark is laid only beside an ahead file that stands whole. A
// harness that said it packed a pass and wrote no file leaves
// nothing to bind: the pass fails in a line that opens with skiff
// and ends on what to do, however long the file's path is, and
// nothing is asked laid.
#[tokio::test]
async fn a_pass_whose_ahead_file_does_not_stand_is_not_bound_and_fails_in_a_bounded_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);
    let places = node.shares.clone().expect("it shares");
    let own = places.scratch.join(HARBOUR).join(HANDOVER).join("skiff");
    fs::remove_file(own.join(format!("{SESSION}.ahead.json"))).expect("the file is taken away");
    let mut asks = tern_lays(&node, vec![laid(4)]).await;

    let answered = answers(&node, &of_harbour()).await;
    let why = answered["Err"].as_str().expect("the pass is refused");
    assert!(
        why.starts_with("skiff bound no pass ahead of s-harbour to tern: ")
            && why.ends_with("; ask for it again, or carry the session with no pass"),
        "said by skiff, ending on the way: {why}"
    );
    assert!(why.chars().count() < 240, "and bounded: {why}");
    assert_eq!(
        asked_of_tern(&mut asks),
        [asks_of_tern().0],
        "tern held the hypha, and is asked to lay no pass"
    );
    assert_eq!(mark(&node), [""; 0], "no mark is laid");
}

/// What skiff says where no link reaches tern for its ask to hold a
/// hypha.
const HOLD_UNASKED: &str = "skiff asked nothing, so no hypha is held for a pass ahead; ask \
                            again once a link reaches the landing machine: no link reaches \
                            tern now";

/// What skiff says of an answer of tern's that is no answer to an
/// ask to hold a hypha.
const NO_HOLDS_ANSWER: &str = "tern answered an ask to hold a hypha for a pass ahead with what \
                               is no answer to one, so skiff binds no pass to it; carry the \
                               session with no pass";

/// What skiff says where the link that took its ask to hold a hypha
/// dropped and no link held for it.
const HOLD_UNHEARD: &str = "skiff's ask to hold a hypha for a pass ahead went unanswered, so \
                            tern may hold it; ask again once a link reaches tern, which holds \
                            nothing twice: the link to tern dropped before it answered";

/// The pass of [`SESSION`]'s scratch to tern, as the node's own
/// road names it.
fn pass_of_harbour() -> crate::ahead::Asked {
    crate::ahead::Asked {
        quest: HARBOUR.to_owned(),
        session: SESSION.to_owned(),
        to: "tern".to_owned(),
    }
}

// An ask to hold a hypha goes the road an ask to lay goes, and was
// answered in a lay's words where it went unasked or was answered
// amiss: its asker read that no pass was laid, of a step that lays
// none. Each is said of the hold, and binds nothing.
#[tokio::test]
async fn a_hold_unasked_or_answered_amiss_is_said_of_the_hold_and_binds_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);

    assert_eq!(
        node.bind_ahead_as_node(&pass_of_harbour()).await,
        Err(HOLD_UNASKED.to_owned()),
        "a hold no link reaches tern for is said in other words than a hold's"
    );
    assert_eq!(mark(&node), [""; 0], "and a mark binds the ahead file");

    let long = "w".repeat(241);
    for (name, amiss) in [
        ("no lay's", json!({"Ok": "Noted"})),
        (
            "past a lay's bounds",
            json!({"Ok": {"LaidAhead": {"why": long}}}),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = skiff_sending(dir.path(), PACKS_FOUR);
        passed(&node);
        let carries = json!({"machine": "tern", "weighs": true, "lays_ahead": true,
                             "binds_ahead": true});
        let mut asks = tern_lays_as(&node, &carries, amiss, vec![laid(4)]).await;

        assert_eq!(
            node.bind_ahead_as_node(&pass_of_harbour()).await,
            Err(NO_HOLDS_ANSWER.to_owned()),
            "an answer that is {name} is said in other words than a hold's"
        );
        assert_eq!(
            asked_of_tern(&mut asks),
            [asks_of_tern().0],
            "tern is asked to hold the hypha, once, its answer being {name}"
        );
        assert_eq!(
            mark(&node),
            [""; 0],
            "a mark binds the ahead file on an answer that is {name}"
        );
    }
}

// The link may drop under an ask to hold as under one to lay. The
// node asks again as a link takes tern's asks, and where none holds
// its asker is told what may stand there: that tern may hold the
// hypha, never that a lay may be running, which none is.
#[tokio::test]
async fn a_hold_whose_links_dropped_unanswered_is_asked_again_and_said_as_a_hold_that_may_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_sending(dir.path(), PACKS_FOUR);
    passed(&node);
    let terns_end = json!({"Carry": {"machine": "tern", "weighs": true, "lays_ahead": true,
                                     "binds_ahead": true}});

    let (mut lines, writing) = carried::carried(&node, &terns_end).await;
    let binding = node.clone();
    let mut bound =
        tokio::spawn(async move { binding.bind_ahead_as_node(&pass_of_harbour()).await });
    let handed = carried::handed(&mut lines, &mut bound).await;
    assert_eq!(
        handed["asked"],
        asks_of_tern().0,
        "tern's link is handed the ask to hold the hypha"
    );
    drop((lines, writing));

    let (mut lines, writing) = carried::carried(&node, &terns_end).await;
    let handed = carried::handed(&mut lines, &mut bound).await;
    assert_eq!(
        handed["asked"],
        asks_of_tern().0,
        "the link that reaches tern next is handed the same ask"
    );
    assert_eq!(
        crate::lines::said_holding("so it is asked again, which holds nothing twice"),
        [
            "an ask to hold a hypha for a pass ahead lost its link to tern unanswered and a \
             link reaches it again, so it is asked again, which holds nothing twice"
        ],
        "the log says it asked again, of a hold"
    );
    drop((lines, writing));

    // The clock stands still but for what waits on it, so the time
    // the node waits for a link passes at once, and none comes.
    tokio::time::pause();
    let waited = tokio::time::timeout(Duration::from_secs(200), &mut bound).await;
    tokio::time::resume();
    assert_eq!(
        waited
            .expect("the node answers once its wait for a link is over")
            .expect("the bind ends"),
        Err(HOLD_UNHEARD.to_owned()),
        "a hold no link held for is said in other words than a hold's"
    );
    assert_eq!(mark(&node), [""; 0], "and a mark binds the ahead file");
}
