//! The serving loop's scenarios: what the guard does step by step, what it
//! tells the desktop, and what the system daemon answers.
//!
//! Long because it holds the scenarios of `src/serve.rs`, one file per
//! source module as this folder's README says, and its cases share the one
//! `Fake` desk and the guards built to step against it.

use crate::procs::{link, stat, text};
use disk_guard::band::Space;
use disk_guard::config::Config;
use disk_guard::daemon::{Guard, Hearing, Places, Senses};
use disk_guard::moments::{Power, Pressure};
use disk_guard::notices::Change;
use disk_guard::serve::{Desk, Unheard, answering, held_up, hold, senses, steps, stopping};
use disk_guard::socket::{Reply, Request, ask};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[test]
fn one_daemon_holds_its_state_at_a_time() {
    let dir = tempfile::tempdir().unwrap();
    let first = hold(dir.path()).unwrap();
    assert!(first.is_some());
    assert!(hold(dir.path()).unwrap().is_none(), "held by the first");
    drop(first);
    // A child another test forked meanwhile shares the lock until it execs.
    crate::waiting::until("the state to be free once it's gone", || {
        hold(dir.path()).unwrap().is_some()
    });
}

/// A readable process sitting in `cwd`, in a fake `/proc`.
fn sitting(proc: &Path, pid: u32, cwd: &Path) {
    let at = |file: &str| format!("{pid}/{file}");
    text(proc, &at("stat"), &stat(pid, "cargo", 0, 500));
    text(proc, &at("status"), "Name:\tcargo\nUid:\t0\t0\t0\t0\n");
    text(proc, &at("cmdline"), "cargo\0build\0");
    text(proc, &at("maps"), "");
    link(proc, &at("cwd"), cwd.to_str().unwrap());
    link(proc, &at("exe"), "/bin/cargo");
    fs::create_dir_all(proc.join(at("fd"))).unwrap();
}

#[test]
fn the_system_daemon_answers_for_what_the_asker_owns() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let mine = root.join("src/app");
    fs::create_dir_all(&mine).unwrap();
    let proc = root.join("proc");
    sitting(&proc, 700, &mine);
    // Beneath what's asked about, but root's.
    sitting(&proc, 701, Path::new("/proc"));
    let socket = root.join("socket");
    answering(&socket, &proc, Duration::ZERO, None).unwrap();
    let request = Request::Processes {
        roots: vec![root.join("src"), "/proc".into()],
        pids: vec![],
        raw: false,
    };
    let answer = |request: &Request| match asked(&socket, request.clone()) {
        Ok(Reply::Answer(answer)) => answer,
        other => panic!("{other:?}"),
    };
    let told = answer(&request);
    assert!(told.vouched.contains(&(700, 500)) && told.vouched.contains(&(701, 500)));
    assert_eq!(told.touching.len(), 1, "{told:?}");
    assert_eq!(told.touching[0].cwd.as_deref(), Some(mine.as_path()));
    let again = answer(&request);
    assert_eq!(again.vouched.len(), 2, "it goes on answering");
}

// Reading every process for one the asker couldn't read cost the system's
// guard a core's worth of scans on a busy desktop, so an asker names the
// processes it wants vouched for, and only those are read.
#[test]
fn the_system_daemon_reads_only_the_processes_it_is_asked_about() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let mine = root.join("src/app");
    fs::create_dir_all(&mine).unwrap();
    let proc = root.join("proc");
    sitting(&proc, 700, &mine);
    sitting(&proc, 701, &mine);
    let socket = root.join("socket");
    answering(&socket, &proc, Duration::ZERO, None).unwrap();
    let request = Request::Processes {
        roots: vec![root.join("src")],
        pids: vec![701, 702],
        raw: false,
    };
    let told = match asked(&socket, request) {
        Ok(Reply::Answer(answer)) => answer,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        told.vouched,
        vec![(701, 500)],
        "it read more than it was asked: {told:?}"
    );
    assert_eq!(told.touching.len(), 1, "{told:?}");
    // An asker from before names none, and is answered for every process.
    let older: Request = serde_json::from_str(r#"{"processes":{"roots":["/src"]}}"#).unwrap();
    assert_eq!(
        older,
        Request::Processes {
            roots: vec!["/src".into()],
            pids: vec![],
            raw: false,
        },
        "an older asker's request no longer reads"
    );
}

// What the two daemons ask each other went as serde tells a path, and it
// refuses one that isn't UTF-8. One process sitting in a folder so named,
// or holding one file so named, failed the whole answer, so its asker
// kept every candidate it had for as long as the process lived; and a
// root so named, or a disk so mounted, failed the ask before it was sent.
// An asker says it reads such a path; one from before doesn't, reads the
// path as naming nothing, and so judged the process as touching none of
// its files, free to clear under. It is refused the whole answer, as it
// always was, and keeps what it can't judge.
#[test]
fn the_system_daemon_answers_of_paths_that_arent_utf8() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let mine = root.join("src").join(crate::odd(b"caf\xe9"));
    fs::create_dir_all(&mine).unwrap();
    let proc = root.join("proc");
    sitting(&proc, 700, &root.join("src"));
    fs::remove_file(proc.join("700/cwd")).unwrap();
    std::os::unix::fs::symlink(&mine, proc.join("700/cwd")).unwrap();
    std::os::unix::fs::symlink(mine.join("open"), proc.join("700/fd/3")).unwrap();
    let socket = root.join("socket");
    let device = disk_guard::pool::pool(&root).unwrap();
    answering(&socket, &proc, Duration::ZERO, Some(device)).unwrap();
    let before = Request::Processes {
        roots: vec![root.join("src")],
        pids: vec![],
        raw: false,
    };
    match asked(&socket, before) {
        Err(why) => assert_eq!(why.to_string(), disk_guard::socket::UNREAD_FORM),
        other => panic!("an asker from before was answered of a path it misreads: {other:?}"),
    }
    for roots in [vec![root.join("src")], vec![mine.clone()]] {
        let request = Request::Processes {
            roots,
            pids: vec![],
            raw: true,
        };
        let told = match asked(&socket, request.clone()) {
            Ok(Reply::Answer(answer)) => answer,
            other => panic!("{request:?} wasn't answered: {other:?}"),
        };
        assert_eq!(
            told.touching
                .iter()
                .map(|process| (process.cwd.clone(), process.files.clone()))
                .collect::<Vec<_>>(),
            [(Some(mine.clone()), vec![mine.join("open")])],
            "the process wasn't told with its paths as they are: {told:?}"
        );
    }
    assert_eq!(
        watching(&socket, vec![mine.clone(), root.clone()])
            .unwrap_or_else(|error| panic!("the heartbeat wasn't answered: {error}")),
        Reply::Collects(vec![mine, root]),
        "a disk watched by such a path wasn't answered for, nor the one beside it"
    );
}

/// Longer than an ask of these cases is let wait, so an ask's own
/// clock ends none: on a builder with more to run than cores the
/// thread that answers has waited past ten seconds for its turn.
/// Each such ask is made on a thread of its own and waited for as
/// the suite waits, which says what hangs where nothing answers.
const NEVER: Duration = Duration::from_secs(3600);

/// What the machine's guard answering at `socket` says of `request`,
/// by no clock of the asker's.
fn asked(socket: &Path, request: Request) -> std::io::Result<Reply> {
    let asking = socket.to_owned();
    let asked = std::thread::spawn(move || ask(&asking, &request, NEVER));
    crate::waiting::until("an ask of the machine's guard to be answered", || {
        asked.is_finished()
    });
    asked.join().unwrap()
}

/// What it says of a heartbeat that watches `paths`.
fn watching(socket: &Path, paths: Vec<std::path::PathBuf>) -> std::io::Result<Reply> {
    asked(socket, Request::Watching { paths })
}

/// What comes of a collect for `asked`, asked of the machine's guard
/// answering at `socket`: the reply that guard gives by itself, or
/// `reached` where it passes the collect to its step. Whichever comes
/// first is read, so a collect refused where one is passed, or passed
/// where one is refused, fails as it happens and by no clock of the
/// asker's: the guard that answers keeps its own second of patience
/// for a request to be sent.
fn collect(socket: &Path, hearing: &Hearing, asked: &Path) -> std::io::Result<Reply> {
    use disk_guard::band::Band;
    let (asking, path) = (socket.to_owned(), asked.to_owned());
    let band = Band::NearlyFull;
    let collected =
        std::thread::spawn(move || ask(&asking, &Request::Collect { path, band }, NEVER));
    let mut passed = None;
    crate::waiting::until("a collect to be passed to the guard, or answered", || {
        passed = hearing.collects.try_recv().ok();
        passed.is_some() || collected.is_finished()
    });
    if let Some((path, band, responder)) = passed {
        assert_eq!((path.as_path(), band), (asked, Band::NearlyFull));
        responder.send(&Reply::Collected("reached".to_owned()));
    }
    collected.join().unwrap()
}

#[test]
fn the_system_daemon_hears_who_watches_its_store_and_passes_on_collects() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let socket = root.join("socket");
    let device = disk_guard::pool::pool(&root).unwrap();
    let hearing = answering(&socket, &root, Duration::ZERO, Some(device)).unwrap();
    // A folder no line can say as it is, on the store's disk: a
    // collect refused for one the heartbeat was told the machine
    // collects on failed at every pass of its asker's.
    let (broken, odd) = (root.join("one\ntwo"), root.join(crate::odd(b"caf\xe9")));
    fs::create_dir(&broken).unwrap();
    fs::create_dir(&odd).unwrap();
    let watched = vec![root.clone(), "/proc".into(), broken.clone(), odd.clone()];
    assert_eq!(
        watching(&socket, watched).unwrap(),
        Reply::Collects(vec![root.clone(), broken.clone(), odd.clone()]),
        "/proc holds no store; or a folder whose name holds a line break or isn't \
         UTF-8, on the store's disk, wasn't answered as collected on"
    );
    assert!(hearing.spoken.lock().unwrap().contains_key(&device));
    assert!(
        !hearing
            .spoken
            .lock()
            .unwrap()
            .contains_key(&disk_guard::pool::pool(Path::new("/proc")).unwrap())
    );
    for asked in [root.clone(), broken, odd] {
        let answered = collect(&socket, &hearing, &asked);
        assert_eq!(
            answered.as_ref().ok(),
            Some(&Reply::Collected("reached".to_owned())),
            "a collect on {asked:?} wasn't passed to the guard: {answered:?}"
        );
    }
    // A folder off the store's disk is refused where it is asked, one
    // that stands there as one that doesn't, whose lookup fails. One
    // of those no line can say is named there quoted: its asker says
    // the refusal on a line of its own journal.
    for (asked, named) in [
        ("/proc", "\"/proc\""),
        ("/proc/one\ntwo", "\"/proc/one\\ntwo\""),
    ] {
        let refused = collect(&socket, &hearing, Path::new(asked)).map_err(|why| why.to_string());
        let said = |why: &String| why.contains("no garbage") && why.contains(named);
        assert!(
            refused.as_ref().is_err_and(said),
            "a collect for {asked:?}, off the store's disk, wasn't refused, or its \
             refusal named the folder other than quoted: {refused:?}"
        );
    }
}

fn guard(root: &Path) -> Guard {
    guard_at(root, "0%")
}

/// A guard whose disk is filling below `share` free.
/// A guard whose every band starts at `share`. Its disk is the real
/// one, which other work fills as the test runs, so at 100% the disk is
/// critically full and has no band past it for a forecast to start a pass for.
fn guard_at(root: &Path, share: &str) -> Guard {
    guard_from(root, share, "")
}

/// A guard whose disk is always healthy, with the budget `budget`.
fn guard_over(root: &Path, budget: &str) -> Guard {
    guard_from(root, "0%", &format!(r#""budget": "{budget}","#))
}

fn guard_from(root: &Path, share: &str, more: &str) -> Guard {
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, {more}
             "bands": {{ "filling": "{share}", "nearly_full": "{share}",
                        "critically_full": "{share}", "target": "{share}" }},
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{ "trash": {{ "kind": "trash", "path": "{0}" }} }} }}"#,
        root.display()
    ))
    .unwrap();
    fs::create_dir_all(root.join("proc")).unwrap();
    Guard::new(
        crate::unpaced(config),
        &Places {
            boot: None,
            state: root.to_owned(),
            status: Some(root.join("status.json")),
            processes: root.join("proc"),
            system: None,
            running: Vec::new(),
        },
    )
    .unwrap()
}

#[test]
fn the_loop_steps_until_told_to_stop_waiting_between() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = guard(dir.path());
    let mut waits = Vec::new();
    let mut err = Vec::new();
    steps(
        &mut guard,
        Duration::from_secs(5),
        |wait| {
            waits.push(wait);
            waits.len() == 3
        },
        &mut Fake::default(),
        &mut err,
    );
    assert_eq!(waits, [Duration::from_secs(5); 3]);
    assert!(dir.path().join("status.json").exists(), "it stepped");
    // Only that it took the stop, for the journal to time.
    assert_eq!(String::from_utf8_lossy(&err), STOPPING);
}

/// A desktop that saves power as told and keeps what it's told.
#[derive(Default)]
pub(crate) struct Fake {
    saving: bool,
    asked: usize,
    told: Vec<Change>,
    refuse: bool,
    /// How many tells it refuses before it hears, as a notification
    /// server still starting does.
    deaf_for: usize,
    /// What each look reads of the power, in turn; past them, the
    /// charger.
    power: std::collections::VecDeque<Result<Power, String>>,
}

impl Desk for Fake {
    fn saving(&mut self) -> bool {
        self.asked += 1;
        self.saving
    }

    fn tell(&mut self, change: &Change) -> Result<(), String> {
        if self.refuse {
            return Err("no one listens".to_owned());
        }
        if self.deaf_for > 0 {
            self.deaf_for -= 1;
            return Err("not started yet".to_owned());
        }
        self.told.push(change.clone());
        Ok(())
    }

    /// On the charger unless a case says what its looks read, whatever
    /// the machine running the tests is on.
    fn power(&mut self) -> Result<Power, String> {
        self.power.pop_front().unwrap_or(Ok(Power {
            on_charger: true,
            battery: None,
        }))
    }

    /// Stalled on nothing, whatever the machine running the tests is
    /// doing: on 8 November a builder swamped on its disk had the guard
    /// here hold its routine work.
    fn senses(&mut self, power: Power) -> Senses {
        Senses {
            power,
            saver: self.saving(),
            pressure: Pressure::default(),
        }
    }
}

/// Steps `guard` `count` times with `desk`, giving what was said.
fn stepped(guard: &mut Guard, count: usize, desk: &mut Fake) -> String {
    let mut waits = 0;
    let mut err = Vec::new();
    steps(
        guard,
        Duration::from_secs(5),
        |_| {
            waits += 1;
            waits == count
        },
        desk,
        &mut err,
    );
    String::from_utf8(err).unwrap()
}

#[test]
fn the_desktop_is_told_once_when_a_disk_becomes_critically_full() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = guard_at(dir.path(), "100%");
    let mut desk = Fake::default();
    let said = stepped(&mut guard, 3, &mut desk);
    assert_eq!(desk.asked, 3, "the power profile is read each step");
    let summaries: Vec<_> = desk
        .told
        .iter()
        .map(|change| match change {
            Change::Show(notice) => notice.summary.clone(),
            Change::Withdraw => "withdrawn".to_owned(),
        })
        .collect();
    // The first pass finds nothing in the empty trash, so it ends short.
    assert_eq!(summaries.len(), 1, "{summaries:?} {said}");
    assert!(
        summaries[0].ends_with("is still critically full"),
        "{summaries:?}"
    );
}

#[test]
fn a_notice_the_desktop_missed_is_told_again_once_it_hears() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = guard_at(dir.path(), "100%");
    let mut desk = Fake {
        deaf_for: 1,
        ..Fake::default()
    };
    let said = stepped(&mut guard, 3, &mut desk);
    assert_eq!(desk.told.len(), 1, "{:?} {said}", desk.told);
    assert!(
        matches!(&desk.told[0], Change::Show(notice)
            if notice.summary.ends_with("is still critically full")),
        "{:?}",
        desk.told
    );
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("status.json")).unwrap()).unwrap();
    assert!(
        status["notice"]["summary"]
            .as_str()
            .is_some_and(|summary| summary.ends_with("is still critically full")),
        "what stands is in the status file too: {status}"
    );
    assert_eq!(status["notice"]["urgency"], "critical", "{status}");
    assert_eq!(status["filesystems"][0]["exhausted"], true, "{status}");
}

#[test]
fn a_disk_below_healthy_has_what_holds_it_measured_on_a_thread_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("kept"), vec![1u8; 64 * 1024]).unwrap();
    let mut guard = guard_at(dir.path(), "100%");
    let mut desk = Fake::default();
    let read = || -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(dir.path().join("status.json")).unwrap()).unwrap()
    };
    // The measure runs beside the steps, so it's looked for over
    // several, for as long as its thread takes.
    let mut waited = crate::waiting::Waited::pausing(Duration::from_millis(50));
    let status = loop {
        stepped(&mut guard, 2, &mut desk);
        let status = read();
        if status["holders_at"].is_number() {
            break status;
        }
        waited.pauses(|| format!("a measure in the status: {status}"));
    };
    let holder = &status["holders"][0];
    assert_eq!(holder["owner"]["kind"], "other", "{status}");
    assert_eq!(holder["owner"]["name"], "trash", "{status}");
    assert!(
        holder["bytes"]
            .as_u64()
            .is_some_and(|bytes| bytes >= 64 * 1024),
        "{status}"
    );
}

/// Whether a status says what holds the disks, measured.
fn holds_measured(status: &serde_json::Value) -> bool {
    status["holders_at"].is_number()
}

/// The status file once its holders are measured.
#[track_caller]
fn measured(guard: &mut Guard, dir: &Path) -> serde_json::Value {
    status_once(guard, dir, "a measure", holds_measured)
}

/// The first status saying what holds the disks once a pass has surveyed
/// them, so the holders say what that survey offered. The status written
/// just before the first pass can carry a measure with no survey yet: on
/// a builder with a core to spare, the measuring thread finished first,
/// and every holder said nothing in it clears.
#[track_caller]
fn surveyed(guard: &mut Guard, dir: &Path) -> serde_json::Value {
    // A pass can end, and its status carry a measure, before any survey
    // has offered a thing: then every holder says the guard hasn't looked.
    // Only a status whose holders have all been looked at has a survey in it.
    status_once(guard, dir, "a whole survey", |status| {
        status["holders"].as_array().is_some_and(|holders| {
            !holders.is_empty()
                && holders.iter().all(|holder| {
                    !holder["why"]
                        .as_str()
                        .is_some_and(|why| why.contains("hasn't yet looked"))
                })
        })
    })
}

/// The first status, step after step, that `ready` takes, however long
/// the thread it waits on takes. A wait taken as hung fails naming
/// `what` and showing the last status.
#[track_caller]
fn status_once(
    guard: &mut Guard,
    dir: &Path,
    what: &str,
    ready: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    let mut desk = Fake::default();
    let mut waited = crate::waiting::Waited::pausing(Duration::from_millis(50));
    loop {
        stepped(guard, 2, &mut desk);
        // Each step named: a failure in here is told at the case's line.
        let status = fs::read_to_string(dir.join("status.json")).expect("reading the status");
        let status: serde_json::Value =
            serde_json::from_str(&status).expect("reading the status as JSON");
        if ready(&status) {
            return status;
        }
        waited.pauses(|| format!("{what}; the last status: {status}"));
    }
}

/// The first status, step after step, that `ready` takes, or the last
/// once `within` has passed, for a test that waits to see it never comes.
fn status_until(
    guard: &mut Guard,
    dir: &Path,
    within: Duration,
    ready: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    let mut desk = Fake::default();
    let deadline = std::time::Instant::now() + within;
    loop {
        stepped(guard, 2, &mut desk);
        let status: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join("status.json")).unwrap()).unwrap();
        if ready(&status) || std::time::Instant::now() > deadline {
            return status;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_healthy_disk_over_its_budget_has_what_holds_it_measured() {
    // A disk can be far from filling and still hold far more than anything
    // there has reason to: 385 GB of a terabyte, against a budget of 250,
    // with no holder named.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("kept"), vec![1u8; 64 * 1024]).unwrap();
    let mut guard = guard_over(dir.path(), "1");
    let status = measured(&mut guard, dir.path());
    assert_eq!(status["filesystems"][0]["band"], "healthy", "{status}");
    assert_eq!(status["holders"][0]["owner"]["name"], "trash", "{status}");
}

#[test]
fn each_measurement_goes_in_the_ledger_and_a_holder_says_what_it_grew_since_one_older() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    fs::write(root.join("kept"), vec![1u8; 64 * 1024]).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    let before = format!(
        r#"[{{ "at": {}, "sizes": {{ "{}": 0 }} }}]"#,
        now - 7200.0,
        root.display()
    );
    fs::write(root.join(disk_guard::ledger::FILE), before).unwrap();
    let mut guard = guard_over(&root, "1");
    // Started, it says the ledger's measure until its own ends, so wait
    // for one taken since: on a busy builder the first status comes first.
    let status = status_once(
        &mut guard,
        &root,
        "a measure taken since it started",
        |status| status["holders_at"].as_f64().is_some_and(|at| at >= now),
    );
    let grew = &status["holders"][0]["grew"];
    assert!(
        grew.is_object(),
        "its own measure says nothing of what grew: {status}"
    );
    assert!(grew["bytes"].as_u64().unwrap() >= 64 * 1024, "{status}");
    assert!(grew["over"].as_f64().unwrap() >= 7200.0, "{status}");
    let at: Vec<f64> = disk_guard::ledger::load(&root)
        .iter()
        .map(|entry| entry.at)
        .collect();
    assert_eq!(at.len(), 2, "the older measurement and this one: {at:?}");
}

#[test]
fn a_healthy_disk_within_its_budget_measures_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = guard_over(dir.path(), "100%");
    let status = status_until(
        &mut guard,
        dir.path(),
        Duration::from_secs(2),
        holds_measured,
    );
    assert!(status["holders_at"].is_null(), "{status}");
}

#[test]
fn a_desktop_refusing_the_same_way_is_told_of_once_until_it_hears_again() {
    let mut unheard = Unheard::default();
    let refused = |why: &str| Err(why.to_owned());
    assert_eq!(
        unheard.said(refused("no one listens")).as_deref(),
        Some("no one listens")
    );
    assert_eq!(unheard.said(refused("no one listens")), None);
    assert_eq!(
        unheard.said(refused("it broke")).as_deref(),
        Some("it broke")
    );
    assert_eq!(unheard.said(Ok(())), None);
    assert_eq!(
        unheard.said(refused("it broke")).as_deref(),
        Some("it broke")
    );
}

#[test]
fn a_healthy_disk_tells_the_desktop_nothing_and_a_deaf_one_is_told_of() {
    let dir = tempfile::tempdir().unwrap();
    let mut desk = Fake::default();
    assert_eq!(stepped(&mut guard(dir.path()), 2, &mut desk), STOPPING);
    assert_eq!(desk.told, [] as [disk_guard::notices::Change; 0]);
    let other = tempfile::tempdir().unwrap();
    let mut deaf = Fake {
        refuse: true,
        ..Fake::default()
    };
    let said = stepped(&mut guard_at(other.path(), "100%"), 2, &mut deaf);
    assert_eq!(
        said,
        format!("disk-guard: telling the desktop: no one listens\n{STOPPING}")
    );
}

// The loop took each look's power by itself, one that failed as on
// the charger: a look that couldn't read, on a laptop on its battery,
// started the routine work that waits for the charger.
#[test]
fn the_loop_goes_by_its_last_look_at_the_power_where_one_fails_and_says_so_once() {
    let dir = tempfile::tempdir().unwrap();
    let on_battery = Power {
        on_charger: false,
        battery: Some(40),
    };
    let unread = || Err("no supply answers".to_owned());
    let mut desk = Fake {
        power: [Ok(on_battery), unread(), unread()].into(),
        ..Fake::default()
    };
    let said = stepped(&mut guard(dir.path()), 3, &mut desk);
    let status = fs::read_to_string(dir.path().join("status.json")).unwrap();
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    let unread = "disk-guard: reading the power: no supply answers: the last reading stands \
                  until it reads again\n";
    assert_eq!(
        (status["routine"].clone(), said),
        (
            serde_json::json!({ "waits_for": "the charger" }),
            format!("{unread}{STOPPING}")
        ),
        "what routine work waits for after a look on a battery and two that couldn't read, \
         and what the loop said"
    );
}

/// What the loop says once it takes its stop, last of all.
const STOPPING: &str = "disk-guard: stopping\n";

#[test]
fn a_step_that_fails_is_told_of_and_the_loop_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let mut guard = guard(dir.path());
    // A status file that can't be written, since its place is a directory.
    fs::create_dir_all(dir.path().join("status.json/x")).unwrap();
    let mut waits = 0;
    let mut err = Vec::new();
    steps(
        &mut guard,
        Duration::from_secs(5),
        |_| {
            waits += 1;
            waits == 2
        },
        &mut Fake::default(),
        &mut err,
    );
    assert_eq!(waits, 2);
    let said = String::from_utf8(err).unwrap();
    // Each failed step, then the stop.
    assert_eq!(said.lines().count(), 3, "{said}");
    assert!(said.ends_with(STOPPING), "{said}");
}

/// A guard over `root` whose one disk, of a hundred megabytes, reads
/// as many free as the count given with it holds: ten, which is
/// critically full, until a case stores another.
pub(crate) fn short_of_room(root: &Path) -> (Guard, Arc<AtomicU64>) {
    let mut guard = guard_at(root, "50%");
    let free = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&free);
    guard.measure_with(Arc::new(move |_| {
        Ok(Space {
            total: 100 << 20,
            free: read.load(Ordering::Relaxed) << 20,
            btrfs: None,
        })
    }));
    (guard, free)
}

// A notice the desktop refused is kept only until a newer change is
// told. Kept past one, a disk told as having room again was told as
// critically full by the next step that changed nothing, and stayed so.
#[test]
fn a_notice_the_desktop_missed_gives_way_to_a_newer_change_it_heard() {
    let dir = tempfile::tempdir().unwrap();
    let (mut guard, free) = short_of_room(dir.path());
    let mut desk = Fake {
        deaf_for: 1,
        ..Fake::default()
    };
    let (mut waits, mut err) = (0, Vec::new());
    // The first step's notice is refused; the second and the third
    // measure room.
    steps(
        &mut guard,
        Duration::from_secs(5),
        |_| {
            free.store(90, Ordering::Relaxed);
            waits += 1;
            waits == 3
        },
        &mut desk,
        &mut err,
    );
    assert_eq!(
        desk.told,
        [Change::Withdraw],
        "a notice the desktop refused was told after the newer change it heard: {}",
        String::from_utf8_lossy(&err)
    );
}

// A step measures its disks before anything of it that can fail, so
// one that fails has moved the guard all the same. Told by the status
// as each step began, a disk a failed step measured with room again
// kept its notice of being full: the step after found nothing moved.
#[test]
fn a_notice_goes_though_the_step_that_measured_room_again_failed() {
    let dir = tempfile::tempdir().unwrap();
    let (mut guard, free) = short_of_room(dir.path());
    let status = dir.path().join("status.json");
    let mut desk = Fake::default();
    let (mut waits, mut err) = (0, Vec::new());
    steps(
        &mut guard,
        Duration::from_secs(5),
        |_| {
            waits += 1;
            match waits {
                // The second step measures room, and its status file's
                // place is a directory by then.
                1 => {
                    free.store(90, Ordering::Relaxed);
                    fs::remove_file(&status).unwrap();
                    fs::create_dir_all(status.join("x")).unwrap();
                }
                2 => fs::remove_dir_all(&status).unwrap(),
                _ => {}
            }
            waits == 3
        },
        &mut desk,
        &mut err,
    );
    let said = String::from_utf8(err).unwrap();
    assert_eq!(
        said.lines().count(),
        2,
        "other than one failed step and the stop: {said}"
    );
    assert!(
        matches!(desk.told.as_slice(), [Change::Show(full), Change::Withdraw]
            if full.summary.ends_with("critically full")),
        "a disk told as critically full wasn't taken back once a step that failed had \
         measured it with room: {:?}",
        desk.told
    );
}

#[test]
fn waiting_ends_early_for_a_signal_to_stop() {
    let mut wait = stopping(&[libc::SIGUSR2]).unwrap();
    let started = std::time::Instant::now();
    assert!(!wait(Duration::from_millis(50)), "no signal, so it waited");
    assert!(started.elapsed() >= Duration::from_millis(50));
    // Raised at this thread, which blocks it, so it waits to be taken.
    assert_eq!(unsafe { libc::raise(libc::SIGUSR2) }, 0);
    // Held short of the five seconds the wait is given, which one blind to
    // the signal already waiting would wait out.
    let started = test_pace::Timed::start().short_of(Duration::from_secs(5));
    assert!(wait(Duration::from_secs(5)), "told to stop");
    assert!(
        started.within(Duration::from_secs(1)),
        "{}",
        started.said(Duration::from_secs(1))
    );
}

/// How long `held_up` watched before it left, given when a stop waits:
/// `waiting(look)` says whether one does at the look'th look.
fn watched(waiting: impl Fn(u32) -> bool) -> u32 {
    let looks = std::cell::Cell::new(0);
    held_up(
        &|| waiting(looks.get()),
        Duration::from_millis(500),
        Duration::from_millis(50),
        &mut |_| looks.set(looks.get() + 1),
    );
    looks.get()
}

#[test]
fn a_stop_a_step_holds_up_is_left_for_within_its_patience() {
    let looks = watched(|look| look >= 3);
    // Ten looks of 50 ms is the 500 ms it may wait, after the three before it.
    assert_eq!(
        looks, 13,
        "left {looks} looks in, not as soon as 500 ms had passed"
    );
}

#[test]
fn a_stop_the_loop_takes_between_steps_is_never_left_for() {
    // Waiting for 9 looks, under its patience, then taken; a second stop at 20.
    let looks = watched(|look| (3..12).contains(&look) || look >= 20);
    assert_eq!(
        looks, 30,
        "left {looks} looks in, for a stop the loop had taken"
    );
}

#[test]
fn this_machine_can_be_sensed() {
    let on_battery = Power {
        on_charger: false,
        battery: Some(40),
    };
    let senses = senses(true, on_battery);
    assert_eq!(senses.power, on_battery, "the power it was handed");
    assert!(senses.saver);
    assert!(senses.pressure.io.some >= 0.0);
}

#[test]
fn a_clear_asked_for_takes_its_folder_s_share_at_once_on_a_healthy_disk() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("files")).unwrap();
    fs::create_dir_all(root.join("info")).unwrap();
    // Trashed just now, as a date past now reads, so a healthy disk's
    // upkeep would keep both a month.
    for name in ["asked.txt", "other.txt"] {
        fs::write(root.join("files").join(name), vec![0u8; 3000]).unwrap();
        let info = format!("[Trash Info]\nPath=/home/u/{name}\nDeletionDate=2099-01-01T08:00:00\n");
        fs::write(root.join("info").join(format!("{name}.trashinfo")), info).unwrap();
    }
    let asked = fs::canonicalize(root.join("files/asked.txt")).unwrap();
    disk_guard::clears::ask(root, &asked, 1.0).unwrap();
    assert_eq!(crate::cli_marks::asked(root), std::slice::from_ref(&asked));
    let mut guard = guard_at(root, "0%");
    stepped(&mut guard, 2, &mut Fake::default());
    assert!(!asked.exists(), "what was asked for goes");
    assert!(root.join("files/other.txt").exists(), "nothing else does");
    assert_eq!(
        crate::cli_marks::asked(root),
        Vec::<std::path::PathBuf>::new(),
        "the ask ends with its pass"
    );
    let journal = fs::read_to_string(root.join("journal.jsonl")).unwrap();
    assert!(
        journal.contains("asked.txt") && journal.contains("reclaimed"),
        "the journal says what went: {journal}"
    );
    // Its pass says the clear set it going, was offered only what the ask
    // holds, and the survey of the sources around it.
    let clear = journal
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|line| line["event"] == "pass" && line["why"] == "clear")
        .unwrap_or_else(|| panic!("a clear's pass: {journal}"));
    assert_eq!(clear["offered"], 1, "{journal}");
    assert!(clear["surveyed"].as_f64() > Some(0.0), "{journal}");
}

#[test]
fn every_clear_one_survey_served_carries_its_seconds() {
    // One walk serving several clears shows on each of their lines, so
    // none reads as having needed no walk.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("files")).unwrap();
    fs::create_dir_all(root.join("info")).unwrap();
    let mut asked = Vec::new();
    for name in ["one.txt", "two.txt"] {
        fs::write(root.join("files").join(name), vec![0u8; 3000]).unwrap();
        let info = format!("[Trash Info]\nPath=/home/u/{name}\nDeletionDate=2099-01-01T08:00:00\n");
        fs::write(root.join("info").join(format!("{name}.trashinfo")), info).unwrap();
        let path = fs::canonicalize(root.join("files").join(name)).unwrap();
        disk_guard::clears::ask(root, &path, 1.0).unwrap();
        asked.push(path);
    }
    let mut guard = guard_at(root, "0%");
    stepped(&mut guard, 2, &mut Fake::default());
    assert!(asked.iter().all(|path| !path.exists()), "both asks went");
    let journal = fs::read_to_string(root.join("journal.jsonl")).unwrap();
    let seconds: Vec<Option<f64>> = journal
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|line| line["event"] == "pass" && line["why"] == "clear")
        .map(|line| line["surveyed"].as_f64())
        .collect();
    assert_eq!(seconds.len(), 2, "a pass for each ask: {journal}");
    assert!(seconds[0].is_some(), "{journal}");
    assert_eq!(
        seconds[0], seconds[1],
        "one walk, the same seconds: {journal}"
    );
}

#[test]
fn a_clear_leaves_what_the_other_holders_could_clear_as_it_was() {
    // A clear surveys only the sources around its folder, so the rest
    // must keep what the last whole survey said of them.
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    for (trash, name) in [("asked", "asked.txt"), ("spare", "spare.txt")] {
        let trash = root.join(trash);
        fs::create_dir_all(trash.join("files")).unwrap();
        fs::create_dir_all(trash.join("info")).unwrap();
        fs::write(trash.join("files").join(name), vec![0u8; 3000]).unwrap();
        let info = format!("[Trash Info]\nPath=/home/u/{name}\nDeletionDate=2099-01-01T08:00:00\n");
        fs::write(trash.join("info").join(format!("{name}.trashinfo")), info).unwrap();
    }
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, "budget": "1",
             "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                        "target": "0%" }},
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{ "asked": {{ "kind": "trash", "path": "{0}/asked" }},
                           "spare": {{ "kind": "trash", "path": "{0}/spare" }} }} }}"#,
        root.display()
    ))
    .unwrap();
    fs::create_dir_all(root.join("proc")).unwrap();
    let mut guard = Guard::new(
        crate::unpaced(config),
        &Places {
            boot: None,
            state: root.clone(),
            status: Some(root.join("status.json")),
            processes: root.join("proc"),
            system: None,
            running: Vec::new(),
        },
    )
    .unwrap();
    let clears = |status: &serde_json::Value| {
        status["holders"]
            .as_array()
            .unwrap()
            .iter()
            .find(|holder| holder["owner"]["name"] == "spare")
            .map(|holder| holder["clears"].clone())
    };
    // Back as soon as the survey is in, however long a loaded builder
    // takes over it.
    let status = surveyed(&mut guard, &root);
    let before = clears(&status);
    assert!(
        before.as_ref().and_then(serde_json::Value::as_u64) > Some(0),
        "the spare trash can be cleared: {}",
        status["holders"]
    );
    disk_guard::clears::ask(&root, &root.join("asked/files/asked.txt"), 1.0).unwrap();
    stepped(&mut guard, 2, &mut Fake::default());
    assert!(
        !root.join("asked/files/asked.txt").exists(),
        "what was asked for goes"
    );
    assert!(
        root.join("spare/files/spare.txt").exists(),
        "nothing else does"
    );
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("status.json")).unwrap()).unwrap();
    assert_eq!(
        clears(&status),
        before,
        "the spare trash's Clear is as it was"
    );
}

#[test]
fn what_is_kept_is_never_cleared_even_on_a_critically_full_disk() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("files")).unwrap();
    fs::create_dir_all(root.join("info")).unwrap();
    for name in ["kept.txt", "spare.txt"] {
        fs::write(root.join("files").join(name), vec![0u8; 3000]).unwrap();
        let info = format!("[Trash Info]\nPath=/home/u/{name}\nDeletionDate=2026-01-01T08:00:00\n");
        fs::write(root.join("info").join(format!("{name}.trashinfo")), info).unwrap();
    }
    let kept = fs::canonicalize(root.join("files/kept.txt")).unwrap();
    disk_guard::keeps::keep(root, &kept, "a copy of the old photos", 1.0).unwrap();
    let mut guard = guard_at(root, "100%");
    stepped(&mut guard, 3, &mut Fake::default());
    assert!(
        !root.join("files/spare.txt").exists(),
        "what isn't kept goes"
    );
    assert!(kept.exists(), "what is kept stays");
}

#[test]
fn what_the_configuration_keeps_is_never_cleared_though_no_daemon_wrote_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("files")).unwrap();
    fs::create_dir_all(root.join("info")).unwrap();
    for name in ["image.ipsw", "spare.txt"] {
        fs::write(root.join("files").join(name), vec![0u8; 3000]).unwrap();
        let info = format!("[Trash Info]\nPath=/home/u/{name}\nDeletionDate=2026-01-01T08:00:00\n");
        fs::write(root.join("info").join(format!("{name}.trashinfo")), info).unwrap();
    }
    let kept = fs::canonicalize(root.join("files/image.ipsw")).unwrap();
    let declared = format!(
        r#""keep": {{ "{}": "the restore image, until the old machine is moved" }},"#,
        kept.display()
    );
    let mut guard = guard_from(root, "100%", &declared);
    stepped(&mut guard, 3, &mut Fake::default());
    assert!(
        !root.join("files/spare.txt").exists(),
        "what isn't kept goes"
    );
    assert!(kept.exists(), "what the configuration keeps stays");
}

#[test]
fn a_footprint_is_only_of_what_the_asker_reaches() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let mine = fs::canonicalize(dir.path()).unwrap();
    let uid = fs::metadata(&mine).unwrap().uid();
    fs::write(mine.join("file"), b"bytes").unwrap();
    // A link of the asker's own to what isn't theirs is judged by where it
    // leads, never by who made the link.
    std::os::unix::fs::symlink("/", mine.join("root")).unwrap();
    let asked = [mine.join("file"), mine.join("root")];
    assert_eq!(
        disk_guard::serve::footprints(&asked, uid.wrapping_add(1)),
        [None, None],
        "another account reaches neither"
    );
    assert_eq!(
        disk_guard::serve::footprints(&asked[1..], uid),
        [None],
        "nor does the link's maker reach what it leads to"
    );
}

/// A folder of the test's account with a trash a pass left in it and a
/// file beside the trash, by a path with no link on it.
#[cfg(target_os = "linux")]
fn left_with_a_trash(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let folder = fs::canonicalize(dir).unwrap().join("scratch");
    let trash = folder.join(".disk-guard-trash-1");
    fs::create_dir_all(trash.join("run/deep")).unwrap();
    fs::write(trash.join("run/deep/reading"), b"root's, were it real").unwrap();
    fs::write(folder.join("beside"), b"no trash").unwrap();
    (folder, trash)
}

/// What /proc says of the control groups of a guard run by the manager
/// of the account `uid`, as home.nix starts one.
#[cfg(target_os = "linux")]
fn guards_groups(uid: u32) -> String {
    format!(
        "0::/user.slice/user-{uid}.slice/user@{uid}.service/background.slice/disk-guard.service\n"
    )
}

/// A test's account owns all it makes, so what only root may remove is
/// stood for by what it can: the VM's test hands over root's own.
#[test]
#[cfg(target_os = "linux")]
fn the_system_daemon_empties_the_trashes_left_in_a_folder_handed_to_it() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let (folder, trash) = left_with_a_trash(dir.path());
    let socket = dir.path().join("socket");
    let me = dir.path().join(format!("proc/{}", std::process::id()));
    fs::create_dir_all(&me).unwrap();
    answering(&socket, &dir.path().join("proc"), Duration::ZERO, None).unwrap();
    // Any process of the account reaches the socket, one run fenced among
    // them: only its guard, which alone moved the trash aside, is heard.
    let uid = fs::metadata(&folder).unwrap().uid();
    for groups in [
        None,
        Some(format!("0::/user.slice/user-{uid}.slice/session-3.scope\n")),
        Some(guards_groups(uid.wrapping_add(1))),
    ] {
        if let Some(groups) = &groups {
            fs::write(me.join("cgroup"), groups).unwrap();
        }
        let unheard = disk_guard::vouch::hand(&socket, &folder);
        assert_eq!(
            unheard,
            Err(disk_guard::socket::NOT_THE_GUARD.to_owned()),
            "asked from {groups:?}"
        );
        assert!(trash.exists(), "emptied for {groups:?}, which is no guard");
    }
    fs::write(me.join("cgroup"), guards_groups(uid)).unwrap();
    assert_eq!(disk_guard::vouch::hand(&socket, &folder), Ok(()));
    assert!(!trash.exists(), "the trash handed over is still there");
    assert!(
        folder.join("beside").exists(),
        "it took what lay in no trash"
    );
    let refused = disk_guard::vouch::hand(&socket, &folder.join("beside"));
    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.contains("os error 20")),
        "a file was taken for a folder: {refused:?}"
    );
}

/// One trash root can't empty, here one deeper than a removal goes, keeps
/// none of the others: each is tried, and the failure is still said.
#[test]
#[cfg(target_os = "linux")]
fn a_trash_that_cannot_be_emptied_leaves_the_others_to_go() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let folder = fs::canonicalize(dir.path()).unwrap().join("scratch");
    let deep = "d/".repeat(260);
    // Listed in no promised order, so a deep one is made first and last.
    fs::create_dir_all(folder.join(".disk-guard-trash-1").join(&deep)).unwrap();
    for trash in 2..6 {
        let trash = folder.join(format!(".disk-guard-trash-{trash}"));
        fs::create_dir_all(trash.join("run")).unwrap();
        fs::write(trash.join("run/reading"), b"left").unwrap();
    }
    fs::create_dir_all(folder.join(".disk-guard-trash-6").join(&deep)).unwrap();
    let uid = fs::metadata(&folder).unwrap().uid();
    let emptied = disk_guard::serve::leftovers(&folder, uid);
    assert!(
        emptied
            .as_ref()
            .is_err_and(|error| error.to_string().contains("too deep")),
        "{emptied:?}"
    );
    let mut left: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    left.sort();
    assert_eq!(left, [".disk-guard-trash-1", ".disk-guard-trash-6"]);
}

/// The folder is named by whoever asked, any process of the account, so
/// a line break in it would write a line of its own in the machine's
/// journal, reading as the guard's.
#[test]
fn a_refused_hand_over_is_said_on_one_line_whatever_its_folder_is_named() {
    use disk_guard::serve::refusal;
    let named = Path::new("/home/a/x\ndisk-guard: emptied 3 of the trashes");
    let said = refusal(1000, named, Some(7));
    assert!(!said.contains('\n'), "{said:?} is two lines");
    assert!(said.contains("process 7"), "{said:?} names no asker");
    assert!(
        refusal(1000, named, None).contains("the kernel didn't name"),
        "an asker with no pid was named"
    );
}

#[test]
fn only_a_process_in_the_accounts_own_guards_unit_is_its_guard() {
    use disk_guard::serve::guards;
    let unit = "user@1000.service/background.slice/disk-guard.service";
    let held = format!("0::/user.slice/user-1000.slice/{unit}\n");
    assert!(guards(&held, 1000), "the guard as its manager starts it");
    assert!(!guards(&held, 1001), "another account's guard");
    for other in [
        "0::/user.slice/user-1000.slice/session-3.scope\n",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/disk-guard.service/x\n",
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/not-disk-guard.service\n",
        "0::/system.slice/disk-guard.service\n",
        "1:name=systemd:/user.slice/user-1000.slice/user@1000.service/disk-guard.service\n",
        "",
    ] {
        assert!(!guards(other, 1000), "{other:?} was taken for the guard");
    }
}

#[test]
#[cfg(target_os = "linux")]
fn leftovers_are_emptied_only_in_the_askers_own_folder_reached_by_no_link() {
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().unwrap();
    let (folder, trash) = left_with_a_trash(dir.path());
    let uid = fs::metadata(&folder).unwrap().uid();
    let another = disk_guard::serve::leftovers(&folder, uid.wrapping_add(1)).unwrap_err();
    assert_eq!(
        another.kind(),
        std::io::ErrorKind::PermissionDenied,
        "{another}"
    );
    // A link the asker made could lead root to a folder that isn't theirs
    // between the check and the emptying.
    let link = folder.with_file_name("link");
    std::os::unix::fs::symlink(folder.parent().unwrap(), &link).unwrap();
    let led = disk_guard::serve::leftovers(&link.join("scratch"), uid);
    assert!(led.is_err(), "a link on the way was followed");
    assert!(
        trash.join("run/deep/reading").exists(),
        "a refusal emptied the trash"
    );
    assert_eq!(disk_guard::serve::leftovers(&folder, uid).unwrap(), 1);
    assert!(!trash.exists(), "the owner's own ask left the trash");
}
