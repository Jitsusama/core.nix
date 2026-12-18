//! What the record of every end a node keeps can't know, beside
//! the cases of [`super::every_end`]: a presence the store left out
//! of a reading, and a record that began past the clock. And where
//! a fault made by hand in that record lived through those cases: a
//! file that says no beginning, an ask before the node looked, a
//! session that runs again with nothing new said, a mark that can't
//! be read, a look that changes nothing, a session coming back
//! through a turn, and a node started over a line that left at the
//! last time there is.

use super::every_end::{began, ended, looks, session};
use super::told_lost::{ended_here, started};
use super::*;

/// A time `days` ago, as a line of the file says one.
pub(super) fn seen(days: i64) -> String {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
    at.to_string()
}

/// Lays `lines` as the file of ends kept in `dir`.
pub(super) fn laid(dir: &Path, lines: &[Value]) {
    let said: String = lines.iter().map(|line| line.to_string() + "\n").collect();
    fs::write(dir.join("ends-work.jsonl"), said).expect("the file");
}

// Our round on #1687 (F1, F7, F15, F22): the store knows nothing of
// a session in two ways. A reading that came up short blinds the
// record; one that left a presence file out, as a file it may not
// open, gave up on or found cut short, is whole all the same, and
// its session is in no list: its kept end passed for ended still.
#[tokio::test]
async fn no_end_is_told_while_a_presence_is_left_out_of_the_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "both ended");

    store.give_up_presences(&["0e52"]);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "none as it is asked");
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "nor once the node looked");

    store.give_up_presences(&[]);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e52"],
        "each is once every presence reads"
    );
}

// The same round (F5, F10, F19, F24): a record that says it began
// later than the node's clock reads notes no end until then, so the
// log says so as the node starts over it.
#[tokio::test]
async fn a_record_that_began_past_the_clock_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), -1);
    let store = Memory::default();
    let _skiff = started(dir.path(), &store);
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("later than this node's clock reads")),
        "the log says the record began past the clock: {said:?}"
    );
}

// The file every node held on 8 December 2026 says no beginning: it
// kept who ended and who left, and nothing says since when. None of
// it is kept, and the record begins as the node starts over it.
#[tokio::test]
async fn a_file_that_says_no_beginning_keeps_none_of_its_lines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    laid(
        dir.path(),
        &[
            json!({"session": "0e58", "since": seen(1), "at": seen(1), "why": "ended"}),
            json!({"session": "0e59", "since": seen(1), "at": seen(1), "left": seen(1)}),
        ],
    );
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    assert!(
        ended(&skiff).is_empty(),
        "an end it says with no beginning is none this node knows"
    );
    let kept = fs::read_to_string(dir.path().join("ends-work.jsonl")).expect("the file");
    let first: Value = serde_json::from_str(kept.lines().next().unwrap_or_default())
        .expect("its first line reads");
    assert!(first["began"].is_string(), "it begins now: {kept}");
    assert!(!kept.contains("0e5"), "and keeps neither line: {kept}");
}

// A line kept says what was so when a node last looked, which may be
// a node that ran before this one: none is told until this one has
// looked for itself.
#[tokio::test]
async fn no_end_the_file_keeps_is_told_before_the_node_looks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    laid(
        dir.path(),
        &[
            json!({"began": seen(2)}),
            json!({"session": "0e58", "since": seen(1), "at": seen(1), "why": "ended"}),
        ],
    );
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    assert!(ended(&skiff).is_empty(), "none before it looks");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e58"], "and it is told once it has");
}

// A session that runs again with nothing new said, as one whose
// process was taken for gone and is back, stands: what it last said
// being as it was kept is not enough to say it ended still.
#[tokio::test]
async fn a_session_that_runs_again_with_nothing_new_said_is_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let at = json!({"at": seen(0)});
    session(&store, "0e51", false, 0, &at);
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51"], "it ended");
    session(&store, "0e51", true, 0, &at);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "it runs, so it is no end");
}

// Machine security's cases (20de1259): a mark of a park that is no
// small plain file, and park markers the node can't list, each say
// nothing of who is parked, so none is told until they read again.
#[tokio::test]
async fn a_mark_or_the_markers_that_cant_be_read_stop_every_end_until_they_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the holds' folder");
    let mut skiff = started(dir.path(), &store);
    skiff.parked = dir.path().join("parked");
    fs::create_dir_all(&skiff.parked).expect("the markers' folder");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "it is told while all reads");

    let mark = held.join("5e551053.kept");
    fs::write(&mark, "0".repeat(4097)).expect("a mark past what one holds");
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "none while a mark is too long");
    fs::remove_file(&mark).expect("the mark goes");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "and it is told again once it reads"
    );

    let shut = fs::Permissions::from_mode(0o000);
    fs::set_permissions(&skiff.parked, shut).expect("the markers shut");
    looks(&skiff);
    let told = ended(&skiff);
    let open = fs::Permissions::from_mode(0o700);
    fs::set_permissions(&skiff.parked, open).expect("the markers open");
    assert!(told.is_empty(), "none while the markers can't be listed");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "and it is told again once they can"
    );
}

// A look that changes nothing writes nothing: the file is the one it
// was, not one written again to say the same.
#[tokio::test]
async fn a_look_that_changes_nothing_leaves_the_file_as_it_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let file = dir.path().join("ends-work.jsonl");
    let stood = fs::metadata(&file).expect("the file").ino();
    looks(&skiff);
    looks(&skiff);
    assert_eq!(
        fs::metadata(&file).expect("the file").ino(),
        stood,
        "it was put whole no second time"
    );
}

// A session coming back through a turn stands to the look as to the
// ask: the look forgets it, so nothing kept says it ended once its
// turn is done and before its pi says it runs.
#[tokio::test]
async fn a_look_forgets_a_session_coming_back_through_a_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e55", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let file = dir.path().join("ends-work.jsonl");
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(kept.contains("0e55"), "it is kept as ended: {kept}");
    let sessions = skiff.lock().state.sessions();
    let _asked = {
        let mut inner = skiff.lock();
        inner
            .turns
            .ask("0e55", &sessions, tokio::time::Instant::now())
    };
    looks(&skiff);
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(!kept.contains("0e55"), "the look forgot it: {kept}");
}

// Our round on #1687 (council 000007, F9): a line that left is
// written with the latest its session could have spoken here, which
// another machine's word can put at the last time there is. A node
// started again over that line reads it, and stops at nothing.
#[tokio::test]
async fn a_node_starts_over_a_line_that_left_at_the_last_time_there_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&held, "5e551072");
    let_go.0.extend([holder, program]);
    let says = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string(),
                      "owner": {"pid": std::process::id()},
                      "wake": held.join("5e551072.wake")});
    store.start_here("0e72", says, true);
    let skiff = started(dir.path(), &store);
    fs::remove_file(held.join("5e551072.json")).expect("its record goes");
    ended_here(
        dir.path(),
        "5e551072",
        0,
        &json!({"code": 0, "asked": true}),
    );
    store
        .remove_own_presence("0e72")
        .expect("its presence goes");
    let there = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                       "busy": false, "state": "listening",
                       "at": jiff::Timestamp::MAX.to_string()});
    store.start_elsewhere("0e72", "kestrel", there);
    looks(&skiff);
    let file = dir.path().join("ends-work.jsonl");
    let kept = fs::read_to_string(&file).expect("the file");
    let line = (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == "0e72")
        .unwrap_or_else(|| panic!("the one that went on is kept: {kept}"));
    assert_eq!(
        line["until"],
        jiff::Timestamp::MAX.to_string(),
        "as having left by the last time there is: {line}"
    );
    drop(skiff);

    let again = started(dir.path(), &store);
    assert!(
        ended(&again).is_empty(),
        "and a node started over it reads on"
    );
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(kept.contains("0e72"), "keeping the line: {kept}");
}

/// The id of a session begun `ago` before now, as pi mints one, and
/// as a node does for a fork: a UUID version 7.
pub(super) fn minted(ago: jiff::SignedDuration, mark: u8) -> String {
    let at = (jiff::Timestamp::now() - ago).as_millisecond();
    crate::fork::new_id(u64::try_from(at).expect("after 1970"), [mark; 10])
}

/// Skiff as an agents' machine's node, started in `dir`: what it starts
/// runs as another account than its own, so every presence here was said on
/// its worker socket, and it has looked once already.
pub(super) fn worker_machine(dir: &Path, store: &Memory) -> Shared<Memory> {
    let mut skiff = started(dir, store);
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    looks(&skiff);
    skiff
}

/// Holds for real, as `hold`, a program started by `command`, as its
/// holder keeps it, and has it say `says` of `session` on skiff the
/// way an agents' machine's node keeps a presence said on its worker
/// socket: its owner is the node's, and its wake file, which names its
/// hold, is the node's word, by the process that said it.
pub(super) fn said_in(
    (store, folder): (&Memory, &Path),
    (hold, command): (&str, &[&str]),
    (session, says): (&str, &Value),
    let_go: &mut LetGo,
) {
    let (holder, program) = holds_for_real(folder, hold);
    let_go.0.extend([holder, program]);
    let record = folder.join(format!("{hold}.json"));
    let mut kept: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a record");
    kept["command"] = json!(command);
    fs::write(&record, kept.to_string()).expect("its record is kept");
    let mut body = json!({"session": session, "addresses": [session.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": folder.join(format!("{hold}.wake"))});
    for (key, value) in says.as_object().into_iter().flatten() {
        body[key] = value.clone();
    }
    store.start_here(session, body, true);
}

/// Ends the hold `hold` kept in `dir`, started by `command`, as
/// asked, its presence of `session` let go as an agents' machine's node
/// lets a session's go.
fn over(dir: &Path, store: &Memory, (hold, command): (&str, &[&str]), session: &str) {
    fs::remove_file(dir.join("held").join(format!("{hold}.json"))).expect("its record goes");
    let how = json!({"code": 0, "asked": true, "command": command});
    ended_here(dir, hold, 0, &how);
    store
        .remove_own_presence(session)
        .expect("its presence goes");
}

/// The line the file of ends in `dir` keeps of `session`, if any.
fn line_of(dir: &Path, session: &str) -> Option<Value> {
    let kept = fs::read_to_string(dir.join("ends-work.jsonl")).expect("the file");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == session)
}

// Our round on the answer by id (council 000011, F13) and on its
// first mend (000012): on a room every presence is said on the
// worker socket by some process of the one account its seats share,
// and a program a hold runs says one of any id it likes. The session
// then stood here, so the look forgot what the record kept of it, a
// line that it left too; it was the one last seen in that hold; and
// the hold's end was noted as that session's. So a lane that knew
// the id of a session carried away, or of one this node never knew,
// had it told ended here, and what was held in its name purged.
#[tokio::test]
async fn a_session_a_held_program_only_said_moves_nothing_on_a_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let day = jiff::SignedDuration::from_hours(24);
    let (carried, unknown) = (minted(day * 3, 1), minted(day * 4, 2));
    laid(
        dir.path(),
        &[
            json!({"began": seen(9)}),
            json!({"session": carried, "since": seen(1), "at": seen(1), "until": seen(1),
                   "to": "kestrel"}),
        ],
    );
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let holds = [("5e551081", &carried), ("5e551082", &unknown)];
    for (hold, session) in holds {
        let said = (session.as_str(), &json!({}));
        said_in((&store, &held), (hold, &["pi"]), said, &mut let_go);
    }
    looks(&skiff);
    for (hold, session) in holds {
        over(dir.path(), &store, (hold, &["pi"]), session);
    }
    looks(&skiff);
    let told = ended(&skiff);
    assert!(
        told.is_empty(),
        "a hold's end is the end of no session a program only said in it: {told:?}"
    );
    let line = line_of(dir.path(), &carried).expect("the one carried away is kept");
    assert_eq!(
        (&line["to"], line["why"].is_null()),
        (&json!("kestrel"), true),
        "as having left for kestrel still: {line}"
    );
}

// The same rounds (000012 F1, F17): the node places a presence in a
// hold by the process that said it, and one said from no hold, or
// one that says it is a host's, read as standing in none. So a line
// that says a session left was forgotten on such a presence too,
// and what the record knew of the leaving went with it.
#[tokio::test]
async fn one_kept_as_left_stays_so_whatever_is_said_of_it_from_no_hold_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let day = jiff::SignedDuration::from_hours(24);
    let (bare, hosted) = (minted(day * 3, 3), minted(day * 3, 4));
    let left = |session: &str| {
        json!({"session": session, "since": seen(1), "at": seen(1), "until": seen(1),
               "to": "kestrel"})
    };
    laid(
        dir.path(),
        &[json!({"began": seen(9)}), left(&bare), left(&hosted)],
    );
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    // One said by a process in no hold, and one a held program says
    // as a conversation of a host.
    let says = json!({"session": bare, "addresses": ["BARE"], "groups": [], "busy": false,
                      "state": "listening", "at": jiff::Timestamp::now().to_string()});
    store.start_here(&bare, says, true);
    let host = json!({"hosted": {"host": "h1", "conversation": "c1"}});
    let said = (hosted.as_str(), &host);
    said_in((&store, &held), ("5e551083", &["pi"]), said, &mut let_go);
    looks(&skiff);
    for session in [&bare, &hosted] {
        store.remove_own_presence(session).expect("it goes");
    }
    looks(&skiff);
    for session in [&bare, &hosted] {
        let line = line_of(dir.path(), session);
        assert_eq!(
            line.as_ref().map(|line| &line["to"]),
            Some(&json!("kestrel")),
            "{session} is kept as having left for kestrel still: {line:?}"
        );
    }
    assert!(ended(&skiff).is_empty(), "and no end is told");
}

// The same round (000012 F18): a presence that says it is parked
// reads as ended, and one nothing marks as a park to be woken was
// noted as ended for good, with no hold over. So a held program had
// any session it named told ended by saying it parked.
#[tokio::test]
async fn a_park_a_held_program_says_of_another_session_is_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let named = minted(jiff::SignedDuration::from_hours(72), 5);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let said = (named.as_str(), &json!({"state": "parked"}));
    said_in((&store, &held), ("5e551084", &["pi"]), said, &mut let_go);
    looks(&skiff);
    let told = ended(&skiff);
    assert!(
        told.is_empty(),
        "a park said of a session its hold is not for ends nothing: {told:?}"
    );
    assert_eq!(
        line_of(dir.path(), &named),
        None,
        "and nothing is kept of it"
    );
}

// The other side of the cases above, each as the fleet runs it: a
// hold's end is still the end of the session the hold is for. One
// pi began in the hold; one a start named, as an agents' machine's session
// is started again after its machine was (`--session`), as a fork is
// (`--session-id`) and as a carry arrives; none by a line laid in the book
// of starts, which a machine's node writes for none of them.
#[tokio::test]
async fn a_holds_end_is_the_end_of_the_session_it_is_for_on_a_machine() {
    const QUEST: &str = "QEST-20261115-HARBOR";
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let old = jiff::SignedDuration::from_hours(72);
    let began_here = minted(jiff::SignedDuration::from_secs(5), 6);
    let (reopened, forked, arrived) = (minted(old, 7), minted(old, 8), minted(old, 9));
    let arrival = crate::carry::arriving(
        QUEST,
        "kestrel",
        "skiff",
        &crate::carry::Done {
            session: arrived.clone(),
            started_before: None,
        },
        None,
    )
    .command;
    let arrival: Vec<&str> = arrival.iter().map(String::as_str).collect();
    let again = [
        "bash",
        "pi-session-reap",
        "/home/held",
        "fence",
        "--session",
        reopened.as_str(),
        "carry on",
    ];
    let fork = ["pi", "--fork", "/copy", "--session-id", forked.as_str()];
    let sessions: [(&str, &[&str], &String); 4] = [
        ("5e551085", &["pi"], &began_here),
        ("5e551086", &again, &reopened),
        ("5e551087", &fork, &forked),
        ("5e551088", &arrival, &arrived),
    ];
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    for (hold, command, session) in sessions {
        let said = (session.as_str(), &json!({}));
        said_in((&store, &held), (hold, command), said, &mut let_go);
    }
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "each runs");
    for (hold, command, session) in sessions {
        over(dir.path(), &store, (hold, command), session);
    }
    looks(&skiff);
    let mut told = ended(&skiff);
    told.sort();
    let mut all = [&began_here, &reopened, &forked, &arrived].map(String::clone);
    all.sort();
    assert_eq!(told, all, "each hold's own session ended with it");
}

// A session carried away from its own hold on an agents' machine: the
// hold's end comes first and the mark that kestrel started it comes later.
// Each look after judges that same end again, which is how the record
// learns where the session went. And a carry that brings it back, by a
// start that names it, is what forgets that line: it stands here
// again, and the end of the hold it came back into is noted of it:
// as an end where that hold began after what said it left, which
// the cases of one carried back hold, and as a leaving here, where
// the hold's holder says it began before the carry was ordered.
#[tokio::test]
async fn a_session_carried_from_a_machine_is_kept_as_left_until_a_start_brings_it_back() {
    const QUEST: &str = "QEST-20261115-HARBOR";
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let id = minted(jiff::SignedDuration::from_secs(5), 10);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let mut skiff = worker_machine(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let said = (id.as_str(), &json!({}));
    said_in((&store, &held), ("5e551089", &["pi"]), said, &mut let_go);
    looks(&skiff);
    let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    let carry = json!({"at": ordered.to_string(), "by": "person", "session": id,
                       "address": "0E98", "quest": QUEST, "from": "skiff", "to": "kestrel"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    over(dir.path(), &store, ("5e551089", &["pi"]), &id);
    looks(&skiff);
    let kept = line_of(dir.path(), &id).expect("the seat is kept");
    assert_eq!(
        (
            kept["until"].is_string(),
            &kept["to"],
            kept["why"].is_null()
        ),
        (true, &Value::Null, true),
        "as having left, for no machine yet: {kept}"
    );
    fs::write(
        handover.join(format!("{id}.started")),
        format!("{id}\nkestrel\nabc\n"),
    )
    .expect("a mark");
    looks(&skiff);
    let kept = line_of(dir.path(), &id).expect("the seat is kept");
    assert_eq!(
        (&kept["to"], kept["why"].is_null()),
        (&json!("kestrel"), true),
        "for kestrel, once its start there is marked: {kept}"
    );
    assert!(ended(&skiff).is_empty(), "and no end is told of it");

    let back = crate::carry::arriving(
        QUEST,
        "kestrel",
        "skiff",
        &crate::carry::Done {
            session: id.clone(),
            started_before: None,
        },
        None,
    )
    .command;
    let back: Vec<&str> = back.iter().map(String::as_str).collect();
    said_in((&store, &held), ("5e55108a", &back), said, &mut let_go);
    looks(&skiff);
    assert_eq!(line_of(dir.path(), &id), None, "it stands here again");
    over(dir.path(), &store, ("5e55108a", &back), &id);
    looks(&skiff);
    assert!(
        line_of(dir.path(), &id).is_some(),
        "and the end of the hold it came back into is noted of it"
    );
}

// The security reading of this mend's first head (11f91bd9): a seat
// whose hold is over, started again in a hold whose command names
// it in no way the node reads (`pi --continue`, a wrapper that takes
// the id from a file), keeps its old seat. Out of that seat it
// didn't stand, so its old hold's end was noted of it while it ran.
// A hold's end is the end of no session the node itself sees in a
// hold that lives here: the hold a presence is in is the node's own
// word, so a held program holds back another session's end no
// longer than its own hold lives.
#[tokio::test]
async fn an_old_holds_end_ends_no_session_the_node_sees_in_a_living_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let session = minted(jiff::SignedDuration::from_secs(5), 11);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let said = (session.as_str(), &json!({}));
    said_in((&store, &held), ("5e55108b", &["pi"]), said, &mut let_go);
    looks(&skiff);
    // Its hold ends, and it runs again in another before the next
    // look, started by a command that names no session.
    over(dir.path(), &store, ("5e55108b", &["pi"]), &session);
    let again = ["pi", "--continue"];
    said_in((&store, &held), ("5e55108c", &again), said, &mut let_go);
    looks(&skiff);
    let told = ended(&skiff);
    assert!(
        told.is_empty(),
        "one that runs here is not ended by a hold it ran in before: {told:?}"
    );
    assert_eq!(
        line_of(dir.path(), &session),
        None,
        "and nothing is kept of it"
    );
}

// Our round on that head (000013 F3, F11, F19): the same seat, where
// a look falls between its hold's end and its running again. It is
// kept as ended by then, truly; out of its seat it didn't stand, so
// that line was never forgotten, and it would be told ended the
// moment its presence went, as while its pi starts again in a hold
// that lives. One kept as ended that the node sees in a living hold
// is forgotten, as it was before seats were kept.
#[tokio::test]
async fn one_kept_as_ended_that_runs_again_in_any_living_hold_is_forgotten() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let session = minted(jiff::SignedDuration::from_secs(5), 12);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let said = (session.as_str(), &json!({}));
    said_in((&store, &held), ("5e55108d", &["pi"]), said, &mut let_go);
    looks(&skiff);
    over(dir.path(), &store, ("5e55108d", &["pi"]), &session);
    looks(&skiff);
    let kept = line_of(dir.path(), &session).expect("it is kept");
    assert_eq!(kept["why"], json!("ended"), "as ended: {kept}");
    let again = ["pi", "--continue"];
    said_in((&store, &held), ("5e55108e", &again), said, &mut let_go);
    looks(&skiff);
    assert_eq!(line_of(dir.path(), &session), None, "it runs here again");
}

// The same round (F6): a conversation a host runs says its presence
// from the host's hold, and the record never took a hold's end as
// the end of one: its host is started again and takes it up with no
// command naming it. So the end of a host's hold ends none of the
// conversations begun in it.
#[tokio::test]
async fn a_hosts_holds_end_ends_no_conversation_it_ran() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let hosted = minted(jiff::SignedDuration::from_secs(5), 13);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let host = json!({"hosted": {"host": "h1", "conversation": "c1"}});
    let said = (hosted.as_str(), &host);
    said_in((&store, &held), ("5e55108f", &["pi"]), said, &mut let_go);
    looks(&skiff);
    over(dir.path(), &store, ("5e55108f", &["pi"]), &hosted);
    looks(&skiff);
    let told = ended(&skiff);
    assert!(
        told.is_empty(),
        "a host's hold ended, and no conversation with it: {told:?}"
    );
    assert_eq!(
        line_of(dir.path(), &hosted),
        None,
        "and nothing is kept of it"
    );
}

// Our round on the second fix (000014 F6, F20): the same seat run
// again by a process in no hold at all, as one started by hand on a
// room is. The node sees it here and running, in no hold that could
// end, so its old hold's end is not its end, and one kept as ended
// is forgotten, as before seats were kept.
#[tokio::test]
async fn an_old_holds_end_ends_no_session_that_runs_here_in_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let session = minted(jiff::SignedDuration::from_secs(5), 14);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let said = (session.as_str(), &json!({}));
    said_in((&store, &held), ("5e551090", &["pi"]), said, &mut let_go);
    looks(&skiff);
    over(dir.path(), &store, ("5e551090", &["pi"]), &session);
    let bare = || {
        json!({"session": session, "addresses": ["BARE"], "groups": [], "busy": false,
               "state": "listening", "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": std::process::id()}})
    };
    store.start_here(&session, bare(), true);
    looks(&skiff);
    assert_eq!(
        line_of(dir.path(), &session),
        None,
        "it runs here, in no hold, so nothing is kept of it"
    );
    // And where a look falls while it runs nowhere, it is kept as
    // ended until it runs again.
    store.remove_own_presence(&session).expect("it goes");
    looks(&skiff);
    let kept = line_of(dir.path(), &session).expect("it is kept");
    assert_eq!(kept["why"], json!("ended"), "as ended: {kept}");
    store.start_here(&session, bare(), true);
    looks(&skiff);
    assert_eq!(line_of(dir.path(), &session), None, "it runs here again");
}
