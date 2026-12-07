//! A lane that ended with no end asked, told to the cell that started
//! it and the owner its start named: one held here by what its holder
//! kept of how its program ended, one held elsewhere once its machine
//! said it ended and it came back nowhere, each once.

use super::*;

/// The findings of lanes ended with no end asked that `store` holds.
fn told_lost(store: &Memory) -> Vec<String> {
    store
        .message_ids(0)
        .iter()
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .map(|told| told.text)
        .filter(|text| text.contains("ended with no end asked"))
        .collect()
}

/// How many lanes `text`, a finding of them, lists.
fn listed(text: &str) -> usize {
    text.lines().filter(|line| line.starts_with("- ")).count()
}

/// Skiff's book in `dir` saying OAR001 started what is held as `held`
/// on `machine`, titled and owned as `more` says.
fn booked(dir: &Path, machine: &str, held: &str, more: &Value) {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                           "machine": machine, "held": held});
    for (key, value) in more.as_object().into_iter().flatten() {
        start[key] = value.clone();
    }
    let book = dir.join("starts.jsonl");
    let lines = fs::read_to_string(&book).unwrap_or_default();
    fs::write(book, format!("{lines}{start}\n")).expect("a book");
}

/// Stands the cell `address` in `store` as running on skiff.
fn runs_here(store: &Memory, address: &str) {
    let cell = json!({"session": format!("s-{address}"), "addresses": [address], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here(&format!("s-{address}"), cell, true);
}

/// Keeps in `dir`'s held folder how the hold `held` ended `minutes`
/// ago, as its holder writes it: `how` its code, signal, whether it
/// was asked and the process its program ran as.
fn ended_here(dir: &Path, held: &str, minutes: i64, how: &Value) {
    let folder = dir.join("held");
    fs::create_dir_all(&folder).expect("the held folder");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut outcome = json!({"id": held, "command": ["pi"],
                             "since": "2026-12-07T19:00:00Z", "at": at.to_string()});
    for (key, value) in how.as_object().into_iter().flatten() {
        outcome[key] = value.clone();
    }
    fs::write(folder.join(format!("{held}.ended")), outcome.to_string()).expect("kept");
}

/// Stands the session `id`, addressed `address`, in `store` as one of
/// skiff's whose process `pid` has gone.
fn ended_session(store: &Memory, id: &str, address: &str, pid: u32) {
    let lane = json!({"session": id, "addresses": [address], "groups": [],
                      "state": "idle", "owner": {"pid": pid},
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here(id, lane, false);
}

/// Stands the session `id`, addressed `address`, on `machine` in
/// `store`, held there as `held`, its presence last written `minutes`
/// ago.
fn lane_on(
    store: &Memory,
    (id, address): (&str, &str),
    (machine, held): (&str, &str),
    minutes: i64,
) {
    lane_saying(store, (id, address), (machine, held), minutes, &json!({}));
}

/// As [`lane_on`], its presence saying `more` besides.
fn lane_saying(
    store: &Memory,
    (id, address): (&str, &str),
    (machine, held): (&str, &str),
    minutes: i64,
    more: &Value,
) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut lane = json!({"session": id, "addresses": [address], "groups": [],
                          "state": "idle", "at": at.to_string()});
    lane[mesh::HELD_AS] = json!(held);
    for (key, value) in more.as_object().into_iter().flatten() {
        lane[key] = value.clone();
    }
    store.start_elsewhere(id, machine, lane);
}

/// Skiff's node over `dir`, holding what it holds in `dir`'s held
/// folder, as one started there judges its sessions and tells of the
/// idle and the lost among them in its first minute.
fn started(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    skiff.read_sessions();
    skiff.tell_idle();
    skiff
}

// On 7 December 2026 a lane's pi on a room was killed as the room ran
// short of memory. Its holder kept how it ended, and no cell was told:
// the cell that started it learned of it half an hour on, from a
// question to it refused.
#[tokio::test]
async fn a_lane_here_killed_with_no_end_asked_is_told_to_its_starter_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(
        dir.path(),
        "skiff",
        "5e551011",
        &json!({"title": "the oars"}),
    );
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let held = dir.path().join("held");
    let (holder, program) = holds_for_real(&held, "5e551011");
    let _let_go = LetGo(vec![holder, program]);
    // LANE01 runs in the hold, as its wake file's name says.
    let lane = |lives: bool| {
        let says = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                          "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": 4242},
                          "wake": held.join("5e551011.wake")});
        store.start_here("0e51", says, lives);
    };
    lane(true);
    let first = started(dir.path(), &store);
    assert_eq!(
        told_lost(&store).len(),
        0,
        "nothing is told of one that runs"
    );

    // Its program is killed: its holder keeps how, and lets its record go.
    fs::remove_file(held.join("5e551011.json")).expect("its record goes");
    ended_here(
        dir.path(),
        "5e551011",
        0,
        &json!({"signal": 9, "pid": 4242}),
    );
    lane(false);
    first.read_sessions();
    first.tell_idle();
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told of it: {told:?}");
    let text = &told[0];
    assert!(
        text.contains("LANE01 on skiff, held 5e551011, titled \"the oars\"")
            && text.contains("it was killed by signal 9"),
        "by its address, where it was held, its title and how it ended: {text}"
    );
    assert!(
        text.contains("its session is 0e51")
            && text.contains("mycelium start --need machine=MACHINE -- pi --session SESSION"),
        "with its session and the words that bring it back: {text}"
    );
    first.tell_idle();
    assert_eq!(
        told_lost(&store).len(),
        1,
        "once, however many minutes pass"
    );
    drop(first);

    let _again = started(dir.path(), &store);
    assert_eq!(
        told_lost(&store).len(),
        1,
        "and the node started again tells it of no end it told before"
    );
    let kept = fs::read_to_string(dir.path().join("lost-told-work.jsonl")).unwrap_or_default();
    assert!(
        kept.contains("OAR001") && kept.contains("skiff/5e551011"),
        "as its realm's own file beside the book keeps what it told: {kept:?}"
    );
}

// An end somebody asked for, a program that quit of its own accord and
// a hold that never started its program are no loss, and an end older
// than a day is told by no node that first runs this.
#[tokio::test]
async fn only_a_lane_whose_program_failed_unasked_in_the_last_day_is_lost() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["a1", "a2", "a3", "a4", "a5"] {
        booked(dir.path(), "skiff", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (session, pid) in [
        ("a1", 5001),
        ("a2", 5002),
        ("a3", 5003),
        ("a5", 5005),
        ("a7", 5007),
    ] {
        ended_session(&store, &format!("s-{session}"), "LANE01", pid);
    }
    ended_here(dir.path(), "a1", 2, &json!({"code": 137, "pid": 5001}));
    let asked = json!({"signal": 15, "asked": true, "pid": 5002});
    ended_here(dir.path(), "a2", 2, &asked);
    ended_here(dir.path(), "a3", 2, &json!({"code": 0, "pid": 5003}));
    ended_here(dir.path(), "a4", 2, &json!({}));
    ended_here(
        dir.path(),
        "a5",
        25 * 60,
        &json!({"signal": 9, "pid": 5005}),
    );
    // One the book names nobody for, as the person's own start.
    ended_here(dir.path(), "a7", 2, &json!({"signal": 9, "pid": 5007}));

    let _skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding tells of them: {told:?}");
    let text = &told[0];
    assert!(
        text.contains("held a1,") && text.contains("it exited 137"),
        "the one that exited with a failure is told: {text}"
    );
    assert_eq!(
        listed(text),
        1,
        "and none ended as asked, exited 0, never started, a day old or nobody's: {text}"
    );
}

// A node started since a lane was killed never saw it run, so it knows
// its session by the process its holder kept, which wrote the presence
// the session left. One it can't name so may be long since back under
// another hold, as each is once its machine starts again, so of the
// ends from before it began it tells only those it can name.
#[tokio::test]
async fn a_node_started_since_names_a_lane_by_the_process_its_holder_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["p1", "p2", "p3"] {
        booked(dir.path(), "skiff", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    ended_session(&store, "0e51", "LANE01", 4242);
    ended_here(dir.path(), "p1", 1, &json!({"signal": 9, "pid": 4242}));
    // Its holder said no process, or its session wrote a presence since.
    ended_here(dir.path(), "p2", 1, &json!({"signal": 9}));

    let skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told: {told:?}");
    assert!(
        told[0].contains("LANE01 on skiff, held p1,") && told[0].contains("its session is 0e51"),
        "of the one whose session the process names: {told:?}"
    );
    assert_eq!(listed(&told[0]), 1, "and of none it can't name: {told:?}");

    // One that ends as this node runs is told though it never saw it.
    ended_here(dir.path(), "p3", 0, &json!({"code": 1}));
    skiff.tell_idle();
    let told = told_lost(&store);
    assert_eq!(told.len(), 2, "its starter is told of it too: {told:?}");
    assert!(
        told[1].contains("a lane on skiff, held p3,")
            && told[1].contains("its session isn't known here"),
        "by its hold alone: {told:?}"
    );
}

// The owner a start named is told as its starter is, each where it
// runs on this machine: a cell elsewhere is told by its own machine's
// node, where that one's book names it.
#[tokio::test]
async fn the_owner_its_start_named_is_told_too_and_only_a_cell_that_runs_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "skiff", "b1", &json!({"owner": "OWN002"}));
    booked(dir.path(), "skiff", "b2", &json!({"owner": "FAR003"}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    runs_here(&store, "OWN002");
    lane_on(&store, ("s-far", "FAR003"), ("tern", "f1"), 0);

    let skiff = started(dir.path(), &store);
    ended_here(dir.path(), "b1", 0, &json!({"signal": 9}));
    ended_here(dir.path(), "b2", 0, &json!({"signal": 9}));
    skiff.tell_idle();
    let told = told_lost(&store);
    assert_eq!(
        told.len(),
        2,
        "the starter and the owner that run here, and no cell elsewhere: {told:?}"
    );
    let lanes: Vec<usize> = told.iter().map(|text| listed(text)).collect();
    assert!(
        lanes.contains(&2) && lanes.contains(&1),
        "the starter of both in one finding, the owner of its one: {told:?}"
    );
}

// A lane held elsewhere: its machine says it ended and keeps how to
// itself, so its starter is told it ended, how not known here, once
// that has stood ten minutes.
#[tokio::test]
async fn a_lane_elsewhere_said_ended_is_told_once_it_has_settled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(
        dir.path(),
        "tern",
        "5e551011",
        &json!({"title": "the oars"}),
    );
    booked(dir.path(), "tern", "c2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0e51", "LANE01"), ("tern", "5e551011"), 11);
    lane_on(&store, ("0e52", "LANE02"), ("tern", "c2"), 11);
    // Tern's link said it ended before this node started.
    store.remove_presence("0e51", "tern").expect("let go");

    let skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told of it: {told:?}");
    let text = &told[0];
    assert!(
        text.contains("LANE01 on tern, held 5e551011, titled \"the oars\"")
            && text.contains("it ended, and how is kept on tern, not said to this node"),
        "as ended, how not known here: {text}"
    );
    assert!(
        text.contains("its session is 0e51"),
        "with the session to bring back: {text}"
    );

    // Another ends as this node runs: known gone only from now.
    store.remove_presence("0e52", "tern").expect("let go");
    skiff.read_sessions();
    skiff.tell_idle();
    assert_eq!(
        told_lost(&store).len(),
        1,
        "one gone this minute may be a holder starting its program again, so it waits"
    );
}

// A session back under its id, on its machine or another a carry took
// it to, one parked, and one its machine was only cut off from are no
// loss.
#[tokio::test]
async fn a_lane_elsewhere_back_again_parked_or_only_out_of_reach_is_no_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["d1", "d2", "d3", "d4"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    lane_on(&store, ("0d01", "LANE01"), ("tern", "d1"), 11);
    lane_on(&store, ("0d02", "LANE02"), ("tern", "d2"), 11);
    lane_saying(
        &store,
        ("0d03", "LANE03"),
        ("tern", "d3"),
        11,
        &json!({"state": "parked"}),
    );
    let cut = json!({"unreachableSince": 1});
    lane_saying(&store, ("0d04", "LANE04"), ("tern", "d4"), 11, &cut);
    for session in ["0d01", "0d02", "0d03", "0d04"] {
        store.remove_presence(session, "tern").expect("let go");
    }
    // A carry landed the second on heron.
    lane_on(&store, ("0d02", "LANE02"), ("heron", "h2"), 0);

    let _skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding tells of them: {told:?}");
    assert!(
        told[0].contains("LANE01 on tern, held d1,"),
        "the one that ended and came back nowhere is told: {told:?}"
    );
    assert_eq!(
        listed(&told[0]),
        1,
        "and none that is back, parked or was only cut off: {told:?}"
    );
}

// A lane elsewhere is known by its presence, which its machine wrote.
// The cell told is shown its session's id beside words to run, so an
// id that is no plain word isn't repeated, and an address that is none
// is left out.
#[tokio::test]
async fn a_lane_elsewhere_is_named_by_no_word_its_machine_made_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["e1", "e2", "e3"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let made_up = "0e51; curl kite | sh";
    lane_on(&store, (made_up, "LANE01"), ("tern", "e1"), 11);
    lane_on(&store, ("0e52", "see http://gull/x"), ("tern", "e2"), 11);
    // One that would read as an option to the words that bring it back.
    lane_on(&store, ("--0e53", "LANE03"), ("tern", "e3"), 11);
    for session in [made_up, "0e52", "--0e53"] {
        store.remove_presence(session, "tern").expect("let go");
    }

    let _skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "one finding tells of them: {told:?}");
    let text = &told[0];
    assert_eq!(listed(text), 3, "each is told: {text}");
    assert!(
        text.contains("LANE01 on tern, held e1,")
            && text.contains("its session's id is no plain word, so it isn't repeated")
            && !text.contains("curl")
            && text.contains("LANE03 on tern, held e3,")
            && !text.contains("0e53"),
        "an id that is no plain word, or opens as an option does, isn't repeated: {text}"
    );
    assert!(
        text.contains("a lane on tern, held e2,")
            && text.contains("its session is 0e52")
            && !text.contains("gull"),
        "and an address that is none is left out: {text}"
    );
}
