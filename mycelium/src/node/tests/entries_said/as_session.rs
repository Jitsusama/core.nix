//! A session's entries asked at this node's own socket by a
//! session. The node proves which session asks. One it judges to
//! run looser than strictly fenced is read the entries of any
//! session the node keeps; a strictly fenced one, as each case's
//! is unless it says otherwise, those of a session it started,
//! judged as an ask made as a session over a link is, and of no
//! other; a session the record
//! shows on another machine is asked of that machine as the session
//! that asks. Sessions' asks take turns of their own, a few for all
//! of them and fewer for any one, so agents that ask at once refuse
//! one another and never the person.
//!
//! Each case hands the node's own answering a connection of its
//! making: it sets what the node's record of holds and its book
//! keep, which no socket served here can be told.

use super::super::entries_afar::as_session::{
    ANOTHER, HOLD, HOSTED, NO_HOLD, NO_WORD, SHARED, booked_as, refused, seen_with,
};
use super::*;

mod afar;

/// The session skiff's pi [`P7001`] runs, which each case's book
/// says asked the start of [`HOLD`].
const OSPREY: &str = "s-osprey-01";

/// The session skiff's pi [`P7002`] runs.
const HERON: &str = "s-heron-04";

/// The session skiff's pi [`P7003`] runs.
const GULL: &str = "s-gull-09";

/// The session each case's record gives [`HOLD`].
const BEGUN: &str = "s-tern-02";

/// A session tern runs, by the record.
const FAR: &str = "s-far-06";

/// The sessions that stand on skiff where a case counts turns: each
/// with its pi, the session it started and the hold that one began
/// in.
const STARTED: [(&str, i32, &str, &str); 3] = [
    (OSPREY, P7001, BEGUN, HOLD),
    (HERON, P7002, "s-kite-07", "0b0e11ed"),
    (GULL, P7003, "s-wren-05", "5ba7ed01"),
];

/// What a read by a session is refused with while four by sessions
/// are being answered by this machine's reader.
const SESSIONS_BUSY: &str = "4 asks by sessions for a session's entries are being answered \
                             here already, the most at once: ask again once one has ended";

/// What a follow by a session is refused with while eight by
/// sessions are being answered by this machine's reader.
const SESSIONS_FOLLOWS_BUSY: &str = "8 asks by sessions to follow a session's entries are \
                                     being answered here already, the most at once: ask \
                                     without following, and follow again once one has ended";

/// What a read by `session` is refused with while two of its own
/// are being answered.
fn ones_busy(session: &str) -> Value {
    json!({"Err": format!(
        "session {session} has 2 asks for a session's entries being answered here already, \
         the most one session has at once: ask again once one has ended"
    )})
}

/// What a follow by `session` is refused with while four of its own
/// are being answered.
fn ones_follows_busy(session: &str) -> Value {
    json!({"Err": format!(
        "session {session} has 4 asks to follow a session's entries being answered here \
         already, the most one session has at once: ask without following, and follow again \
         once one has ended"
    )})
}

/// What an ask is refused with where its process isn't known to be
/// the one that connected.
const TAKEN: &str = "the process that asked can't be told from one that took its number since";

/// The line skiff's node says first of entries the reader of
/// `machine` reads.
fn read_on(machine: &str) -> Value {
    json!({"Ok": {"Entering": {"machine": machine}}})
}

/// An ask to follow the entries of the session `session`.
fn follow_of(session: &str) -> Value {
    json!({"Entries": {"session": session, "follow": true}})
}

/// Stands `session` on skiff as one the pi `pid` owns, that pi
/// holding its log open, strictly fenced by its own word, and has
/// this process ask below that pi from here on.
fn stands(node: &Shared<Memory>, dir: &Path, session: &str, pid: i32) {
    stands_as(node, dir, (session, "strict", &[]), pid);
}

/// [`stands`], the session saying it runs in the fence `fence` and
/// goes by `addresses`: the node lists no session of its own
/// machine that says no address.
fn stands_as(
    node: &Shared<Memory>,
    dir: &Path,
    (session, fence, addresses): (&str, &str, &[&str]),
    pid: i32,
) {
    let owner = json!({"pid": pid, "startTicks": started_at(pid)});
    let at = jiff::Timestamp::now().to_string();
    let says = json!({"session": session, "addresses": addresses, "groups": [], "busy": false,
                      "state": "listening", "fence": fence, "at": at, "owner": owner});
    node.store.start_here(session, says, true);
    let socket = socket_in(dir);
    asks_below(&socket, pid);
    holds_log(&socket, pid, session);
}

/// Has skiff's `node` hold that `asker` asked here the start of the
/// hold `held`, by its book, and that `begun` began in that hold,
/// by its own record.
fn started(node: &Shared<Memory>, asker: &str, begun: &str, held: &str) {
    booked_as(node, held, None, Some(asker));
    seen_with(node, &[(begun, false)], held);
}

/// Skiff's node over `dir`, its reader sleeping past a case's end,
/// with each session of [`STARTED`] standing there as the starter
/// of its own.
fn three_started(dir: &Path) -> Shared<Memory> {
    reader_saying(dir, &entry("e1", 5), "sleep 30");
    let node = skiff_unserved(dir);
    for (asker, pid, begun, held) in STARTED {
        started(&node, asker, begun, held);
        stands(&node, dir, asker, pid);
    }
    node
}

/// Hands `node` the ask `ask` on a connection of its own, a line as
/// a client writes it, and answers what the node says there.
async fn asked(node: &Shared<Memory>, ask: &Value) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    let line = format!("{ask}\n");
    (asking.write_all(line.as_bytes()).await).expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// Has the first two sessions of [`STARTED`] each put `each` asks
/// that `ask` makes of the session it started, every one answered
/// by skiff's reader, and answers what holds those answers open,
/// the first session's first.
async fn two_ask(
    node: &Shared<Memory>,
    dir: &Path,
    each: usize,
    ask: fn(&str) -> Value,
) -> Vec<Said> {
    let mut answering = Vec::new();
    for (asker, pid, begun, _) in STARTED.into_iter().take(2) {
        asks_below(&socket_in(dir), pid);
        for nth in 1..=each {
            let mut said = asked(node, &ask(begun)).await;
            assert_eq!(
                next(&mut said).await,
                read_on("skiff"),
                "wanted ask {nth} of the {each} by {asker} answered"
            );
            answering.push(said);
        }
    }
    answering
}

// An agent judges a session it started only where it can read what
// that session wrote, and every read at a node's socket was the
// person's login's alone. The node proves which session asks, by
// the process that owns it, and its book says that session asked
// here the start of the hold its own record gives the one asked
// for: so that session is read the entries, by this machine's
// reader, which is handed nothing of who asked.
#[tokio::test]
async fn a_session_is_read_the_entries_of_a_session_it_started_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e1", 5), entry("e2", 5));
    reader_saying(dir.path(), &lines, "true");
    let node = skiff_unserved(dir.path());
    started(&node, OSPREY, BEGUN, HOLD);
    stands(&node, dir.path(), OSPREY, P7001);
    let ask = json!({"Entries": {"session": BEGUN, "after": "e0"}});

    let mut said = asked(&node, &ask).await;

    assert_eq!(
        next(&mut said).await,
        read_on("skiff"),
        "wanted the session that started it answered, skiff's reader reading"
    );
    let (text, ended) = rest(&mut said).await;
    assert_eq!(text, lines, "wanted each line the reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "wanted its end after them");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": BEGUN, "after": "e0"})),
        "wanted the reader handed the entries asked, and nothing of who asked"
    );
}

// Where sessions run as the node's own account the node keeps no
// record of which session each hold is for, so every session's
// ask for another's talk was refused there, and anywhere a session
// was read only what it had started: never one the person started
// himself, which is the one he asked why no cell could read. A
// session the node judges to run in the agent fence is one of his
// own in this realm, and is read the entries of any session the
// node keeps: one another session started, one a start with no
// asker began, one the node saw begin in no hold, and its own.
// An id the node keeps no session of is refused, saying so, since
// a reader reads a log by its id whatever realm wrote it.
#[tokio::test]
async fn a_session_in_the_agent_fence_is_read_any_session_the_node_keeps_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    started(&node, OSPREY, BEGUN, HOLD);
    booked_as(&node, "0b0e11ed", None, None);
    seen_with(&node, &[("s-kite-07", false)], "0b0e11ed");
    stands_as(&node, dir.path(), (GULL, "strict", &["9GULL9"]), P7003);
    stands_as(&node, dir.path(), (HERON, "fence", &["4HERON"]), P7002);
    node.read_sessions();

    // Each answer is read to its end before the next is asked,
    // so none waits on a turn another holds.
    let mut first = Vec::new();
    for session in [BEGUN, "s-kite-07", GULL, HERON] {
        let mut said = asked(&node, &entries_of(session)).await;
        first.push(next(&mut said).await);
        if first.last() == Some(&read_on("skiff")) {
            rest(&mut said).await;
        }
    }
    let mut unkept = asked(&node, &entries_of("s-wren-77")).await;

    assert_eq!(
        first[0],
        read_on("skiff"),
        "wanted a session another session here started read to one in the agent fence"
    );
    assert_eq!(
        first[1],
        read_on("skiff"),
        "wanted a session a start with no asker began, as the person's is, read too"
    );
    assert_eq!(
        first[2],
        read_on("skiff"),
        "wanted a session the node saw begin in no hold read by its listing alone"
    );
    assert_eq!(
        first[3],
        read_on("skiff"),
        "wanted the session that asks read its own"
    );
    assert_eq!(
        next(&mut unkept).await,
        refused(
            HERON,
            "s-wren-77",
            "skiff",
            "node keeps no session of that id"
        ),
        "wanted an id this node keeps no session of refused, saying so"
    );
}

// The book keeps who asked a start as a pair, the machine that
// relayed it and the session, so a strictly fenced session here is
// the one that asked only where the line says its id and no machine. Another
// session of this machine is refused, and so is this one of a
// start that says no asker, of a session the node saw begin in no
// hold, and of a start a session of its very id asked on another
// machine. Each refusal is the one an ask made as a session over a
// link is given, and no reader hears of any.
#[tokio::test]
async fn a_session_is_read_no_entries_here_of_a_session_it_did_not_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    started(&node, OSPREY, BEGUN, HOLD);
    booked_as(&node, "0b0e11ed", None, None);
    seen_with(&node, &[("s-kite-07", false)], "0b0e11ed");
    booked_as(&node, "5ba7ed01", Some("tern"), Some(HERON));
    seen_with(&node, &[("s-wren-05", false)], "5ba7ed01");
    stands(&node, dir.path(), HERON, P7002);

    let mut anothers = asked(&node, &entries_of(BEGUN)).await;
    let mut unsaid = asked(&node, &entries_of("s-kite-07")).await;
    let mut unseen = asked(&node, &entries_of("s-gull-09")).await;
    let mut afar = asked(&node, &entries_of("s-wren-05")).await;

    assert_eq!(
        next(&mut anothers).await,
        refused(HERON, BEGUN, "skiff", ANOTHER),
        "wanted a session another session here started refused"
    );
    assert_eq!(
        next(&mut unsaid).await,
        refused(HERON, "s-kite-07", "skiff", NO_WORD),
        "wanted a start that says no asker to be nobody's to read"
    );
    assert_eq!(
        next(&mut unseen).await,
        refused(HERON, "s-gull-09", "skiff", NO_HOLD),
        "wanted a session the node saw begin in no hold to be nobody's to read"
    );
    assert_eq!(
        next(&mut afar).await,
        refused(HERON, "s-wren-05", "skiff", ANOTHER),
        "wanted a start a session of its id asked on tern to be another's"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of any");
}

// The book says who asked the start of a hold, never which session
// in it that start began, and a conversation a host runs began by
// no start at all. So here as over a link: a hold the node's
// record gives more than one session, and a session that said last
// that a host runs it, are read to no session, the one the book
// names for the hold among them.
#[tokio::test]
async fn a_hold_of_more_than_one_and_a_hosts_conversation_are_read_to_no_session_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    booked_as(&node, HOLD, None, Some(OSPREY));
    seen_with(&node, &[(BEGUN, false), ("s-kite-07", false)], HOLD);
    booked_as(&node, "0c0ffee0", None, Some(OSPREY));
    seen_with(&node, &[("s-wren-05", true)], "0c0ffee0");
    stands(&node, dir.path(), OSPREY, P7001);

    let mut one_of_two = asked(&node, &entries_of(BEGUN)).await;
    let mut a_hosts = asked(&node, &entries_of("s-wren-05")).await;

    assert_eq!(
        next(&mut one_of_two).await,
        refused(OSPREY, BEGUN, "skiff", SHARED),
        "wanted one of two sessions in a hold refused the session the book names"
    );
    assert_eq!(
        next(&mut a_hosts).await,
        refused(OSPREY, "s-wren-05", "skiff", HOSTED),
        "wanted a conversation a host runs refused the session the book names for its hold"
    );
    assert_eq!(
        handed(dir.path()),
        None,
        "wanted no reader to hear of either"
    );
}

// A host's sessions share its process, so a tool a host runs for
// one of them, as its own child, is told from the others only by
// the session it names; and a harness asks for its sessions so. A
// node that takes the host's word reads such an asker as the
// session it names among those the host proves, and judges that
// session as any.
#[tokio::test]
async fn a_hosts_own_child_asks_as_the_session_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    let socket = socket_in(dir.path());
    started(&node, HERON, BEGUN, HOLD);
    let procs = procs_of(&socket);
    let host = procs.join(P7101.to_string());
    asks_below(&socket, P7101);
    for (nth, session) in [(3, HERON), (4, OSPREY)] {
        let owner = json!({"pid": P7101, "startTicks": started_at(P7101), "host": "work"});
        let at = jiff::Timestamp::now().to_string();
        let says = json!({"session": session, "addresses": [], "groups": [], "busy": false,
                          "state": "listening", "fence": "strict", "at": at, "owner": owner});
        node.store.start_here(session, says, true);
        let log = socket
            .with_file_name("sessions")
            .join("--home-joel--")
            .join(format!("2026-11-15T17-00-00-000Z_{session}.jsonl"));
        fs::create_dir_all(log.parent().expect("its folder")).expect("its folder is made");
        fs::write(&log, "{\"type\":\"session\"}\n").expect("the host's log of it is written");
        crate::stand_in::holds_open(&host.join("fd"), &nth.to_string(), &log);
    }
    hosts_sessions(&socket, P7101, &[OSPREY, HERON]);
    let closed = "node\0--disable-sigusr1\0/x/scripts/pi-host.ts\0background\0";
    fs::write(host.join("cmdline"), closed).expect("the host's command line is written");
    let scope = procs.join("sys/kernel/yama");
    fs::create_dir_all(&scope).expect("its folder is made");
    fs::write(scope.join("ptrace_scope"), "1\n").expect("the scope is written");
    let names = procs.join(std::process::id().to_string()).join("environ");
    fs::write(names, format!("PI_SESSION_ID={HERON}\0")).expect("its command names its session");

    let mut said = asked(&node, &entries_of(BEGUN)).await;

    assert_eq!(
        next(&mut said).await,
        read_on("skiff"),
        "wanted the host's child read what the session it names started"
    );
}

// A session the record shows on another machine is that machine's
// to judge: its node keeps the book and the record of the start.
// So the ask goes to the link that reaches it saying which session
// asks, never as the person's, whose ask that node would answer
// whole; and what comes back is said as the person's own ask of
// another machine is, this machine's reader hearing nothing.
#[tokio::test]
async fn a_session_elsewhere_is_asked_of_its_machine_as_the_session_that_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    stands(&node, dir.path(), OSPREY, P7001);
    let far = on_quest(FAR, "FARAWY", "tern", "busy", "QEST-20261128-TERNAA");
    node.lock().state.set_sessions(vec![far]);
    let mut terns = node.asks.entries_asked_of("tern");
    let ask = json!({"Entries": {"session": FAR, "after": "e0"}});

    let mut said = asked(&node, &ask).await;
    let (asker, entries, saying, answer) = tokio::select! {
        put = terns.recv() => put.expect("tern's link stands"),
        line = next(&mut said) => panic!("wanted the ask put to tern's link: {line}"),
    };
    let entering = Response::Entering {
        machine: "tern".to_owned(),
    };
    (answer.send(Ok(entering))).expect("the ask waits on its answer");
    (saying.send(crate::wire::Entered::Ended).await).expect("the ask waits on its end");

    assert_eq!(
        asker.as_ref().map(|one| one.session.as_str()),
        Some(OSPREY),
        "wanted the ask to say which session asks, and never to go as the person's"
    );
    assert_eq!(
        (entries.session.as_str(), entries.after.as_deref()),
        (FAR, Some("e0")),
        "wanted the entries asked put to tern as they were asked"
    );
    assert_eq!(
        next(&mut said).await,
        read_on("tern"),
        "wanted the session told tern's reader reads them"
    );
    assert_eq!(
        next(&mut said).await,
        json!("Ended"),
        "wanted what tern said after"
    );
    assert_eq!(
        handed(dir.path()),
        None,
        "wanted skiff's reader to hear nothing"
    );
}

// The machine a session runs on refuses in words that name the
// session that asks and the one asked for; the node that asked for
// it says them whole, after the machine they come from.
#[tokio::test]
async fn what_the_machine_a_session_runs_on_refuses_is_said_naming_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    stands(&node, dir.path(), OSPREY, P7001);
    let far = on_quest(FAR, "FARAWY", "tern", "busy", "QEST-20261128-TERNAA");
    node.lock().state.set_sessions(vec![far]);
    let mut terns = node.asks.entries_asked_of("tern");
    let Some(terns_word) = refused(OSPREY, FAR, "tern", NO_HOLD)
        .get("Err")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        panic!("wanted a refusal's words");
    };

    let mut said = asked(&node, &entries_of(FAR)).await;
    let (_, _, _, answer) = tokio::select! {
        put = terns.recv() => put.expect("tern's link stands"),
        line = next(&mut said) => panic!("wanted the ask put to tern's link: {line}"),
    };
    (answer.send(Err(terns_word.clone()))).expect("the ask waits on its answer");

    assert_eq!(
        next(&mut said).await,
        json!({"Err": format!("that session runs on tern: {terns_word}")}),
        "wanted tern's refusal whole, after the machine it came from"
    );
}

// An ask is held to an ask's shape before the judge reads it, so a
// name that is no id is refused a session in that shape's words,
// which say nothing of it back.
#[tokio::test]
async fn a_sessions_ask_in_no_asks_shape_is_refused_in_that_shapes_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    stands(&node, dir.path(), OSPREY, P7001);

    let mut said = asked(&node, &entries_of("../s-tern-02")).await;

    assert_eq!(
        next(&mut said).await,
        json!({"Err": "a session is named by its id, of letters, digits, - and _, 96 at most"}),
        "wanted the shape's own refusal, saying back nothing of the name asked"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of it");
}

// Who asks is judged by its process's number, and a number is
// taken again once its process ends. So an asker whose process
// began at another time than the node read as it took the
// connection up is refused as that, the person's own login and a
// proved session alike, and no reader hears of either.
#[tokio::test]
async fn a_process_that_took_its_askers_number_is_read_nothing_as_the_person_or_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let node = skiff_unserved(dir.path());
    let socket = socket_in(dir.path());
    started(&node, OSPREY, BEGUN, HOLD);
    for asker in ["the person's own login", "a session"] {
        if asker == "a session" {
            stands(&node, dir.path(), OSPREY, P7001);
        }
        began(&socket, 4242);
        // A word the node refuses at once, so by its answer the
        // node has read when the process at its connection began.
        let mut said = asked(&node, &json!("NoWordOfTheNodes")).await;
        let first = next(&mut said).await;
        assert!(
            first.get("Err").is_some(),
            "wanted a word the node has none of refused: {first}"
        );
        // The number it connected by is another process's by now:
        // one that began later.
        began(&socket, 4243);
        let ask = format!("{}\n", entries_of(BEGUN));
        let written = said.get_mut().get_mut().write_all(ask.as_bytes()).await;
        written.expect("the ask is written whole");

        assert_eq!(
            next(&mut said).await,
            json!({"Err": TAKEN}),
            "wanted {asker} whose number another process took refused as that"
        );
    }
    assert_eq!(
        handed(dir.path()),
        None,
        "wanted no reader to hear of either"
    );
}

// Agents ask in numbers no person does, so the reads sessions make
// here take turns of their own: four by all of them together, and
// a fifth is refused at once in words that say so. A follow by a
// session is no read, and the person's own read is answered beside
// the sessions' four.
#[tokio::test]
async fn reads_by_sessions_here_take_turns_of_their_own_and_none_of_the_persons() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = three_started(dir.path());
    let socket = socket_in(dir.path());
    let _answering = two_ask(&node, dir.path(), 2, entries_of).await;

    asks_below(&socket, P7003);
    let mut fifth = asked(&node, &entries_of("s-wren-05")).await;
    let fifth = next(&mut fifth).await;
    let mut follows = asked(&node, &follow_of("s-wren-05")).await;
    let followed = next(&mut follows).await;
    asks_as_the_person(&socket);
    let mut the_persons = asked(&node, &entries_of(BEGUN)).await;

    assert_eq!(
        fifth,
        json!({"Err": SESSIONS_BUSY}),
        "wanted a fifth read by a session refused at once, saying the sessions' count"
    );
    assert_eq!(
        followed,
        read_on("skiff"),
        "wanted a follow by that session answered beside the four reads"
    );
    assert_eq!(
        next(&mut the_persons).await,
        read_on("skiff"),
        "wanted the person's own read answered beside the sessions' four"
    );
}

// A follow holds its turn for as long as it is answered, so the
// follows sessions leave open here are bounded apart: eight by all
// of them together, a ninth refused at once, and a read by a
// session and the person's own follow answered beside the eight.
#[tokio::test]
async fn follows_by_sessions_here_take_turns_of_their_own_and_none_of_the_persons() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = three_started(dir.path());
    let socket = socket_in(dir.path());
    let _answering = two_ask(&node, dir.path(), 4, follow_of).await;

    asks_below(&socket, P7003);
    let mut ninth = asked(&node, &follow_of("s-wren-05")).await;
    let ninth = next(&mut ninth).await;
    let mut reads = asked(&node, &entries_of("s-wren-05")).await;
    let read = next(&mut reads).await;
    asks_as_the_person(&socket);
    let mut the_persons = asked(&node, &follow_of(BEGUN)).await;

    assert_eq!(
        ninth,
        json!({"Err": SESSIONS_FOLLOWS_BUSY}),
        "wanted a ninth follow by a session refused at once, saying the sessions' count"
    );
    assert_eq!(
        read,
        read_on("skiff"),
        "wanted a read by that session answered beside the eight follows"
    );
    assert_eq!(
        next(&mut the_persons).await,
        read_on("skiff"),
        "wanted the person's own follow answered beside the sessions' eight"
    );
}

// One agent that asks in a loop must not take every turn the
// sessions have: one session has two reads answered at once and
// four follows, each count its own, and its next is refused at
// once in words that name it, while another session's read is
// answered.
#[tokio::test]
async fn one_sessions_reads_and_follows_are_bounded_apart_from_anothers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = three_started(dir.path());
    let socket = socket_in(dir.path());
    asks_below(&socket, P7001);
    let mut answering = Vec::new();
    for (ask, most) in [(entries_of(BEGUN), 2), (follow_of(BEGUN), 4)] {
        for nth in 1..=most {
            let mut said = asked(&node, &ask).await;
            assert_eq!(
                next(&mut said).await,
                read_on("skiff"),
                "wanted ask {nth} of the {most} one session has at once answered: {ask}"
            );
            answering.push(said);
        }
    }

    let mut third = asked(&node, &entries_of(BEGUN)).await;
    let third = next(&mut third).await;
    let mut fifth = asked(&node, &follow_of(BEGUN)).await;
    let fifth = next(&mut fifth).await;
    asks_below(&socket, P7002);
    let mut anothers = asked(&node, &entries_of("s-kite-07")).await;

    assert_eq!(
        third,
        ones_busy(OSPREY),
        "wanted the session's third read refused at once, naming it"
    );
    assert_eq!(
        fifth,
        ones_follows_busy(OSPREY),
        "wanted the session's fifth follow refused at once, naming it"
    );
    assert_eq!(
        next(&mut anothers).await,
        read_on("skiff"),
        "wanted another session's read answered beside them"
    );
}

// A turn is held for as long as its ask is answered and no longer:
// with the sessions' four reads taken, two of them one session's,
// that session's next read is refused twice over, and once it lets
// one go both its own turn and the sessions' are the next ask's.
// Nothing tells an asker when a turn is free, so it asks again
// every few milliseconds until it is answered.
#[tokio::test]
async fn a_read_a_session_lets_go_gives_back_its_own_turn_and_the_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = three_started(dir.path());
    let answering = two_ask(&node, dir.path(), 2, entries_of).await;
    asks_below(&socket_in(dir.path()), P7001);
    let mut refused = asked(&node, &entries_of(BEGUN)).await;
    assert_eq!(
        next(&mut refused).await,
        ones_busy(OSPREY),
        "wanted the session's third read refused while its two are answered"
    );

    let mut answering = answering.into_iter();
    drop(answering.next());

    // Asked again every few milliseconds: nothing says a turn is
    // free.
    let taken = async {
        while next(&mut asked(&node, &entries_of(BEGUN)).await).await != read_on("skiff") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    (tokio::time::timeout(PATIENCE, taken).await)
        .expect("wanted a turn a session let go taken by its next read");
}

// An ask put to another machine is answered by that machine's
// reader, so it takes none of the turns this machine's reader has
// for sessions; but it is one of its session's own, here and over
// links together, or one agent could hold every link's turns. So a
// session's third read is refused whichever machine it is for and
// is put to no link, and with four reads by sessions under way on
// tern a read here is answered still.
#[tokio::test]
async fn asks_put_to_another_machine_hold_their_sessions_turn_and_none_of_this_readers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = three_started(dir.path());
    let socket = socket_in(dir.path());
    let far = on_quest(FAR, "FARAWY", "tern", "busy", "QEST-20261128-TERNAA");
    node.lock().state.set_sessions(vec![far]);
    let mut terns = node.asks.entries_asked_of("tern");
    let mut answering = Vec::new();
    for (asker, pid, ..) in STARTED.into_iter().take(2) {
        asks_below(&socket, pid);
        for nth in 1..=2 {
            let mut said = asked(&node, &entries_of(FAR)).await;
            let (_, _, saying, answer) = tokio::select! {
                put = terns.recv() => put.expect("tern's link stands"),
                line = next(&mut said) => panic!("wanted the ask put to tern's link: {line}"),
            };
            let entering = Response::Entering {
                machine: "tern".to_owned(),
            };
            (answer.send(Ok(entering))).expect("the ask waits on its answer");
            assert_eq!(
                next(&mut said).await,
                read_on("tern"),
                "wanted read {nth} of the two {asker} has on tern answered"
            );
            answering.push((said, saying));
        }
    }

    let mut third = asked(&node, &entries_of(FAR)).await;
    let third = next(&mut third).await;
    let mut here = asked(&node, &entries_of("s-kite-07")).await;
    let here = next(&mut here).await;
    asks_below(&socket, P7003);
    let mut anothers = asked(&node, &entries_of("s-wren-05")).await;

    assert_eq!(
        third,
        ones_busy(HERON),
        "wanted the session's third read refused, its two being answered on tern"
    );
    assert_eq!(
        here,
        ones_busy(HERON),
        "wanted its read of a session here refused as well, for the same two"
    );
    assert!(
        terns.try_recv().is_err(),
        "wanted no refused ask put to tern's link"
    );
    assert_eq!(
        next(&mut anothers).await,
        read_on("skiff"),
        "wanted a read here answered with four by sessions under way on tern"
    );
}
