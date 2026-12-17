//! A session's entries asked as a session its own machine's node
//! says runs looser than strictly fenced: read a session this
//! node keeps, over a link whose key proved that machine, whoever
//! made which, whoever started the session asked for and whatever
//! quest it is on or none, but one on a quest that says another
//! realm or keeps its documents home. The word
//! is another node's, so it is weighed only as a link's end says
//! it of a machine its key proved; an id this node keeps no
//! session of is refused, and no reader hears of any refusal. What
//! the judge of what leaves answered is kept by its day, once for
//! each session and answer, so what stayed and why is counted.

use super::as_session::{began, refused};
use super::*;

/// What a node refuses such an ask with where no link's key proved
/// the machine it names, or what says so is no link's end.
const ONLY_A_LINK: &str = "a session of another machine is read what this machine's sessions \
                           wrote only as a link whose key proved that machine says it asks: \
                           ask through your own machine's node";

/// The line a node on `machine` refuses the session `asker`, of
/// another machine, the entries of `session` by where its quest
/// says it is another realm's, or keeps its documents home.
fn stays_here(asker: &str, session: &str, machine: &str) -> Value {
    json!({"Err": format!(
        "{machine}'s node gives {asker} none of {session}'s entries: its quest names another \
         realm or keeps its documents home; ask a session of that quest"
    )})
}

/// A quest skiff's store holds that names skiff's realm, whose
/// documents it sends by name.
const SENT: &str = "QEST-20261116-SKIFFS";

/// One that names skiff's realm, marked to keep its documents home.
const HOME: &str = "QEST-20261116-TERNS1";

/// One that names no realm, and one that names another than skiff's.
const NO_REALM: &str = "QEST-20261116-HERONS";
const ANOTHERS: &str = "QEST-20261116-WRENS2";

/// One that names skiff's realm twice, one in a front matter that
/// doesn't close, and one that names it below its front matter.
const TWICE: &str = "QEST-20261116-KITES3";
const OPEN: &str = "QEST-20261116-GULLS4";
const BELOW: &str = "QEST-20261116-OSPRY5";

/// One that names skiff's realm and another's, one that names
/// skiff's in quotes, and one that names another's in a front
/// matter that doesn't close.
const BOTH: &str = "QEST-20261116-KSTRL6";
const QUOTED: &str = "QEST-20261116-TERNS7";
const OPEN_ANOTHERS: &str = "QEST-20261116-HERON8";

/// Has skiff's store, under `dir`, hold the quests these cases
/// name, and `node`'s record list the session `s-tern-02` on this
/// machine, on the quest `quest` where one is given.
fn listed_on(node: &Shared<Memory>, dir: &Path, quest: Option<&str>) {
    let realm = format!("realm: {}", node.realm);
    for (id, readme) in [
        (SENT, format!("---\n{realm}\nstatus: active\n---\n# Row\n")),
        (HOME, format!("---\n{realm}\ndocuments: home\n---\n# Row\n")),
        (NO_REALM, "---\nstatus: active\n---\n# Row\n".to_owned()),
        (ANOTHERS, format!("---\n{realm}s\n---\n# Row\n")),
        (TWICE, format!("---\n{realm}\n{realm}\n---\n# Row\n")),
        (OPEN, format!("---\n{realm}\nstatus: active\n# Row\n")),
        (BELOW, format!("---\nstatus: active\n---\n{realm}\n")),
        (BOTH, format!("---\n{realm}\n{realm}s\n---\n# Row\n")),
        (
            QUOTED,
            format!("---\nrealm: {:?}\n---\n# Row\n", node.realm),
        ),
        (
            OPEN_ANOTHERS,
            format!("---\n{realm}s\nstatus: active\n# Row\n"),
        ),
    ] {
        let folder = dir.join("quests").join(id);
        fs::create_dir_all(&folder).expect("the quest's folder");
        fs::write(folder.join("README.md"), readme).expect("the quest's README");
    }
    let mut session = json!({
        "id": "s-tern-02", "address": "TERN02", "machine": "skiff", "groups": [],
        "state": "idle", "at": "2026-11-18T08:00:00Z",
    });
    if let Some(quest) = quest {
        session["quest"] = json!(quest);
    }
    let session = serde_json::from_value(session).expect("a session");
    node.lock().state.set_sessions(vec![session]);
}

/// Asks `node` for what `entries` names as the session `asker`,
/// said looser than strictly fenced, as its link's end says `from`
/// asked, `proven` or not and never as the machine that made this
/// one, and answers what the node says there.
async fn asked_looser(
    node: &Shared<Memory>,
    (from, proven): (&str, bool),
    asker: &str,
    entries: Value,
) -> Said {
    let mut ask = json!({"from": from, "asker": asker, "asked": entries, "looser": true});
    if proven {
        ask["proven"] = json!(true);
    }
    let (mut asking, answering) = UnixStream::pair().expect("a connection's two ends");
    tokio::spawn(serve(answering, node.clone()));
    asking
        .write_all(format!("{}\n", json!({ "EntriesAs": ask })).as_bytes())
        .await
        .expect("the ask is written whole");
    BufReader::new(asking).lines()
}

// The person asked why only his own login could read the talk of a
// session he had recorded on a machine in the cloud: a cell that
// reads no other's talk can judge none of its work, and the cell
// that would read it is as often on another of his machines. A
// node read a session over a link only what that session had
// started, and only the machine that made it. So a session its own
// node says runs looser than strictly fenced is read a session
// this node keeps on a quest of its realm whose documents it
// sends, one another session started among them, from a machine beside this one that
// didn't make it, whether a person works here or none does.
#[tokio::test]
async fn a_session_said_looser_is_read_a_session_this_node_may_send_over_a_proved_link() {
    for attended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut node, _) = a_machine(dir.path(), Keeps::AsAWorker, attended);
        asks_as(dir.path(), false);
        let lines = format!("{}{}", entry("e1"), entry("e2"));
        reads(&mut node, dir.path(), "true", &lines);
        began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
        listed_on(&node, dir.path(), Some(SENT));
        let said_before = crate::lines::said().len();
        let entries = json!({"session": "s-tern-02", "after": "e0"});

        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries.clone()).await;

        assert_eq!(
            next(&mut said).await,
            entering(),
            "attended {attended}: wanted a session another started read to one said looser"
        );
        let (text, ended) = rest(&mut said).await;
        assert_eq!(text, lines, "attended {attended}: each line, unchanged");
        assert_eq!(ended, json!("Ended"), "attended {attended}: then its end");
        let handed = fs::read_to_string(dir.path().join("asked")).expect("what it was handed");
        assert_eq!(
            serde_json::from_str::<Value>(&handed).expect("an ask is JSON"),
            entries,
            "attended {attended}: its reader is handed the entries, and nothing of who asked"
        );
        let told = "runs looser than strictly fenced is answered what this machine's sessions";
        let said_since = crate::lines::said().split_off(said_before);
        assert!(
            said_since.iter().any(|line| line.contains(told)),
            "attended {attended}: wanted the log to say such a session was answered"
        );
    }
}

// The word is the asking machine's node's, and a node takes it only
// from a link whose key proved that machine: said over a link no
// key proved, or by a session's own process that opened this socket
// and wrote a link's words, it reads nothing, in one fixed line
// that tells neither what this node keeps, and no reader hears.
#[tokio::test]
async fn a_session_said_looser_is_refused_unless_a_proved_links_end_says_so() {
    let entries = json!({"session": "s-tern-02"});
    for (case, proven, a_sessions) in [
        ("a link no key proved", false, false),
        ("a session's own process", true, true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = made_by_tern(dir.path());
        asks_as(dir.path(), a_sessions);
        reads(&mut node, dir.path(), "true", &entry("e1"));
        began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));

        let mut said = asked_looser(&node, (MAKER, proven), "s-osprey-01", entries.clone()).await;

        assert_eq!(
            next(&mut said).await,
            json!({ "Err": ONLY_A_LINK }),
            "{case}: wanted the word refused, though the book says this session started it"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "{case}: wanted no reader to hear of it"
        );
    }
}

// The person said that anything on a realm has the information
// anything else on it has: the realm is the bound, and the realm a
// session is of is the realm of the node that keeps it. So a
// session of another machine is read a session this node keeps
// whatever quest it is on, and on none: one on a quest that names
// no realm, one whose quest's README can't be read to say, one on
// a quest the store holds none of, one the record lists on no
// quest or doesn't list, and one kept by a node with no store of
// quests are each read as one on a quest of the node's realm is,
// and the day's record says each may leave.
#[tokio::test]
async fn a_session_said_looser_is_read_a_session_this_node_keeps_on_no_quest_of_another_realm() {
    for (case, quest, store) in [
        ("a quest that names no realm", Some(Some(NO_REALM)), true),
        (
            "a quest that names its realm twice",
            Some(Some(TWICE)),
            true,
        ),
        (
            "a quest whose front matter doesn't close",
            Some(Some(OPEN)),
            true,
        ),
        (
            "a quest that names it below its front matter",
            Some(Some(BELOW)),
            true,
        ),
        (
            "a quest the store holds none of",
            Some(Some("QEST-20261116-GULLS9")),
            true,
        ),
        ("no quest", Some(None), true),
        ("a session the record doesn't list", None, true),
        ("a node with no store of quests", Some(Some(SENT)), false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = keeping_under(dir.path());
        asks_as(dir.path(), false);
        let lines = entry("e1");
        reads(&mut node, dir.path(), "true", &lines);
        began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
        if let Some(quest) = quest {
            listed_on(&node, dir.path(), quest);
        }
        if !store {
            node.shares = None;
        }
        let entries = json!({"session": "s-tern-02"});

        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries).await;

        assert_eq!(
            next(&mut said).await,
            entering(),
            "{case}: wanted a session this node keeps read to one of its realm"
        );
        let (text, ended) = rest(&mut said).await;
        assert_eq!(text, lines, "{case}: each line, unchanged");
        assert_eq!(ended, json!("Ended"), "{case}: then its end");
        assert_eq!(
            judged(&node),
            [json!({"road": "entries", "session": "s-tern-02", "answer": "may-leave"})],
            "{case}: wanted it kept that its words may leave"
        );
    }
}

// One thing a node can read says a session it keeps is none of its
// realm's: its quest. A session presents to its machine's first
// realm unless it is told another, so a node keeps sessions of
// quests that are another realm's, and what one wrote can't be
// taken back once another machine has it. So a session on a quest
// whose README says a realm that is not this node's to the letter,
// on any line of its front matter, closed or not, beside this
// node's or quoted, is read to no session of another machine, as
// one on a quest that keeps its documents home is, and no reader
// hears of it. Such a session is read on its own machine alone. A
// refusal's reader may show its first 240 characters, so the line
// is whole in them where both ids are the 36 a harness makes and
// the machine's name is 34.
#[tokio::test]
async fn a_session_said_looser_is_read_no_session_on_a_quest_of_another_realm_or_one_kept_home() {
    let entries = json!({"session": "s-tern-02"});
    let (id, name) = (
        "0191e8a2-7c1d-7b3e-9f40-5a6b7c8d9e0f",
        "kestrel-heron-kite-gull-wren-00001",
    );
    let longest = stays_here(id, id, name);
    assert_eq!(
        longest.get("Err").and_then(Value::as_str).map(str::len),
        Some(227),
        "wanted the refusal whole in what a reader shows: {longest}"
    );
    for (case, quest) in [
        ("a quest that keeps its documents home", HOME),
        ("a quest that names another realm", ANOTHERS),
        ("a quest that names its realm and another", BOTH),
        ("a quest that names its realm in quotes", QUOTED),
        (
            "a quest that names another in a front matter left open",
            OPEN_ANOTHERS,
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = made_by_tern(dir.path());
        asks_as(dir.path(), false);
        reads(&mut node, dir.path(), "true", &entry("e1"));
        began(&node, "s-tern-02", Some(MAKER), Some("s-kite-07"));
        listed_on(&node, dir.path(), Some(quest));

        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries.clone()).await;

        assert_eq!(
            next(&mut said).await,
            stays_here("s-kite-07", "s-tern-02", "skiff"),
            "{case}: wanted what it wrote kept on this machine"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "{case}: wanted no reader to hear of it"
        );
    }
}

// A reader reads a log by its id alone, whatever realm wrote it, so
// a session said looser is read the sessions this node keeps and no
// other id: one it keeps none of is refused, saying so, to the
// session that asked and before any reader hears of it.
#[tokio::test]
async fn a_session_said_looser_is_refused_an_id_this_node_keeps_no_session_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = keeping_under(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    let entries = json!({"session": "s-gull-77"});

    let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries).await;

    assert_eq!(
        next(&mut said).await,
        refused(
            "s-kite-07",
            "s-gull-77",
            "skiff",
            "node keeps no session of that id"
        ),
        "wanted an id this node keeps no session of refused, saying so"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
    assert_eq!(
        judged(&node),
        Vec::<Value>::new(),
        "wanted no line kept of an ask its judge was never asked of"
    );
}

/// Skiff, made by tern, keeping its state under `dir` as a node
/// that runs keeps it in its state's folder, so what it keeps of
/// its judge's answers can be read there.
fn keeping_under(dir: &Path) -> Shared<Memory> {
    let mut node = made_by_tern(dir);
    node.carries = dir.join("carries.jsonl");
    node
}

/// Each line `node` keeps of what its judge of what leaves this
/// machine answered, in the order of its days' files and of their
/// lines, each less the time it says, which must be one.
fn judged(node: &Shared<Memory>) -> Vec<Value> {
    let folder = node.carries.with_file_name("leaves");
    let mut days: Vec<PathBuf> = fs::read_dir(folder)
        .map(|kept| kept.flatten().map(|day| day.path()).collect())
        .unwrap_or_default();
    days.sort();
    let mut lines = Vec::new();
    for day in days {
        let named = day.file_stem().and_then(|name| name.to_str());
        let named = named.and_then(|name| name.parse::<jiff::civil::Date>().ok());
        assert!(
            named.is_some(),
            "a day's file is named by its date: {day:?}"
        );
        for line in fs::read_to_string(&day).expect("a day's file").lines() {
            let mut line: Value = serde_json::from_str(line).expect("a line is JSON");
            let at = line.as_object_mut().and_then(|line| line.remove("at"));
            let at = at
                .as_ref()
                .and_then(Value::as_str)
                .map(str::parse::<jiff::Timestamp>);
            assert!(matches!(at, Some(Ok(_))), "a line says when: {line}");
            lines.push(line);
        }
    }
    lines
}

// The outcome is that what leaves and what stays is counted: a
// judge nobody can read the answers of is taken on trust, which is
// how three changes reached a gate with the same gap. So each
// answer is kept as a line of its day's
// file beside the node's carries, naming the road, the session and
// the answer, once for each of the three however often it is
// asked: a session that polls another's talk grows no file.
#[tokio::test]
async fn what_the_judge_of_what_leaves_answers_is_kept_by_its_day_once_for_each_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = keeping_under(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    let entries = json!({"session": "s-tern-02"});

    listed_on(&node, dir.path(), Some(SENT));
    for _ in 0..2 {
        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries.clone()).await;
        assert_eq!(next(&mut said).await, entering(), "wanted it read");
        rest(&mut said).await;
    }
    listed_on(&node, dir.path(), Some(ANOTHERS));
    for _ in 0..2 {
        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries.clone()).await;
        assert_eq!(
            next(&mut said).await,
            stays_here("s-kite-07", "s-tern-02", "skiff"),
            "wanted it refused"
        );
    }

    assert_eq!(
        judged(&node),
        [
            json!({"road": "entries", "session": "s-tern-02", "answer": "may-leave"}),
            json!({"road": "entries", "session": "s-tern-02", "answer": "another-realm"}),
        ],
        "wanted one line for each answer, naming the road and the session and no more"
    );
}

// A count that says only «refused» can't tell a session of another
// realm's quest kept back from one whose quest keeps its documents
// home. So each line says which of the two reasons kept a
// session's words on this road.
#[tokio::test]
async fn why_a_sessions_words_stayed_is_kept_by_its_reason() {
    for (case, quest, answer) in [
        ("a quest that keeps its documents home", HOME, "kept-home"),
        (
            "a quest that names another realm",
            ANOTHERS,
            "another-realm",
        ),
        (
            "a quest that names its realm and another",
            BOTH,
            "another-realm",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = keeping_under(dir.path());
        asks_as(dir.path(), false);
        reads(&mut node, dir.path(), "true", &entry("e1"));
        began(&node, "s-tern-02", Some(MAKER), Some("s-kite-07"));
        listed_on(&node, dir.path(), Some(quest));
        let entries = json!({"session": "s-tern-02"});

        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries).await;

        assert_eq!(
            next(&mut said).await,
            stays_here("s-kite-07", "s-tern-02", "skiff"),
            "{case}: wanted what it wrote kept on this machine"
        );
        assert_eq!(
            judged(&node),
            [json!({"road": "entries", "session": "s-tern-02", "answer": answer})],
            "{case}: wanted its reason kept"
        );
    }
}

// The record is kept on the machine whose sessions are asked for,
// by whatever another machine asks, so it is held to a size: a
// day's file that has reached the most a day's holds takes no
// more, the answer is given all the same, and the log says once
// that the day's count stops there, so a reader of the file knows
// it is short.
#[tokio::test]
async fn a_days_record_of_what_was_judged_grows_no_further_once_it_is_full() {
    const MOST: usize = 1 << 20;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = keeping_under(dir.path());
    asks_as(dir.path(), false);
    reads(&mut node, dir.path(), "true", &entry("e1"));
    began(&node, "s-tern-02", Some(MAKER), Some("s-osprey-01"));
    listed_on(&node, dir.path(), Some(ANOTHERS));
    let folder = node.carries.with_file_name("leaves");
    fs::create_dir_all(&folder).expect("the folder");
    // Today's and tomorrow's, so a midnight between here and the
    // ask changes nothing.
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let days = [today, today.tomorrow().expect("a day after")];
    let days = days.map(|day| folder.join(format!("{day}.jsonl")));
    for day in &days {
        fs::write(day, vec![b'\n'; MOST]).expect("a full day's file");
    }
    let said_before = crate::lines::said().len();
    let entries = json!({"session": "s-tern-02"});

    for _ in 0..2 {
        let mut said = asked_looser(&node, (BESIDE, true), "s-kite-07", entries.clone()).await;
        assert_eq!(
            next(&mut said).await,
            stays_here("s-kite-07", "s-tern-02", "skiff"),
            "wanted it answered all the same"
        );
    }

    for day in &days {
        let holds = fs::metadata(day).expect("the day's file").len();
        assert_eq!(
            holds, MOST as u64,
            "wanted a full day's file left as it was"
        );
    }
    let said_since = crate::lines::said().split_off(said_before);
    let full = said_since
        .iter()
        .filter(|line| line.contains("the most a day's does"));
    assert_eq!(
        full.count(),
        1,
        "wanted it said once that the day's is full: {said_since:?}"
    );
}
