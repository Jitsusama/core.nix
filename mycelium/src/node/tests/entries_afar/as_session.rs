//! A session's entries asked as a session: read for the session
//! this node's book of starts says asked the start of the hold
//! this node's own record says the session asked for began in,
//! over its maker's link, and for no other. Every other ask is
//! refused in words that name the session that asked, the session
//! asked for and the machine whose node answers, with no reader
//! hearing of it; and an ask in no ask's shape is refused first, in
//! that shape's own words.

use super::*;

/// The line a link's end writes its node for such an ask and, after
/// it, the line a node whose book keeps no start of the session
/// asked for answers: one text for this file's case and a link's.
const LINES: &str = include_str!("../../../wire/tests/entries_as.jsonl");

/// The hold each case's book says the session asked for began in.
pub(in crate::node::tests) const HOLD: &str = "5e551011";

/// Hands `node` the ask `line` on a connection of its own, as the
/// end of a link writes it, and answers what the node says there.
async fn handed(node: &Shared<Memory>, line: &str) -> Said {
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    asking
        .write_all(format!("{line}\n").as_bytes())
        .await
        .expect("the ask is written whole");
    BufReader::new(asking).lines()
}

/// Asks `node` for what `entries` names as the session `asker`, as
/// its link's end says `from` asked, proven and made as given, and
/// answers what the node says there.
pub(super) async fn asked_by(
    node: &Shared<Memory>,
    (from, proven, made): (&str, bool, bool),
    asker: &str,
    entries: Value,
) -> Said {
    let mut ask = json!({"from": from, "asker": asker, "asked": entries});
    if proven {
        ask["proven"] = json!(true);
    }
    if made {
        ask["made"] = json!(true);
    }
    handed(node, &json!({"EntriesAs": ask}).to_string()).await
}

/// Asks `node` for what `entries` names as the session `asker`, as
/// the end of tern's link writes the ask, proven and made, and
/// answers what the node says there.
pub(super) async fn asked_as(node: &Shared<Memory>, asker: &str, entries: Value) -> Said {
    asked_by(node, (MAKER, true, true), asker, entries).await
}

/// Keeps in `node`'s book of starts that the hold [`HOLD`] here
/// began as a start `relayed` relayed to it, where one did, whose
/// node said the session `asker` asked it, where it said one.
fn booked(node: &Shared<Memory>, relayed: Option<&str>, asker: Option<&str>) {
    booked_as(node, HOLD, relayed, asker);
}

/// Keeps in `node`'s book of starts that the hold `held` here
/// began as [`booked`] says of [`HOLD`]. A start relayed here is
/// kept as one taken as its maker's, the person's: of an agent's
/// relay the book reads no word of who asked.
pub(in crate::node::tests) fn booked_as(
    node: &Shared<Memory>,
    held: &str,
    relayed: Option<&str>,
    asker: Option<&str>,
) {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut who = json!({"by": {"cell": "4UHC5Q"}, "at": at, "words": "7e".repeat(32)});
    if let Some(asker) = asker {
        who["asker"] = json!(asker);
    }
    let by = if relayed.is_some() {
        json!("Person")
    } else {
        json!({"Agent": "strict"})
    };
    let mut line = json!({"at": at, "by": by, "started_by": "4UHC5Q",
                          "program": "pi", "asked": who});
    if let Some(relayed) = relayed {
        line["relayed_from"] = json!(relayed);
    }
    let start: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = node.starts.admit(start).expect("it may start");
    let landed = (node.machine.clone(), held.to_owned());
    node.starts.keep(admitted, Ok(landed), 0);
}

/// Has `node`'s own record give `session` the hold `held`, as a
/// look does that finds it there while the hold's command names
/// it.
fn seen_in(node: &Shared<Memory>, session: &str, held: &str) {
    seen_with(node, &[(session, false)], held);
}

/// Has `node`'s own record give each of `sessions` the hold
/// `held`, as a conversation a host runs where it is said beside
/// one, as a look does that finds them there while the hold's
/// command names each.
pub(in crate::node::tests) fn seen_with(
    node: &Shared<Memory>,
    sessions: &[(&str, bool)],
    held: &str,
) {
    let found: Vec<_> = (sessions.iter())
        .map(|&(session, hosted)| ended::sessions_held::Found {
            session,
            hold: held,
            hosted,
            left: false,
            spoke: None,
        })
        .collect();
    let named = sessions
        .iter()
        .flat_map(|&(session, _)| ["--session", session]);
    let command: Vec<String> = ["pi"].into_iter().chain(named).map(str::to_owned).collect();
    let living = ended::sessions_held::Hold {
        id: held,
        command: &command,
        since: "2026-12-09T00:00:00Z",
    };
    let looked = node
        .in_holds
        .look(&found, &[living], &[], jiff::Timestamp::now());
    assert!(looked.is_ok(), "wanted the look kept: {looked:?}");
    for (session, _) in sessions {
        assert!(
            node.in_holds.sits(session, held),
            "wanted the node's own record to give {session} the hold {held}"
        );
    }
}

/// Has `node` hold that `session` began in the hold [`HOLD`] here,
/// by its own record, and that the hold began as a start
/// `relayed` relayed to it, where one did, whose node said the
/// session `asker` asked it, where it said one.
pub(super) fn began(
    node: &Shared<Memory>,
    session: &str,
    relayed: Option<&str>,
    asker: Option<&str>,
) {
    booked(node, relayed, asker);
    seen_in(node, session, HOLD);
}

/// The line a node on `machine` refuses the session `asker` the
/// entries of `session` by, where what it holds of who started that
/// session `says` so.
pub(in crate::node::tests) fn refused(
    asker: &str,
    session: &str,
    machine: &str,
    says: &str,
) -> Value {
    json!({"Err": format!(
        "session {asker} reads none of session {session}'s entries: {machine}'s {says}; \
         ask its hypha for them"
    )})
}

/// What a node says of a session its own record gives no hold.
pub(in crate::node::tests) const NO_HOLD: &str = "node saw it begin in no hold";

/// What a node says where its book keeps no start of the hold a
/// session began in, or one that says no session asked it.
pub(in crate::node::tests) const NO_WORD: &str = "book of starts keeps no word of who started it";

/// What a node says where its book says another than the session
/// that asks, or that session on another machine, asked the start.
pub(in crate::node::tests) const ANOTHER: &str = "book of starts says another asked its start";

/// What a node says of a session whose hold its own record gives
/// more than one session.
pub(in crate::node::tests) const SHARED: &str =
    "node keeps more than one session in its hold, begun by one start";

/// What a node says of a session that said last in its hold that
/// it is a conversation a host runs.
pub(in crate::node::tests) const HOSTED: &str =
    "node reads it as a host's conversation, which no start began";

// An agent judges a session it started only where it can read what
// that session wrote, and every such read was the person's login's
// alone. The node a start was relayed to keeps the machine that
// relayed it and the session that machine's node proved asked it,
// and gives the session it sees begin the hold that start
// landed as: so that session's ask over that machine's link is
// read the entries, by this machine's own reader, as its maker's
// own ask is.
#[tokio::test]
async fn a_session_is_read_the_entries_of_a_session_it_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    let lines = format!("{}{}", entry("e1"), entry("e2"));
    reads(&mut node, dir.path(), "true", &lines);
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let said_before = crate::lines::said().len();
    let entries = json!({"session": "s-tern-02", "after": "e0"});

    let mut said = asked_as(&node, "s-osprey-01", entries.clone()).await;

    assert_eq!(
        next(&mut said).await,
        entering(),
        "wanted the session that started it answered, this machine's reader reading"
    );
    let (text, ended) = rest(&mut said).await;
    assert_eq!(text, lines, "wanted each line the reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "wanted its end after them");
    let handed = fs::read_to_string(dir.path().join("asked")).expect("what it was handed");
    assert_eq!(
        serde_json::from_str::<Value>(&handed).expect("an ask is JSON"),
        entries,
        "wanted its reader handed the entries asked, and nothing of who asked"
    );
    let told = "entries: \"tern\", the machine that made this one, is answered what";
    let said_since = crate::lines::said().split_off(said_before);
    assert!(
        said_since.iter().any(|line| line.contains(told)),
        "wanted the log to say a machine was answered, naming it: {said_since:?}"
    );
}

// The book keeps a pair, the machine that relayed a start and the
// session that machine's node proved asked it, and an id alone is
// another machine's word: so another session of that machine is
// refused, and so is the very id said from a machine beside. Each
// refusal names both sessions and this machine and ends on whose
// quest to ask; no reader hears of either.
#[tokio::test]
async fn a_session_is_read_no_entries_of_a_session_another_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let entries = json!({"session": "s-tern-02"});

    let mut another = asked_as(&node, "s-kite-07", entries.clone()).await;
    let mut beside = asked_by(&node, (BESIDE, true, false), "s-osprey-01", entries).await;

    assert_eq!(
        next(&mut another).await,
        refused("s-kite-07", "s-tern-02", "skiff", ANOTHER),
        "wanted another session of the machine that relayed it refused"
    );
    assert_eq!(
        next(&mut beside).await,
        refused("s-osprey-01", "s-tern-02", "skiff", ANOTHER),
        "wanted the id that asked it refused where another machine says it"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of either"
    );
}

// A start counted here was relayed by no machine, so the session
// its line names asked at this node, and the same id said over a
// link is another machine's session: refused as another's.
#[tokio::test]
async fn a_session_another_machine_names_is_read_no_entries_of_a_start_asked_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", None, Some("s-osprey-01"));

    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;

    assert_eq!(
        next(&mut said).await,
        refused("s-osprey-01", "s-tern-02", "skiff", ANOTHER),
        "wanted a start no machine relayed to be no far session's"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}

// A start whose line says no session asked it is read to nobody,
// since a word left out is never a yes: one a node from before the
// word relayed, one the person asked, one an agent's relay kept
// nothing of. The refusal says the book keeps no word. A session
// this node saw begin in no hold is nobody's either, and the
// refusal says that of it.
#[tokio::test]
async fn a_session_whose_start_says_no_asker_is_read_to_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), None);

    let mut unsaid = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;
    let mut unkept = asked_as(&node, "s-osprey-01", json!({"session": "s-gull-09"})).await;

    assert_eq!(
        next(&mut unsaid).await,
        refused("s-osprey-01", "s-tern-02", "skiff", NO_WORD),
        "wanted a start that says no asker to be nobody's to read"
    );
    assert_eq!(
        next(&mut unkept).await,
        refused("s-osprey-01", "s-gull-09", "skiff", NO_HOLD),
        "wanted a session the node saw begin in no hold to be nobody's to read"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of either"
    );
}

// The book says who asked the start that began a hold, and never
// which session in the hold that start began: a program a hold
// runs may begin a session of its own there. So a hold this
// node's own record gives more than one session is read to no
// session, each of them refused to the very session the book
// names, in words that say why and end on whose quest to ask, and
// no reader hears of either.
#[tokio::test]
async fn a_session_in_a_hold_of_more_than_one_is_read_to_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    booked(&node, Some(MAKER), Some("s-osprey-01"));
    seen_with(&node, &[("s-tern-02", false), ("s-kite-07", false)], HOLD);

    let mut one = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;
    let mut other = asked_as(&node, "s-osprey-01", json!({"session": "s-kite-07"})).await;

    assert_eq!(
        next(&mut one).await,
        refused("s-osprey-01", "s-tern-02", "skiff", SHARED),
        "wanted one of two sessions in a hold refused the session the book names"
    );
    assert_eq!(
        next(&mut other).await,
        refused("s-osprey-01", "s-kite-07", "skiff", SHARED),
        "wanted the other of the two refused it as well"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of either"
    );
}

// A conversation a host runs begins as its host takes it up, by no
// start the book keeps: the hold it sits in began as its host's
// start, which says nothing of who asked for the conversation. So
// a session that said last in its hold that a host runs it is read
// to no session, the one the book names for that hold among them.
#[tokio::test]
async fn a_conversation_a_host_runs_is_read_to_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    booked(&node, Some(MAKER), Some("s-osprey-01"));
    seen_with(&node, &[("s-tern-02", true)], HOLD);

    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;

    assert_eq!(
        next(&mut said).await,
        refused("s-osprey-01", "s-tern-02", "skiff", HOSTED),
        "wanted a conversation a host runs refused the session the book names for its hold"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}

// The book's pair is kept only of a relay taken as its maker's, so
// an ask that names a pair the book keeps and is not its maker's
// own, over a link its key proved, from the link's own end, is some
// other asker's saying a link's words: refused in the one fixed
// line every such asker is, and no reader hears of it.
#[tokio::test]
async fn a_pair_the_book_keeps_is_read_to_its_makers_link_alone() {
    /// How a case asks: whether a session's process asks in the
    /// link's end's place, and whether the ask says its link's key
    /// proved the machine and that the machine made this one.
    type Case = (&'static str, bool, (bool, bool));
    let cases: [Case; 3] = [
        ("over a link no key proved", false, (false, true)),
        ("not said to have made this one", false, (true, false)),
        (
            "a session's process saying a link's words",
            true,
            (true, true),
        ),
    ];
    for (what, a_sessions, (proven, made)) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = made_by_tern(dir.path());
        asks_as(dir.path(), a_sessions);
        reads(&mut node, dir.path(), "true", &entry("e1"));
        began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
        let entries = json!({"session": "s-tern-02"});

        let mut said = asked_by(&node, (MAKER, proven, made), "s-osprey-01", entries).await;

        assert_eq!(
            next(&mut said).await,
            json!({"Err": ONLY_ITS_MAKER}),
            "{what}: wanted it refused in the one fixed line"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "{what}: wanted no reader to hear of it"
        );
    }
}

// A session the book says began here and the record shows on
// another machine was carried on: this node asks no machine on, so
// the session that started it is refused, naming where it runs.
#[tokio::test]
async fn a_session_it_started_that_runs_elsewhere_is_refused_naming_where() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let far = on_quest(
        "s-tern-02",
        "FARAWY",
        BESIDE,
        "busy",
        "QEST-20261128-TERNAA",
    );
    node.lock().state.set_sessions(vec![far]);

    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "s-tern-02"})).await;

    assert_eq!(
        next(&mut said).await,
        json!({"Err": "that session runs on wren: a node asked over a link says the \
                       entries of its own machine's sessions alone"}),
        "wanted the session that started it told where it runs now"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}

// A presence is its writer's word: a program in the hold a session
// sprouted can write one under any id, naming its own hold, and the
// book then keeps that id among the sessions of the sprout's start.
// The session that asked that start is on another machine, where
// this judge alone stands between it and the entries, so the judge
// reads which hold a session began in from the node's own record
// and never from that list: a session so named that the node saw
// begin in no hold is refused, and so is one it saw begin in a hold
// the book keeps no start of.
#[tokio::test]
async fn a_session_a_presence_put_on_the_askers_start_is_read_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let at = jiff::Timestamp::now().as_millisecond();
    let named = ["s-heron-04", "s-kite-07"].map(|one| (one, Some((node.machine.as_str(), HOLD))));
    let over = node.starts.names(named, at);
    assert!(
        over.is_empty(),
        "wanted the start to keep each id a presence said"
    );
    seen_in(&node, "s-kite-07", "0b0e11ed");

    let mut unseen = asked_as(&node, "s-osprey-01", json!({"session": "s-heron-04"})).await;
    let mut elsewhere = asked_as(&node, "s-osprey-01", json!({"session": "s-kite-07"})).await;

    assert_eq!(
        next(&mut unseen).await,
        refused("s-osprey-01", "s-heron-04", "skiff", NO_HOLD),
        "wanted a session the node saw begin in no hold refused, whatever start keeps its id"
    );
    assert_eq!(
        next(&mut elsewhere).await,
        refused("s-osprey-01", "s-kite-07", "skiff", NO_WORD),
        "wanted a session judged by the hold the node saw it begin in, not the one a \
         presence named"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of either"
    );
}

// An agent that watches a session it started follows it, and a herd
// of such asks must crowd out no read: an ask made as a session
// takes the turns an ask made for the person over a link does, four
// reads and eight follows, each count its own. So with the four
// reads taken a follow is answered still, and a fifth read is
// refused at once, saying the count. The reader sleeps past the
// case's end, so each turn stays taken while the case asks.
#[tokio::test]
async fn a_follow_asked_as_a_session_takes_a_follows_turn_and_no_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "sleep 30", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let read = || json!({"session": "s-tern-02"});
    let mut answering = Vec::new();
    for nth in 1..=4 {
        let mut said = asked_as(&node, "s-osprey-01", read()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "wanted read {nth} of the four answered"
        );
        answering.push(said);
    }
    let follow = json!({"session": "s-tern-02", "follow": true});

    let mut followed = asked_as(&node, "s-osprey-01", follow).await;
    let mut fifth = asked_as(&node, "s-osprey-01", read()).await;

    assert_eq!(
        next(&mut followed).await,
        entering(),
        "wanted a follow answered beside the four reads, on a turn of its own"
    );
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": AS_SESSIONS_BUSY}),
        "wanted a fifth read refused at once, saying the count of its own kind"
    );
}

/// What a read asked as a session is refused with while four asked
/// so are being answered.
pub(super) const AS_SESSIONS_BUSY: &str = "4 asks by sessions over links for a session's \
                                           entries are being answered here already, the \
                                           most at once: ask again once one has ended";

/// What a follow asked as a session is refused with while eight
/// asked so are being answered.
const FOLLOWS_AS_SESSIONS_BUSY: &str = "8 asks by sessions over links to follow a session's \
                                        entries are being answered here already, the most at \
                                        once: ask without following, and follow again once \
                                        one has ended";

// An ask made as a session is an agent's, and agents ask in numbers
// no person does. Counted with the asks its maker makes for the
// person, four agents reading at once had the person's own read of
// a session here refused, and the person's four had every agent's.
// So each kind has four turns of its own, and a fifth of either is
// refused at once in its own kind's words.
#[tokio::test]
async fn reads_asked_as_sessions_and_for_the_person_take_none_of_each_others_turns() {
    let mut answering = Vec::new();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "sleep 30", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let read = || json!({"session": "s-tern-02"});
    for nth in 1..=4 {
        let mut said = asks(&node, (MAKER, true, true), read()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "wanted read {nth} of the four made for the person answered"
        );
        answering.push(said);
    }

    for nth in 1..=4 {
        let mut said = asked_as(&node, "s-osprey-01", read()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "wanted read {nth} asked as a session answered beside the person's four"
        );
        answering.push(said);
    }
    let mut a_sessions = asked_as(&node, "s-osprey-01", read()).await;
    let mut the_persons = asks(&node, (MAKER, true, true), read()).await;

    assert_eq!(
        next(&mut a_sessions).await,
        json!({"Err": AS_SESSIONS_BUSY}),
        "wanted a fifth read asked as a session refused in its own kind's words"
    );
    assert_eq!(
        next(&mut the_persons).await,
        json!({"Err": BUSY}),
        "wanted a fifth read made for the person refused as it was"
    );
}

// A follow holds its turn for as long as it is answered, so the
// follows agents leave open are bounded apart too: eight asked as
// sessions stand beside eight made for the person, and a ninth of
// either is refused in its own kind's words.
#[tokio::test]
async fn follows_asked_as_sessions_and_for_the_person_take_none_of_each_others_turns() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "sleep 30", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let follow = || json!({"session": "s-tern-02", "follow": true});
    let mut answering = Vec::new();
    for nth in 1..=8 {
        let mut said = asked_as(&node, "s-osprey-01", follow()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "wanted follow {nth} of the eight asked as a session answered"
        );
        answering.push(said);
    }

    for nth in 1..=8 {
        let mut said = asks(&node, (MAKER, true, true), follow()).await;
        assert_eq!(
            next(&mut said).await,
            entering(),
            "wanted follow {nth} made for the person answered beside the sessions' eight"
        );
        answering.push(said);
    }
    let mut a_sessions = asked_as(&node, "s-osprey-01", follow()).await;
    let mut the_persons = asks(&node, (MAKER, true, true), follow()).await;

    assert_eq!(
        next(&mut a_sessions).await,
        json!({"Err": FOLLOWS_AS_SESSIONS_BUSY}),
        "wanted a ninth follow asked as a session refused in its own kind's words"
    );
    assert_eq!(
        next(&mut the_persons).await,
        json!({"Err": FOLLOWS_BUSY}),
        "wanted a ninth follow made for the person refused as it was"
    );
}

// The kept text is what a link's end writes and what a node that
// saw the session asked for begin in no hold answers, so a link's
// case and this one hold one ask and one refusal between them.
#[tokio::test]
async fn entries_asked_as_a_session_given_no_hold_are_refused_as_the_kept_text_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    reads(&mut node, dir.path(), "true", &entry("e1"));
    let mut kept = LINES.lines();
    let ask = kept.next().expect("the kept text opens on the ask");
    let refusal = kept.next().expect("the kept text holds the refusal next");
    let refusal: Value = serde_json::from_str(refusal).expect("the kept refusal is JSON");

    let mut said = handed(&node, ask).await;

    assert_eq!(
        next(&mut said).await,
        refusal,
        "wanted skiff's node to answer the kept ask by the kept refusal, whole"
    );
    assert_eq!(
        refusal,
        refused("s-osprey-01", "s-tern-02", "skiff", NO_HOLD),
        "wanted the kept refusal to be the one of a session given no hold"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}

// A refusal's reader may show its first 240 characters, and each
// refusal says back two ids and a machine's name, each as long as it
// comes: 219 characters, 222, 204, 240 and 236 where both ids are
// the 36 a harness makes and the name is 34, so whose quest to ask
// is shown; and whole where each id is the longest its shape lets,
// 64 for the session that asks and 96 for the one asked for.
#[tokio::test]
async fn the_refusal_of_entries_asked_as_a_session_holds_ids_as_long_as_they_come() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    let machine = "kestrel-heron-kite-gull-wren-00001";
    node.machine = machine.to_owned();
    let asker = "0191e8a2-7c1d-7b3e-9f40-5a6b7c8d9e0f";
    let session = "0191e8a2-7c1d-7b3e-9f40-0f9e8d7c6b5a";
    began(&node, session, Some(MAKER), Some("s-osprey-01"));

    let mut said = asked_as(&node, asker, json!({"session": session})).await;
    let another = next(&mut said).await;
    let unbooked = "0191e8a2-7c1d-7b3e-9f40-000000000000";
    seen_in(&node, unbooked, "0b0e11ed");
    let mut said = asked_as(&node, asker, json!({"session": unbooked})).await;
    let no_word = next(&mut said).await;
    let unseen = "0191e8a2-7c1d-7b3e-9f40-111111111111";
    let mut said = asked_as(&node, asker, json!({"session": unseen})).await;
    let no_hold = next(&mut said).await;
    let (twin, twinned) = (
        "0191e8a2-7c1d-7b3e-9f40-222222222222",
        "0191e8a2-7c1d-7b3e-9f40-333333333333",
    );
    seen_with(&node, &[(twin, false), (twinned, false)], "5ba7ed01");
    let mut said = asked_as(&node, asker, json!({"session": twin})).await;
    let shared = next(&mut said).await;
    let conversation = "0191e8a2-7c1d-7b3e-9f40-444444444444";
    seen_with(&node, &[(conversation, true)], "0c0ffee0");
    let mut said = asked_as(&node, asker, json!({"session": conversation})).await;
    let hosted = next(&mut said).await;
    let (long, longest) = ("a".repeat(64), "b".repeat(96));
    let mut said = asked_as(&node, &long, json!({"session": longest})).await;
    let whole = next(&mut said).await;

    assert_eq!(
        another,
        refused(asker, session, machine, ANOTHER),
        "wanted the refusal whole of ids a harness makes"
    );
    assert_eq!(
        another.get("Err").and_then(Value::as_str).map(str::len),
        Some(219),
        "wanted that refusal 219 characters long: {another}"
    );
    assert_eq!(
        no_word.get("Err").and_then(Value::as_str).map(str::len),
        Some(222),
        "wanted the refusal of a hold the book keeps no start of 222 characters long: {no_word}"
    );
    assert_eq!(
        no_hold.get("Err").and_then(Value::as_str).map(str::len),
        Some(204),
        "wanted the refusal of a session given no hold 204 characters long: {no_hold}"
    );
    assert_eq!(
        shared.get("Err").and_then(Value::as_str).map(str::len),
        Some(240),
        "wanted the refusal of a hold of more than one session 240 characters long: {shared}"
    );
    assert_eq!(
        hosted.get("Err").and_then(Value::as_str).map(str::len),
        Some(236),
        "wanted the refusal of a conversation a host runs 236 characters long: {hosted}"
    );
    assert_eq!(
        whole,
        refused(&long, &longest, machine, NO_HOLD),
        "wanted the refusal whole of the longest ids"
    );
}

// The session asked for is said back in the refusal, so the entries
// asked are held to an ask's shape before anything is said of them:
// a name that is no id is refused in that shape's words, which say
// nothing of it back.
#[tokio::test]
async fn entries_asked_as_a_session_in_no_asks_shape_are_refused_in_that_shapes_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = made_by_tern(dir.path());
    reads(&mut node, dir.path(), "true", &entry("e1"));
    let mut said = asked_as(&node, "s-osprey-01", json!({"session": "../s-tern-02"})).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Err": "a session is named by its id, of letters, digits, - and _, 96 at most"}),
        "wanted the shape's own refusal, saying back nothing of the name asked"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}
