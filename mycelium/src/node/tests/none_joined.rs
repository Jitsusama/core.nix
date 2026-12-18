//! The tests of the word a carry's arrival says that no terminal ever
//! joined the session it brings: what the node first asked says of it
//! to the machine it relays the arrival to, whatever the ask said, and
//! what the node an arrival is relayed to tells the holder it starts.
//!
//! Long because each reading that leaves or drops the word has a row
//! that stands up a node and asserts the whole line its log says.

use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{BESIDE, Keeps, MAKER, a_machine, declaring_none, relayed_as};
use super::starter_said::{arriving, ends_link_with};
use super::*;

/// The quest the sessions these tests carry are in.
const QUEST: &str = "QEST-20261107-HARBOR";

/// `start` as a relaying node sends it, or as an ask says it, saying
/// that none ever joined the session it brings: written and read as a
/// line is, so a build that knows no such word reads it too.
fn saying_none_joined(start: &Start) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["none_joined"] = json!(true);
    serde_json::from_value(said).expect("a start reads, whatever it says of its joins")
}

/// Whether the holder the start last relayed in `dir` began was told
/// that none ever joined its session, by the words its stand-in keeps.
fn holder_told(dir: &Path) -> bool {
    let words = fs::read_to_string(dir.join("given")).expect("the holder was given its words");
    words
        .split_whitespace()
        .any(|word| word == "--never-joined")
}

/// When the live holds these tests make began: seven seconds before
/// the id [`MADE`] says its session did.
const BEGAN: &str = "2024-12-07T15:17:40Z";

/// An id as pi makes one, which says its session began at
/// 2024-12-07T15:17:47.604Z, and one more that says the same.
const MADE: [&str; 2] = [
    "0193a1b2-c3d4-7e5f-8a6b-012345678901",
    "0193a1b2-c3d4-7e5f-8a6b-012345678902",
];

/// An id that says its session began at 2024-12-07T15:17:38.432Z,
/// before [`BEGAN`].
const OLDER: &str = "0193a1b2-a000-7e5f-8a6b-012345678903";

/// Has `session` seen on `skiff` in its hold `hold`, running there
/// where `lives` says so, and as a host's own where `hosted` does.
fn seen_in(skiff: &Shared<Memory>, session: &str, hold: &str, (lives, hosted): (bool, bool)) {
    let mut presence = json!({"session": session, "addresses": [format!("GONE{hold}")],
                              "groups": [], "busy": false, "state": "listening",
                              "at": jiff::Timestamp::now().to_string(),
                              "cwd": skiff.held, "wake": hold::wake(&skiff.held, hold)});
    if hosted {
        presence["hosted"] = json!({"by": "s-host"});
    }
    skiff.store.start_here(session, presence, lives);
    skiff.read_sessions();
}

/// Has `session` last seen on `skiff` in its hold `hold`, which is
/// over and kept as having counted `counted` of the terminals that
/// joined it.
fn ended_in(skiff: &Shared<Memory>, session: &str, hold: &str, counted: &Value) {
    fs::create_dir_all(&skiff.held).expect("its folder of holds");
    let ended = json!({"id": hold, "command": ["pi", "--session", session],
                       "since": "2026-12-09T07:00:00Z", "at": "2026-12-09T08:00:00Z",
                       "code": 0, "counted": counted});
    fs::write(hold::outcome::path(&skiff.held, hold), ended.to_string())
        .expect("how its last hold ended");
    seen_in(skiff, session, hold, (false, false));
}

/// Has `session` seen on `skiff` in its hold `hold`, which began at
/// [`BEGAN`] and lives, its holder a process that runs, last started
/// as `command` and counting `joined` terminals joined, where it
/// counts them, none since `unjoined_since` where it says a time.
fn lives_in(
    skiff: &Shared<Memory>,
    (session, hold): (&str, &str),
    command: &[&str],
    (joined, unjoined_since): (Option<u32>, Option<&str>),
) {
    fs::create_dir_all(&skiff.held).expect("its folder of holds");
    let record = hold::Held {
        id: hold.to_owned(),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        folder: skiff.held.clone(),
        holder: std::process::id(),
        pid: std::process::id(),
        parked: false,
        since: BEGAN.to_owned(),
        joined,
        unjoined_since: unjoined_since.map(str::to_owned),
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&record).expect("a record");
    fs::write(skiff.held.join(format!("{hold}.json")), record).expect("the record is written");
    let answers = std::os::unix::net::UnixListener::bind(skiff.held.join(format!("{hold}.sock")))
        .expect("its socket answers");
    // It answers for as long as the test runs, as a live holder's does.
    std::mem::forget(answers);
    seen_in(skiff, session, hold, (true, false));
}

/// How many starts tern was relayed, and what the newest says of its
/// session's joins, none where it says nothing.
fn relayed_last(relayed: &Mutex<Vec<Value>>) -> (usize, Option<Value>) {
    let relayed = relayed.lock().expect("no test panicked holding it");
    let last = relayed.last().and_then(|last| last.get("none_joined"));
    (relayed.len(), last.cloned())
}

/// The arrival at tern of `session`, carried from `from` in [`QUEST`]
/// by the person, under no name.
fn arrival(session: &str, from: &str) -> Start {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    Start {
        once: None,
        ..crate::carry::arriving(QUEST, from, "tern", &one, None)
    }
}

// The owner seat's terms of 9 December 2026 (240d6eae): the word is
// the node's own, as `carries` is, so what an ask says of it is never
// taken. Each of these says it, of a session whose hold here doesn't,
// or of a start that is no arrival of a session from here, and tern
// is relayed none of it.
#[tokio::test]
async fn an_arrival_sent_afar_never_says_none_joined_as_the_ask_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    skiff.held = dir.path().join("held");
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    // One left s-ferry's hold, s-kelp's says none ever joined, and
    // s-crane's does too, in a hold its host runs it in.
    let left = json!({"joined": 0, "unjoined_since": "2026-12-09T07:30:00Z"});
    ended_in(&skiff, "s-ferry", "e0d01", &left);
    ended_in(&skiff, "s-kelp", "e0d02", &json!({"joined": 0}));
    ended_in(&skiff, "s-crane", "e0d03", &json!({"joined": 0}));
    seen_in(&skiff, "s-crane", "e0d03", (false, true));
    // s-gull is seen in a hold that neither lives nor is kept.
    seen_in(&skiff, "s-gull", "e0d07", (false, false));
    // Holds that live: one a terminal is joined to, one a terminal
    // left, one begun after the session it names was, one whose
    // holder counts no joins, and one that says none ever joined a
    // session another hold, kept here, says a terminal left.
    let named = |session: &'static str| ["pi", "--session", session];
    let joined = (Some(1), None);
    lives_in(&skiff, ("s-heron", "e0d04"), &named("s-heron"), joined);
    let since = Some("2026-12-09T07:30:00Z");
    lives_in(
        &skiff,
        (MADE[1], "e0d05"),
        &["pi", "tidy"],
        (Some(0), since),
    );
    let began = (Some(0), Some(BEGAN));
    lives_in(&skiff, (OLDER, "e0d06"), &named(OLDER), began);
    lives_in(&skiff, ("s-smew", "e0d08"), &named("s-smew"), (None, None));
    ended_in(&skiff, "s-rail", "e0d10", &left);
    lives_in(
        &skiff,
        ("s-rail", "e0d09"),
        &named("s-rail"),
        (Some(0), None),
    );
    let mut shaped = arrival("s-kelp", "skiff");
    shaped.command.push("one word more".to_owned());
    let resumed = Start {
        command: named("s-kelp").map(str::to_owned).to_vec(),
        ..arrival("s-kelp", "skiff")
    };
    for (what, start) in [
        ("a session one left", arrival("s-ferry", "skiff")),
        ("a session whose hold is gone", arrival("s-gull", "skiff")),
        ("a session said to leave another", arrival("s-kelp", "wren")),
        ("a session its host runs", arrival("s-crane", "skiff")),
        ("a session one is joined to", arrival("s-heron", "skiff")),
        ("a session one left as it runs", arrival(MADE[1], "skiff")),
        ("a session older than its hold", arrival(OLDER, "skiff")),
        (
            "a session whose hold counts none",
            arrival("s-smew", "skiff"),
        ),
        (
            "a session one left a hold before",
            arrival("s-rail", "skiff"),
        ),
        ("a start only shaped as one", shaped),
        ("a start that is no arrival", resumed),
    ] {
        let had = relayed_last(&relayed).0;
        let said = saying_none_joined(&start);
        let began = (skiff.counted((By::Person, None), said, 0, Whither::Placed, None)).await;
        assert!(began.is_ok(), "the arrival of {what} begins: {began:?}");
        assert_eq!(
            relayed_last(&relayed),
            (had + 1, None),
            "the arrival of {what} says nothing of its joins, whatever the ask said"
        );
    }
}

// The same terms: the node an arrival is relayed to tells its holder
// so of nothing but a carry's arrival from the machine relaying it,
// word for word, asked by the end holding this node's claim on that
// machine over a link a key proved. Each of the rest begins as it did,
// its holder told nothing, so its session is listed from its arrival.
#[tokio::test]
async fn a_machine_tells_no_holder_none_joined_of_any_other_relay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    let said =
        |session: &str, from: &str| saying_none_joined(&arriving(&fenced, session, from, None));
    let mut shaped = said("s-crane", MAKER);
    shaped.command.push("one word more".to_owned());
    let nothing = saying_none_joined(&declaring_none(&fenced));
    for (what, marked, start) in [
        ("no key proved", (MAKER, false, true), said("s-auk", MAKER)),
        (
            "no claim held on",
            (BESIDE, true, false),
            said("s-wren", BESIDE),
        ),
        (
            "it leaves another than",
            (MAKER, true, true),
            said("s-kite", BESIDE),
        ),
        ("only shaped as one from", (MAKER, true, true), shaped),
        (
            "its own trees from",
            (MAKER, true, true),
            said(QUEST, MAKER),
        ),
        ("no arrival from", (MAKER, true, true), nothing),
        (
            "nothing said of its joins by",
            (MAKER, true, true),
            arriving(&fenced, "s-rook", MAKER, None),
        ),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{what} {marked:?} begins: {began:?}");
        assert!(
            !holder_told(dir.path()),
            "{what} {marked:?} has its holder told nothing of its joins"
        );
    }
    // An asker that speaks for no link, then sessions that run as the
    // node's own account, any of which may open its socket.
    let began_at = link.client_started;
    link.client_started = Some(311);
    for session in ["s-gull", "s-dove"] {
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), said(session, MAKER)).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        assert!(
            !holder_told(dir.path()),
            "{session}'s holder is told nothing of its joins"
        );
        (link.client_started, link.starts_apart) = (began_at, false);
    }
}

// The same terms, of the two things the machine asks past the word's shape:
// the claim, which the person's line asks itself, and what the machine kept
// of the session. An end that holds no claim on its maker has its word
// dropped; and so has the proved end, of a session a hold kept here says a
// terminal left, which is listed whatever another machine says of it.
#[tokio::test]
async fn a_machine_tells_no_holder_none_joined_unclaimed_or_against_a_hold_it_kept() {
    let bare = tempfile::tempdir().expect("a temporary folder");
    let (unclaimed, fenced) = a_machine(bare.path(), Keeps::AsAWorker, false);
    let start = saying_none_joined(&arriving(&fenced, "s-lark", MAKER, None));
    let began = relayed_as(&unclaimed, bare.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "an unclaimed end's begins: {began:?}");
    assert!(
        !holder_told(bare.path()),
        "an end holding no claim on its maker has its holder told nothing"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    link.held = dir.path().join("held");
    fs::create_dir_all(&link.held).expect("its folder of holds");
    let left = json!({"id": "e0d09", "command": ["pi", "--session", "s-ibis"],
                      "since": "2026-12-09T07:00:00Z", "at": "2026-12-09T08:00:00Z", "code": 0,
                      "counted": {"joined": 0, "unjoined_since": "2026-12-09T07:30:00Z"}});
    fs::write(hold::outcome::path(&link.held, "e0d09"), left.to_string())
        .expect("how its hold here ended");
    let start = saying_none_joined(&arriving(&fenced, "s-ibis", MAKER, None));
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "its arrival begins: {began:?}");
    assert!(
        !holder_told(dir.path()),
        "a session a hold kept here says a terminal left has its holder told nothing"
    );
}

// Joel, 9 December 2026: two of his sessions closed their windows and
// nothing said which, and the list that names them must not grow past
// his own windows (KP0L6A e9eb3f5e). A session a carry brought to
// another machine was listed there from its arrival on, its new
// holder's start being the time none had joined since, whether or not
// it ever had a window. The node that carries a session away reads
// the hold it ended in here, as it reads one it takes up again, and
// says on the arrival it relays where that hold says none ever joined.
#[tokio::test]
async fn an_arrival_sent_afar_says_none_ever_joined_a_session_whose_hold_here_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    skiff.held = dir.path().join("held");
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    // A hold over, told none ever joined; and two that live, as a
    // carried session's does while its carry asks the arrival: one
    // begun with its session, none joined since, and one told none
    // ever joined whose holder now runs the join its session named.
    ended_in(&skiff, "s-kelp", "e0d02", &json!({"joined": 0}));
    lives_in(
        &skiff,
        (MADE[0], "e0d03"),
        &["pi", "tidy"],
        (Some(0), Some(BEGAN)),
    );
    let joins = [
        "node",
        "carried-join.ts",
        "--session",
        "s-teal",
        "--to",
        "tern",
    ];
    lives_in(&skiff, ("s-teal", "e0d04"), &joins, (Some(0), None));
    for session in ["s-kelp", MADE[0], "s-teal"] {
        // Whether or not the ask says so, which is never read.
        let unsaid = arrival(session, "skiff");
        for start in [unsaid.clone(), saying_none_joined(&unsaid)] {
            let had = relayed_last(&relayed).0;
            let began = (skiff.counted((By::Person, None), start, 0, Whither::Placed, None)).await;
            assert!(
                began.is_ok(),
                "tern's node answers it as started: {began:?}"
            );
            assert_eq!(
                relayed_last(&relayed),
                (had + 1, Some(json!(true))),
                "{session}'s arrival says none ever joined it, as its hold here does"
            );
        }
    }
}

// And the node the arrival is relayed to keeps the word by the proof
// it keeps a starter said by: its holder is told none ever joined, so
// the session's record says no time it lost a terminal it never had.
#[tokio::test]
async fn a_machine_tells_the_holder_none_joined_where_a_proved_end_says_so_of_an_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    ends_link_with(&mut link, dir.path(), BESIDE);
    // The machine keeps how two holds ended: another session's, which a
    // terminal left, and one of s-heron's own that none ever joined.
    // Neither says a terminal joined a session that arrives.
    link.held = dir.path().join("held");
    fs::create_dir_all(&link.held).expect("its folder of holds");
    for (hold, session, counted) in [
        (
            "e0d11",
            "s-pipit",
            json!({"joined": 0, "unjoined_since": "2026-12-09T07:30:00Z"}),
        ),
        ("e0d12", "s-heron", json!({"joined": 0})),
    ] {
        let ended = json!({"id": hold, "command": ["pi", "--session", session],
                           "since": "2026-12-09T07:00:00Z", "at": "2026-12-09T08:00:00Z",
                           "code": 0, "counted": counted});
        fs::write(hold::outcome::path(&link.held, hold), ended.to_string())
            .expect("how a hold here ended");
    }
    // An order's arrival, which comes as its maker's relay and is the
    // person's; the person's carry's, marked, an agent's; and a machine
    // beside's, an agent's always.
    let ordered = saying_none_joined(&arriving(&fenced, "s-heron", MAKER, Some("WCJQSG")));
    let persons = Start {
        carries: true,
        ..saying_none_joined(&arriving(&fenced, "s-harbour", MAKER, None))
    };
    let besides = saying_none_joined(&arriving(&fenced, "s-wren", BESIDE, None));
    for (marked, start) in [
        ((MAKER, true, true), ordered),
        ((MAKER, true, true), persons),
        ((BESIDE, true, false), besides),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{marked:?} begins: {began:?}");
        assert!(
            holder_told(dir.path()),
            "{marked:?} has its holder told none ever joined its session"
        );
    }
}

// On the wire the word is said only where it is so, so a node from
// before it reads every start that says nothing of it as it did.
#[test]
fn a_start_says_none_joined_only_where_it_is_so() {
    let start = arrival("s-kelp", "skiff");
    let said = |start: &Start| serde_json::to_value(start).expect("a start is JSON");
    assert_eq!(said(&start).get("none_joined"), None, "left out where not");
    assert_eq!(
        said(&saying_none_joined(&start)).get("none_joined"),
        Some(&json!(true)),
        "and said where so"
    );
    // A word of another shape costs the start that word alone.
    for other in [
        json!(false),
        json!(null),
        json!(1),
        json!("yes"),
        json!([true]),
    ] {
        let mut odd = said(&start);
        odd["none_joined"] = other.clone();
        let read: Start = serde_json::from_value(odd).expect("it is still a start");
        assert_eq!(read, start, "{other} says nothing of its joins");
    }
}

/// The lines this thread's log holds past its first `past` that say
/// anything of the terminals that joined a session.
fn said_of_joins(past: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(past);
    said.filter(|line| {
        line.contains("no terminal ever joined") || line.contains("nothing of its terminals")
    })
    .collect()
}

/// What skiff's log says as it counts the arrival of `session`, which
/// a carry takes from it: that the arrival says none ever joined it,
/// or that it says nothing and `why`.
fn counted_line(session: &str, why: Option<&str>) -> String {
    match why {
        None => format!(
            "a carry takes {session:?} from here, and the hold it is seen in here says no \
             terminal ever joined it: its arrival says so where it is sent on"
        ),
        Some(why) => format!(
            "a carry takes {session:?} from here, and its arrival says nothing of its terminals, \
             so it is listed where it lands: {why}"
        ),
    }
}

/// What an agents' machine's log says of a start relayed from `from` that
/// says none ever joined `session`: that the word is kept, or that it is
/// dropped and `why`.
fn relayed_line(from: &str, session: &str, why: Option<&str>) -> String {
    // Quoted, as an asker's own words are; "its session" is the
    // node's, of a start that names none.
    let session = match session {
        "its session" => session.to_owned(),
        named => format!("{named:?}"),
    };
    let said = format!("a start relayed from {from:?} says that no terminal ever joined {session}");
    match why {
        None => format!("{said}, which is kept for its holder"),
        Some(why) => {
            format!("{said}, which is dropped, so it is listed from its start: {why}")
        }
    }
}

// The owner seat's order of 9 December 2026: the first build of this
// word was green and never said it in a real carry, and nothing a
// person could read said why. The log of the machine a session
// leaves says of each arrival it counts whether the arrival says the
// word, and where it says nothing, which of its own readings stopped
// it; each reading here is one our councils on the word (000101,
// 000102) found no test would miss.
#[tokio::test]
async fn the_log_says_of_an_arrival_sent_afar_what_it_says_of_its_joins_and_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    skiff.held = dir.path().join("held");
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    let left = json!({"joined": 0, "unjoined_since": "2026-12-09T07:30:00Z"});
    ended_in(&skiff, "s-kelp", "e0d02", &json!({"joined": 0}));
    ended_in(&skiff, "s-crane", "e0d03", &json!({"joined": 0}));
    seen_in(&skiff, "s-crane", "e0d03", (false, true));
    ended_in(&skiff, "s-rail", "e0d10", &left);
    let named = ["pi", "--session", "s-rail"];
    lives_in(&skiff, ("s-rail", "e0d09"), &named, (Some(0), None));
    // A terminal is joined to s-heron's hold, which lives.
    let named = ["pi", "--session", "s-heron"];
    lives_in(&skiff, ("s-heron", "e0d04"), &named, (Some(1), None));
    // s-pipit's presence names no wake file, so no hold.
    let bare = json!({"session": "s-pipit", "addresses": ["GONEPIPIT"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string(), "cwd": skiff.held});
    skiff.store.start_here("s-pipit", bare, false);
    skiff.read_sessions();
    let by_agent = (
        By::Agent(crate::declared::Kind::None),
        Some("s-asker".to_owned()),
    );
    for (session, by, why) in [
        ("s-kelp", (By::Person, None), None),
        ("s-kelp", by_agent, None),
        (
            "s-absent",
            (By::Person, None),
            Some("it isn't seen on this machine"),
        ),
        (
            "s-crane",
            (By::Person, None),
            Some("a pi host runs it, whose hold counts none of its terminals"),
        ),
        (
            "s-pipit",
            (By::Person, None),
            Some("its presence names no hold"),
        ),
        (
            "s-rail",
            (By::Person, None),
            Some("a hold kept here as ended names it and doesn't say none joined it"),
        ),
        (
            "s-heron",
            (By::Person, None),
            Some(
                "the hold it is seen in, living or kept as ended, isn't read to say none ever \
                 joined it",
            ),
        ),
    ] {
        let (past, had) = (crate::lines::said().len(), relayed_last(&relayed).0);
        let start = saying_none_joined(&arrival(session, "skiff"));
        let began = (skiff.counted(by, start, 0, Whither::Placed, None)).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        let says = why.is_none().then_some(json!(true));
        assert_eq!(
            relayed_last(&relayed),
            (had + 1, says),
            "what {session}'s arrival says of its joins"
        );
        assert_eq!(
            said_of_joins(past),
            [counted_line(session, why)],
            "what the log says of {session}'s arrival"
        );
    }
    // A start that is no arrival of a session from here has nothing
    // read for it and no line.
    let past = crate::lines::said().len();
    let other = saying_none_joined(&arrival("s-kelp", "wren"));
    let began = (skiff.counted((By::Person, None), other, 0, Whither::Placed, None)).await;
    assert!(began.is_ok(), "another machine's arrival begins: {began:?}");
    assert_eq!(said_of_joins(past), [""; 0], "nothing is said of it");
}

// The same order, of the two readings left: where sessions have
// seats, a session seen out of its own says nothing, its presence
// being some program's word of which hold to read; and an arrival
// that placement lands on the machine its session leaves has the
// word dropped, since no carry takes it anywhere. Neither had a test
// (000102, F18 and F25).
#[tokio::test]
async fn the_log_says_of_an_arrival_out_of_its_session_or_landing_here_that_it_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    skiff.held = dir.path().join("held");
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    ended_in(&skiff, "s-kelp", "e0d02", &json!({"joined": 0}));
    // Pinned to skiff itself, where its hold says none ever joined.
    let past = crate::lines::said().len();
    let here = Start {
        work: work(vec![Need::Machine("skiff".to_owned())]),
        ..arrival("s-kelp", "skiff")
    };
    let _ = (skiff.counted((By::Person, None), here, 0, Whither::Placed, None)).await;
    assert_eq!(relayed_last(&relayed).0, 0, "tern is relayed nothing");
    assert_eq!(
        said_of_joins(past),
        [
            counted_line("s-kelp", None),
            "the arrival of \"s-kelp\" lands on this machine, so its holder is told nothing of its \
             terminals: that none ever joined is said only to the machine a carry takes a \
             session to"
                .to_owned()
        ],
        "the word read is dropped where the arrival lands here"
    );
    // Sessions run as an account of their own, and s-kelp is in no
    // place this node keeps.
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    let past = crate::lines::said().len();
    let start = arrival("s-kelp", "skiff");
    let began = (skiff.counted((By::Person, None), start, 0, Whither::Placed, None)).await;
    assert!(began.is_ok(), "its arrival begins: {began:?}");
    assert_eq!(
        relayed_last(&relayed),
        (1, None),
        "it says nothing of its joins"
    );
    assert_eq!(
        said_of_joins(past),
        [counted_line("s-kelp", Some("it is seen out of its seat"))],
        "and the log says its seat is why"
    );
}

/// Why an agents' machine drops the word of a relay that is no arrival of a
/// session from the machine relaying it.
const NO_ARRIVAL: &str = "it is no arrival of a session a carry takes from that machine";

/// Why a machine whose sessions run as its node's own account drops
/// the word, whoever relays it.
const AS_ITS_NODE: &str = "this machine's sessions run as its node's own account, where no asker \
                           is taken for a link's end";

// The same order, at the machine an arrival is relayed to: of every
// start that says the word its log says whether it kept it, and
// which gate dropped it where it didn't, on an agent's relay and on
// one taken as the person's, whose gates no test told apart (000101,
// F6 and F14). A start that says nothing of its joins has no line.
#[tokio::test]
async fn the_log_says_of_a_relay_saying_none_joined_whether_it_is_kept_or_what_dropped_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    link.held = dir.path().join("held");
    fs::create_dir_all(&link.held).expect("its folder of holds");
    let left = json!({"id": "e0d09", "command": ["pi", "--session", "s-ibis"],
                      "since": "2026-12-09T07:00:00Z", "at": "2026-12-09T08:00:00Z", "code": 0,
                      "counted": {"joined": 0, "unjoined_since": "2026-12-09T07:30:00Z"}});
    fs::write(hold::outcome::path(&link.held, "e0d09"), left.to_string())
        .expect("how its hold here ended");
    let said =
        |session: &str, from: &str| saying_none_joined(&arriving(&fenced, session, from, None));
    let unproved = "no link's key proved that machine, or what asked isn't the end holding this \
                    node's claim on it";
    let mut shaped = said("s-crane", MAKER);
    shaped.command.push("one word more".to_owned());
    for (marked, start, session, why) in [
        ((MAKER, true, true), said("s-heron", MAKER), "s-heron", None),
        (
            (MAKER, false, true),
            said("s-auk", MAKER),
            "s-auk",
            Some(unproved),
        ),
        (
            (BESIDE, true, false),
            said("s-wren", BESIDE),
            "s-wren",
            Some(unproved),
        ),
        (
            (MAKER, true, true),
            said("s-kite", BESIDE),
            "s-kite",
            Some(NO_ARRIVAL),
        ),
        ((MAKER, true, true), shaped, "s-crane", Some(NO_ARRIVAL)),
        (
            (MAKER, true, true),
            said(QUEST, MAKER),
            "its session",
            Some(NO_ARRIVAL),
        ),
        (
            (MAKER, true, true),
            saying_none_joined(&declaring_none(&fenced)),
            "its session",
            Some(NO_ARRIVAL),
        ),
        (
            (MAKER, true, true),
            said("s-ibis", MAKER),
            "s-ibis",
            Some("a hold kept here as ended names its session and doesn't say the same"),
        ),
    ] {
        let past = crate::lines::said().len();
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{session} {marked:?} begins: {began:?}");
        assert_eq!(
            holder_told(dir.path()),
            why.is_none(),
            "what {session}'s holder is told {marked:?}"
        );
        assert_eq!(
            said_of_joins(past),
            [relayed_line(marked.0, session, why)],
            "what the log says of {session} {marked:?}"
        );
    }
    let past = crate::lines::said().len();
    let unsaid = arriving(&fenced, "s-rook", MAKER, None);
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), unsaid).await;
    assert!(began.is_ok(), "one saying nothing begins: {began:?}");
    assert_eq!(said_of_joins(past), [""; 0], "nothing is said of it");
    // An agent's relay from a machine beside, once the end that asks holds
    // the claim on it.
    ends_link_with(&mut link, dir.path(), BESIDE);
    let past = crate::lines::said().len();
    let besides = said("s-wren", BESIDE);
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), besides).await;
    assert!(began.is_ok(), "a room beside's begins: {began:?}");
    assert_eq!(said_of_joins(past), [relayed_line(BESIDE, "s-wren", None)]);
    // The same end and claim on a machine whose sessions run as its
    // node's own account, which takes no asker for a link's end: the
    // log says that, and blames no claim that is held (our council
    // 000116).
    link.starts_apart = false;
    let past = crate::lines::said().len();
    let besides = said("s-dove", BESIDE);
    let began = relayed_as(&link, dir.path(), (BESIDE, true, false), besides).await;
    assert!(
        began.is_ok(),
        "one to the node's own account begins: {began:?}"
    );
    assert_eq!(
        (holder_told(dir.path()), said_of_joins(past)),
        (
            false,
            vec![relayed_line(BESIDE, "s-dove", Some(AS_ITS_NODE))]
        )
    );
}

// The gates of a relay taken as the person's, each alone: an end that
// holds no claim on its maker, an asker that is no link's end, and,
// on a machine that keeps no maker and so takes every relay as the
// person's, one no link's key proved.
#[tokio::test]
async fn the_log_says_which_gate_of_the_persons_relay_dropped_none_joined() {
    let bare = tempfile::tempdir().expect("a temporary folder");
    let (unclaimed, fenced) = a_machine(bare.path(), Keeps::AsAWorker, false);
    let start = saying_none_joined(&arriving(&fenced, "s-lark", MAKER, None));
    let past = crate::lines::said().len();
    let began = relayed_as(&unclaimed, bare.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "an unclaimed end's begins: {began:?}");
    let unclaimed = "what asked doesn't hold this node's claim on that machine";
    assert_eq!(
        (holder_told(bare.path()), said_of_joins(past)),
        (false, vec![relayed_line(MAKER, "s-lark", Some(unclaimed))])
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut makerless, fenced) = a_machine(dir.path(), Keeps::None, true);
    ends_link_with(&mut makerless, dir.path(), MAKER);
    let start = saying_none_joined(&arriving(&fenced, "s-teal", MAKER, None));
    let past = crate::lines::said().len();
    let began = relayed_as(&makerless, dir.path(), (MAKER, false, true), start.clone()).await;
    assert!(began.is_ok(), "an unproved relay begins: {began:?}");
    let unproved = "no link's key proved that machine's relay";
    assert_eq!(
        (holder_told(dir.path()), said_of_joins(past)),
        (false, vec![relayed_line(MAKER, "s-teal", Some(unproved))])
    );
    // The same machine's asker as a process that began at another time than
    // the link's end did, so it speaks for no link.
    let began_at = makerless.client_started.replace(311);
    let past = crate::lines::said().len();
    let began = relayed_as(&makerless, dir.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "one from no link's end begins: {began:?}");
    let no_end = "what asked is no link's end";
    assert_eq!(
        (holder_told(dir.path()), said_of_joins(past)),
        (false, vec![relayed_line(MAKER, "s-teal", Some(no_end))])
    );
    // The link's end again, its key proved, on a machine whose
    // sessions run as its node's own account.
    (makerless.client_started, makerless.starts_apart) = (began_at, false);
    let start = saying_none_joined(&arriving(&fenced, "s-smew", MAKER, None));
    let past = crate::lines::said().len();
    let began = relayed_as(&makerless, dir.path(), (MAKER, true, true), start).await;
    assert!(
        began.is_ok(),
        "one to the node's own account begins: {began:?}"
    );
    assert_eq!(
        (holder_told(dir.path()), said_of_joins(past)),
        (
            false,
            vec![relayed_line(MAKER, "s-smew", Some(AS_ITS_NODE))]
        )
    );
}
