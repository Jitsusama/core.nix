//! A session's return that can't be begun at the boot's first look.
//!
//! On 10 December 2026 a room was stopped and started with two
//! sessions held. Its node asked each to begin again one second
//! after it came up, before the room had been handed what its
//! sessions need, on a room marked to take no new seat; both were
//! refused, and by its own rule neither was asked again until the
//! machine next booted. These tests hold the node to what a return
//! is: no new seat, held back while the machine could run no session
//! and begun at the look that finds it could, and asked again, at
//! the pace its line keeps, where no machine takes it now.

use super::begins_again::{asked, begun, booted, left_by_a_boot, line, looks_and_begins_none};
use super::begun_paced::says_here;
use super::*;

/// Has skiff feel its room by a kernel's words kept in `dir`, calm
/// and with half its memory free, and read the record its room's
/// queue keeps there; answers that record's file.
fn feels_its_room(skiff: &mut Shared<Memory>, dir: &Path) -> PathBuf {
    let procs = dir.join("proc");
    fs::create_dir_all(procs.join("pressure")).expect("its pressure");
    let calm = "some avg10=0.00 avg60=0.00 avg300=0.00 total=1\n\
                full avg10=0.00 avg60=0.00 avg300=0.00 total=1\n";
    for felt in ["cpu", "memory", "io"] {
        fs::write(procs.join("pressure").join(felt), calm).expect("its kernel says it");
    }
    fs::write(
        procs.join("meminfo"),
        "MemTotal: 64000000 kB\nMemAvailable: 32000000 kB\n",
    )
    .expect("its kernel says it");
    skiff.processes = Arc::new(Processes::Folder(procs));
    let told = dir.join("queue.json");
    skiff.queue_record = Some(Arc::new(ToldQueue {
        file: told.clone(),
        fault: Mutex::default(),
    }));
    told
}

/// Writes the record `told` as its room's queue keeps it now, saying
/// a session started there would lack each of `lacks`, or nothing
/// where that is empty.
fn room_lacks(told: &Path, lacks: &str) {
    let now = jiff::Timestamp::now();
    let mut room = json!({"vms": 0, "builds": 0, "running": {}, "waiting": 0,
                          "runningCores": {"said": 0, "unsaid": 0}});
    if !lacks.is_empty() {
        room["lacks"] = json!(lacks);
    }
    let record = json!({"v": 1, "at": now.to_string(), "heartbeat": now.as_second(),
                        "room": room});
    fs::write(told, record.to_string()).expect("its queue keeps its record");
}

/// Writes the record `told` as a queue wrote it that last kept it
/// `ago` seconds before now, saying a session there lacks nothing.
fn room_kept_ago(told: &Path, ago: i64) {
    let heartbeat = jiff::Timestamp::now().as_second() - ago;
    let room = json!({"vms": 0, "builds": 0, "running": {}, "waiting": 0,
                      "runningCores": {"said": 0, "unsaid": 0}});
    let record = json!({"v": 1, "at": jiff::Timestamp::now().to_string(),
                        "heartbeat": heartbeat, "room": room});
    fs::write(told, record.to_string()).expect("its queue keeps its record");
}

/// What the log is told where no return is begun since the record
/// `told` doesn't say what a session there would lack, up to why it
/// doesn't.
fn unsaid_by(told: &Path) -> String {
    format!(
        "no session the boot before this one ended is begun again at this look, since \
         this machine would run none now: its own record doesn't say what a session \
         there would lack, since {}",
        told.display()
    )
}

/// Has skiff ask one provider, a stand-in in `dir` that offers
/// nothing; answers the file that program writes each time it is run.
pub(super) fn asks_a_provider(skiff: &mut Shared<Memory>, dir: &Path) -> PathBuf {
    let (provider, run) = (dir.join("provider"), dir.join("provider.run"));
    let program = format!("#!/bin/sh\n: > '{}'\n", run.display());
    crate::stand_in::program(&provider, &program);
    skiff.providers = Arc::from(vec![provider.display().to_string()]);
    run
}

/// Has skiff declare what `declaring` makes of its declaration.
pub(super) fn declares(
    skiff: &Shared<Memory>,
    declaring: impl FnOnce(&mut crate::declared::Declared),
) {
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    declaring(&mut said);
    fs::write(
        &skiff.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

/// How many times the log was told `told` since its line `before`.
fn said_since(before: usize, told: &str) -> usize {
    crate::lines::said()[before..]
        .join("\n")
        .matches(told)
        .count()
}

/// Waits until the line of the hold `id` in `dir` says its session
/// was refused `waits` times for a cause that may pass, and answers
/// what it says of the last.
async fn waits(dir: &Path, id: &str, waits: u64) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let again = line(dir, id).map(|line| line["again"].clone());
            if let Some(again) = again.filter(|again| again["waits"] == json!(waits)) {
                break again;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its line says how many times it was refused")
}

/// Sets the line of the hold `id` in `dir` as last asked `seconds`
/// ago, as a node started again in the same boot would read it.
fn asked_ago(dir: &Path, id: &str, seconds: i64) {
    let mut kept = line(dir, id).expect("its line");
    let at = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() - seconds);
    kept["again"]["at"] = json!(at.expect("a time").to_string());
    let file = dir.join("comes-back").join(format!("{id}.json"));
    fs::write(file, kept.to_string()).expect("its line");
}

// A mark that keeps new sessions off a machine refused the return of a
// session that stood there when the boot took it. A return is no new
// session: it is begun.
#[tokio::test]
async fn a_return_is_begun_on_a_machine_marked_to_take_no_new_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    declares(&skiff, |said| {
        said.taints.push(crate::declared::Taint {
            key: "kept-for-runs".to_owned(),
            effect: crate::declared::Effect::Never,
            why: "kept for runs: no seat is placed or carried here".to_owned(),
        });
    });
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "m1", ("s-marked", "MARK01"), &none);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-marked",
        "the session that stood there is begun again"
    );
}

// An agents' machine started again is handed what its sessions need some
// seconds after its node's first look. Until then no return is begun and no
// line is marked, the log saying why once, and the look after the machine
// lacks nothing begins it.
#[tokio::test]
async fn a_return_held_back_for_what_its_room_lacks_is_begun_once_the_room_lacks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let told = feels_its_room(&mut skiff, dir.path());
    room_lacks(&told, "tool-gateway github");
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-unfed", "FEED01"), &none);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun while its own record says a session there would lack a thing"
        );
    }
    assert!(
        line(dir.path(), "g1").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let held = "no session the boot before this one ended is begun again at this look, since \
                this machine would run none now: its own record says a session there would lack \
                tool-gateway and 1 more";
    assert_eq!(said_since(before, held), 1, "said once for the cause");
    room_lacks(&told, "");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-unfed",
        "the look after its own record names no lack begins it"
    );
}

// A machine that held thirty sessions owes thirty returns when what
// held them back passes. The look that finds the cause gone begins
// all thirty, one after another, the longest held first. Each says
// it is here as it is begun, as its pi would, so the look asks for
// the next on that word. Until 12 December 2026 none said it, the
// look waited its two seconds out before each, and this one case
// ran a minute on every machine.
#[tokio::test]
async fn thirty_returns_held_back_are_all_begun_at_the_look_that_finds_the_cause_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let told = feels_its_room(&mut skiff, dir.path());
    room_lacks(&told, "atoll");
    let none = json!({"ran": "none"});
    for held in 0..30 {
        let (id, session) = (format!("t{held:02}"), format!("s-{held:02}"));
        let address = format!("MANY{held:02}");
        left_by_a_boot(&skiff, dir.path(), &id, (&session, &address), &none);
    }
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "none is begun while its own record says a session there would lack a thing"
    );
    room_lacks(&told, "");
    skiff.settle_carries();
    let (mut resumed, mut let_go) = (Vec::new(), Vec::new());
    for held in 0..30 {
        let (given, one) = begun(dir.path(), 1).await;
        let session = given_after(&given[0], "--session").to_owned();
        says_here(&skiff, &session, &format!("MANY{held:02}"));
        resumed.push(session);
        let_go.push(one);
    }
    let held: Vec<String> = (0..30).map(|held| format!("s-{held:02}")).collect();
    assert_eq!(resumed, held, "all thirty at that look, in the order held");
}

// A return no machine takes now, here a machine that holds as many
// sessions as it holds at most, is asked again while the boot lasts.
// Its line keeps the refusal, which is of its own machine and no
// other, and how many times it was refused, and the log says it once
// for the cause. It is asked
// again once its wait is over, which doubles, and at once at the
// look that finds what the machine declares changed; a node started
// again in the same boot reads the pace from the line.
#[tokio::test]
async fn a_return_no_machine_takes_now_is_asked_again_at_the_pace_its_line_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let far = placement::tests::machine("far-rook", "linux", 8, &[]);
    skiff.store.put_machine(&far).expect("a machine is kept");
    declares(&skiff, |said| said.sessions_at_most = Some(0));
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-full", "FULL01"), &none);

    skiff.settle_carries();
    let again = waits(dir.path(), "w1", 1).await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert_eq!(
        why,
        format!("nowhere: skiff holds the 0 sessions it holds at most{NO_FLAG}"),
        "its line keeps the refusal, which says why skiff takes it and nothing of the machine \
         beside, which the return never named, and ends as the refusal of work naming skiff \
         does"
    );
    let waiting = format!(
        "s-full, which the boot before this one ended in the hold w1, isn't begun again \
         yet, and is asked again while this boot lasts: {why}"
    );
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await
            && asked(dir.path(), "w1").await["waits"] == json!(1),
        "the next look asks nothing of it: its wait isn't over"
    );
    asked_ago(dir.path(), "w1", 61);
    skiff.settle_carries();
    waits(dir.path(), "w1", 2).await;
    asked_ago(dir.path(), "w1", 61);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await
            && asked(dir.path(), "w1").await["waits"] == json!(2),
        "a minute after its second refusal it isn't asked: the wait doubled"
    );
    assert_eq!(said_since(before, &waiting), 1, "said once for the cause");
    declares(&skiff, |said| said.sessions_at_most = None);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-full",
        "the look that finds what the machine declares changed begins it"
    );
    assert!(
        waits(dir.path(), "w1", 0).await["why"].is_null(),
        "and its line says it began"
    );
}

// What a line keeps of why nothing began, and the log says, is cut
// to its opening with a count of the rest. Here the reason names
// the machine's own record by a path that runs past that opening.
#[tokio::test]
async fn a_long_reason_no_return_is_begun_is_said_by_its_opening_and_a_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let deep = dir.path().join("r".repeat(200));
    fs::create_dir(&deep).expect("a folder with a long name");
    let told = feels_its_room(&mut skiff, &deep);
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u1", ("s-early", "EARL01"), &none);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "none is begun while its own record isn't there"
    );
    let whole = format!(
        "its own record doesn't say what a session there would lack, since {} isn't there: \
         no queue keeps it yet, or this node was told the wrong file",
        told.display()
    );
    // The most characters of a reason that are kept.
    let most = 240;
    let opening: String = whole.chars().take(most).collect();
    let cut = format!(
        "since this machine would run none now: {opening} (and {} more characters)",
        whole.chars().count() - most
    );
    assert_eq!(
        said_since(before, &cut),
        1,
        "the log says the reason's opening and how many characters more it ran to: {:?}",
        &crate::lines::said()[before..]
    );
}

// An agents' machine's record sits in a folder every boot empties, and
// nothing orders its keeper's first write ahead of the node's first look. A
// node told of a record that isn't there can't tell what a session would
// lack, so it begins none and marks no line, the log saying why once. The
// record's first word, that the machine lacks a feed, holds the return back
// as any lack does, and the look after it lacks nothing begins the session,
// on a machine marked to take no new session.
#[tokio::test]
async fn a_return_waits_for_the_record_its_queue_has_not_written_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let told = feels_its_room(&mut skiff, dir.path());
    declares(&skiff, |said| {
        said.taints.push(crate::declared::Taint {
            key: "kept-for-runs".to_owned(),
            effect: crate::declared::Effect::Never,
            why: "kept for runs: no seat is placed or carried here".to_owned(),
        });
    });
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u1", ("s-early", "EARL01"), &none);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun while its own record isn't there"
        );
    }
    assert!(
        line(dir.path(), "u1").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let absent = format!("{} isn't there", unsaid_by(&told));
    assert_eq!(said_since(before, &absent), 1, "said once for the cause");
    room_lacks(&told, "tool-gateway");
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "nor while the record's first word is that a session would lack a thing"
    );
    let lacks = "since this machine would run none now: its own record says a session there would \
                 lack tool-gateway";
    assert_eq!(
        said_since(before, lacks),
        1,
        "which the log says as its own cause"
    );
    room_lacks(&told, "");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-early",
        "the look after its own record names no lack begins it"
    );
}

// A keeper that has stopped writing leaves a record that says what
// the machine lacked once. A node reads one nobody has kept within two
// minutes as no word at all, so it begins none, marks no line and
// says why once; the look after the record is kept again begins the
// session.
#[tokio::test]
async fn a_return_waits_while_nobody_keeps_its_machines_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let told = feels_its_room(&mut skiff, dir.path());
    room_kept_ago(&told, 180);
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u2", ("s-unkept", "UNKP01"), &none);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun while nobody keeps its own record"
        );
    }
    assert!(
        line(dir.path(), "u2").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let unkept = format!("{} wasn't kept within two minutes of now", unsaid_by(&told));
    assert_eq!(said_since(before, &unkept), 1, "said once for the cause");
    room_kept_ago(&told, 0);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-unkept",
        "the look after its record is kept again begins it"
    );
}

// A record that can't be read as one says nothing of what a session
// would lack either: none is begun, no line is marked and the log
// says why once, until a look reads it.
#[tokio::test]
async fn a_return_waits_while_its_machines_record_cannot_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let told = feels_its_room(&mut skiff, dir.path());
    fs::write(&told, "{").expect("half a record is written");
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u3", ("s-unread", "UNRD01"), &none);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun while its own record can't be read"
        );
    }
    assert!(
        line(dir.path(), "u3").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let unread = format!("{} is no queue's record", unsaid_by(&told));
    assert_eq!(said_since(before, &unread), 1, "said once for the cause");
    room_lacks(&told, "");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-unread",
        "the look that reads its record begins it"
    );
}

/// Has skiff look again and again, as a node does, and never ends.
async fn looks_on(skiff: &Shared<Memory>) -> std::convert::Infallible {
    loop {
        skiff.settle_carries();
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Waits until the log was told `told` since its line `before`.
async fn told_since(before: usize, told: &str) {
    tokio::time::timeout(PATIENCE, async {
        while said_since(before, told) == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the log is told");
}

// A session that ran in a fence is begun as an agent's start, which
// the person's stop of agents' starts refuses. Until 10 December
// 2026 that refusal ended its return for the boot, though a stop is
// lifted. While the stop stands its line is passed over and marked
// in nothing, the log saying why once, and a session that ran in no
// fence is begun beside it, since that is the person's own start.
// The look after starts are resumed begins the fenced one.
#[tokio::test]
async fn a_fenced_return_waits_out_the_persons_stop_of_agents_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    skiff.starts.stop().expect("agents' starts are stopped");
    let before = crate::lines::said().len();
    let fenced = json!({});
    left_by_a_boot(&skiff, dir.path(), "p1", ("s-fenced", "FENC01"), &fenced);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun while the person's stop stands"
        );
    }
    assert!(
        line(dir.path(), "p1").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let stopped = "that ran in a fence is begun again at this look, since the person stopped \
                   agents starting sessions";
    assert_eq!(said_since(before, stopped), 1, "said once");
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "p2", ("s-open", "OPEN01"), &none);
    skiff.settle_carries();
    let (given, _held) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-open",
        "one that ran in no fence is the person's own start, which no stop holds"
    );
    skiff.starts.resume().expect("agents' starts are resumed");
    // It looks as a node does, again and again: a look made while
    // the one that began the other is still ending begins nothing.
    let (given, _let_go) = tokio::select! {
        begun = begun(dir.path(), 1) => begun,
        never = looks_on(&skiff) => match never {},
    };
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-fenced",
        "the look after starts are resumed begins it"
    );
}

// A start this node couldn't make, here since the program that holds
// a session isn't there to run, was kept as a refusal for the whole
// boot, though a later ask may well find it there. Only a refusal
// for the folder its line names lasts so. This one is asked again at
// the pace its line keeps, and begun once its holder is back.
#[tokio::test]
async fn a_return_this_node_could_not_start_is_asked_again_while_the_boot_lasts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let (holder, away) = (dir.path().join("holder"), dir.path().join("holder.away"));
    fs::rename(&holder, &away).expect("its holder is taken away");
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "k1", ("s-unheld", "UNHL01"), &none);

    skiff.settle_carries();
    let again = asked(dir.path(), "k1").await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        !why.starts_with("nowhere"),
        "the refusal is this node's own and not placement's: {why}"
    );
    assert_eq!(again["waits"], json!(1), "it waits to be asked: {why}");
    let waiting = format!(
        "s-unheld, which the boot before this one ended in the hold k1, isn't begun again \
         yet, and is asked again while this boot lasts: {why}"
    );
    assert_eq!(said_since(before, &waiting), 1, "said once for the cause");
    fs::rename(&away, &holder).expect("its holder is back");
    asked_ago(dir.path(), "k1", 61);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-unheld",
        "the look after its wait begins it"
    );
}

// A session's folder may lie in a tree only its sessions' account
// can enter while its line keeps no tree, as where its hold's was
// left behind when the node was told another folder for its lines.
// Its return then names the folder itself, which the node's own
// account can't look at, and until this was refused as a folder the
// machine hasn't, for the whole boot. A folder closed to the node
// is there to be opened: its return waits as closed, and is begun
// at the ask after it is opened.
#[tokio::test]
async fn a_return_to_a_folder_closed_to_the_node_waits_and_is_begun_once_it_is_opened() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let top = dir.path().join("shut");
    let within = top.join("in");
    fs::create_dir_all(&within).expect("its folder");
    let shut = json!({"ran": "none", "folder": dir.path(), "cwd": within});
    left_by_a_boot(&skiff, dir.path(), "c1", ("s-shut", "SHUT01"), &shut);

    fs::set_permissions(&top, fs::Permissions::from_mode(0o000)).expect("it is closed");
    skiff.settle_carries();
    let again = asked(dir.path(), "c1").await;
    fs::set_permissions(&top, fs::Permissions::from_mode(0o700)).expect("it is opened");
    // The system's account enters every folder, so nothing is closed
    // to a node that runs as it.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let why = again["why"].as_str().expect("why nothing began is kept");
    let closed = format!(
        "skiff{}{}, since its node holds it as account ",
        enters::CANT_BEGIN_IN,
        within.display()
    );
    assert!(why.starts_with(&closed), "it is closed to the node: {why}");
    assert_eq!(again["waits"], json!(1), "it waits to be asked: {why}");
    asked_ago(dir.path(), "c1", 61);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-shut",
        "the look after its wait begins it"
    );
    assert!(
        given[0].contains(&within.display().to_string()),
        "in the folder its line names: {:?}",
        given[0]
    );
}

// A waiting line whose mark couldn't be written was asked no more by
// that run of the node, so a disk refusing one write cost a session
// its return. The node paces such a line from its own memory: it is
// not asked while its wait lasts, and it is begun at the look that
// finds what the machine declares changed.
#[tokio::test]
async fn a_waiting_return_whose_line_cannot_be_kept_is_paced_from_memory() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    declares(&skiff, |said| said.sessions_at_most = Some(0));
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "n1", ("s-unmarked", "UNMK01"), &none);
    // What a line is written under first, there as a folder that
    // holds a file: it can't be removed as a file is, so no line of
    // this hold can be kept.
    let writing = dir.path().join("comes-back").join(".n1.new");
    fs::create_dir(&writing).expect("a folder in its way");
    fs::write(writing.join("kept"), "").expect("which isn't empty");
    let unkept = "that s-unmarked was asked to begin again can't be kept on its line";

    skiff.settle_carries();
    told_since(before, unkept).await;
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await && said_since(before, unkept) == 1,
        "the next look asks nothing of it: its wait isn't over"
    );
    declares(&skiff, |said| said.sessions_at_most = None);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&given[0], "--session"),
        "s-unmarked",
        "the look that finds what the machine declares changed begins it"
    );
}

// A return names this machine alone, so no machine a provider
// offers would ever take it. Each ask of one this machine didn't
// take ran every provider's program for its offers all the same,
// ninety times a day for a line refused a day, each for up to half
// a minute. The node asks no provider of a session it brings back.
#[tokio::test]
async fn a_return_no_machine_takes_now_asks_no_provider_for_an_offer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let run = asks_a_provider(&mut skiff, dir.path());
    declares(&skiff, |said| said.sessions_at_most = Some(0));
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "p1", ("s-full", "FULL01"), &none);

    skiff.settle_carries();
    let again = waits(dir.path(), "p1", 1).await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        why.starts_with("nowhere"),
        "no machine takes it now, by placement's word: {why}"
    );
    assert!(
        !run.exists(),
        "and no provider's program was run for it: {why}"
    );
}

// A machine whose home's disk is critically full could run no
// session now, a returning one neither: what it writes would fail.
// So a return tolerates no full disk its guard says, whatever its
// work disk reads.
#[test]
fn a_return_tolerates_no_full_disk_its_guard_says() {
    let mut skiff = placement::tests::machine("skiff", "linux", 30, &[]);
    skiff.disk_band = Some(crate::disk::Band::CriticallyFull);
    skiff.work_disk = Some(facts::WorkDisk {
        size: 1000 << 30,
        free: 300 << 30,
    });
    assert_eq!(
        crate::node::begins_again::marks(&skiff),
        Vec::<String>::new(),
        "it declares nothing, so its return tolerates nothing"
    );
}

// A machine whose work disk is 70% used takes no new work, by a key
// no declaration of its own lays. A return is no new session, and
// such a disk still takes what a session writes: where the work disk
// alone lays the key, a return tolerates it, so a boot there costs
// no session its place.
#[test]
fn a_return_tolerates_a_work_disk_that_takes_no_new_work() {
    let mut skiff = placement::tests::machine("skiff", "linux", 30, &[]);
    skiff.work_disk = Some(facts::WorkDisk {
        size: 1000 << 30,
        free: 300 << 30,
    });
    assert_eq!(
        crate::node::begins_again::marks(&skiff),
        ["disk-full"],
        "the one key its work disk lays to refuse"
    );
}
