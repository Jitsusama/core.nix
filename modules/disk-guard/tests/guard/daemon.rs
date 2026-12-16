use crate::waiting::Waited;
use disk_guard::band::Band;
use disk_guard::clock::Tick;
use disk_guard::config::Config;
use disk_guard::daemon::{Explained, Guard, Places, Senses};
use disk_guard::moments::{Power, Pressure};
use disk_guard::pass::RELISTING;
use disk_guard::replaced::Uses;
use disk_guard::sizes::SETTLED;
use disk_guard::socket::{Reply, Request};
use disk_guard::units::Size;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn wall() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

/// A tick an hour into a boot that hasn't been suspended.
pub(crate) fn tick() -> Tick {
    Tick {
        wall: wall(),
        monotonic: 3600.0,
        suspended: 0.0,
        boot: "test".into(),
    }
}

pub(crate) const CALM: Senses = Senses {
    power: Power {
        on_charger: true,
        battery: None,
    },
    saver: false,
    pressure: Pressure {
        io: disk_guard::moments::Stall {
            some: 0.0,
            full: 0.0,
            full_minute: 0.0,
        },
        memory: disk_guard::moments::Stall {
            some: 0.0,
            full: 0.0,
            full_minute: 0.0,
        },
        cpu: disk_guard::moments::Stall {
            some: 0.0,
            full: 0.0,
            full_minute: 0.0,
        },
        memory_room: None,
    },
};

/// What a machine senses off the charger with its battery at `charge`
/// percent, calm otherwise.
pub(crate) fn on_battery(charge: u8) -> Senses {
    Senses {
        power: Power {
            on_charger: false,
            battery: Some(charge),
        },
        ..CALM
    }
}

pub(crate) fn touch(path: &Path, seconds: i64) {
    let at = Timespec {
        tv_sec: seconds,
        tv_nsec: 0,
    };
    let times = Timestamps {
        last_access: at,
        last_modification: at,
    };
    utimensat(CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
}

pub(crate) struct Home {
    _dir: tempfile::TempDir,
    pub(crate) root: PathBuf,
}

impl Home {
    pub(crate) fn new() -> Home {
        Home::within(tempfile::tempdir().unwrap())
    }

    pub(crate) fn within(dir: tempfile::TempDir) -> Home {
        let root = fs::canonicalize(dir.path()).unwrap();
        fs::create_dir_all(root.join("state")).unwrap();
        // No processes, so nothing is in use.
        fs::create_dir_all(root.join("proc")).unwrap();
        Home { _dir: dir, root }
    }

    /// A scratch entry nothing has written to since 2001.
    pub(crate) fn cold_scratch(&self, name: &(impl AsRef<Path> + ?Sized)) -> PathBuf {
        let entry = self.root.join("scratch").join(name);
        fs::create_dir_all(&entry).unwrap();
        fs::write(entry.join("out"), "x".repeat(8192)).unwrap();
        touch(&entry.join("out"), 1_000_000_000);
        touch(&entry, 1_000_000_000);
        entry
    }

    pub(crate) fn trashed(&self, name: &str, deleted: &str) -> PathBuf {
        let trash = self.root.join("Trash");
        fs::create_dir_all(trash.join("files")).unwrap();
        fs::create_dir_all(trash.join("info")).unwrap();
        fs::write(trash.join("files").join(name), "old").unwrap();
        fs::write(
            trash.join("info").join(format!("{name}.trashinfo")),
            format!("[Trash Info]\nPath=/x/{name}\nDeletionDate={deleted}\n"),
        )
        .unwrap();
        trash.join("files").join(name)
    }

    /// A user config whose bands are shares of the filesystem, so `100%`
    /// has any disk filling and `0%` keeps it healthy. Its Nix store
    /// doesn't exist: with no system daemon answering, a user daemon
    /// collects garbage itself once nearly full, and the machine's own store
    /// is no test's to collect.
    pub(crate) fn config(&self, filling: &str, target: &str) -> Config {
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "status_file": true,
                 "bands": {{ "filling": "{filling}", "nearly_full": "0%", "critically_full": "0%",
                            "target": "{target}" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{
                   "scratch": {{ "kind": "scratch", "path": "{0}/scratch" }},
                   "trash": {{ "kind": "trash", "path": "{0}/Trash" }}
                 }} }}"#,
            self.root.display()
        ))
        .unwrap()
    }

    pub(crate) fn guard(&self, config: Config) -> Guard {
        Guard::new(crate::unpaced(config), &self.places()).unwrap()
    }

    pub(crate) fn places(&self) -> Places {
        Places {
            boot: None,
            state: self.root.join("state"),
            status: Some(self.root.join("status.json")),
            processes: self.root.join("proc"),
            system: None,
            running: Vec::new(),
        }
    }

    /// A process of root's this account can't read.
    pub(crate) fn hidden(&self, pid: u32, start: u64) {
        let proc = self.root.join("proc");
        let at = |file: &str| format!("{pid}/{file}");
        crate::procs::text(
            &proc,
            &at("stat"),
            &crate::procs::stat(pid, "rustc", 0, start),
        );
        crate::procs::text(&proc, &at("status"), "Name:\trustc\nUid:\t0\t0\t0\t0\n");
        crate::procs::text(&proc, &at("cmdline"), "");
    }

    pub(crate) fn journal(&self) -> Vec<serde_json::Value> {
        fs::read_to_string(self.root.join("state/journal.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub(crate) fn status(&self) -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(self.root.join("status.json")).unwrap()).unwrap()
    }
}

/// Somewhere short for a socket: the temp directory as named, not
/// resolved. A TMPDIR that is a link, as a pi quest's is, can resolve to
/// a path that leaves a socket past its 108-byte limit.
pub(crate) fn socket_dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// A system daemon at `socket` that vouches for process 300, says it
/// collects on every filesystem watched when `collects`, and collects
/// whenever asked, telling what it heard.
pub(crate) fn fake_system(socket: &Path, collects: bool) -> std::sync::mpsc::Receiver<Request> {
    fake_system_ending(socket, collects, "reached")
}

/// A fake system daemon as [`fake_system`], whose every collect ends as
/// `ended` says, in the journal's words.
pub(crate) fn fake_system_ending(
    socket: &Path,
    collects: bool,
    ended: &'static str,
) -> std::sync::mpsc::Receiver<Request> {
    fake_system_saying(socket, collects, &Saying::new(ended.into()))
}

/// The word a fake system daemon's collects end with, as last set.
type Saying = std::sync::Arc<std::sync::Mutex<&'static str>>;

/// A fake system daemon as [`fake_system`], whose every collect ends as
/// `ended` says when it is asked, in the journal's words.
fn fake_system_saying(
    socket: &Path,
    collects: bool,
    ended: &Saying,
) -> std::sync::mpsc::Receiver<Request> {
    let ended = Saying::clone(ended);
    let mut server = disk_guard::socket::Server::bind(socket, std::time::Duration::ZERO).unwrap();
    let (telling, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        loop {
            server
                .serve(&mut |_, request, responder| {
                    let reply = match &request {
                        Request::Processes { .. } => Reply::Answer(disk_guard::vouch::Answer {
                            vouched: vec![(300, 77)],
                            touching: vec![],
                        }),
                        Request::Watching { paths } if collects => Reply::Collects(paths.clone()),
                        Request::Watching { .. } => Reply::Collects(Vec::new()),
                        Request::Collect { .. } => {
                            Reply::Collected((*ended.lock().unwrap()).to_owned())
                        }
                        Request::Footprint { paths } => Reply::Footprints(vec![None; paths.len()]),
                        Request::Leftovers { .. } => Reply::Emptied,
                    };
                    let _ = telling.send(request);
                    responder.send(&reply);
                })
                .unwrap();
        }
    });
    heard
}

/// A system daemon at `socket` that hears every heartbeat and collects
/// nothing, but answers an ask about processes with something else, as
/// one too busy to scan them might fail it.
pub(crate) fn fake_system_vouching_nothing(socket: &Path) -> std::thread::JoinHandle<()> {
    fake_system_collecting_on(socket, Vec::new())
}

/// A system daemon at `socket` that answers whatever it is asked as
/// collecting on `paths`, whichever paths a heartbeat watches.
pub(crate) fn fake_system_collecting_on(
    socket: &Path,
    paths: Vec<PathBuf>,
) -> std::thread::JoinHandle<()> {
    let mut server = disk_guard::socket::Server::bind(socket, std::time::Duration::ZERO).unwrap();
    std::thread::spawn(move || {
        loop {
            server
                .serve(&mut |_, _, responder| responder.send(&Reply::Collects(paths.clone())))
                .unwrap();
        }
    })
}

#[test]
fn a_user_daemon_asks_the_system_for_the_store_garbage_in_its_turn() {
    let home = Home::new();
    home.cold_scratch("run-1");
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let heard = fake_system(&socket, true);
    let places = Places {
        system: Some(socket),
        ..home.places()
    };
    let mut healthy = Guard::new(crate::unpaced(home.config("0%", "0%")), &places).unwrap();
    healthy.step(&tick(), &CALM).unwrap();
    let asked: Vec<Request> = heard.try_iter().collect();
    let [Request::Watching { paths }] = asked.as_slice() else {
        panic!("a heartbeat, and nothing collected while healthy: {asked:?}");
    };
    let mount = paths[0].clone();
    assert!(home.root.starts_with(&mount), "{mount:?}");
    let mut pressed = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    pressed.step(&tick(), &CALM).unwrap();
    let asked: Vec<Request> = heard.try_iter().collect();
    let collect = Request::Collect {
        path: mount,
        band: Band::Filling,
    };
    assert!(asked.contains(&collect), "{asked:?}");
    let garbage = home
        .journal()
        .into_iter()
        .any(|line| line["kind"] == "garbage" && line["outcome"] == "reclaimed");
    assert!(garbage, "{:?}", home.journal());
}

#[test]
fn the_system_daemon_vouches_for_what_this_account_cant_read() {
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    home.hidden(300, 77);
    let mut alone = home.guard(home.config("100%", "100%"));
    alone.step(&tick(), &CALM).unwrap();
    assert!(cold.exists(), "kept while process 300 can't be judged");

    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let _heard = fake_system(&socket, false);
    let places = Places {
        system: Some(socket),
        ..home.places()
    };
    let mut vouched = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    vouched.step(&tick(), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "process 300 touches nothing of this account's"
    );
}

/// A config whose disk is filling, or nearly full where `nearly_full` is
/// `100%`, and which heeds the writers' hold `mark`.
pub(crate) fn held_by(home: &Home, mark: &Path, nearly_full: &str) -> Config {
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true,
             "bands": {{ "filling": "100%", "nearly_full": "{nearly_full}",
                        "critically_full": "0%", "target": "100%" }},
             "writer_holds": ["{1}"],
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{ "scratch": {{ "kind": "scratch", "path": "{0}/scratch" }} }} }}"#,
        home.root.display(),
        mark.display()
    ))
    .unwrap()
}

#[test]
fn a_writers_hold_stops_a_pass_until_the_disk_is_nearly_full() {
    // A cell holding heavy disk writers, as while Joel is on a call, leaves
    // a mark; what it says counts for nothing.
    let home = Home::new();
    let mark = home.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "a call is on").unwrap();
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(held_by(&home, &mark, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(
        cold.exists(),
        "a filling disk passed under the writers' hold"
    );
    fs::remove_file(&mark).unwrap();
    guard.step(&tick_at(60.0), &CALM).unwrap();
    assert!(!cold.exists(), "no pass came once the writers' hold ended");

    fs::write(&mark, "").unwrap();
    let cold = home.cold_scratch("run-2");
    let mut nearly_full = home.guard(held_by(&home, &mark, "100%"));
    nearly_full.step(&tick_at(0.0), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a nearly full disk waited on the writers' hold"
    );
}

/// Has the account whose runtime folder is `1000` under `runtimes` say
/// whether a call is on, as calls-heard writes it there, `ago` seconds
/// before now.
pub(crate) fn calls_heard(runtimes: &Path, says: &str, ago: u64) {
    let folder = runtimes.join("1000");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("calls-heard");
    fs::write(&file, format!("{says}\n")).unwrap();
    let written = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(written)
        .unwrap();
}

/// A config whose disk is filling, or nearly full where `nearly_full` is
/// `100%`, and which hears calls in the runtime folders under `runtimes`.
fn hearing_calls(home: &Home, runtimes: &Path, nearly_full: &str) -> Config {
    let mut config = held_by(home, &home.root.join("never-held"), nearly_full);
    config.calls_heard = Some(runtimes.to_owned());
    config
}

#[test]
fn a_call_stops_a_pass_until_it_ends_or_the_disk_is_nearly_full() {
    // On 8 December a reach that surveyed for ten minutes and a measure
    // that read 23 GB in seventeen both ran inside a call of Joel's.
    let home = Home::new();
    let runtimes = home.root.join("run-user");
    calls_heard(&runtimes, "on", 0);
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(cold.exists(), "a filling disk passed while a call was on");
    assert_eq!(
        home.status()["filesystems"][0]["waiting"],
        true,
        "a disk held for a call didn't say its clearing waits"
    );
    // calls-heard started again mid-call, as it is whenever PipeWire is,
    // says `off` until it has listened two seconds.
    calls_heard(&runtimes, "off", 0);
    guard.step(&tick_at(5.0), &CALM).unwrap();
    calls_heard(&runtimes, "on", 0);
    guard.step(&tick_at(10.0), &CALM).unwrap();
    assert!(cold.exists(), "one `off` in the middle of a call ended it");
    calls_heard(&runtimes, "off", 0);
    for at in [15.0, 20.0, 25.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
    }
    assert!(
        cold.exists(),
        "a call ended before its account had said so for fifteen seconds"
    );
    guard.step(&tick_at(30.0), &CALM).unwrap();
    assert!(!cold.exists(), "no pass came once the call ended");

    calls_heard(&runtimes, "on", 0);
    let cold = home.cold_scratch("run-2");
    let mut nearly_full = home.guard(hearing_calls(&home, &runtimes, "100%"));
    nearly_full.step(&tick_at(0.0), &CALM).unwrap();
    assert!(!cold.exists(), "a nearly full disk waited on a call");
}

#[test]
fn a_call_s_word_holds_nothing_once_stale_or_where_it_is_not_the_account_s_own() {
    // calls-heard writes its file every two seconds, so one a minute old
    // is a follower that stopped mid-call, which would hold the disk for
    // good. And only a file is read, as what an account keeps in its
    // runtime folder is the account's to point anywhere.
    let home = Home::new();
    let runtimes = home.root.join("run-user");
    // The same file fresh, which does hold one, so what follows shows
    // what its age and its kind change.
    calls_heard(&runtimes, "on", 0);
    let cold = home.cold_scratch("run-0");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(cold.exists(), "a call's fresh word in a file held no pass");

    calls_heard(&runtimes, "on", 60);
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(!cold.exists(), "a call's word a minute old held a pass");

    let elsewhere = home.root.join("said-elsewhere");
    fs::write(&elsewhere, "on\n").unwrap();
    let heard = runtimes.join("1000/calls-heard");
    fs::remove_file(&heard).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &heard).unwrap();
    let cold = home.cold_scratch("run-2");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(!cold.exists(), "a link in a runtime folder held a pass");
}

#[test]
fn a_call_heard_on_goes_on_a_minute_while_its_account_says_nothing() {
    // calls-heard starts again whenever PipeWire does, and a pass begun
    // in that gap would survey for minutes beside the call.
    let home = Home::new();
    let runtimes = home.root.join("run-user");
    calls_heard(&runtimes, "on", 0);
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    calls_heard(&runtimes, "on", 30);
    guard.step(&tick_at(30.0), &CALM).unwrap();
    assert!(
        cold.exists(),
        "a call ended the moment its account's word went stale"
    );
    guard.step(&tick_at(90.0), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a call whose account said nothing for a minute and a half still held a pass"
    );
}

#[test]
fn a_call_stops_a_measure_of_what_holds_the_disks_until_it_ends() {
    // The measure sizes every tree, workspace and cache whole: 23 GB read
    // in seventeen minutes on 8 December, begun three minutes into a call.
    let home = Home::new();
    let runtimes = home.root.join("run-user");
    home.cold_scratch("build");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    let mut at = 0.0;
    for _ in 0..4 {
        calls_heard(&runtimes, "on", 0);
        guard.step(&tick_at(at), &CALM).unwrap();
        at += 5.0;
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let walked = walks(&home, "holders");
    assert!(
        walked.is_empty(),
        "what holds the disks was measured while a call was on: {walked:?}"
    );
    // A walk's line is written only as its measure ends; one begun is
    // kept in memory at once.
    let kept = fs::read_to_string(home.root.join("state/memory.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    assert!(
        kept.as_ref()
            .is_none_or(|memory| memory["holders_measured"].is_null()),
        "a measure of what holds the disks began while a call was on: {kept:?}"
    );
    calls_heard(&runtimes, "off", 0);
    let mut waited = Waited::pausing(std::time::Duration::from_millis(50));
    while walks(&home, "holders").is_empty() {
        guard.step(&tick_at(at), &CALM).unwrap();
        at += 5.0;
        waited.pauses(|| "a measure once the call ended".to_owned());
    }
    let walked = walks(&home, "holders");
    assert_eq!(walked.len(), 1, "one measure and no more: {walked:?}");
}

#[test]
fn a_call_begun_under_a_measure_of_what_holds_the_disks_cuts_it_short() {
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Duration;
    // On 8 December a measure read 20 GB in nine minutes at 70 MB a
    // second, and a call begun under it would have had it read on.
    let home = Home::new();
    let runtimes = home.root.join("run-user");
    home.cold_scratch("build");
    let mut guard = home.guard(hearing_calls(&home, &runtimes, "0%"));
    // A measure reads the sizes the last kept before it sizes a place,
    // so a pipe in their place holds its thread until something writes.
    let kept = home.root.join("state/sized.json");
    crate::collecting::silent_pipe(&kept);
    guard.step(&tick_at(0.0), &CALM).unwrap();
    calls_heard(&runtimes, "on", 0);
    guard.step(&tick_at(5.0), &CALM).unwrap();
    let writing = || {
        fs::File::options()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&kept)
    };
    crate::waiting::until("the measure's thread to read the pipe", || {
        writing().is_ok()
    });
    let mut at = 10.0;
    let mut stepped_until = |says: &str, lines: usize| {
        let mut waited = Waited::pausing(Duration::from_millis(50));
        while walks(&home, "holders").len() < lines {
            calls_heard(&runtimes, says, 0);
            guard.step(&tick_at(at), &CALM).unwrap();
            at += 5.0;
            waited.pauses(|| format!("{lines} measures journaled with a call {says}"));
        }
        walks(&home, "holders")
    };
    let walked = stepped_until("on", 1);
    assert_eq!(walked.len(), 1, "one measure and no more: {walked:?}");
    assert_eq!(
        walked[0]["cut_short"], true,
        "a measure read on through a call begun under it: {walked:?}"
    );
    let memory: serde_json::Value =
        serde_json::from_slice(&fs::read(home.root.join("state/memory.json")).unwrap()).unwrap();
    assert_eq!(
        memory["holders_measured"]["took"], 0.0,
        "a guard started again wouldn't take a measure cut short for unfinished: {memory}"
    );
    let walked = stepped_until("off", 2);
    assert_eq!(walked.len(), 2, "one more and no more: {walked:?}");
    assert!(
        walked[1]["cut_short"].is_null() && walked[1]["spared"].is_u64(),
        "the measure begun again wasn't whole: {walked:?}"
    );
}

/// Asks a clear of cold scratch under a writers' hold, giving back the
/// guard and the scratch entry it should take.
fn clear_asked_under_a_hold(home: &Home) -> (Guard, PathBuf) {
    let mark = home.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "").unwrap();
    let scratch = home.cold_scratch("build");
    disk_guard::clears::ask(&home.root.join("state"), scratch.parent().unwrap(), 0.0).unwrap();
    (home.guard(held_by(home, &mark, "0%")), scratch)
}

/// Steps a clear asked under a writers' hold, giving back the guard and,
/// each time its survey looked, what the status said of the held disk's
/// waiting (left out when false) and of the pass at work. A status that
/// lists no disk reads as waiting "no disk listed", so a case pinning the
/// field as left out can't pass on a disk that's missing.
fn clear_under_a_hold(home: &Home) -> (Guard, Vec<(serde_json::Value, serde_json::Value)>) {
    let (mut guard, scratch) = clear_asked_under_a_hold(home);
    // Asked once its survey has walked, before any pass judges.
    let status = home.root.join("status.json");
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seeing = std::rc::Rc::clone(&seen);
    guard.stop_when(Box::new(move || {
        if let Ok(text) = fs::read_to_string(&status) {
            let read: serde_json::Value = serde_json::from_str(&text).unwrap();
            let disk = &read["filesystems"][0];
            let waiting = if disk.is_object() {
                disk["waiting"].clone()
            } else {
                serde_json::json!("no disk listed")
            };
            seeing
                .borrow_mut()
                .push((waiting, read["passing"]["why"].clone()));
        }
        false
    }));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(
        !scratch.exists(),
        "the clear asked for didn't run under the hold"
    );
    guard.stop_when(Box::new(|| false));
    let seen = seen.borrow().clone();
    assert!(
        !seen.is_empty(),
        "nothing read the status while the clear surveyed"
    );
    (guard, seen)
}

#[test]
fn a_clear_asked_under_a_writers_hold_says_it_clears_from_before_its_survey() {
    // Its survey can walk for minutes, in which a status still saying the
    // disk waits tells Joel his clear never started.
    let home = Home::new();
    let (mut guard, seen) = clear_under_a_hold(&home);
    assert!(
        seen.iter()
            .all(|(waiting, why)| waiting.is_null() && why == "clear"),
        "a disk whose clear was surveying wasn't told at work clearing: {seen:?}"
    );
    // Its pass says it was surveyed, so no walk stands beside it.
    let beside = walks(&home, "clear");
    assert!(
        beside.is_empty(),
        "a clear that passed journalled a walk: {beside:?}"
    );
    // A clear of a folder with nothing in it to clear runs no pass, and
    // the disk is told at work no longer once it ends.
    let empty = home.root.join("scratch/nothing-here");
    fs::create_dir_all(&empty).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &empty, 60.0).unwrap();
    guard.step(&tick_at(60.0), &CALM).unwrap();
    assert!(
        home.status()["passing"].is_null(),
        "a clear with nothing to clear left its disk told at work: {}",
        home.status()["passing"]
    );
    assert_eq!(
        home.status()["filesystems"][0]["waiting"],
        true,
        "the held disk didn't say it waits once its clear ended"
    );
}

/// A subvolume has a device number of its own, which names no watched
/// disk: they're known by their pool. Off Btrfs a disk's pool is its
/// device, so only a Btrfs folder can tell the two apart.
#[test]
#[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't: \
            run with --ignored and TMPDIR on a Btrfs folder"]
fn a_clear_in_a_subvolume_under_a_writers_hold_says_it_clears() {
    let home = Home::new();
    assert!(
        crate::pool::on_btrfs(&home.root),
        "{} isn't on Btrfs, so no subvolume can be made there",
        home.root.display()
    );
    crate::pool::subvolume(&home.root, "scratch");
    let (_, seen) = clear_under_a_hold(&home);
    assert!(
        seen.iter()
            .all(|(waiting, why)| waiting.is_null() && why == "clear"),
        "a disk whose clear in a subvolume was surveying wasn't told at work clearing: {seen:?}"
    );
}

#[test]
fn a_filling_disk_under_a_writers_hold_says_its_clearing_waits() {
    let home = Home::new();
    let mark = home.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "").unwrap();
    home.cold_scratch("run-1");
    let mut guard = home.guard(held_by(&home, &mark, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    let says = home.status()["says"].as_str().unwrap().to_owned();
    assert!(
        says.contains("waits") && !says.contains("is clearing"),
        "a held guard said it was clearing: {says}"
    );
    assert_eq!(
        home.status()["filesystems"][0]["says"].as_str(),
        Some(says.as_str()),
        "the disk's own sentence said otherwise"
    );
    assert_eq!(
        home.status()["filesystems"][0]["waiting"],
        true,
        "the status's flag didn't say the disk waits"
    );

    fs::remove_file(&mark).unwrap();
    guard.step(&tick_at(60.0), &CALM).unwrap();
    let says = home.status()["says"].as_str().unwrap().to_owned();
    assert!(
        !says.contains("waits"),
        "the guard still said it waited once the hold ended: {says}"
    );
    assert!(
        home.status()["filesystems"][0].get("waiting").is_none(),
        "a status with no hold carried the flag: {}",
        home.status()["filesystems"][0]
    );
}

#[test]
fn a_directory_is_begun_in_the_journal_before_it_is_moved() {
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    let trashed = home.trashed("old.txt", "2001-09-09T01:46:40");
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.step(&tick(), &CALM).unwrap();
    let said: Vec<(String, String)> = home
        .journal()
        .iter()
        .map(|line| {
            (
                line["event"].as_str().unwrap().to_owned(),
                line["path"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    let at = |event: &str, path: &Path| {
        said.iter()
            .position(|(e, p)| e == event && p == path.to_str().unwrap())
    };
    let (begun, done) = (at("begin", &cold).unwrap(), at("action", &cold).unwrap());
    assert!(begun < done, "{said:?}");
    assert!(
        at("begin", &trashed).is_none(),
        "a file goes in one unlink: {said:?}"
    );
    assert!(at("action", &trashed).unwrap() < at("pass", Path::new("")).unwrap());
    let beginning = &home.journal()[begun];
    assert_eq!(
        beginning["root"],
        home.root.join("scratch").to_str().unwrap()
    );
}

#[test]
fn what_a_guard_left_moved_aside_is_emptied_when_the_next_starts() {
    let home = Home::new();
    let left = |name: &str| {
        let entry = home.root.join("scratch").join(name);
        let trash = entry.join(".disk-guard-trash-abc123");
        fs::create_dir_all(trash.join("deep")).unwrap();
        fs::write(trash.join("deep/out"), "built").unwrap();
        (entry, trash)
    };
    let (unfinished, its_trash) = left("run-1");
    let (finished, kept_trash) = left("run-2");
    let scratch = home.root.join("scratch");
    let line = |event: &str, path: &Path| {
        format!(
            r#"{{"event":"{event}","at":1.0,"band":"filling","path":"{}","root":"{}","kind":"scratch","size":5,"outcome":"reclaimed"}}"#,
            path.display(),
            scratch.display()
        )
    };
    fs::write(
        home.root.join("state/journal.jsonl"),
        [
            line("begin", &unfinished),
            line("begin", &finished),
            line("action", &finished),
        ]
        .join("\n")
            + "\n",
    )
    .unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(!its_trash.exists(), "emptied");
    assert!(unfinished.exists(), "only what was moved aside goes");
    assert!(kept_trash.exists(), "what was ended is no one's to resume");
    let resumed = home
        .journal()
        .into_iter()
        .find(|line| line["event"] == "action" && line["kind"] == "resumed")
        .unwrap();
    assert_eq!(resumed["path"], unfinished.to_str().unwrap());
    assert_eq!(resumed["outcome"], "reclaimed");
    guard.step(&tick(), &CALM).unwrap();
    let resumptions = home
        .journal()
        .iter()
        .filter(|line| line["kind"] == "resumed")
        .count();
    assert_eq!(
        resumptions, 1,
        "what was resumed is ended, and not resumed again"
    );
}

/// A producer's command that adds a line to `marker` each time it runs,
/// so a test counts the runs by counting the lines.
pub(crate) fn echo_ran(marker: &Path) -> Vec<String> {
    vec![
        "/bin/sh".to_owned(),
        "-c".to_owned(),
        format!("echo ran >> {}", marker.display()),
    ]
}

#[test]
fn a_producer_that_ran_is_not_run_again_within_the_hour_even_by_the_next_guard() {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let marker = home.root.join("ran");
    let watched = home.root.join("watched");
    fs::write(&watched, "").unwrap();
    let mut config = home.config("100%", "100%");
    // Nearly full, so a pass that finds nothing rests a minute and the same
    // guard is asked again.
    config.bands.nearly_full = disk_guard::units::Size::Percent(100.0);
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: echo_ran(&marker),
            path: home.root.clone(),
            every: None,
            from: Some(Band::Filling),
            watch: vec![watched.clone()],
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let runs = || fs::read_to_string(&marker).map_or(0, |text| text.lines().count());
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    // Walls move with the steps, so a rest of a few minutes in place of the
    // hour would run the news below.
    let start = wall().floor();
    let at = |monotonic: f64| Tick {
        wall: start + monotonic - 3600.0,
        monotonic,
        ..tick()
    };
    let mut guard = home.guard(config.clone());
    guard.step(&at(3600.0), &CALM).unwrap();
    assert_eq!((runs(), passes()), (1, 1));
    // News within the hour waits too, in its own pass or a pressed one: on
    // a workstation one build cache gained a build every 12 minutes or so, and
    // most of the runs each set off freed nothing.
    fs::write(&watched, "a build").unwrap();
    // Past the rest that pass earned, and within the hour; past the band's
    // five-minute longest rest too, so the pass doesn't follow it in a row
    // and rest the disk, across the restart, until what it offered ripens.
    // Rests count from when a pass really ended, so each step after one
    // leaves ten seconds for it to take on a loaded builder.
    guard.step(&at(3975.0), &CALM).unwrap();
    assert_eq!((runs(), passes()), (1, 2));
    drop(guard);
    let mut guard = home.guard(config);
    guard.step(&at(4010.0), &CALM).unwrap();
    assert_eq!((runs(), passes()), (1, 3), "remembered across guards");
    let ran = home
        .journal()
        .into_iter()
        .find(|line| line["kind"] == "producer")
        .unwrap();
    assert_eq!(ran["path"], format!("{}#gc", home.root.display()));
    assert_eq!(ran["outcome"], "reclaimed");
}

#[test]
fn a_producer_runs_again_once_what_it_watches_changes() {
    // A tool's cache that gains a version every few minutes keeps every old
    // one until its producer runs: run every six hours, a cache of zone
    // builds held 24 versions of each tool and 17.7 GiB of the store on 28
    // October, where its own rule keeps four.
    // What it watches is said by what it holds, not when it was written:
    // a janitor that rewrote its links and touched its marker each time it
    // looked set off a walk of every source every ten minutes on 29
    // October.
    let home = Home::new();
    let marker = home.root.join("ran");
    let cache = home.root.join("cache");
    let latest = cache.join("tool/default/latest");
    fs::create_dir_all(latest.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("sha/1", &latest).unwrap();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    touch(&stamp, 1_000_000_000);
    let point = |at: &str| {
        fs::remove_file(&latest).unwrap();
        std::os::unix::fs::symlink(at, &latest).unwrap();
    };
    let config = six_hourly(&home, &marker, vec![stamp.clone(), cache.clone()]);
    let runs = || fs::read_to_string(&marker).map_or(0, |text| text.lines().count());
    let start = wall().floor();
    let at = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let mut guard = home.guard(config);
    guard.step(&at(0.0), &CALM).unwrap();
    assert_eq!(runs(), 1, "the first upkeep runs it");
    // Due at the next upkeep, six hours on, and not before: a producer's
    // news is its own, and walked every source each time on 29 October.
    let trashed = home.trashed("old.txt", "2001-09-09T01:46:40");
    guard.step(&at(61.0), &CALM).unwrap();
    assert_eq!(runs(), 1, "nothing it watches has changed");
    point("sha/2");
    // Nor is a pass set off for it, which would walk its sources for
    // nothing.
    let produced = || {
        let journal = home.journal();
        let passes = journal.iter().filter(|line| line["event"] == "pass");
        passes.filter(|line| line["why"] == "producers").count()
    };
    guard.step(&at(183.0), &CALM).unwrap();
    let waited = (runs(), produced());
    assert_eq!(waited, (1, 0), "news within the hour of its run waits");
    guard.step(&at(3700.0), &CALM).unwrap();
    let kept = (runs(), produced());
    assert_eq!(kept, (2, 1), "news kept until the hour is up");
    // Well past the hour, where the watch is read, a change already run for
    // is no news, nor is the same written again.
    #[expect(clippy::cast_possible_truncation, reason = "a wall clock in seconds")]
    touch(&stamp, start as i64 + 3800);
    point("sha/2");
    guard.step(&at(7400.0), &CALM).unwrap();
    let quiet = (runs(), produced());
    assert_eq!(quiet, (2, 1), "written again saying the same");
    fs::write(&stamp, "a version").unwrap();
    guard.step(&at(7461.0), &CALM).unwrap();
    assert_eq!(runs(), 3, "a file saying something new");
    fs::write(&stamp, "another version").unwrap();
    guard.step(&at(7522.0), &CALM).unwrap();
    assert_eq!(runs(), 3, "the hour counts from each run");
    guard.step(&at(11100.0), &CALM).unwrap();
    assert_eq!(runs(), 4, "news kept past the next hour too");
    guard.step(&at(14800.0), &CALM).unwrap();
    assert_eq!(runs(), 4, "an hour on with nothing new");
    assert!(trashed.exists(), "only the producer ran, not all of upkeep");
    let walked = walks(&home, "producers");
    assert!(
        walked.is_empty(),
        "a producers' pass had a walk beside it: {walked:?}"
    );
    // Journaled as the producers' own pass, with its survey's seconds.
    let journal = home.journal();
    let pass = journal
        .iter()
        .rfind(|line| line["event"] == "pass")
        .unwrap();
    assert_eq!(pass["why"], "producers", "{journal:?}");
    assert!(pass["surveyed"].as_f64() > Some(0.0), "{journal:?}");
    // Its start too, journalled as it began, so a pass at work for most of
    // an hour shows in the journal while it works.
    let last = |event: &str| journal.iter().rposition(|line| line["event"] == event);
    let passed = last("pass").unwrap();
    let start = last("start")
        .filter(|&at| at < passed)
        .map(|at| &journal[at]);
    assert!(
        start.is_some_and(|start| start["why"] == pass["why"] && start["path"].is_string()),
        "no start was journalled before the last pass, saying why and on which disk: {journal:?}"
    );
    assert!(
        pass["rested"].is_f64() && pass["settled"].is_f64() && pass["batches"].is_u64(),
        "a pass didn't say how long it rested and settled, and in how many batches: {pass}"
    );
    // A producers' pass judges its own offers alone, so it has nothing
    // to say of what was left for sessions, and says none.
    assert!(
        pass.get("left_for_sessions")
            .is_some_and(serde_json::Value::is_null),
        "a producers' pass said what it left for sessions, or left the key out: {pass}"
    );
    if cfg!(target_os = "linux") {
        assert!(
            pass["read"].is_u64() && pass["survey_read"].is_u64(),
            "a pass didn't say what it and its survey read from disk: {pass}"
        );
        // The whole guard's count holds the pass's own thread's.
        assert!(
            pass["whole_read"].as_u64() >= pass["read"].as_u64(),
            "a pass didn't say what the whole guard read while it ran: {pass}"
        );
    }
}

/// A guard whose one producer, on its home, writes to `marker` each run,
/// due every six hours or once what it watches says something new.
pub(crate) fn six_hourly(home: &Home, marker: &Path, watch: Vec<PathBuf>) -> Config {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let mut config = home.config("0%", "0%");
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: echo_ran(marker),
            path: home.root.clone(),
            every: Some(Span(std::time::Duration::from_hours(6))),
            from: None,
            watch,
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    config
}

/// The configuration of `producer_heard`'s guard: one producer, on
/// `folder`, that watches the home's stamp.
pub(crate) fn heard_config(home: &Home, folder: &Path) -> Config {
    use disk_guard::config::Source;
    let stamp = home.root.join("stamp");
    let mut config = six_hourly(home, &home.root.join("ran"), vec![stamp]);
    if let Some(Source::Producer { path, .. }) = config.sources.get_mut("gc") {
        folder.clone_into(path);
    }
    config
}

/// A guard whose one producer, on `folder`, ran at its first step and
/// whose watched stamp has said something new since, with the tick an
/// hour and more on at which it's due again.
pub(crate) fn producer_heard(home: &Home, folder: &Path) -> (Guard, Tick) {
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let config = heard_config(home, folder);
    let start = wall().floor();
    let at = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let mut guard = home.guard(config);
    guard.step(&at(0.0), &CALM).unwrap();
    fs::write(&stamp, "a version").unwrap();
    (guard, at(3700.0))
}

/// A producer whose folder is a file by its survey is offered nothing,
/// though its disk is known, and its walk says it was surveyed, where a
/// start alone was cut short. It's heard again only an hour on, or the
/// owners' look a minute on would survey it again, and each minute after.
#[test]
fn a_producers_survey_that_offers_nothing_journals_its_walk() {
    let home = Home::new();
    // The disk stays watched by another source once the producer's
    // folder is no folder.
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let cache = home.root.join("cache");
    fs::create_dir_all(&cache).unwrap();
    let (mut guard, due) = producer_heard(&home, &cache);
    let before = home.journal().len();
    fs::remove_dir_all(&cache).unwrap();
    fs::write(&cache, "not a folder").unwrap();
    guard.step(&due, &CALM).unwrap();
    let next = Tick {
        wall: due.wall + 61.0,
        monotonic: due.monotonic + 61.0,
        ..tick()
    };
    guard.step(&next, &CALM).unwrap();
    let journal: Vec<_> = home.journal().split_off(before);
    let looked = |event: &str, key: &str| {
        let rows = journal.iter().filter(|line| line["event"] == event);
        rows.filter(|line| line[key] == "producers").count()
    };
    assert_eq!(
        (looked("start", "why"), looked("walk", "step")),
        (1, 1),
        "a producer offered nothing wasn't surveyed once, with its start and walk: \
         {journal:?}"
    );
    let started = journal
        .iter()
        .rposition(|line| line["event"] == "start" && line["why"] == "producers");
    let walked = journal
        .iter()
        .rposition(|line| line["event"] == "walk" && line["step"] == "producers");
    assert!(
        started.is_some_and(|at| walked > Some(at)),
        "a producers' survey that offered nothing journalled no start and walk after it: \
         {journal:?}"
    );
    // Stamped with its step, as its start is, so sorted by time it still
    // follows its start rather than the next step's lines.
    let [start, walk] = [started, walked].map(|at| at.and_then(|at| journal[at]["at"].as_f64()));
    assert!(
        start.is_some() && walk == start,
        "the walk wasn't stamped with its start's step: {start:?} and {walk:?}"
    );
    // What the walk is journalled for: how long it took, and its read.
    let walk = &journal[walked.unwrap()];
    assert!(
        walk["seconds"].as_f64() >= Some(0.0) && walk["read"].is_u64(),
        "the walk didn't say its seconds and what it read from disk: {walk}"
    );
    assert!(
        home.status()["passing"].is_null(),
        "a producers' survey that offered nothing left its telling: {}",
        home.status()["passing"]
    );
}

/// A producers' pass or a clear journals its start as its survey begins,
/// as a whole survey's does, so a walk a stop cuts short still says a
/// pass began, and nothing after it: no pass, nor the walk a survey that
/// ran to its end and offered nothing journals.
#[test]
fn a_pass_cut_short_in_its_survey_says_it_began_and_nothing_more() {
    for why in ["producers", "clear"] {
        let home = Home::new();
        let (mut guard, due) = if why == "clear" {
            let mut guard = home.guard(home.config("100%", "100%"));
            guard.step(&tick_at(0.0), &CALM).unwrap();
            let scratch = home.cold_scratch("build");
            let state = home.root.join("state");
            disk_guard::clears::ask(&state, scratch.parent().unwrap(), 60.0).unwrap();
            (guard, tick_at(60.0))
        } else {
            producer_heard(&home, &home.root)
        };
        guard.stop_when(Box::new(|| true));
        let stepped = guard.step(&due, &CALM);
        assert_eq!(
            stepped.map_err(|error| error.kind()),
            Err(std::io::ErrorKind::Interrupted),
            "the stop didn't end the {why} survey"
        );
        let journal = home.journal();
        let started = journal
            .iter()
            .rposition(|line| line["event"] == "start" && line["why"] == why);
        assert_eq!(
            started.map(|at| at + 1),
            Some(journal.len()),
            "a {why} pass cut short journalled no start, or something after it: {journal:?}"
        );
        // Told before its survey, so a survey that ends early must end the
        // telling, or the status says it's at work until another pass.
        assert!(
            home.status()["passing"].is_null(),
            "a {why} pass cut short was still told at work: {}",
            home.status()["passing"]
        );
    }
}

/// The ways a producer's survey offers it nothing: its folder a file, or
/// gone, which names no disk to tell a start on. Each with the reason
/// the guard keeps for it.
const UNOFFERED: [(&str, &str); 2] = [
    ("no folder", "its path not a folder"),
    ("gone", "its folder gone"),
];

/// A producer its survey offered nothing keeps what it heard, so it runs
/// on it once its folder is back, an hour on at most, but isn't heard
/// again until an hour on, as after a run, and each hour it stays away
/// rests it an hour more: spending its news, as a run would, lost that
/// run, and hearing it each minute surveyed for nothing each minute the
/// folder stayed away. Why is kept beside the rest, as its survey found
/// it, and follows what becomes of the folder: the log said it once, so
/// a folder gone and then a file went on reading as gone.
#[test]
fn a_producer_offered_nothing_keeps_its_news_and_runs_an_hour_on() {
    for (turn, (way, why)) in UNOFFERED.into_iter().enumerate() {
        let (_, later) = UNOFFERED[1 - turn];
        let home = Home::new();
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let cache = home.root.join("cache");
        fs::create_dir_all(&cache).unwrap();
        let (mut guard, due) = producer_heard(&home, &cache);
        let said = home.memory()["said"]["gc"].clone();
        let before = home.journal().len();
        fs::remove_dir_all(&cache).unwrap();
        if way == "no folder" {
            fs::write(&cache, "not a folder").unwrap();
        }
        let at = |seconds: f64| Tick {
            wall: due.wall + seconds,
            monotonic: due.monotonic + seconds,
            ..tick()
        };
        let runs = || {
            let ran = fs::read_to_string(home.root.join("ran")).unwrap_or_default();
            ran.lines().count()
        };
        guard.step(&due, &CALM).unwrap();
        guard.step(&at(61.0), &CALM).unwrap();
        // A guard started within the hour keeps the rest it finds.
        drop(guard);
        let mut guard = home.guard(heard_config(&home, &cache));
        guard.step(&at(122.0), &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (
                runs(),
                &memory["said"]["gc"],
                memory["unrun"]["gc"].as_f64(),
                memory["unrun_why"]["gc"].as_str()
            ),
            (1, &said, Some(due.wall), Some(why)),
            "a producer whose folder was {way} ran, spent its news, wasn't rested once \
             from its survey or didn't keep why: {memory}"
        );
        // A folder gone names no disk to tell a start on, so nothing of
        // its survey is journalled, where a file's says it was walked.
        let journal = home.journal().split_off(before);
        let told = |event: &str, key: &str| {
            let lines = journal.iter().filter(|line| line["event"] == event);
            lines.filter(|line| line[key] == "producers").count()
        };
        let once = usize::from(way == "no folder");
        assert_eq!(
            (
                told("start", "why"),
                told("walk", "step"),
                told("pass", "why")
            ),
            (once, once, 0),
            "a producer whose folder was {way} journalled other than its one survey: \
             {journal:?}"
        );
        // Still away an hour on, and away the other way, it's rested an
        // hour more from then, for the reason that holds now.
        if way == "no folder" {
            fs::remove_file(&cache).unwrap();
        } else {
            fs::write(&cache, "not a folder").unwrap();
        }
        guard.step(&at(3600.0), &CALM).unwrap();
        guard.step(&at(3661.0), &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (
                runs(),
                memory["unrun"]["gc"].as_f64(),
                memory["unrun_why"]["gc"].as_str()
            ),
            (1, Some(due.wall + 3600.0), Some(later)),
            "a producer whose folder was {way} an hour on ran, wasn't rested an hour more \
             from then, or kept a reason that no longer held: {memory}"
        );
        // Back within that hour, it waits the hour out.
        if way == "gone" {
            fs::remove_file(&cache).unwrap();
        }
        fs::create_dir_all(&cache).unwrap();
        guard.step(&at(3722.0), &CALM).unwrap();
        assert_eq!(runs(), 1, "a producer offered nothing ran within the hour");
        guard.step(&at(7200.0), &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (runs(), &memory["unrun"]["gc"], &memory["unrun_why"]["gc"]),
            (2, &serde_json::Value::Null, &serde_json::Value::Null),
            "a producer whose folder was {way} and came back didn't run on what it heard \
             an hour on, or stayed rested: {memory}"
        );
    }
}

/// A producer run only from a filling band has no window a producers'
/// pass could take it in, planned as healthy upkeep as it is, so its
/// news sets none off: heard, it was surveyed with a start and a pass
/// that judged nothing, each minute at first and then each hour, until
/// the disk filled. What it heard is kept for the whole survey of a
/// filling disk, which reads its news for itself and runs it, with no
/// producers' pass in the same step before it: that one rested it, and
/// said it would be heard an hour on, seconds before it ran.
#[test]
fn a_producer_no_producers_pass_can_take_is_left_to_its_band() {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let marker = home.root.join("ran");
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let gc = Source::Producer {
        command: echo_ran(&marker),
        path: home.root.clone(),
        every: None,
        from: Some(Band::Filling),
        watch: vec![stamp.clone()],
        leaves_files: false,
        timeout: Span(std::time::Duration::from_secs(10)),
    };
    let with_gc = |mut config: Config| {
        config.sources.insert("gc".to_owned(), gc.clone());
        config
    };
    let runs = || fs::read_to_string(&marker).map_or(0, |text| text.lines().count());
    let start = wall().floor();
    let at = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let nearly_full = || {
        let mut full = home.config("100%", "100%");
        full.bands.nearly_full = disk_guard::units::Size::Percent(100.0);
        home.guard(with_gc(full))
    };
    // Run once on a nearly full disk, so its news is what it watches
    // saying something new since.
    let mut guard = nearly_full();
    guard.step(&at(0.0), &CALM).unwrap();
    assert_eq!(runs(), 1, "a nearly full disk's pass didn't run it");
    drop(guard);
    let said = home.memory()["said"]["gc"].clone();
    let before = home.journal().len();
    fs::write(&stamp, "a version").unwrap();
    let mut guard = home.guard(with_gc(home.config("0%", "0%")));
    // Its starts and its pass lines, since one that judges nothing still
    // journals both.
    let produced = || {
        let journal = home.journal().split_off(before);
        let lines = journal.iter().filter(|line| line["why"] == "producers");
        lines.count()
    };
    // The second step and the one an hour on are those that surveyed it
    // again.
    for seconds in [3700.0, 3761.0, 7360.0] {
        guard.step(&at(seconds), &CALM).unwrap();
    }
    let memory = home.memory();
    assert_eq!(
        (
            runs(),
            produced(),
            &memory["said"]["gc"],
            &memory["unrun"]["gc"]
        ),
        (1, 0, &said, &serde_json::Value::Null),
        "a producer no producers' pass can take ran on a healthy disk, was surveyed for \
         one, spent its news or was rested: {memory}"
    );
    // With its news fresh and no rest standing, the step that fills the
    // disk runs it once, by its whole survey's pass alone.
    drop(guard);
    let mut guard = nearly_full();
    guard.step(&at(7400.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(), produced(), &memory["unrun"]["gc"]),
        (2, 0, &serde_json::Value::Null),
        "a nearly full disk's pass didn't run it on what it heard, or a producers' pass \
         came first and rested it: {memory}"
    );
}

/// A producer a cut pass left untried isn't rested, as it may well run
/// the next minute, where a rest would hold it off an hour. The stop is
/// this thread's alone, raised as the producers' survey asks, and a test
/// home reads no processes, so the pass is the first to see it.
#[cfg(target_os = "linux")]
#[test]
fn a_producer_a_cut_pass_left_untried_is_heard_again_a_minute_on() {
    std::thread::spawn(|| {
        let home = Home::new();
        let (mut guard, due) = producer_heard(&home, &home.root);
        let before = home.journal().len();
        let ran = home.root.join("ran");
        let runs = || fs::read_to_string(&ran).map_or(0, |text| text.lines().count());
        let mut taken = disk_guard::serve::stopping(&[libc::SIGTERM]).unwrap();
        // SAFETY: raise sends to this thread, which blocks the signal, so
        // it waits until it's taken back below.
        guard.stop_when(Box::new(|| unsafe { libc::raise(libc::SIGTERM) } != 0));
        // The stop may end the step's later passes too, so only what the
        // producers' pass left is read.
        let _ = guard.step(&due, &CALM);
        guard.stop_when(Box::new(|| false));
        assert!(
            taken(std::time::Duration::ZERO),
            "no stop waited for the pass to see"
        );
        let journal = home.journal().split_off(before);
        let pass = journal
            .iter()
            .find(|line| line["event"] == "pass" && line["why"] == "producers");
        assert!(
            runs() == 1 && pass.is_some_and(|pass| pass["end"] == "stopped"),
            "the producers' pass ran it or wasn't cut: {journal:?}"
        );
        let next = Tick {
            wall: due.wall + 61.0,
            monotonic: due.monotonic + 61.0,
            ..tick()
        };
        guard.step(&next, &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (runs(), &memory["unrun"]["gc"]),
            (2, &serde_json::Value::Null),
            "a producer a cut pass left untried was rested rather than run a minute on: \
             {memory}"
        );
    })
    .join()
    .unwrap();
}

/// The walks outside passes, each journaled with what it read from disk.
pub(crate) fn walks(home: &Home, step: &str) -> Vec<serde_json::Value> {
    home.journal()
        .into_iter()
        .filter(|line| line["event"] == "walk" && line["step"] == step)
        .collect()
}

#[test]
fn a_measure_of_what_holds_the_disks_journals_what_it_read() {
    // On 25 November a guard read 9.2 GB in the eleven minutes after its
    // start, and nothing said whether that was its survey or this.
    let home = Home::new();
    home.cold_scratch("build");
    let mut guard = home.guard(home.config("100%", "100%"));
    let mut waited = Waited::pausing(std::time::Duration::from_millis(50));
    let mut at = 0.0;
    let mut walls = Vec::new();
    while walks(&home, "holders").is_empty() {
        let tick = tick_at(at);
        walls.push(tick.wall);
        guard.step(&tick, &CALM).unwrap();
        at += 5.0;
        // Its thread is joined at the next step that finds it done.
        waited.pauses(|| "the measure to be journaled".to_owned());
    }
    let walked = walks(&home, "holders");
    assert_eq!(
        walked.len(),
        1,
        "the measure wasn't journaled once: {walked:?}"
    );
    assert!(walked[0]["seconds"].as_f64() >= Some(0.0), "{walked:?}");
    // Stamped when it began, so it sorts beside what it ran with, not
    // at the later step that found it done.
    assert!(walls.len() > 1, "no later step joined the measure");
    assert_eq!(
        walked[0]["at"].as_f64(),
        walls.first().copied(),
        "the measure wasn't stamped when it began: {walked:?}"
    );
    assert_eq!(
        walked[0]["spared"].as_u64(),
        Some(0),
        "a guard's first measure didn't say it spared no place: {walked:?}"
    );
    if cfg!(target_os = "linux") {
        assert!(
            walked[0]["read"].is_u64(),
            "it didn't say what it read: {walked:?}"
        );
    }
}

#[test]
fn a_guard_started_again_measures_what_holds_the_disks_only_when_one_is_due() {
    // On 3 December each switch's restart measured anew, reading 24 to 34
    // GB over 12 to 30 minutes with the person at the desk.
    let home = Home::new();
    let config = home.config("100%", "100%");
    let (mut at, began) = measured_by_a_first_guard(&home, &config);
    let mut guard = home.guard(config);
    for _ in 0..5 {
        guard.step(&tick_at(at), &CALM).unwrap();
        at += 5.0;
    }
    // A measure begun is kept as it starts, so this reads one that began
    // whether or not it has finished.
    assert_eq!(
        home.memory()["holders_measured"]["at"],
        began,
        "a guard started a minute after a measure measured again"
    );
}

#[test]
fn a_guard_started_again_with_a_source_added_measures_at_once_with_no_hours() {
    // A source a switch adds shows unsized until a measure reaches it,
    // which the measure kept would otherwise hold off for half an hour to
    // six hours.
    let home = Home::new();
    let config = home.config("100%", "100%");
    let (at, began) = measured_by_a_first_guard(&home, &config);
    let mut added = config.clone();
    let trash = added.sources["trash"].clone();
    added.sources.insert("trash-again".to_owned(), trash);
    let mut guard = home.guard(added);
    guard.step(&tick_at(at), &CALM).unwrap();
    assert_ne!(
        home.memory()["holders_measured"]["at"],
        began,
        "a guard started with a source the last measure didn't size waited to measure"
    );
}

#[test]
fn a_guard_started_again_with_a_source_gone_waits_to_measure() {
    // A source gone leaves nothing unsized, and measuring for it would read
    // 24 to 34 GB for nothing.
    let home = Home::new();
    let config = home.config("100%", "100%");
    let (at, began) = measured_by_a_first_guard(&home, &config);
    let mut fewer = config.clone();
    fewer.sources.remove("trash");
    let mut guard = home.guard(fewer);
    guard.step(&tick_at(at), &CALM).unwrap();
    assert_eq!(
        home.memory()["holders_measured"]["at"],
        began,
        "a guard started with a source fewer measured again"
    );
}

/// Has a first guard on `config` step until a measure of what holds the
/// disks has finished and been saved, and answers the step's clock after
/// it and when that measure began.
fn measured_by_a_first_guard(home: &Home, config: &Config) -> (f64, serde_json::Value) {
    // A scratch gives the measure a folder to size.
    home.cold_scratch("build");
    let mut waited = Waited::pausing(std::time::Duration::from_millis(50));
    let mut at = 0.0;
    let finished = |home: &Home| home.memory()["holders_measured"]["took"].as_f64() > Some(0.0);
    let mut guard = home.guard(config.clone());
    // The memory reads only once a step has saved it, which the first does.
    while !(at > 0.0 && finished(home)) {
        guard.step(&tick_at(at), &CALM).unwrap();
        at += 5.0;
        waited.pauses(|| "the first guard to finish a measure".to_owned());
    }
    let began = home.memory()["holders_measured"]["at"].clone();
    assert!(began.is_f64(), "the measure wasn't kept");
    (at, began)
}

#[test]
fn a_measure_the_last_guard_did_not_finish_is_taken_again_at_once_with_no_hours() {
    // Stopped while measuring, it kept a measure that took no time yet,
    // which would otherwise read as finished and hold the next for hours.
    let home = Home::new();
    home.cold_scratch("build");
    let unfinished = wall() - 60.0;
    let config = home.config("100%", "100%");
    // Of the sources this guard names, so only its being unfinished is due.
    let memory = disk_guard::state::Memory {
        holders_measured: Some(disk_guard::holders::LastMeasure {
            at: unfinished,
            used: std::collections::BTreeMap::new(),
            took: 0.0,
            sources: Some(config.sources.keys().cloned().collect()),
            asked: false,
        }),
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
    let mut guard = home.guard(config);
    guard.step(&tick_at(0.0), &CALM).unwrap();
    let began = home.memory()["holders_measured"]["at"].as_f64();
    assert!(
        began > Some(unfinished),
        "an unfinished measure held the next: began {began:?}"
    );
}

/// Senses a disk and memory stalling half the time, as a machine building
/// all day does.
fn busy() -> Senses {
    let stalling = disk_guard::moments::Stall {
        some: 50.0,
        full: 5.0,
        full_minute: 5.0,
    };
    Senses {
        pressure: Pressure {
            io: stalling,
            memory: stalling,
            ..CALM.pressure
        },
        ..CALM
    }
}

/// A machine's pressure files, stalling as `busy` says, so whatever reads
/// them rather than the senses finds the machine busy too.
fn stalling(home: &Home) {
    let pressure = home.root.join("proc/pressure");
    fs::create_dir_all(&pressure).unwrap();
    for resource in ["io", "memory"] {
        fs::write(
            pressure.join(resource),
            "some avg10=50.00 avg60=50.00 avg300=50.00 total=0\n\
             full avg10=5.00 avg60=5.00 avg300=5.00 total=0\n",
        )
        .unwrap();
    }
}

#[test]
fn routine_upkeep_takes_what_is_due_however_busy_the_machine() {
    // A workstation that's always busy would never be tidied if upkeep
    // waited for calm, so it paces its deletes instead.
    let home = Home::new();
    let old = home.trashed("old.txt", "2001-09-09T01:46:40");
    let older = home.trashed("older.txt", "2001-09-08T01:46:40");
    stalling(&home);
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &busy()).unwrap();
    assert!(!old.exists() && !older.exists());
    let outcomes: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["event"] == "action")
        .map(|line| line["outcome"].clone())
        .collect();
    assert_eq!(outcomes, ["reclaimed", "reclaimed"]);
}

/// The scheduling policy a producer ran under in one step of a guard
/// whose filling and nearly full bands start at `filling` and `nearly_full`.
fn producer_policy(filling: &str, nearly_full: f64) -> String {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let marker = home.root.join("policy");
    let mut config = home.config(filling, "100%");
    config.bands.nearly_full = Size::Percent(nearly_full);
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: vec![
                "/bin/sh".to_owned(),
                "-c".to_owned(),
                format!("cut -d' ' -f41 /proc/$$/stat > {}", marker.display()),
            ],
            path: home.root.clone(),
            every: Some(Span(std::time::Duration::from_secs(60))),
            from: Some(Band::NearlyFull),
            watch: Vec::new(),
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    home.guard(config).step(&tick(), &CALM).unwrap();
    fs::read_to_string(&marker).unwrap().trim().to_owned()
}

#[test]
fn a_command_runs_at_idle_priority_unless_the_disk_is_nearly_full() {
    assert_eq!(
        producer_policy("0%", 0.0),
        libc::SCHED_IDLE.to_string(),
        "upkeep"
    );
    assert_eq!(
        producer_policy("100%", 100.0),
        crate::commands::guards_policy().to_string(),
        "nearly full"
    );
}

#[test]
fn a_pass_on_a_nearly_full_disk_never_gives_way() {
    let home = Home::new();
    let old = home.trashed("old.txt", "2001-09-09T01:46:40");
    let busy = home.root.join("proc/pressure");
    fs::create_dir_all(&busy).unwrap();
    fs::write(
        busy.join("memory"),
        "some avg10=90.00 avg60=0.00 avg300=0.00 total=0\n",
    )
    .unwrap();
    let mut config = home.config("100%", "100%");
    config.bands.nearly_full = Size::Percent(100.0);
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    assert!(!old.exists());
    let pass = home
        .journal()
        .into_iter()
        .find(|line| line["event"] == "pass")
        .unwrap();
    assert_eq!(pass["band"], "nearly-full");
}

pub(crate) fn tick_at(monotonic: f64) -> Tick {
    Tick {
        monotonic,
        ..tick()
    }
}

#[test]
fn a_pass_that_falls_short_rests_before_the_next_and_longer_each_time() {
    let home = Home::new();
    home.cold_scratch("run-1");
    // Kept every time, since process 300 can't be judged.
    home.hidden(300, 77);
    // Nearly full; no writers' hold is ever marked here. The second pass
    // comes more than the band's five-minute longest rest after the first
    // rest ends, so it doesn't follow it in a row and doubles the rest
    // rather than resting until what was offered ripens.
    let mut guard = home.guard(held_by(&home, &home.root.join("never-held"), "100%"));
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 3605.0, 3655.0, 4000.0, 4030.0, 4110.0, 4140.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(seen, [1, 1, 1, 2, 2, 2, 3], "a minute's rest, then two");
}

#[test]
fn a_filling_disk_whose_passes_twice_running_leave_nothing_to_ripen_rests_six_hours() {
    // On 25 November a reach pass freed 0 B and found nothing left, and
    // the next came 17 minutes on and read 15 GB of the disk's metadata
    // in 24 minutes, while evaluations and pushes needed it. The first
    // such pass still rests only a minute: the machine's guard expiring
    // generations leaves garbage only its next pass can take. With nothing
    // offered to grow idle into the band's reach, only six hours end the
    // second's rest, as upkeep's on a healthy disk.
    let home = Home::new();
    rests_six_hours_once_left_with_nothing_twice(&home, home.config("100%", "100%"), "filling");
}

#[test]
fn a_nearly_full_disk_whose_passes_twice_running_leave_nothing_to_ripen_rests_six_hours() {
    // On 3 December a nearly full disk, resting at most five minutes after
    // each pass that found nothing left, surveyed ten times in six hours,
    // reading 104 GB, while it still had 148 GiB free.
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.bands.nearly_full = Size::Percent(100.0);
    rests_six_hours_once_left_with_nothing_twice(&home, config, "nearly-full");
}

#[test]
fn a_disk_left_with_nothing_while_the_store_is_listed_again_gets_five_passes_uncounted() {
    // On 7 December the system daemon's collect expired generations its
    // listing still called alive, and the account's next pass came before
    // another listing was kept: twice left with nothing, the disk rested
    // six hours with that garbage unlisted. Told the store is listed
    // again, a pass that ran out doesn't count as leaving nothing, and
    // the disk looks again as after any pass that fell short, though only
    // for five passes in a row: a listing that can't begin for hours, or
    // an account keeping one asked for, would have it surveyed without end.
    let home = Home::new();
    let seen = told_at(&home, &ROW.map(|at| (at, RELISTING)));
    assert_eq!(
        (seen, rests(&home)),
        (
            stepped(1..=6, 0).chain([(7, 1)]).collect(),
            vec![(21_600.0, false)]
        ),
        "a disk whose store was listed again rested as one left with nothing twice, or \
         never did once five passes in a row had gone uncounted"
    );
}

/// When a row of seven passes is stepped: each well past the rest before
/// it, of 1, 2, 4, 8 and 15 minutes, then 15 again once a pass counts,
/// and the last within 15 of that one's end.
const ROW: [f64; 7] = [3600.0, 4000.0, 4600.0, 5200.0, 6000.0, 7000.0, 8000.0];

/// What [`told_at`] returns for steps that each added a pass, `passes`
/// counting them, with `rests` emptied rests journalled throughout.
fn stepped(
    passes: std::ops::RangeInclusive<usize>,
    rests: usize,
) -> impl Iterator<Item = (usize, usize)> {
    passes.map(move |passes| (passes, rests))
}

#[test]
fn a_disk_emptied_while_its_store_is_listed_again_gets_five_more_once_emptied_with_none_asked() {
    // A row begun again at every emptied rest would give an ask that
    // stands seven surveys a rest where it had one, for as long as any
    // account kept a listing asked for: on 3 December ten in six hours
    // read 104 GB. So a disk emptied while told of a listing gets one
    // pass a rest, at each rest the ask stands through, and its five
    // again only once a rest's first pass, told of none, has emptied
    // it again.
    let home = Home::new();
    // Each 200 s past the six hours before it.
    let after = [
        (29_800.0, RELISTING),
        (51_600.0, RELISTING),
        (73_400.0, "exhausted"),
    ];
    // And each a hundred seconds past the 15 minutes' rest before it.
    let again = (0_u8..7).map(|step| (95_200.0 + 1000.0 * f64::from(step), RELISTING));
    let row = ROW.map(|at| (at, RELISTING));
    let steps = row.into_iter().chain(after).chain(again);
    let seen = told_at(&home, &steps.collect::<Vec<_>>());
    let rested = [(7, 1), (8, 2), (9, 3), (10, 4)].into_iter();
    assert_eq!(
        seen[6..],
        rested
            .chain(stepped(11..=16, 4))
            .chain([(17, 5)])
            .collect::<Vec<_>>(),
        "a disk emptied while told its store was listed again got more than a pass a \
         rest while the ask stood, or not its five once a pass told of none emptied it"
    );
}

#[test]
fn an_ask_let_go_as_the_row_ends_buys_no_five_at_the_next_rest() {
    // The pass that empties the disk ends the row, and only it need be
    // told of no listing. Were that to begin the row again, an ask let
    // go by the seventh pass, as one is by itself once its listing has
    // rested, would get seven surveys a rest for good, where one that
    // stands gets one.
    let home = Home::new();
    let mut row = ROW.map(|at| (at, RELISTING));
    row[6].1 = "exhausted";
    // 200 s past the six hours.
    let after = [(29_800.0, RELISTING)];
    let seen = told_at(&home, &row.into_iter().chain(after).collect::<Vec<_>>());
    assert_eq!(
        seen[6..],
        [(7, 1), (8, 2)],
        "a disk emptied by a pass told of no listing, five having gone uncounted since \
         its last emptied rest, got them again at its next"
    );
}

#[test]
fn a_pass_that_waited_out_of_an_emptied_rest_begins_no_row_again() {
    // Only a pass that empties the disk again shows a rest no listing
    // was met in. Were one that waited, told of none, to begin the row
    // again, a disk on one pass a rest would get seven whenever the
    // system daemon's deletes rested at its rest's end.
    let home = Home::new();
    let row = ROW.map(|at| (at, RELISTING));
    // The first 200 s past the six hours, each of the others a hundred
    // past the 15 minutes' rest before it.
    let after = [
        (29_800.0, "waiting"),
        (30_800.0, RELISTING),
        (31_800.0, RELISTING),
    ];
    let seen = told_at(&home, &row.into_iter().chain(after).collect::<Vec<_>>());
    assert_eq!(
        (&seen[7..], ends(&home)[7].as_str()),
        (&[(8, 1), (9, 1), (10, 2)][..], "waiting"),
        "a pass that waited out of an emptied rest began the five again, so the two \
         after it went uncounted, or the pass meant to wait ended otherwise"
    );
}

#[test]
fn a_disk_just_out_of_six_hours_rest_gets_its_five_passes_while_the_store_is_listed_again() {
    // The passes that go uncounted were first told by the length of the
    // disk's last rest, which a disk just out of a six-hour rest had
    // already spent: the one pass it got, told the store was listed
    // again, rested it six hours more with that garbage unlisted.
    let home = Home::new();
    // The second a hundred seconds past the first's minute of rest.
    let emptying = [(3600.0, "exhausted"), (3760.0, "exhausted")];
    // The first 140 s past the six hours, and each a hundred past the
    // 15 minutes' rest before it, for a loaded builder's step.
    let after = [
        25_500.0, 26_500.0, 27_500.0, 28_500.0, 29_500.0, 30_500.0, 31_500.0,
    ];
    let steps = emptying.into_iter().chain(after.map(|at| (at, RELISTING)));
    let seen = told_at(&home, &steps.collect::<Vec<_>>());
    let rested = [(1, 0)].into_iter().chain(stepped(2..=8, 1));
    assert_eq!(
        seen,
        rested.chain([(9, 2)]).collect::<Vec<_>>(),
        "a disk just out of a six-hour rest, told its store was listed again, rested six \
         more within five passes, or never did once five had gone uncounted"
    );
}

#[test]
fn a_disk_whose_passes_waited_gets_its_five_passes_while_the_store_is_listed_again() {
    // Nor had a disk whose rests had doubled to the longest for another
    // reason any left: five passes that waited on the system daemon's
    // resting deletes, then two told the store was listed again, and the
    // disk rested six hours.
    let home = Home::new();
    let waiting = ROW.map(|at| (at, "waiting"));
    // Each a hundred seconds past the 15 minutes' rest before it.
    let relisting = (0_u8..7).map(|step| (7000.0 + 1000.0 * f64::from(step), RELISTING));
    let steps = waiting[..5].iter().copied().chain(relisting);
    let seen = told_at(&home, &steps.collect::<Vec<_>>());
    assert_eq!(
        ends(&home)[..5],
        ["waiting"; 5],
        "the passes meant to wait ended otherwise, so no rest doubled to its longest"
    );
    assert_eq!(
        seen,
        stepped(1..=11, 0).chain([(12, 1)]).collect::<Vec<_>>(),
        "a disk whose passes had waited a quarter hour rested six hours within five \
         passes told its store was listed again, or never did once five had gone uncounted"
    );
}

#[test]
fn a_pass_between_those_a_listing_spares_buys_no_survey_and_begins_no_row_again() {
    // Were a pass that fell short with no listing told to begin the
    // row again, answers that alternate would keep a disk surveyed
    // every quarter hour without end; were one that waited counted in
    // the row, a disk waiting on the system daemon's deletes would
    // spend its five. One that ran out told of none does spend one,
    // though: it rests the disk as a spared pass does, the pass before
    // it having been spared, so a listing that ends between each two
    // passes, or an ask let go and given again, got eleven surveys in
    // a row where an ask that stands gets seven.
    let waited = [
        "waiting", RELISTING, "waiting", RELISTING, "waiting", RELISTING, RELISTING, "waiting",
        RELISTING, RELISTING, RELISTING,
    ];
    let mut ran_out = [RELISTING; 7];
    for word in ran_out.iter_mut().skip(1).step_by(2) {
        *word = "exhausted";
    }
    for words in [&waited[..], &ran_out[..]] {
        let home = Home::new();
        // Each a hundred seconds or more past the rest before it.
        let times = (0_u8..).map(|step| 3600.0 + 1000.0 * f64::from(step));
        let steps = times.zip(words.iter().copied()).collect::<Vec<_>>();
        let seen = told_at(&home, &steps);
        let waits = |ends: &[&str]| ends.iter().filter(|end| **end == "waiting").count();
        let journalled = ends(&home);
        let journalled = journalled.iter().map(String::as_str).collect::<Vec<_>>();
        let last = words.len();
        assert_eq!(
            (seen, waits(&journalled)),
            (
                stepped(1..=last - 1, 0).chain([(last, 1)]).collect(),
                waits(words)
            ),
            "told {words:?}, a pass that waited was counted among the five a listing \
             spares, one that ran out told of none wasn't, or either began them again, \
             so the disk never rested, or one meant to wait ended otherwise"
        );
    }
}

/// How each pass `home`'s guard journalled ended, oldest first.
fn ends(home: &Home) -> Vec<String> {
    let journal = home.journal();
    let passes = journal.iter().filter(|line| line["event"] == "pass");
    passes
        .map(|line| line["end"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_pass_that_ran_out_uncounted_says_the_store_is_listed_again_and_not_that_nothing_is_left() {
    // Through the five passes a listing spares, the journal said each
    // had ended `exhausted` and the status that the disk had cleared all
    // it may, with nothing to say why it was looked at again a minute on.
    let spared = Home::new();
    let walk = ROW.map(|at| (at, RELISTING));
    told_at(&spared, &walk[..5]);
    let counted = Home::new();
    told_at(&counted, &walk[..6]);
    let says = |home: &Home| home.status()["filesystems"][0]["exhausted"].clone();
    let mut expected = vec![RELISTING.to_owned(); 5];
    expected.push("exhausted".into());
    assert_eq!(
        (ends(&counted), says(&spared), says(&counted)),
        (expected, false.into(), true.into()),
        "a pass that ran out uncounted was journalled or told as leaving nothing, or the \
         sixth, which counts, wasn't"
    );
}

/// Steps a user daemon's guard on `home`'s filling disk, nothing on it to
/// clear, at each time, its system daemon's collect ending then as the
/// word beside the time says, and returns after each step how many passes
/// the journal holds and how many emptied rests.
fn told_at(home: &Home, steps: &[(f64, &'static str)]) -> Vec<(usize, usize)> {
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let sockets = socket_dir();
    let system = Some(sockets.path().join("system.socket"));
    let ended = Saying::new("reached".into());
    let _heard = fake_system_saying(system.as_deref().unwrap(), true, &ended);
    let places = Places {
        system,
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    let seen = steps.iter().map(|&(at, word)| {
        *ended.lock().unwrap() = word;
        guard.step(&tick_at(at), &CALM).unwrap();
        let journal = home.journal();
        let passes = journal.iter().filter(|line| line["event"] == "pass");
        (passes.count(), rests(home).len())
    });
    seen.collect()
}

/// Steps a guard on `home` with `config`, whose disk reads in `band` with
/// nothing to clear, and asserts it rests a minute after the first pass
/// and six hours after the second, saying so in its journal.
fn rests_six_hours_once_left_with_nothing_twice(home: &Home, config: Config, band: &str) {
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(config);
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 3670.0, 7280.0, 25_260.0, 25_280.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
        assert_eq!(
            home.status()["filesystems"][0]["exhausted"],
            true,
            "a resting disk didn't say it has cleared all it may at {at} s"
        );
    }
    assert_eq!(
        seen,
        [1, 2, 2, 2, 3],
        "a {band} disk rested other than a minute, then six hours once left with nothing twice"
    );
    assert_eq!(
        rests(home),
        [(21_600.0, false), (21_600.0, false)],
        "the journal didn't say each emptied rest was six hours for want of anything ripe"
    );
    assert!(
        home.journal()
            .iter()
            .filter(|line| line["event"] == "rest")
            .all(|line| line["band"] == band),
        "an emptied disk's rest didn't say the band it rests in"
    );
}

/// Each emptied disk's rest `home`'s guard journalled, as how long it
/// was and whether it waited for what ripens.
fn rests(home: &Home) -> Vec<(f64, bool)> {
    home.journal()
        .iter()
        .filter(|line| line["event"] == "rest")
        .map(|line| {
            (
                line["seconds"]
                    .as_f64()
                    .expect("a rest's line had no seconds"),
                line["ripens"]
                    .as_bool()
                    .expect("a rest's line didn't say if it ripens"),
            )
        })
        .collect()
}

/// A scratch entry last written `hours` before the wall clock's `begun`,
/// which a filling disk's band takes once it's a day idle, known from an
/// earlier survey to hold a gigabyte: the guard counts the blocks a file
/// holds, and a test writes none of that size. The steps after it are
/// dated from `begun` too, so however slow the runner, it has idled as
/// long as each says.
fn scratch_idle_for(home: &Home, name: &str, hours: f64, begun: f64) -> PathBuf {
    let entry = home.root.join("scratch").join(name);
    fs::create_dir_all(&entry).unwrap();
    fs::write(entry.join("out"), "x".repeat(8192)).unwrap();
    // On a whole second, as touch dates it.
    let written = (begun - hours * 3600.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a time in seconds since the epoch, floored, fits an i64"
    )]
    let written = written as i64;
    touch(&entry.join("out"), written);
    touch(&entry, written);
    // Past the time a stamp must settle for, so the survey reads the size
    // kept for it rather than walking it.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let path = fs::canonicalize(&entry).unwrap();
    let kept = serde_json::json!({
        "version": disk_guard::sizes::VERSION,
        "sizes": [{
            "path": path,
            "stamp": disk_guard::sizes::stamp(&path),
            "size": 1_u64 << 30,
            "walked": wall(),
        }],
    });
    let state = home.root.join("state");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join(disk_guard::sizes::FILE), kept.to_string()).unwrap();
    entry
}

#[test]
fn a_filling_disk_left_with_nothing_rests_until_what_it_was_offered_ripens() {
    // On 1 December seven surveys an hour apart on a filling disk read 9.3
    // to 13.5 GB apiece and freed 0.2 to 1.75 GB, as what the band takes
    // ripens by idle time alone. Scratch 22 hours idle ripens in two.
    let home = Home::new();
    let begun = wall().floor();
    let entry = scratch_idle_for(&home, "run-22h", 22.0, begun);
    // Two hours from the first pass is 10,800 s, less what the second's
    // 70 s brought, so the disk rests through 10,000 s and passes by
    // 10,900 s, when the scratch is past its day.
    let mut guard = home.guard(home.config("100%", "100%"));
    let mut seen = Vec::new();
    let mut kept = None;
    for (step, at) in [3600.0, 3670.0, 10_000.0, 10_900.0].into_iter().enumerate() {
        assert!(entry.exists(), "scratch went before its window, by {at} s");
        guard.step(&dated(begun, at), &CALM).unwrap();
        seen.push(passes(&home));
        // Once the second pass rests the disk, and before the pass that
        // takes the scratch ends the rest.
        if step == 1 {
            kept = home.memory()["emptied_for"]
                .as_object()
                .and_then(|lengths| lengths.values().next().and_then(serde_json::Value::as_f64));
        }
    }
    assert_eq!(
        seen,
        [1, 2, 2, 3],
        "an emptied filling disk rested other than until its scratch ripened"
    );
    assert!(!entry.exists(), "the ripened scratch was left");
    // The pass that took the scratch may rest the disk again, for want of
    // anything else, so only the first rest is the scratch's.
    let rested = rests(&home);
    assert!(
        matches!(rested.first(), Some(&(seconds, true)) if (7000.0..=7200.0).contains(&seconds)),
        "the journal didn't say the disk rested about two hours for its scratch: {rested:?}"
    );
    assert_eq!(
        kept,
        rested.first().map(|&(seconds, _)| seconds),
        "the guard kept other than the rest's own length for a restart"
    );
}

/// How many passes `home`'s guard has journalled.
fn passes(home: &Home) -> usize {
    home.journal()
        .iter()
        .filter(|line| line["event"] == "pass")
        .count()
}

/// A step `monotonic` seconds on, the wall clock as far past `begun` less
/// the hour a guard's first step is dated at.
fn dated(begun: f64, monotonic: f64) -> Tick {
    Tick {
        wall: begun + monotonic - 3600.0,
        monotonic,
        ..tick()
    }
}

/// The passes a guard on a filling disk with `entry` alone in its scratch
/// has journalled after each of `steps`, on the monotonic clock, dated
/// from `begun`.
fn passes_after(home: &Home, begun: f64, steps: &[f64]) -> Vec<usize> {
    let mut guard = home.guard(home.config("100%", "100%"));
    steps
        .iter()
        .map(|&at| {
            guard.step(&dated(begun, at), &CALM).unwrap();
            passes(home)
        })
        .collect()
}

#[test]
fn an_emptied_disk_whose_offers_ripen_past_six_hours_rests_six() {
    // Scratch written just now ripens in a day, yet what neither ripening
    // nor an owner's end tells of waits no longer than upkeep would.
    let home = Home::new();
    let begun = wall().floor();
    scratch_idle_for(&home, "run-new", 0.0, begun);
    // Six hours from the second pass at 3,670 s is 25,270 s.
    let seen = passes_after(&home, begun, &[3600.0, 3670.0, 25_200.0, 25_300.0]);
    assert_eq!(
        seen,
        [1, 2, 2, 3],
        "an emptied disk rested other than six hours for what ripens in a day"
    );
}

#[test]
fn an_emptied_disk_whose_offers_ripen_within_a_minute_rests_one() {
    // Scratch 80 s short of a day at the first pass is ten short at the
    // second, 70 s on, and ripens at once, but a survey reads gigabytes,
    // so the disk rests the first rest's minute at least.
    let home = Home::new();
    let begun = wall().floor();
    scratch_idle_for(&home, "run-near", 24.0 - 80.0 / 3600.0, begun);
    let seen = passes_after(&home, begun, &[3600.0, 3670.0, 3700.0, 3740.0]);
    assert_eq!(
        seen,
        [1, 2, 2, 3],
        "an emptied disk rested other than a minute for what ripens in seconds"
    );
}

/// A filling disk's config whose trees' builds an owner holds.
fn owned_trees_filling(home: &Home) -> Config {
    let mut config = owned_trees(home);
    config.bands.filling = Size::Percent(100.0);
    config.bands.target = Size::Percent(100.0);
    config
}

#[test]
fn builds_an_owner_left_end_an_emptied_disk_s_rest() {
    // An owner ending spends its builds at once, which no ripening tells.
    // The second pass lands fifteen minutes on, past the spacing any
    // survey under 75 seconds asks, yet soon enough after the first's rest
    // to be a pass in a row, which empties the disk. The wake comes an
    // hour into the six it then rests for want of anything ripe, past the
    // spacing any survey under five minutes asks. So this home's survey
    // takes far longer than it does before its length decides anything.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let begun = wall();
    let emptied = 3600.0 + 900.0;
    let mut guard = home.guard(owned_trees_filling(&home));
    guard.step(&dated(begun, 3600.0), &CALM).unwrap();
    guard.step(&dated(begun, emptied), &CALM).unwrap();
    assert_eq!(passes(&home), 2, "the disk wasn't passed over twice");
    assert!(built.exists(), "a held tree's build went");
    // The first pass alone has the status say exhausted, so only the
    // emptied rest's own line tells that the second rests past the wake,
    // and not the ordinary minutes an owner's end needn't wake.
    let rested = rests(&home);
    assert!(
        matches!(rested.as_slice(), [(seconds, _)] if *seconds > 3600.0),
        "the second pass didn't rest the disk past the wake as emptied: {rested:?}"
    );
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&dated(begun, emptied + 3600.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a build whose holder ended waited out an emptied disk's rest"
    );
}

#[test]
fn builds_an_owner_left_go_from_an_emptied_disk_within_the_spacing_walking_only_their_tree() {
    // Owners end every few minutes on a busy machine, and a survey of
    // every source reads gigabytes, so an owner's end walks only its tree,
    // and needn't wait out the spacing after the last whole walk.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let begun = wall();
    let at = move |wall: f64, monotonic: f64| Tick {
        wall: begun + wall,
        monotonic,
        ..tick()
    };
    {
        let mut first = home.guard(owned_trees_filling(&home));
        first.step(&at(0.0, 3600.0), &CALM).unwrap();
        first.step(&at(70.0, 3670.0), &CALM).unwrap();
    }
    // A walk of an hour, as on a loaded disk, spaces the next three hours.
    let mut kept = home.memory();
    kept["surveyed"] = serde_json::json!([begun + 70.0, 3600.0]);
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let mut next = home.guard(owned_trees_filling(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a build whose holder ended waited out the spacing"
    );
    let passed = home
        .journal()
        .into_iter()
        .rfind(|line| line["event"] == "pass")
        .unwrap();
    assert_eq!(passed["why"], "ended", "{passed}");
    assert_eq!(
        home.memory()["surveyed"],
        serde_json::json!([begun + 70.0, 3600.0]),
        "an owner's end walked every source"
    );
}

#[test]
fn builds_an_owner_left_end_an_emptied_disk_s_rest_when_its_last_survey_is_dated_ahead() {
    // A clock set back leaves the last survey in the future, which spaces
    // nothing, as it doesn't for the passes due either.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let begun = wall();
    let at = move |wall: f64, monotonic: f64| Tick {
        wall: begun + wall,
        monotonic,
        ..tick()
    };
    {
        let mut first = home.guard(owned_trees_filling(&home));
        first.step(&at(0.0, 3600.0), &CALM).unwrap();
        first.step(&at(70.0, 3670.0), &CALM).unwrap();
    }
    let mut kept = home.memory();
    kept["surveyed"] = serde_json::json!([begun + 86_400.0, 3600.0]);
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let mut next = home.guard(owned_trees_filling(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a survey dated a day ahead kept an emptied disk resting past its owner's end"
    );
}

/// Has a first guard pass twice on a filling disk with nothing to clear,
/// so the disk is emptied and its hour's rest kept, as the restart tests
/// all start. Answers when the clock began and the clock those passes
/// stepped on, which takes seconds from that start and a monotonic time,
/// for the guard after the restart to step on.
fn emptied_by_a_first_guard(home: &Home) -> (f64, impl Fn(f64, f64) -> Tick) {
    emptied_in_a_band_by_a_first_guard(home, filling)
}

/// A config whose disk reads filling.
fn filling(home: &Home) -> Config {
    home.config("100%", "100%")
}

/// A config whose disk reads nearly full.
pub(crate) fn nearly_full(home: &Home) -> Config {
    let mut config = home.config("100%", "100%");
    config.bands.nearly_full = Size::Percent(100.0);
    config
}

/// As [`emptied_by_a_first_guard`], on a disk `config` puts in its band.
fn emptied_in_a_band_by_a_first_guard(
    home: &Home,
    config: fn(&Home) -> Config,
) -> (f64, impl Fn(f64, f64) -> Tick) {
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let begun = wall();
    let at = move |wall: f64, monotonic: f64| Tick {
        wall: begun + wall,
        monotonic,
        ..tick()
    };
    let mut first = home.guard(config(home));
    first.step(&at(0.0, 3600.0), &CALM).unwrap();
    first.step(&at(70.0, 3670.0), &CALM).unwrap();
    (begun, at)
}

#[test]
fn a_guard_started_within_an_emptied_disk_s_hour_rests_it_for_what_is_left() {
    // On 27 November a switch restarted the guard minutes after a pass
    // found nothing left on a filling disk, and the new guard walked every
    // source again, reading 40 GB in ten minutes to find the same.
    rests_for_what_is_left(false, filling);
}

#[test]
fn a_nearly_full_disk_s_pass_follows_its_rest_whatever_a_survey_spaced() {
    // A survey's spacing holds off no pass of a disk worse than filling,
    // so it moves none of when that pass could first go: one begun hours
    // after its rest ended, as a guard started again then begins it,
    // judges what those hours built and rests the disk no six hours.
    let home = Home::new();
    let (begun, at) = emptied_in_a_band_by_a_first_guard(&home, nearly_full);
    let rested = rests(&home).len();
    // A survey that walked five minutes, its spacing ended ten seconds
    // before the next guard's second step.
    let mut kept = home.memory();
    kept["surveyed"] = serde_json::json!([begun + 21_000.0, 300.0]);
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(nearly_full(&home));
    // Inside the rest, which the next guard keeps for what is left of
    // it, and then not again until hours after its end.
    next.step(&at(21_100.0, 24_700.0), &CALM).unwrap();
    assert_eq!(passes(&home), 2, "the next guard didn't keep the rest");
    next.step(&at(24_610.0, 28_210.0), &CALM).unwrap();
    assert_eq!(passes(&home), 3, "the next guard's pass didn't come");
    assert_eq!(
        rests(&home).len(),
        rested,
        "a nearly full disk's pass hours after its rest followed it in a row, for a \
         spacing that never held it off"
    );
}

#[test]
fn a_pass_a_survey_s_spacing_held_off_still_follows_its_rest_in_a_row() {
    // On 8 December a filling laptop's surveys walked about five minutes
    // each, so each spaced the next an hour off, four times the quarter
    // hour a pass may follow its rest by. No pass followed in a row, no
    // rest waited for what ripens, and 17 surveys an hour apart read
    // 170 GB to free 7. No scenario's survey walks long enough to space
    // the next, so the walk here is one an earlier guard kept.
    let home = Home::new();
    let (begun, at) = emptied_by_a_first_guard(&home);
    assert_eq!(
        rests(&home).len(),
        1,
        "the first guard's second pass didn't empty the disk"
    );
    // Its six hours end 21,670 s on. A survey that walked five minutes
    // and ended 670 s before that spaces the next until 24,600 s on.
    let mut kept = home.memory();
    kept["surveyed"] = serde_json::json!([begun + 21_000.0, 300.0]);
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(filling(&home));
    let mut seen = Vec::new();
    for (wall, monotonic) in [
        (21_100.0, 24_700.0),
        (21_700.0, 25_300.0),
        (24_610.0, 28_210.0),
    ] {
        next.step(&at(wall, monotonic), &CALM).unwrap();
        seen.push(passes(&home));
    }
    assert_eq!(
        seen,
        [2, 2, 3],
        "the rest and then the spacing didn't hold the third pass off"
    );
    let rested = rests(&home);
    assert_eq!(
        rested.len(),
        2,
        "a pass ten seconds after the spacing let it go didn't follow its rest in a row, so \
         the disk rests minutes and surveys again: {rested:?}"
    );
}

#[test]
fn a_rest_kept_without_its_length_rests_for_what_is_left_too() {
    // A guard from before the length was kept leaves only the rest's end,
    // which the six hours an emptied disk rests at most still bound.
    rests_for_what_is_left(true, filling);
}

#[test]
fn a_guard_started_within_a_nearly_full_disk_s_rest_rests_it_for_what_is_left() {
    // On 3 December a nearly full disk's rest came back as filling's, so
    // the first step of each guard a switch started walked every source
    // again, about 10 GB, to find the nothing its last pass had found.
    rests_for_what_is_left(false, nearly_full);
}

#[test]
fn a_filling_rest_kept_ends_once_the_disk_is_nearly_full() {
    // The band kept is the one the rest was given in, so a worse band
    // still ends it after a restart, as it would have before one.
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (_, at) = emptied_by_a_first_guard(&home);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut next = home.guard(nearly_full(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(),
        3,
        "a filling disk's rest kept across a restart held it once it read nearly full"
    );
}

#[test]
fn a_band_kept_with_another_rest_is_read_as_filling_s() {
    // A guard from before the band was kept writes a later rest's end and
    // keeps the band it can't read as it was, so a nearly full disk's
    // band left from an earlier rest mustn't hold the disk once it reads
    // nearly full again.
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (_, at) = emptied_in_a_band_by_a_first_guard(&home, nearly_full);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut kept = home.memory();
    for until in kept["emptied"].as_object_mut().unwrap().values_mut() {
        *until = serde_json::json!(until.as_f64().unwrap() - 1.0);
    }
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(nearly_full(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(),
        3,
        "a band kept with another rest held a nearly full disk after a restart"
    );
}

#[test]
fn a_bare_band_the_guard_before_kept_is_read_as_filling_s() {
    // The guard before kept bare bands, tied to no rest, so one it left
    // may be an earlier rest's, and mustn't hold a nearly full disk.
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (_, at) = emptied_in_a_band_by_a_first_guard(&home, nearly_full);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut kept = home.memory();
    let bare: serde_json::Map<String, serde_json::Value> = kept["emptied"]
        .as_object()
        .unwrap()
        .keys()
        .map(|path| (path.clone(), serde_json::json!("nearly-full")))
        .collect();
    assert_eq!(bare.len(), 1, "the first guard didn't keep its rest");
    let memory = kept.as_object_mut().unwrap();
    memory.remove("emptied_bands");
    memory.insert("emptied_band".to_owned(), bare.into());
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(nearly_full(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(),
        3,
        "a bare band the guard before kept held a nearly full disk after a restart"
    );
    // Dropped at the keep, or the guard before, brought back, would pair
    // it with this guard's later rests.
    assert_eq!(
        home.memory().get("emptied_band"),
        None,
        "a keep left the bare bands the guard before kept"
    );
}

#[test]
fn a_band_this_guard_does_not_know_leaves_the_rest_kept() {
    // A newer guard may name a band this one doesn't know; going back a
    // release must still read the rest it kept, as filling's.
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (_, at) = emptied_by_a_first_guard(&home);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut kept = home.memory();
    assert_eq!(
        kept["emptied_bands"].as_object().map(serde_json::Map::len),
        Some(1),
        "the first guard didn't keep its rest's band"
    );
    for band in kept["emptied_bands"].as_object_mut().unwrap().values_mut() {
        band["band"] = serde_json::json!("brimming");
    }
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(filling(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(),
        2,
        "a band this guard doesn't know lost the rest kept beside it"
    );
}

/// Has a second guard, started minutes into the rest a first gave a disk
/// `config` puts in its band and emptied, rest it for the six hours'
/// remainder, after taking the rest's length out of what the first kept
/// when `lengthless`.
fn rests_for_what_is_left(lengthless: bool, config: fn(&Home) -> Config) {
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (_, at) = emptied_in_a_band_by_a_first_guard(&home, config);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut kept = home.memory();
    assert_eq!(
        kept["emptied_for"]
            .as_object()
            .map(|lengths| lengths.values().collect::<Vec<_>>()),
        Some(vec![&serde_json::json!(21_600.0)]),
        "the first guard didn't keep its six hours' rest as that long"
    );
    if lengthless {
        kept.as_object_mut().unwrap().remove("emptied_for");
        fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    }
    let mut next = home.guard(config(&home));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    // Read before the next guard passes, so only the rest it restored
    // can say so.
    assert_eq!(
        home.status()["filesystems"][0]["exhausted"],
        true,
        "the next guard didn't say the disk has cleared all it may"
    );
    let mut seen = vec![passes()];
    // The six hours left end about 21,540 s on, at 25,270, and six hours
    // from the restart would end at 25,330, so a step at 25,300 tells
    // them apart.
    for (wall, monotonic) in [(21_000.0, 24_600.0), (21_700.0, 25_300.0)] {
        next.step(&at(wall, monotonic), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(
        seen,
        [2, 2, 3],
        "a guard started within an emptied disk's rest didn't rest it for what was left"
    );
}

#[test]
fn a_disk_that_read_healthy_since_it_emptied_rests_no_more_after_a_restart() {
    // A running guard ends an emptied disk's rest once it reads healthy,
    // so a restart mustn't bring that rest back once the disk fills again.
    let home = Home::new();
    let reaches = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass" && line["why"] != "upkeep")
            .count()
    };
    let (_, at) = emptied_by_a_first_guard(&home);
    assert_eq!(reaches(), 2, "the first guard didn't pass twice");
    {
        let mut healthy = home.guard(home.config("0%", "0%"));
        healthy.step(&at(130.0, 3730.0), &CALM).unwrap();
    }
    let mut filling = home.guard(home.config("100%", "100%"));
    filling.step(&at(190.0, 3790.0), &CALM).unwrap();
    assert_eq!(
        reaches(),
        3,
        "a guard restarted on a disk filling again rested it for an hour that ended once it \
         read healthy"
    );
}

#[test]
fn a_kept_hour_or_spacing_dated_ahead_of_the_clock_holds_nothing() {
    // A wall clock set back leaves what was kept ahead of it, and neither
    // may hold a filling disk past what it would have held.
    let home = Home::new();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let (begun, at) = emptied_by_a_first_guard(&home);
    assert_eq!(passes(), 2, "the first guard didn't pass twice");
    let mut kept = home.memory();
    let emptied = kept["emptied"].as_object_mut().unwrap();
    assert!(!emptied.is_empty(), "the first guard kept no emptied hour");
    // Past the longest an emptied disk rests, six hours.
    for until in emptied.values_mut() {
        *until = serde_json::json!(begun + 30_000.0);
    }
    kept["surveyed"] = serde_json::json!([begun + 7200.0, 500.0]);
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(home.config("100%", "100%"));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(),
        3,
        "a kept hour or survey dated ahead of the clock held a filling disk"
    );
}

#[test]
fn a_kept_rest_reading_longer_than_it_was_holds_nothing() {
    // A wall clock set back after a rest of minutes was kept leaves it
    // reading as hours, under the six an emptied disk rests at most, and a
    // guard started then mustn't hold a filling disk that long.
    let home = Home::new();
    let (_, at) = emptied_by_a_first_guard(&home);
    assert_eq!(passes(&home), 2, "a first guard didn't pass twice");
    let mut kept = home.memory();
    let lengths = kept["emptied_for"].as_object_mut().unwrap();
    assert_eq!(
        lengths.len(),
        1,
        "the first guard kept no emptied rest's length"
    );
    // The six hours kept now read as left of a ten-minute rest.
    for seconds in lengths.values_mut() {
        *seconds = serde_json::json!(600.0);
    }
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(home.config("100%", "100%"));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(&home),
        3,
        "a kept rest reading longer than it was held a filling disk"
    );
}

#[test]
fn a_rest_kept_without_its_length_holds_a_disk_six_hours_at_most() {
    // A guard from before the length was kept leaves only the rest's end,
    // and one past six hours ahead, as a clock set back leaves it, mustn't
    // hold a filling disk past the six an emptied disk rests at most.
    rest_ending_past_six_hours_holds_nothing(None);
}

#[test]
fn a_rest_kept_as_longer_than_six_hours_holds_a_disk_six_at_most() {
    // A length kept past six hours, as a damaged memory could leave it,
    // is held to the six an emptied disk rests at most.
    rest_ending_past_six_hours_holds_nothing(Some(40_000.0));
}

/// Has a first guard empty the disk, then dates its kept rest to end
/// 70 s past six hours from the second guard's start, with its length
/// taken out when `kept_for` is none and set to it when some, and has the
/// second guard pass at once: a bound 70 s or more past six hours would
/// rest instead.
fn rest_ending_past_six_hours_holds_nothing(kept_for: Option<f64>) {
    let home = Home::new();
    let (begun, at) = emptied_by_a_first_guard(&home);
    assert_eq!(passes(&home), 2, "a first guard didn't pass twice");
    let mut kept = home.memory();
    let emptied = kept["emptied"].as_object_mut().unwrap();
    assert!(!emptied.is_empty(), "the first guard kept no emptied rest");
    // The second guard starts 130 s on, so 21,600 s of rest from then
    // ends at 21,730.
    for until in emptied.values_mut() {
        *until = serde_json::json!(begun + 21_800.0);
    }
    match kept_for {
        None => {
            kept.as_object_mut().unwrap().remove("emptied_for");
        }
        Some(seconds) => {
            for length in kept["emptied_for"].as_object_mut().unwrap().values_mut() {
                *length = serde_json::json!(seconds);
            }
        }
    }
    fs::write(home.root.join("state/memory.json"), kept.to_string()).unwrap();
    let mut next = home.guard(home.config("100%", "100%"));
    next.step(&at(130.0, 3730.0), &CALM).unwrap();
    assert_eq!(
        passes(&home),
        3,
        "a kept rest ending past six hours held a filling disk (length kept: {kept_for:?})"
    );
}

/// Has the guard remember a whole survey that ended at `ended` and walked
/// `seconds`, as an earlier guard's would.
pub(crate) fn surveyed_before(home: &Home, ended: f64, seconds: f64) {
    let memory = disk_guard::state::Memory {
        surveyed: Some((ended, seconds)),
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
}

#[test]
fn a_filling_disk_waits_twelve_times_the_last_survey_s_walk_even_across_a_restart() {
    // On 27 November surveys reading 15 GB apiece walked for 32 of 50
    // minutes, one of them minutes after a switch restarted the guard.
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let begun = wall();
    surveyed_before(&home, begun - 100.0, 500.0);
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut guard = home.guard(home.config("100%", "100%"));
    let mut seen = Vec::new();
    for (wall, monotonic) in [(0.0, 3600.0), (5800.0, 9400.0), (6000.0, 9600.0)] {
        let at = Tick {
            wall: begun + wall,
            monotonic,
            ..tick()
        };
        guard.step(&at, &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(
        seen,
        [0, 0, 1],
        "a filling disk didn't wait 6,000 s after a survey that walked 500 s"
    );
    let kept = home.memory()["surveyed"].clone();
    assert!(
        kept[0].as_f64() >= Some(begun + 6000.0),
        "the survey wasn't kept as ended: {kept}"
    );
}

#[test]
fn a_survey_s_spacing_lasts_three_hours_at_most() {
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let begun = wall();
    surveyed_before(&home, begun - 100.0, 5000.0);
    let mut guard = home.guard(home.config("100%", "100%"));
    let mut seen = Vec::new();
    for (wall, monotonic) in [(10_650.0, 3600.0), (10_750.0, 3700.0)] {
        let at = Tick {
            wall: begun + wall,
            monotonic,
            ..tick()
        };
        guard.step(&at, &CALM).unwrap();
        seen.push(home.journal().iter().any(|line| line["event"] == "pass"));
    }
    assert_eq!(
        seen,
        [false, true],
        "a survey that walked 5,000 s spaced the next other than three hours"
    );
}

#[test]
fn a_nearly_full_disk_never_waits_for_a_survey_s_spacing() {
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let begun = wall();
    surveyed_before(&home, begun - 100.0, 500.0);
    let mut guard = home.guard(held_by(&home, &home.root.join("no-hold"), "100%"));
    let at = Tick {
        wall: begun,
        monotonic: 3600.0,
        ..tick()
    };
    guard.step(&at, &CALM).unwrap();
    assert!(
        home.journal().iter().any(|line| line["event"] == "pass"),
        "a nearly full disk waited out a survey's spacing"
    );
}

#[test]
fn an_upkeep_unheard_twice_in_a_row_is_done_until_the_next() {
    // On 27 November the system daemon, busy with its own passes, went
    // unheard upkeep after upkeep, and each came back ten minutes on for
    // another walk. A healthy disk's upkeep keeps a build whose holder it
    // can't tell from root's unseen process.
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
    let _heard = fake_system_vouching_nothing(&socket);
    let begun = wall();
    let mut seen = Vec::new();
    // The six-hourly upkeep after the second gets its own retry.
    for (wall, monotonic) in [
        (0.0, 3600.0),
        (610.0, 4210.0),
        (1220.0, 4820.0),
        (22210.0, 25810.0),
        (22820.0, 26420.0),
    ] {
        let at = Tick {
            wall: begun + wall,
            monotonic,
            ..tick()
        };
        guard.step(&at, &CALM).unwrap();
        seen.push(
            home.journal()
                .iter()
                .filter(|line| line["event"] == "pass" && line["why"] == "upkeep")
                .count(),
        );
    }
    assert!(
        built.exists(),
        "what only the system daemon could vouch for went"
    );
    assert_eq!(
        seen,
        [1, 2, 2, 3, 4],
        "an unheard upkeep didn't come back once, and only once, each time"
    );
}

#[test]
fn an_upkeep_made_due_anew_after_an_unheard_one_comes_back_too() {
    // A new boot, a switch or a spent snapshot makes upkeep due for a
    // reason of its own, so the upkeep it brings isn't the unheard one's
    // retry. A boot restarts the guard, which keeps what it last heard,
    // and comes settled ten minutes after the last guard's last step. The
    // fourth boot comes while the third's unheard upkeep waits on its
    // retry, so its own upkeep is the first unheard, not the second.
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
    let _heard = fake_system_vouching_nothing(&socket);
    let begun = wall();
    let mut seen = Vec::new();
    for (wall, monotonic, boot, restarted) in [
        (0.0, 3600.0, tick().boot, false),
        (610.0, 4210.0, tick().boot, false),
        (1300.0, 650.0, "another".to_string(), true),
        (1910.0, 1260.0, "another".to_string(), false),
        (2520.0, 650.0, "third".to_string(), true),
        (3130.0, 650.0, "fourth".to_string(), true),
        (3740.0, 1260.0, "fourth".to_string(), false),
    ] {
        if restarted {
            guard = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
        }
        let at = Tick {
            wall: begun + wall,
            monotonic,
            boot,
            ..tick()
        };
        guard.step(&at, &CALM).unwrap();
        seen.push(
            home.journal()
                .iter()
                .filter(|line| line["event"] == "pass" && line["why"] == "upkeep")
                .count(),
        );
    }
    assert!(
        built.exists(),
        "what only the system daemon could vouch for went"
    );
    let heard: Vec<String> = home
        .journal()
        .iter()
        .map(|line| {
            let at = line["at"].as_f64().map_or(-1.0, |at| at - begun);
            format!("{at:.0} {} {} {}", line["event"], line["why"], line["step"])
        })
        .collect();
    assert_eq!(
        seen,
        [1, 2, 3, 4, 5, 6, 7],
        "an upkeep a new boot made due, unheard, didn't come back ten minutes on: {heard:#?}"
    );
}

#[test]
fn passes_kept_short_by_an_unheard_system_daemon_never_rest_a_filling_disk_an_hour() {
    // What they kept wanted only the system daemon's word, which a restart
    // of it gives back in a minute or two, so they found nothing left only
    // in that they couldn't ask.
    let home = Home::new();
    home.cold_scratch("run-1");
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    let _heard = fake_system_vouching_nothing(&socket);
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 3670.0, 3800.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(
        seen,
        [1, 2, 3],
        "two unheard passes rested the disk longer than two minutes"
    );
}

#[test]
fn passes_that_find_nothing_far_apart_are_not_two_in_a_row() {
    // A hold of hours between them lets builds leave garbage the second
    // is the first to see, as after expiring generations.
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(home.config("100%", "100%"));
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 5000.0, 5130.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(
        seen,
        [1, 2, 3],
        "passes 23 minutes apart counted as two in a row"
    );
}

#[test]
fn passes_that_find_nothing_are_in_a_row_only_within_a_filling_disk_s_longest_rest() {
    // The first pass rests a minute, to 3660 s. The second comes 890 s
    // or 1200 s after that rest ended, either side of the 15 minutes a
    // filling disk rests longest. In a row, it rests the hour, so a step
    // ten minutes on, well past the two it would otherwise rest, runs no
    // third pass. The rest counts from the pass's real end, which a loaded
    // builder delays, so the far side keeps five minutes in hand, and the
    // third step eight.
    for (gap, third) in [(890.0, 2), (1200.0, 3)] {
        let home = Home::new();
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let mut guard = home.guard(home.config("100%", "100%"));
        let passes = || {
            home.journal()
                .iter()
                .filter(|line| line["event"] == "pass")
                .count()
        };
        let second = 3660.0 + gap;
        let mut seen = Vec::new();
        for at in [3600.0, second, second + 600.0] {
            guard.step(&tick_at(at), &CALM).unwrap();
            seen.push(passes());
        }
        assert_eq!(
            seen,
            [1, 2, third],
            "a pass {gap} s after its rest ended counted other than as the window says"
        );
    }
}

#[test]
fn a_rest_counts_from_when_its_pass_ended() {
    // On 25 November a pass ran 24 minutes, and a rest counted from its
    // start had ended before it did, so the next came at once and never
    // counted as in a row.
    let home = Home::new();
    home.trashed("old.txt", "2001-09-09T01:46:40");
    home.trashed("older.txt", "2001-09-08T01:46:40");
    let mut config = home.config("100%", "100%");
    // Not through `guard`, which takes the rest away: a pass of four
    // seconds at least, resting between its two deletes.
    config.pacing = disk_guard::config::Pacing {
        files: 1,
        rest: disk_guard::units::Span(std::time::Duration::from_secs(4)),
    };
    // At any hour, as `unpaced` has it, so the case does the same
    // whenever it runs: a measure's hours are the night's otherwise.
    config.holders.hours = None;
    let mut guard = Guard::new(config, &home.places()).unwrap();
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    // A rest counted from the step's start ended at 3660 s; from the
    // pass's end, at 3664 s at the earliest. The last step leaves the
    // pass ten minutes, for a commit's wait on a loaded builder, and
    // still comes before an hour's rest could have ended.
    for at in [3600.0, 3663.0, 4300.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(
        seen,
        [1, 1, 2],
        "the minute's rest counted from before its pass's four seconds"
    );
}

#[test]
fn each_pass_journals_what_set_it_going_what_it_was_offered_and_its_survey() {
    // In the day to 03:00 on 21 November half the passes freed nothing,
    // and their lines couldn't say whether each reached, upkept or
    // collected, or whether it had anything to take. Reach and upkeep
    // are here; producers, clear, garbage and collect are with their own
    // cases.
    let passes = |home: &Home| -> Vec<serde_json::Value> {
        home.journal()
            .into_iter()
            .filter(|line| line["event"] == "pass")
            .collect()
    };
    let filling = Home::new();
    filling.cold_scratch("run-1");
    // Kept, since process 300 can't be judged, so the pass judges
    // something and frees nothing: the waste its line is there to show.
    filling.hidden(300, 77);
    let mut guard = filling.guard(filling.config("100%", "100%"));
    guard.step(&tick_at(3600.0), &CALM).unwrap();
    let reach = passes(&filling);
    assert_eq!(reach.len(), 1, "{reach:?}");
    assert_eq!(reach[0]["why"], "reach");
    assert_eq!(reach[0]["offered"], 1, "{reach:?}");
    assert_eq!(reach[0]["judged"], 1, "{reach:?}");
    assert_eq!(reach[0]["freed"], 0, "{reach:?}");
    assert!(reach[0]["surveyed"].as_f64() > Some(0.0), "{reach:?}");
    let healthy = Home::new();
    healthy.trashed("old.txt", "2020-01-01T00:00:00");
    let mut guard = healthy.guard(healthy.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let upkeep = passes(&healthy);
    assert_eq!(upkeep.len(), 1, "{upkeep:?}");
    assert_eq!(upkeep[0]["why"], "upkeep");
    assert!(upkeep[0]["offered"].as_u64() >= Some(1), "{upkeep:?}");
    assert_eq!(upkeep[0]["judged"], 1, "the old trash was due: {upkeep:?}");
    assert!(upkeep[0]["surveyed"].as_f64() > Some(0.0), "{upkeep:?}");
    // Trash deleted after now is inside every window, so the routine is
    // offered it and has nothing due: not the waste of one that kept it.
    let young = Home::new();
    young.trashed("new.txt", "2099-01-01T00:00:00");
    let mut guard = young.guard(young.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let undue = passes(&young);
    assert_eq!(undue.len(), 1, "{undue:?}");
    assert!(undue[0]["offered"].as_u64() >= Some(1), "{undue:?}");
    assert_eq!(undue[0]["judged"], 0, "nothing was due: {undue:?}");
    // A scratch folder with nothing in it is watched, and offers nothing.
    let empty = Home::new();
    fs::create_dir_all(empty.root.join("scratch")).unwrap();
    let mut guard = empty.guard(empty.config("100%", "100%"));
    guard.step(&tick_at(3600.0), &CALM).unwrap();
    let nothing = passes(&empty);
    assert_eq!(nothing.len(), 1, "{nothing:?}");
    assert_eq!(
        (&nothing[0]["offered"], &nothing[0]["judged"]),
        (&serde_json::json!(0), &serde_json::json!(0)),
        "a pass with nothing to take says so"
    );
}

#[test]
fn a_pass_kept_short_by_an_unheard_system_daemon_looks_again_once_it_answers() {
    // The first pass after the account's daemon starts may find the system
    // daemon not answering in time: on 8 November that left a critical
    // disk's cache and an idle build target a full minute's rest.
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    guard.step(&tick_at(3600.0), &CALM).unwrap();
    assert!(cold.exists(), "kept while no one vouches for process 300");

    let _heard = fake_system(&socket, false);
    guard.step(&tick_at(3605.0), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "looked at again once the system daemon answers, not a minute on"
    );
}

#[test]
fn a_pass_kept_short_twice_by_an_unheard_system_daemon_rests() {
    // A system daemon whose heartbeat answers but whose vouching keeps
    // failing would otherwise have every step survey again.
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(home.config("100%", "100%")), &places).unwrap();
    let _heard = fake_system_vouching_nothing(&socket);
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 3605.0, 3610.0, 3615.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert!(cold.exists());
    assert_eq!(seen, [1, 2, 2, 2], "looked at once more, then rested");
}

#[test]
fn a_routine_pass_rests_after_each_batch_it_unlinks() {
    let home = Home::new();
    let old = home.trashed("old.txt", "2001-09-09T01:46:40");
    let older = home.trashed("older.txt", "2001-09-08T01:46:40");
    let mut config = home.config("0%", "0%");
    // Not through `guard`, which takes the rest away: a batch of one
    // file, and a second's rest after each.
    config.pacing = disk_guard::config::Pacing {
        files: 1,
        rest: disk_guard::units::Span(std::time::Duration::from_secs(1)),
    };
    // At any hour, as `unpaced` has it, so the case does the same
    // whenever it runs.
    config.holders.hours = None;
    let mut guard = Guard::new(config, &home.places()).unwrap();
    let began = std::time::Instant::now();
    guard.step(&tick(), &CALM).unwrap();
    assert!(!old.exists() && !older.exists());
    let took = began.elapsed();
    assert!(took >= std::time::Duration::from_secs(2), "{took:?}");
    // Its row says the rests, which its seconds hold beside its takes.
    let journal = home.journal();
    let pass = journal.iter().rfind(|line| line["event"] == "pass");
    let said = |key: &str| pass.and_then(|pass| pass[key].as_f64());
    let (rested, settled, seconds) = (said("rested"), said("settled"), said("seconds"));
    assert!(
        rested >= Some(2.0) && rested < seconds,
        "a pass that rested a second after each of two files didn't say so: {pass:?}"
    );
    // And what its pass settled, which the rest holds none of: two small
    // takes of an upkeep are measured once, in seconds the pass's own hold.
    let counted = |key: &str| pass.and_then(|pass| pass[key].as_u64());
    assert!(
        counted("batches") == Some(1) && counted("unmeasured") == Some(0),
        "a pass of two takes said other than one measure of both: {pass:?}"
    );
    assert!(
        settled >= Some(0.0)
            && rested
                .zip(settled)
                .map(|(rested, settled)| rested + settled)
                <= seconds,
        "a pass's rest and its settling came to more than its seconds: {pass:?}"
    );
}

#[test]
fn a_pressed_disk_is_reclaimed_at_once_however_busy_the_machine() {
    let home = Home::new();
    let old = home.trashed("old.txt", "2001-09-09T01:46:40");
    stalling(&home);
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.step(&tick(), &busy()).unwrap();
    assert!(!old.exists());
    let pass = home
        .journal()
        .into_iter()
        .find(|line| line["event"] == "pass")
        .unwrap();
    assert_eq!(pass["band"], "filling");
}

/// A stop that comes while the survey walks ends the step there, and what
/// the survey found is taken by nobody, however full the disk. The walk
/// it cut short is kept, so the guard a switch starts spaces the next.
#[test]
fn a_stop_during_the_survey_ends_the_step_taking_nothing() {
    let home = Home::new();
    let old = home.trashed("old.txt", "2001-09-09T01:46:40");
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.stop_when(Box::new(|| true));
    let stepped = guard.step(&tick(), &CALM);
    assert_eq!(stepped.unwrap_err().kind(), std::io::ErrorKind::Interrupted);
    assert!(old.exists());
    assert!(home.journal().iter().all(|line| line["event"] != "pass"));
    // Journalled once, as its survey began, so a start with no pass says
    // it was cut short.
    let journal = home.journal();
    let starts: Vec<_> = journal
        .iter()
        .filter(|line| line["event"] == "start")
        .collect();
    assert!(
        matches!(starts[..], [start] if start["path"].is_string()),
        "a pass cut short in its survey didn't journal one start: {journal:?}"
    );
    let kept = home.memory()["surveyed"].clone();
    assert!(
        kept[0].as_f64() >= Some(tick().wall - 60.0),
        "a survey a stop cut short wasn't kept for the next one's spacing: {kept}"
    );
}

/// A pass cut short ended with its step, so the next step's pass on the
/// same disk journals a start of its own.
#[test]
fn a_pass_after_one_cut_short_journals_its_own_start() {
    let home = Home::new();
    // Its folder makes the disk watched, and so surveyed.
    home.trashed("old.txt", "2001-09-09T01:46:40");
    let mut config = home.config("100%", "100%");
    // Critically full, so the next survey waits out no spacing.
    config.bands.nearly_full = Size::Percent(100.0);
    config.bands.critically_full = Size::Percent(100.0);
    let mut guard = home.guard(config);
    guard.stop_when(Box::new(|| true));
    let stepped = guard.step(&tick(), &CALM);
    assert_eq!(
        stepped.map_err(|error| error.kind()).err(),
        Some(std::io::ErrorKind::Interrupted),
        "the stop didn't end the step in the survey"
    );
    guard.stop_when(Box::new(|| false));
    guard.step(&tick_at(3700.0), &CALM).unwrap();
    let journal = home.journal();
    let count = |event: &str| journal.iter().filter(|line| line["event"] == event).count();
    assert_eq!(
        (count("start"), count("pass")),
        (2, 1),
        "not a start for each pass begun, the one cut short and the one after: {journal:?}"
    );
}

/// A clear that found nothing ran no pass, so the disk's own pass after
/// it in the same step journals a start of its own, saying why it ran.
#[test]
fn a_pass_after_a_clear_that_ran_none_journals_its_own_start() {
    let home = Home::new();
    let mut guard = home.guard(home.config("100%", "100%"));
    let empty = home.root.join("scratch/nothing-here");
    fs::create_dir_all(&empty).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &empty, 3600.0).unwrap();
    guard.step(&tick_at(3600.0), &CALM).unwrap();
    let journal = home.journal();
    let whys = |event: &str| -> Vec<serde_json::Value> {
        journal
            .iter()
            .filter(|line| line["event"] == event)
            .map(|line| line["why"].clone())
            .collect()
    };
    assert_eq!(
        (whys("start"), whys("pass")),
        (vec!["clear".into(), "reach".into()], vec!["reach".into()]),
        "the clear's start, then the reach's own before its pass, wasn't journalled: \
         {journal:?}"
    );
    // Its walk says it was surveyed, where a start alone was cut short.
    let clear = journal
        .iter()
        .position(|line| line["event"] == "start" && line["why"] == "clear");
    let walked = journal
        .iter()
        .position(|line| line["event"] == "walk" && line["step"] == "clear");
    assert!(
        clear.is_some_and(|at| walked > Some(at)),
        "a clear that found nothing journalled no walk after its start: {journal:?}"
    );
}

#[test]
fn a_pass_that_falls_short_when_critically_full_rests_a_minute_at_most() {
    let home = Home::new();
    home.cold_scratch("run-1");
    home.hidden(300, 77);
    let mut config = home.config("100%", "100%");
    config.bands.nearly_full = Size::Percent(100.0);
    config.bands.critically_full = Size::Percent(100.0);
    let mut guard = home.guard(config);
    let passes = || {
        home.journal()
            .iter()
            .filter(|line| line["event"] == "pass")
            .count()
    };
    let mut seen = Vec::new();
    for at in [3600.0, 3670.0, 3790.0, 3860.0, 3930.0] {
        guard.step(&tick_at(at), &CALM).unwrap();
        seen.push(passes());
    }
    assert_eq!(seen, [1, 2, 3, 4, 5], "a minute's rest each time");
}

#[test]
fn a_preview_says_how_many_processes_it_could_not_judge_and_why() {
    let home = Home::new();
    home.cold_scratch("run-1");
    let mut guard = home.guard(home.config("0%", "100%"));
    guard
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    assert_eq!(guard.unread(), (0, None));
    home.hidden(300, 77);
    // And one of the account's, read whole.
    let proc = home.root.join("proc");
    let me = unsafe { libc::geteuid() };
    crate::procs::text(&proc, "400/stat", &crate::procs::stat(400, "zsh", 0, 90));
    crate::procs::text(
        &proc,
        "400/status",
        &format!("Name:\tzsh\nUid:\t{me}\t{me}\t{me}\t{me}\n"),
    );
    crate::procs::text(&proc, "400/cmdline", "zsh");
    crate::procs::text(&proc, "400/maps", "");
    crate::procs::link(&proc, "400/cwd", "/");
    fs::create_dir_all(proc.join("400/fd")).unwrap();
    let places = Places {
        system: Some(home.root.join("no-system.sock")),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(home.config("0%", "100%")), &places).unwrap();
    guard
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    let (unread, why) = guard.unread();
    assert_eq!(unread, 1);
    assert!(why.is_some(), "the system daemon didn't answer");
}

#[test]
fn a_preview_says_what_a_pass_would_take_and_takes_nothing() {
    let home = Home::new();
    let first = home.cold_scratch("run-1");
    let second = home.cold_scratch("run-2");
    let trashed = home.trashed("old.txt", "2001-09-09T01:46:40");
    let mut guard = home.guard(home.config("0%", "100%"));
    let (surveyed, previews) = guard
        .preview(&tick(), Some(Band::Filling), None, false)
        .unwrap();
    assert_eq!(surveyed, None, "no pass kept a survey, so it surveyed");
    assert_eq!(previews.len(), 1);
    let preview = &previews[0];
    assert_eq!(preview.band, Band::Filling);
    let mut taken: Vec<_> = preview.taken.iter().map(|c| c.path.clone()).collect();
    taken.sort();
    let mut expected = vec![first.clone(), second.clone(), trashed.clone()];
    expected.sort();
    assert_eq!(taken, expected);
    assert_eq!(preview.end, "exhausted");
    assert!(first.exists() && second.exists() && trashed.exists());
    assert!(
        home.journal().is_empty(),
        "nothing done, nothing journalled"
    );
}

/// A step can run for minutes, and its status was stamped with the
/// moment it began: on 28 October a system guard's read 189 seconds old
/// as it was written, and the desktop said the disks weren't watched.
#[test]
fn a_status_is_stamped_when_it_is_written_not_when_its_step_began() {
    let home = Home::new();
    let mut guard = home.guard(home.config("0%", "0%"));
    let begun = Tick {
        wall: wall() - 300.0,
        ..tick()
    };
    guard.step(&begun, &CALM).unwrap();
    let age = wall() - home.status()["heartbeat"].as_f64().unwrap();
    assert!(age < 5.0, "written {age:.0} seconds ago");
}

/// One disk that has written its bytes and is 3% worn.
struct OneDisk(u64);

impl disk_guard::disks::Disks for OneDisk {
    fn read(&mut self, health: bool) -> Vec<disk_guard::disks::Reading> {
        vec![disk_guard::disks::Reading {
            name: "nvme0n1".into(),
            written: self.0,
            wear: health.then_some(disk_guard::disks::Wear {
                used: 3,
                written: 60 * self.0,
                hours_on: 1_161,
            }),
        }]
    }
}

#[test]
fn a_guard_watching_disks_says_their_writes_and_wear_and_one_not_says_none() {
    let home = Home::new();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(home.status().get("disks"), None, "{}", home.status());

    guard.watch_disks(Box::new(OneDisk(1 << 30)));
    guard.step(&tick(), &CALM).unwrap();
    let disk = &home.status()["disks"][0];
    assert_eq!(disk["name"], "nvme0n1", "{disk}");
    assert_eq!(disk["written_this_boot"], 1u64 << 30);
    assert_eq!(disk["used_percent"], 3);
    assert_eq!(disk["written_in_life"], 60u64 << 30);
    assert!(disk["rated_wear_in"].as_f64().is_some(), "{disk}");
}

/// A restarted guard's first step can take minutes, in which the status
/// the last one left went quiet and the desktop took a restart for a
/// guard that had stopped. It beats from its first moment, on what the
/// last one said until it has said something itself.
#[test]
fn a_restarted_guard_beats_on_the_last_status_before_its_first_step() {
    let home = Home::new();
    fs::write(
        home.root.join("status.json"),
        r#"{ "version": 2, "heartbeat": 1, "says": "left by the last guard" }"#,
    )
    .unwrap();
    let guard = home.guard(home.config("0%", "0%"));
    guard.beating()();
    let status = home.status();
    let age = wall() - status["heartbeat"].as_f64().unwrap();
    assert!(age < 5.0, "beat {age:.0} seconds ago");
    assert_eq!(status["says"], "left by the last guard");
}

/// A guard only starting has no pass at work, so its first beats never
/// carry on telling the pass the guard before it left mid-way. Nor has
/// it read anybody: restarting a guard short of descriptors is the
/// remedy, and its beats said who writes was unread still. Nor has it
/// read the power, which the last may have left on a battery.
#[test]
fn a_restarted_guard_beats_without_the_pass_the_last_one_left() {
    let home = Home::new();
    fs::write(
        home.root.join("status.json"),
        r#"{ "version": 2, "heartbeat": 1, "says": "left by the last guard",
              "passing": { "since": 1, "path": "/", "band": "filling", "why": "reach" },
              "writers_unread": { "since": 1, "why": "refused", "freezes": true },
              "routine": { "waits_for": "the charger" } }"#,
    )
    .unwrap();
    let guard = home.guard(home.config("0%", "0%"));
    guard.beating()();
    let status = home.status();
    assert_eq!(
        status["says"], "left by the last guard",
        "the rest of what the last guard said is kept"
    );
    assert!(
        status["passing"].is_null(),
        "beat on as at work: {}",
        status["passing"]
    );
    assert!(
        status["writers_unread"].is_null(),
        "beat on as unable to read who writes, having read nobody: {}",
        status["writers_unread"]
    );
    assert!(
        status["routine"].is_null(),
        "beat on as waiting for the charger, having read no power: {}",
        status["routine"]
    );
}

/// A restarted guard's first beats, on the status the last one left,
/// never pass on a moment it told that has since passed, which the broker
/// would forward as still to come; one still to come is kept.
#[test]
fn a_restarted_guard_beats_without_the_last_one_s_passed_moments() {
    let home = Home::new();
    let ahead = wall() + 3600.0;
    fs::write(
        home.root.join("status.json"),
        format!(
            r#"{{ "version": 2, "heartbeat": 1, "says": "left by the last guard",
                  "filesystems": [{{ "path": "/", "full_at": 2, "floor_at": 3 }},
                                   {{ "path": "/b", "full_at": {ahead}, "floor_at": {ahead} }}] }}"#
        ),
    )
    .unwrap();
    let guard = home.guard(home.config("0%", "0%"));
    guard.beating()();
    let status = home.status();
    let filesystems = &status["filesystems"];
    for moment in ["full_at", "floor_at"] {
        assert!(
            filesystems[0][moment].is_null(),
            "beat on with a passed {moment}: {filesystems}"
        );
        assert_eq!(
            filesystems[1][moment].as_f64(),
            Some(ahead),
            "dropped a {moment} still to come: {filesystems}"
        );
    }
}

/// A pass says it's at work in the status for as long as it judges, so
/// the desktop and the notice it withholds read it, and says so no longer
/// once it's done.
#[test]
fn a_pass_is_told_at_work_while_it_runs_and_not_after() {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let seen = home.root.join("seen.json");
    let journalled = home.root.join("journalled.jsonl");
    let mut config = home.config("100%", "100%");
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: vec![
                "/bin/sh".to_owned(),
                "-c".to_owned(),
                format!(
                    "cp {} {}; cp {} {}",
                    home.root.join("status.json").display(),
                    seen.display(),
                    home.root.join("state/journal.jsonl").display(),
                    journalled.display()
                ),
            ],
            path: home.root.clone(),
            every: None,
            from: Some(Band::Filling),
            watch: Vec::new(),
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let mut guard = home.guard(config);
    // A step stamped well before the pass begins, as a step's second disk
    // is, so its start's two times tell apart.
    let stepped = Tick {
        wall: wall() - 600.0,
        ..tick_at(3600.0)
    };
    let before = wall();
    guard.step(&stepped, &CALM).unwrap();
    let during: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&seen).expect("the producer never ran")).unwrap();
    assert_eq!(
        during["passing"]["why"], "reach",
        "not told at work mid-pass: {}",
        during["passing"]
    );
    // Journalled as at work too, as it began rather than as it ended.
    let journal = fs::read_to_string(&journalled).expect("the journal had nothing mid-pass");
    let lines: Vec<serde_json::Value> = journal
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        lines.iter().any(|line| line["event"] == "start"
            && line["why"] == "reach"
            && line["band"].is_string()
            && line["at"]
                .as_f64()
                .is_some_and(|at| (at - stepped.wall).abs() < 1e-3)
            && line["began"].as_f64().is_some_and(|began| began >= before))
            && lines.iter().all(|line| line["event"] != "pass"),
        "mid-pass the journal held no start saying its band, its step's time and when it \
         truly began, or held a pass: {journal}"
    );
    assert!(
        home.status()["passing"].is_null(),
        "still told at work once the pass ended: {}",
        home.status()["passing"]
    );
    guard.beating()();
    assert!(
        home.status()["passing"].is_null(),
        "a beat told the ended pass again: {}",
        home.status()["passing"]
    );
}

#[test]
fn a_status_the_disk_cant_hold_stops_no_pass() {
    // A disk too full for the status file is the one most in need of its
    // pass; telling it at work is only a courtesy.
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let ran = home.root.join("ran");
    let mut config = home.config("100%", "100%");
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: vec![
                "/bin/sh".to_owned(),
                "-c".to_owned(),
                format!("echo once >> {}", ran.display()),
            ],
            path: home.root.clone(),
            every: None,
            from: Some(Band::Filling),
            watch: Vec::new(),
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let mut guard = home.guard(config);
    // A folder holding a file, which no rename can put the status over.
    let status = home.root.join("status.json");
    let _ = fs::remove_file(&status);
    fs::create_dir_all(status.join("held")).unwrap();
    // The step's last write fails as well, once its pass is done.
    let stepped = guard.step(&tick_at(3600.0), &CALM);
    assert!(stepped.is_err(), "the status was written into a folder");
    let runs = fs::read_to_string(&ran).unwrap_or_default().lines().count();
    assert_eq!(runs, 1, "an unwritable status stopped the pass");
    // Told before its survey and again before judging, neither telling
    // written, the pass still journals one start.
    let journal = home.journal();
    let count = |event: &str| journal.iter().filter(|line| line["event"] == event).count();
    assert_eq!(
        (count("start"), count("pass")),
        (1, 1),
        "not one start for the one pass: {journal:?}"
    );
    // The telling its survey began was dropped unwritten, and the row
    // still says the moment its start line does.
    let began = |event: &str| {
        let line = journal.iter().find(|line| line["event"] == event);
        line.map(|line| line["began"].clone())
    };
    assert!(
        began("pass").is_some_and(|began| began.is_f64()) && began("pass") == began("start"),
        "a pass's row said it began at another moment than its start line: {journal:?}"
    );
    // A clear Joel asked for, standing as the disk filled, writes the
    // status before it clears, and stops neither the clear nor the step.
    let scratch = home.cold_scratch("build");
    disk_guard::clears::ask(&home.root.join("state"), scratch.parent().unwrap(), 3600.0).unwrap();
    let stepped = guard.step(&tick_at(7200.0), &CALM);
    assert!(stepped.is_err(), "the status was written into a folder");
    assert!(!scratch.exists(), "an unwritable status stopped the clear");
}

/// A restarted guard's first measure of home takes minutes, in which its
/// status named no holders: on 13 November a switch left the user guard's
/// list empty while the system guard's came back. It says what the ledger
/// last measured until its own measure ends.
#[test]
fn a_restarted_guard_names_the_holders_it_last_measured() {
    let home = Home::new();
    let scratch = home.cold_scratch("build").parent().unwrap().to_owned();
    fs::write(
        home.root.join("state").join(disk_guard::ledger::FILE),
        format!(
            r#"[{{ "at": 1000.0, "sizes": {{ "{}": 5368709120 }} }}]"#,
            scratch.display()
        ),
    )
    .unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let status = home.status();
    assert_eq!(status["holders_at"], 1000.0, "when the ledger measured it");
    assert_eq!(
        status["holders"][0]["path"],
        scratch.display().to_string(),
        "a healthy disk measures nothing new, so the last measure stands"
    );
}

/// A holder named in another encoding, as a folder in the cache's home
/// unpacked from an old archive is, refused the whole status file, and
/// holders are measured just as a disk fills: the file the desktop reads
/// stood at its last good write, its heartbeat kept fresh, while the
/// guard acted. Its bytes stand beside its text, as a journal line's do,
/// since the status is read back for its holders: the command line marks
/// them kept or clearing by path, and the desktop asks a keep or a clear
/// of the path it's given, which by the text alone is another folder's.
#[cfg(target_os = "linux")]
#[test]
fn a_holder_whose_name_isnt_utf8_is_told_by_its_text_and_its_bytes() {
    use disk_guard::holders::{Kind, Owner, Place};
    use std::os::unix::ffi::OsStrExt;
    let home = Home::new();
    let pile = home.root.join("piles").join(crate::odd(b"caf\xe9"));
    fs::create_dir_all(&pile).unwrap();
    let plain = home.root.join("piles/plain");
    fs::create_dir_all(&plain).unwrap();
    let place = |path: &Path, name: &str| Place {
        path: path.to_owned(),
        owner: Owner {
            kind: Kind::Other,
            name: name.to_owned(),
        },
    };
    let measured = [
        (place(&pile, "caf\u{fffd}"), 5 << 30),
        (place(&plain, "plain"), 1 << 30),
    ];
    let rested = std::collections::BTreeMap::new();
    disk_guard::ledger::record(&home.root.join("state"), 1000.0, &measured, &[], &rested)
        .unwrap_or_else(|error| panic!("the ledger was refused: {error}"));
    let mut config = home.config("0%", "0%");
    config.holders.roots.push(home.root.join("piles"));
    let mut guard = home.guard(config);
    guard
        .step(&tick(), &CALM)
        .unwrap_or_else(|error| panic!("the step's status was refused: {error}"));
    let status = home.status();
    let shown = pile.to_string_lossy().into_owned();
    let bytes = serde_json::json!(pile.as_os_str().as_bytes());
    let holders = status["holders"].as_array().expect("no holders were told");
    assert!(
        holders
            .iter()
            .any(|holder| holder["path"] == shown.as_str() && holder["path_raw"] == bytes),
        "the status didn't name the holder by its text and its bytes: {holders:?}"
    );
    let plain = plain.to_string_lossy().into_owned();
    assert!(
        holders
            .iter()
            .any(|holder| holder["path"] == plain.as_str() && holder.get("path_raw").is_none()),
        "a holder whose path is its text wasn't told by it alone: {holders:?}"
    );
}

/// A disk mounted by such a name refused the status file too, at every
/// step, in each place the file names the disk.
#[test]
fn a_disk_mounted_by_a_name_that_isnt_utf8_is_told_by_its_text() {
    use disk_guard::daemon::{FilesystemStatus, LastPass, Passing, Status};
    let disk = crate::odd(b"/mnt/d\xe9");
    let pass = LastPass {
        at: 1.0,
        path: disk.clone(),
        band: Band::Filling,
        end: "exhausted".to_owned(),
        freed: 0,
        unmeasured: 0,
        failing: None,
        gave_way: None,
        measured: None,
    };
    let status = Status {
        filesystems: vec![FilesystemStatus {
            waiting: false,
            held: false,
            unmeasured: None,
            read: disk_guard::daemon::Moment::default(),
            path: disk.clone(),
            band: Band::Filling,
            free: 200,
            total: 1000,
            size: 1000,
            used: 800,
            forecast: None,
            fill_per_hour: None,
            full_at: None,
            nix_floor: None,
            floor_at: None,
            says: String::new(),
            exhausted: false,
        }],
        last: Some(pass.clone()),
        passing: Some(Passing {
            since: 1.0,
            path: disk,
            band: Band::Filling,
            why: "reach".to_owned(),
        }),
        failed: Some(pass),
        // A frozen writer's disk is kept in the memory to the byte, and
        // went into the status in that form, a NUL and `%E9` for the
        // desktop to show.
        frozen: vec![disk_guard::writers::Frozen {
            unit: "build.scope".to_owned(),
            pid: 7,
            start: 9,
            name: "cc".to_owned(),
            path: crate::odd(b"/mnt/d\xe9"),
            at: 3.0,
            unrecorded: false,
        }],
        ..blank(2.0)
    };
    let told = serde_json::to_value(&status)
        .unwrap_or_else(|error| panic!("the status was refused: {error}"));
    let shown = serde_json::json!("/mnt/d\u{fffd}");
    assert_eq!(
        [
            &told["filesystems"][0]["path"],
            &told["last"]["path"],
            &told["passing"]["path"],
            &told["failed"]["path"],
            &told["frozen"][0]["path"],
        ],
        [&shown; 5],
        "a place the status names its disk didn't tell it by its text: {told}"
    );
    assert_eq!(
        (&told["frozen"][0]["unit"], &told["frozen"][0]["pid"]),
        (&serde_json::json!("build.scope"), &serde_json::json!(7)),
        "a frozen writer lost what the desktop thaws it by: {told}"
    );
}

/// Once a guard has written its own, a beat rewrites that, fresh.
#[test]
fn a_beat_rewrites_the_status_last_written_with_a_fresh_heartbeat() {
    let home = Home::new();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let written = home.status();
    fs::write(home.root.join("status.json"), r#"{ "heartbeat": 1 }"#).unwrap();
    guard.beating()();
    let beaten = home.status();
    assert!(wall() - beaten["heartbeat"].as_f64().unwrap() < 5.0);
    assert_eq!(beaten["says"], written["says"]);
    assert_eq!(
        beaten["filesystems"][0]["path"],
        written["filesystems"][0]["path"]
    );
}

/// A status of no disk that says nothing, written at `heartbeat`: what
/// a case builds its own on.
pub(crate) fn blank(heartbeat: f64) -> disk_guard::daemon::Status {
    disk_guard::daemon::Status {
        version: 2,
        heartbeat,
        says: String::new(),
        filesystems: Vec::new(),
        cleared: Vec::new(),
        last: None,
        remeasured: false,
        passing: None,
        failed: None,
        frozen: Vec::new(),
        writer: None,
        notice: None,
        holders: Vec::new(),
        holders_at: None,
        holders_owed_since: None,
        disks: Vec::new(),
        wont_run: std::collections::BTreeMap::new(),
        writers_unread: None,
        routine: None,
    }
}

/// A disk's estimates are remade from its fill's trend at every step, and
/// written each time they woke the desktop 26 times a minute for figures
/// it showed no differently (2026-10-31). They're news only once they
/// move far, or come or go.
#[test]
fn a_status_whose_estimates_only_drift_is_no_news() {
    use disk_guard::daemon::{FilesystemStatus, Moment, Status, news};
    let now = 1_000_000.0;
    let disk = |forecast: Option<f64>, fill: f64, full_in: f64, says: &str| FilesystemStatus {
        waiting: false,
        held: false,
        unmeasured: None,
        read: disk_guard::daemon::Moment::default(),
        path: PathBuf::from("/"),
        band: Band::Healthy,
        free: 500,
        total: 1000,
        size: 1000,
        used: 500,
        forecast,
        fill_per_hour: Some(fill),
        full_at: Some(now + full_in),
        nix_floor: None,
        floor_at: None,
        says: says.to_string(),
        exhausted: false,
    };
    let status = |one: FilesystemStatus, heartbeat: f64| Status {
        says: one.says.clone(),
        filesystems: vec![one],
        ..blank(heartbeat)
    };
    let said = "The disk has room.";
    let written = status(
        disk(Some(507_791.0), 205_352_626.0, 9_000_000.0, said),
        now - 5.0,
    );
    let drifted = status(disk(Some(508_357.0), 205_124_083.0, 9_000_817.0, said), now);
    assert!(!news(&written, &drifted, now), "half a percent is no news");
    // Every step's measure is a later one than the last.
    let mut again = status(disk(Some(507_791.0), 205_352_626.0, 9_000_000.0, said), now);
    again.filesystems[0].read = disk_guard::daemon::Moment { turn: 7, wall: now };
    assert!(
        !news(&written, &again, now),
        "a later measure that read the same room is news"
    );
    // So is every failed measure of an outage that stands: which
    // found it first and last is news to nobody, and why is.
    let unread = |began: u64, last: u64, why: &str| {
        let mut one = status(disk(None, 205_352_626.0, 9_000_000.0, said), now);
        let (began, last) = (
            Moment {
                turn: began,
                wall: now,
            },
            Moment {
                turn: last,
                wall: now,
            },
        );
        one.filesystems[0].unmeasured = Some(disk_guard::daemon::Unmeasured {
            since: now - 60.0,
            why: why.to_owned(),
            aside: None,
            began,
            last,
        });
        one
    };
    let found = unread(3, 3, "no room read");
    assert_eq!(
        [
            news(&found, &unread(5, 3, "no room read"), now),
            news(&found, &unread(3, 9, "no room read"), now),
            news(&found, &unread(3, 3, "gone"), now),
        ],
        [false, false, true],
        "a later failed measure of an outage that stands is news, by which measure found \
         it first or which last, or another reason it fails is none"
    );
    let moved = status(disk(Some(400_000.0), 205_124_083.0, 9_000_817.0, said), now);
    assert!(
        news(&written, &moved, now),
        "a forecast a fifth sooner is news"
    );
    let gone = status(disk(None, 205_124_083.0, 9_000_817.0, said), now);
    assert!(news(&written, &gone, now), "a forecast that goes is news");
    let told = status(
        disk(Some(508_357.0), 205_124_083.0, 9_000_817.0, "Now full."),
        now,
    );
    assert!(news(&written, &told, now), "what's said is news");
    // Nix's store's disk above Nix's floor counts to the floor instead.
    let floored = |floor_in: f64| FilesystemStatus {
        full_at: None,
        nix_floor: Some(100),
        floor_at: Some(now + floor_in),
        ..disk(Some(507_791.0), 205_352_626.0, 0.0, said)
    };
    let written = status(floored(9_000_000.0), now - 5.0);
    assert!(
        !news(&written, &status(floored(9_000_817.0), now), now),
        "half a percent nearer the floor is no news"
    );
    assert!(
        news(&written, &status(floored(7_000_000.0), now), now),
        "the floor a fifth sooner is news"
    );
}

/// A disk's counts move at every step and are said at each beat, so they
/// alone aren't news; its health read, or a disk coming or going, is.
#[test]
fn a_disks_counts_alone_are_no_news_and_its_health_or_a_disk_coming_is() {
    use disk_guard::daemon::{Status, news};
    use disk_guard::disks::DiskStatus;
    use disk_guard::units::float;
    let now = 1_000_000.0;
    let disk = |name: &str, written: u64, used: Option<u8>| DiskStatus {
        name: name.into(),
        written_this_boot: written,
        written_per_hour: Some(float(written) / 10.0),
        used_percent: used,
        // What it wrote in its life is read with its health, an hour
        // apart, so it moves with its wear here.
        written_in_life: used.map(|used| u64::from(used) * 20_000),
        hours_on: used.map(|used| u64::from(used) * 100),
        rated_wear_in: used.map(|_| float(written)),
    };
    let status = |disks: Vec<DiskStatus>, heartbeat: f64| Status {
        disks,
        ..blank(heartbeat)
    };
    let written = status(vec![disk("nvme0n1", 1000, Some(2))], now - 5.0);
    let counted = status(vec![disk("nvme0n1", 9000, Some(2))], now);
    assert!(!news(&written, &counted, now), "counts alone");
    let worn = status(vec![disk("nvme0n1", 9000, Some(3))], now);
    assert!(news(&written, &worn, now), "a percent more worn");
    let unread = status(vec![disk("nvme0n1", 9000, None)], now);
    assert!(news(&written, &unread, now), "its health gone unread");
    let more = status(
        vec![disk("nvme0n1", 9000, Some(2)), disk("sda", 10, None)],
        now,
    );
    assert!(news(&written, &more, now), "a disk come");
    let other = status(vec![disk("nvme1n1", 9000, Some(2))], now);
    assert!(news(&written, &other, now), "another disk");
}

#[test]
fn a_preview_reads_the_survey_the_last_pass_kept_rather_than_walking_again() {
    // On 9 November a plan walked every source itself and ran past 200
    // seconds on a full machine without a word.
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    let at = tick().wall;
    let mut daemon = home.guard(home.config("100%", "100%"));
    daemon.step(&tick(), &CALM).unwrap();
    assert!(!cold.exists(), "the pass took it");
    drop(daemon);
    let mut planner = home.guard(home.config("100%", "100%"));
    let (surveyed, kept) = planner
        .preview(&tick(), Some(Band::Filling), None, false)
        .unwrap();
    assert!(
        surveyed.is_some_and(|when| (when - at).abs() < 60.0),
        "it answers from the pass's survey: {surveyed:?}"
    );
    assert_eq!(kept[0].taken[0].path, cold, "as that survey saw it");
    let (surveyed, fresh) = planner
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    assert_eq!(surveyed, None, "asked fresh, it surveys");
    assert_eq!(fresh[0].taken, [], "and finds it gone");
}

// On 27 November the sizes surveys knew lived only in the running guard,
// so every restart's first survey walked every candidate again.
#[test]
fn a_restarted_guard_knows_the_sizes_its_last_whole_survey_kept() {
    let home = Home::new();
    let entry = home.cold_scratch("run-1");
    // Past the time a stamp must settle for, so the survey keeps its size.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let mut daemon = home.guard(home.config("0%", "100%"));
    daemon.step(&tick(), &CALM).unwrap();
    assert!(entry.exists(), "an upkeep pass took scratch with no window");
    let kept = home.root.join("state").join(disk_guard::sizes::FILE);
    assert!(kept.exists(), "the whole survey kept no sizes");
    drop(daemon);
    // Grown where its stamp doesn't read, and dated back, so only a
    // record could still say its old size.
    let out = entry.join("out");
    fs::write(&out, "x".repeat(65_536)).unwrap();
    touch(&out, 1_000_000_000);
    let sized = || {
        let mut planner = home.guard(home.config("0%", "100%"));
        let (_, fresh) = planner
            .preview(&tick(), Some(Band::Filling), None, true)
            .unwrap();
        let taken = fresh[0].taken.iter().find(|taken| taken.path == entry);
        taken.expect("the preview didn't take the entry").size
    };
    let known = sized();
    fs::remove_file(&kept).unwrap();
    let walked = sized();
    assert!(
        known < walked,
        "the restarted guard walked the entry again: {known} against {walked}"
    );
}

#[test]
fn pretending_free_space_bands_the_preview() {
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(home.config("50%", "60%"));
    let (_, short) = guard
        .preview(&tick(), None, Some(Size::Bytes(0)), true)
        .unwrap();
    assert_eq!(short[0].band, Band::Filling);
    assert_eq!(short[0].free, 0);
    assert_eq!(short[0].taken[0].path, cold);
    let total = short[0].total;
    let (_, roomy) = guard
        .preview(&tick(), None, Some(Size::Percent(100.0)), true)
        .unwrap();
    assert_eq!(roomy[0].free, total);
    let mut low = home.guard(home.config("1%", "2%"));
    let (_, banded) = low
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    assert!(
        banded[0].free < total / 100,
        "a band alone pretends free space just short of it: {} of {total}",
        banded[0].free
    );
    assert_eq!(banded[0].taken[0].path, cold);
    assert_eq!(roomy[0].band, Band::Healthy);
    assert!(
        roomy[0].taken.is_empty(),
        "scratch with no healthy window stays while healthy"
    );
    assert!(cold.exists());
}

#[test]
fn a_disk_in_a_band_is_answered_by_a_pass() {
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a day idle goes once filling: {:?}",
        home.journal()
    );
    let journal = home.journal();
    let action = journal
        .iter()
        .find(|line| line["event"] == "action")
        .unwrap();
    assert_eq!(action["path"], cold.to_str().unwrap());
    assert_eq!(action["outcome"], "reclaimed");
    let pass = journal.iter().find(|line| line["event"] == "pass").unwrap();
    assert_eq!(pass["band"], "filling");
    assert_eq!(pass["end"], "exhausted");
    let status = home.status();
    assert_eq!(status["filesystems"][0]["band"], "filling");
    assert!(status["heartbeat"].as_f64().unwrap() > 0.0);
    assert!(home.root.join("state/memory.json").exists());
    assert_eq!(status["version"], 2);
    let disk = &status["filesystems"][0];
    assert_eq!(
        disk["used"].as_u64().unwrap() + disk["free"].as_u64().unwrap(),
        disk["size"].as_u64().unwrap()
    );
    assert!(
        disk["says"].as_str().unwrap().contains("is filling"),
        "{disk}"
    );
    assert_eq!(
        status["says"], disk["says"],
        "the machine speaks for its one disk"
    );
    let cleared = &status["cleared"][0];
    assert_eq!(cleared["path"], cold.to_str().unwrap());
    assert_eq!(cleared["kind"], "scratch");
    assert!(
        cleared["says"]
            .as_str()
            .unwrap()
            .starts_with("Cleared scratch space, "),
        "{cleared}"
    );
}

// A folder named in another encoding, as one unpacked from an old archive
// is, stopped the guard at every pass that came to it: its journal line
// panicked before it was moved, and the guard started again 30 s on to
// the same folder.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_whose_name_isnt_utf8_is_cleared_and_told() {
    use std::os::unix::ffi::OsStrExt;
    let home = Home::new();
    let odd = home.cold_scratch(std::ffi::OsStr::from_bytes(b"caf\xe9"));
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !odd.exists(),
        "a folder whose name isn't UTF-8 stayed: {:?}",
        home.journal()
    );
    let shown = odd.to_string_lossy().into_owned();
    let journal = home.journal();
    assert!(
        journal.iter().any(|line| line["event"] == "action"
            && line["path"] == shown.as_str()
            && line["outcome"] == "reclaimed"),
        "its action wasn't journalled by its text: {journal:?}"
    );
    let cleared = &home.status()["cleared"][0];
    assert_eq!(
        cleared["path"],
        shown.as_str(),
        "the status file didn't list it by its text: {cleared}"
    );
}

// A guard that died with such a folder moved aside left a begin naming
// it by its bytes, and the next guard finds the very folder by them and
// empties it, though its text names none.
#[cfg(target_os = "linux")]
#[test]
fn what_a_guard_left_moved_aside_by_a_name_that_isnt_utf8_is_emptied() {
    use disk_guard::journal::{Journal, Line};
    let home = Home::new();
    let scratch = home.root.join("scratch");
    let entry = scratch.join(crate::odd(b"caf\xe9"));
    let trash = entry.join(".disk-guard-trash-abc123");
    fs::create_dir_all(trash.join("deep")).unwrap();
    fs::write(trash.join("deep/out"), "built").unwrap();
    // As the guard that died wrote it.
    Journal::new(&home.root.join("state/journal.jsonl"), 1 << 20)
        .write(&Line::Begin {
            at: 1.0,
            path: entry.clone(),
            root: scratch.clone(),
        })
        .unwrap();
    let begun = &home.journal()[0];
    assert_eq!(
        (&begun["path"], begun["path_raw"].is_array()),
        (&serde_json::json!(entry.to_string_lossy()), true),
        "the begin didn't name the folder by its text and its bytes, so this case \
         resumes nothing odd: {begun}"
    );
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !trash.exists(),
        "what was moved aside in a folder whose name isn't UTF-8 wasn't emptied: {:?}",
        home.journal()
    );
    assert!(entry.exists(), "more than what was moved aside went");
    let journal = home.journal();
    let resumed: Vec<_> = journal
        .iter()
        .filter(|line| line["kind"] == "resumed")
        .collect();
    assert_eq!(resumed.len(), 1, "not resumed once: {journal:?}");
    assert_eq!(
        (&resumed[0]["outcome"], &resumed[0]["path_raw"]),
        (&serde_json::json!("reclaimed"), &begun["path_raw"]),
        "its end didn't name the folder its begin did"
    );
    guard.step(&tick(), &CALM).unwrap();
    let resumptions = home
        .journal()
        .iter()
        .filter(|line| line["kind"] == "resumed")
        .count();
    assert_eq!(resumptions, 1, "what was resumed was resumed again");
}

/// A measure that ended at `wall`, its place among the guard's
/// measures unsaid.
fn read_at(wall: f64) -> disk_guard::daemon::Moment {
    disk_guard::daemon::Moment {
        wall,
        ..Default::default()
    }
}

/// A filling disk as a status says it, forecast to fill a minute
/// after 1900 at ten bytes a second.
fn filling_disk() -> disk_guard::daemon::FilesystemStatus {
    disk_guard::daemon::FilesystemStatus {
        waiting: false,
        held: false,
        unmeasured: None,
        read: disk_guard::daemon::Moment::default(),
        path: PathBuf::from("/"),
        band: Band::Filling,
        free: 200,
        total: 1000,
        size: 1000,
        used: 800,
        forecast: Some(60.0),
        fill_per_hour: Some(36_000.0),
        full_at: Some(1960.0),
        nix_floor: None,
        floor_at: None,
        says: String::new(),
        exhausted: false,
    }
}

/// The bands a fresh measure is judged by here, as shares of the disk.
fn shares() -> disk_guard::config::Bands {
    disk_guard::config::Bands {
        filling: Size::Percent(25.0),
        nearly_full: Size::Percent(10.0),
        critically_full: Size::Percent(4.0),
        target: Size::Percent(35.0),
    }
}

/// A healthy disk as a status says it, above the floor Nix keeps
/// and forecast to reach it a minute after 1900.
fn above_nixs_floor() -> disk_guard::daemon::FilesystemStatus {
    disk_guard::daemon::FilesystemStatus {
        waiting: false,
        held: false,
        unmeasured: None,
        read: disk_guard::daemon::Moment::default(),
        path: PathBuf::from("/"),
        band: Band::Healthy,
        free: 500,
        total: 1000,
        size: 1000,
        used: 500,
        forecast: None,
        fill_per_hour: Some(36_000.0),
        full_at: None,
        nix_floor: Some(100),
        floor_at: Some(1960.0),
        says: String::new(),
        exhausted: false,
    }
}

#[test]
fn a_fresh_measure_moves_the_band_a_status_shows() {
    use disk_guard::band::Space;
    let bands = shares();
    let space = |free| Space {
        total: 1000,
        free,
        btrfs: None,
    };
    // A beat measures during a long pass, and what it measures is
    // unmeasured no longer, whatever the step before the pass found.
    let mut status = disk_guard::daemon::FilesystemStatus {
        unmeasured: Some(disk_guard::daemon::Unmeasured {
            since: 1800.0,
            why: "no room read".to_owned(),
            aside: None,
            began: disk_guard::daemon::Moment::default(),
            last: disk_guard::daemon::Moment::default(),
        }),
        ..filling_disk()
    };
    status.measured(&space(210), &bands, read_at(1900.0), None);
    assert_eq!(
        status.unmeasured, None,
        "a disk a beat measured is still said as unmeasured"
    );
    assert_eq!(status.band, Band::Filling);
    assert_eq!(status.free, 210);
    assert_eq!(status.used, 790);
    assert_eq!(
        status.says,
        "The disk is filling, with 210 B free. \
         The guard is clearing builds and caches nobody has used lately. \
         At this rate it fills in 1 m.",
        "said again from the fresh measure, filling to the moment it was due"
    );
    assert_eq!(
        status.forecast,
        Some(60.0),
        "still the band it was made for"
    );
    status.measured(&space(300), &bands, read_at(1900.0), None);
    assert_eq!(status.band, Band::Healthy);
    assert_eq!(status.free, 300);
    assert_eq!(status.forecast, None);
    status.band = Band::Filling;
    status.exhausted = true;
    status.full_at = None;
    status.measured(&space(200), &bands, read_at(1900.0), None);
    assert!(status.exhausted, "the same band's pass still holds");
    assert!(
        status.says.contains("has cleared all it may"),
        "{}",
        status.says
    );
    status.measured(&space(50), &bands, read_at(1900.0), None);
    assert_eq!(status.band, Band::NearlyFull);
    assert!(!status.exhausted, "a worse band's pass hasn't run yet");
    assert!(
        status.says.contains("is clearing everything"),
        "{}",
        status.says
    );
    // Under a writers' hold a beat's measure works out whether the disk
    // waits from its band, whichever way the band moved.
    status.held = true;
    status.measured(&space(50), &bands, read_at(1900.0), None);
    assert!(!status.waiting, "a nearly full disk waited on a hold");
    assert!(
        status.says.contains("is clearing everything"),
        "{}",
        status.says
    );
    status.measured(&space(200), &bands, read_at(1900.0), None);
    assert_eq!(status.band, Band::Filling);
    assert!(status.waiting, "a held disk back to filling didn't wait");
    assert!(status.says.contains("waits to clear"), "{}", status.says);
}

/// Every reader of the status file takes `full_at` as a moment still to
/// come: the bar's Disks piece turned amber and said "full in 0 s" beside
/// 104 GiB free once a long pass outlived its forecast.
#[test]
fn a_fresh_measure_drops_a_forecast_whose_moment_has_passed() {
    use disk_guard::band::Space;
    let bands = shares();
    let mut status = filling_disk();
    let space = Space {
        total: 1000,
        free: 200,
        btrfs: None,
    };
    status.measured(&space, &bands, read_at(1960.0), None);
    assert_eq!(
        status.full_at, None,
        "a disk with room left at its forecast's moment hasn't filled"
    );
    assert!(
        !status.says.contains("fills in"),
        "said no fill once its moment passed: {}",
        status.says
    );
    // A time to Nix's floor goes the same way, since the broker passes it
    // on as a moment still to come. Its sentence was never said for a
    // moment already come, so only the moment is held here.
    status.nix_floor = Some(100);
    status.floor_at = Some(1960.0);
    status.measured(&space, &bands, read_at(1960.0), None);
    assert_eq!(
        status.floor_at, None,
        "a disk above Nix's floor at its forecast's moment hasn't reached it"
    );
}

// A beat stamps the status it writes again and counts a band's
// forecast down by as long as the last stamp stood, to nothing once
// its moment has passed: unstamped, a guard deep in a pass read as
// stopped, and a forecast stood still for as long as the pass ran.
#[test]
fn a_beat_stamps_the_status_and_counts_its_forecasts_down() {
    let mut status = disk_guard::daemon::Status {
        filesystems: vec![filling_disk()],
        ..blank(1900.0)
    };
    status.beats(1930.0);
    let within = (status.heartbeat, status.filesystems[0].forecast);
    status.beats(1990.0);
    assert_eq!(
        (within, status.heartbeat, status.filesystems[0].forecast),
        ((1930.0, Some(30.0)), 1990.0, None),
        "a beat thirty seconds on and one ninety on didn't each stamp the status, with \
         a minute's forecast counted down to thirty seconds and then gone"
    );
}

// When a disk reaches the floor Nix keeps is passed on as a moment
// still to come: kept at a beat that can't measure the disk, it
// counted down on a disk nobody could see.
#[test]
fn a_beat_that_cant_measure_a_disk_says_no_time_to_nixs_floor() {
    let mut status = above_nixs_floor();
    (status.forecast, status.full_at) = (Some(30.0), Some(2000.0));
    status.unread(
        &std::io::Error::other("no room read"),
        read_at(1900.0),
        None,
    );
    let ahead = (
        status.fill_per_hour,
        status.forecast,
        status.full_at,
        status.floor_at,
    );
    assert_eq!(
        (ahead, status.unmeasured.map(|said| said.since)),
        ((None, None, None, None), Some(1900.0)),
        "a beat that couldn't measure a disk left it a fill, a forecast, a time until \
         full or a time to Nix's floor, or didn't say it unmeasured since then"
    );
}

// What a failed beat set aside of a disk's fill is said again by the
// beat that reads, for as long as the fill is taken over: two hours.
// Held from above alone, a bound of minutes passed; a second failed
// beat carries what the first set aside.
#[test]
fn a_fill_set_aside_is_said_again_within_two_hours_and_not_past_them() {
    use disk_guard::band::Space;
    let bands = shares();
    let room = Space {
        total: 1000,
        free: 490,
        btrfs: None,
    };
    let failed = || std::io::Error::other("no room read");
    let again = |lasted: f64, twice: bool| {
        let mut status = above_nixs_floor();
        status.floor_at = Some(90_000.0);
        status.unread(&failed(), read_at(1900.0), None);
        if twice {
            status.unread(&failed(), read_at(1930.0), None);
        }
        let aside = (status.fill_per_hour, status.floor_at);
        status.measured(&room, &bands, read_at(1900.0 + lasted), None);
        (aside, status.fill_per_hour, status.floor_at)
    };
    let said = ((None, None), Some(36_000.0), Some(90_000.0));
    assert_eq!(
        [
            again(7199.0, false),
            again(7199.0, true),
            again(7201.0, false)
        ],
        [said, said, ((None, None), None, None)],
        "a beat that read a second short of two hours after the first that couldn't \
         didn't say the fill and the time to Nix's floor set aside, after one failed \
         beat or two, or one a second past them did"
    );
}

/// Above the free space Nix keeps, Nix collects before the disk fills, so
/// a fresh measure says when it reaches that floor; one at or under it
/// has reached it, and when it's full wasn't worked out.
#[test]
fn a_fresh_measure_above_nixs_floor_says_when_it_reaches_it() {
    use disk_guard::band::Space;
    let bands = shares();
    let space = |free| Space {
        total: 1000,
        free,
        btrfs: None,
    };
    let mut status = above_nixs_floor();
    status.measured(&space(490), &bands, read_at(1900.0), None);
    assert_eq!(
        status.says,
        "The disk has 490 B free. At this rate it reaches the 100 B Nix keeps free in 1 m, \
         where Nix collects its own garbage as it builds.",
        "above the floor, when it reaches it"
    );
    status.measured(&space(300), &bands, read_at(1900.0), None);
    status.measured(&space(100), &bands, read_at(1900.0), None);
    assert!(
        !status.says.contains("At this rate"),
        "at the floor, neither it nor when it fills: {}",
        status.says
    );
    // Worked out under the floor, it said when it fills, and a pass that
    // lifts it back above has Nix collecting, so it fills at no time told.
    status.floor_at = None;
    status.full_at = Some(1960.0);
    status.measured(&space(90), &bands, read_at(1900.0), None);
    assert!(
        status.says.contains("At this rate it fills in 1 m."),
        "under the floor, when it fills: {}",
        status.says
    );
    status.measured(&space(200), &bands, read_at(1900.0), None);
    assert!(
        !status.says.contains("At this rate"),
        "back above the floor, not when it fills: {}",
        status.says
    );
}

/// The heartbeat's fresh measures write the machine's sentence from the
/// room each filesystem tells, so it says what the filesystem's own does,
/// on either side of Nix's floor and across it.
#[test]
fn a_fresh_measures_machine_sentence_says_what_its_own_does() {
    use disk_guard::band::Space;
    use disk_guard::daemon::FilesystemStatus;
    use disk_guard::words::machine;
    let bands = shares();
    let space = |free| Space {
        total: 1000,
        free,
        btrfs: None,
    };
    let mut status = above_nixs_floor();
    let at_rate = |said: &str| said.split("At this rate").nth(1).map(str::to_owned);
    let agrees = |status: &FilesystemStatus, why: &str| {
        let said = machine(&[status.told(1900.0)], None);
        assert_eq!(
            at_rate(&said),
            at_rate(&status.says),
            "{why}: the machine said {said:?} where the disk said {:?}",
            status.says
        );
    };
    status.measured(&space(490), &bands, read_at(1900.0), None);
    agrees(&status, "above the floor");
    status.measured(&space(100), &bands, read_at(1900.0), None);
    agrees(&status, "at the floor");
    status.floor_at = None;
    status.full_at = Some(1960.0);
    status.measured(&space(90), &bands, read_at(1900.0), None);
    agrees(&status, "under the floor");
    status.measured(&space(200), &bands, read_at(1900.0), None);
    agrees(&status, "back above the floor");
}

/// A status counts to Nix's floor while above it with a time to reach
/// it, in its own sentence and the machine's, and to full at or under it.
#[test]
fn a_status_tells_the_time_to_nixs_floor_and_otherwise_to_full() {
    use disk_guard::words::{filesystem, machine};
    let mut status = above_nixs_floor();
    let floor = "it reaches the 100 B Nix keeps free in 1 m";
    let said = filesystem(&status.told(1900.0), None);
    assert!(said.contains(floor), "its own sentence: {said}");
    let said = machine(&[status.told(1900.0)], None);
    assert!(said.contains(floor), "the machine's sentence: {said}");
    status.free = 90;
    status.floor_at = None;
    status.full_at = Some(1960.0);
    let said = filesystem(&status.told(1900.0), None);
    assert!(
        said.contains("At this rate it fills in 1 m."),
        "under the floor, when it fills: {said}"
    );
    // Above the floor Nix collects before the disk fills, so a time to
    // full alone is told as no time at all.
    status.free = 500;
    let said = filesystem(&status.told(1900.0), None);
    assert!(
        !said.contains("At this rate"),
        "above the floor, not when it fills: {said}"
    );
}

#[test]
fn a_filesystem_is_named_by_where_it_is_mounted() {
    use disk_guard::pool::pool;
    use std::os::unix::fs::MetadataExt;
    let named = |home: &Home| {
        home.cold_scratch("run-1");
        home.guard(home.config("0%", "0%"))
            .step(&tick(), &CALM)
            .unwrap();
        PathBuf::from(home.status()["filesystems"][0]["path"].as_str().unwrap())
    };
    let device = |path: &Path| fs::metadata(path).unwrap().dev();
    let pooled = |path: &Path| pool(path).unwrap();
    let home = Home::new();
    let mount = named(&home);
    assert!(
        home.root.starts_with(&mount),
        "{mount:?} holds {:?}",
        home.root
    );
    assert_eq!(pooled(&mount), pooled(&home.root));
    if let Some(above) = mount.parent() {
        assert_ne!(
            pooled(above),
            pooled(&mount),
            "{mount:?} is the top of its filesystem"
        );
    }
    // A mount whose parent lies on another device, which a temporary
    // directory on the root filesystem can't show.
    let shm = Path::new("/dev/shm");
    if shm.is_dir() && device(shm) != device(Path::new("/dev")) {
        let home = Home::within(tempfile::tempdir_in(shm).unwrap());
        assert_eq!(named(&home), shm);
    }
}

/// Btrfs numbers each subvolume as a device of its own, but they share
/// the pool's space, so sources in two of them are on one filesystem.
#[test]
fn the_subvolumes_of_one_pool_are_watched_as_one_filesystem() {
    let home = Home::new();
    if !crate::pool::on_btrfs(&home.root) {
        eprintln!("skipped: {} isn't on Btrfs", home.root.display());
        return;
    }
    crate::pool::subvolume(&home.root, "scratch");
    home.cold_scratch("run-1");
    home.trashed("old", "2001-01-01T00:00:00");
    home.guard(home.config("0%", "0%"))
        .step(&tick(), &CALM)
        .unwrap();
    let filesystems = &home.status()["filesystems"];
    assert_eq!(filesystems.as_array().unwrap().len(), 1, "{filesystems}");
}

#[test]
fn a_band_is_answered_when_the_machine_could_not_spare_upkeep() {
    let home = Home::new();
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(home.config("100%", "100%"));
    let drained = Senses {
        power: Power {
            on_charger: false,
            battery: Some(5),
        },
        ..CALM
    };
    guard.step(&tick(), &drained).unwrap();
    assert!(!cold.exists());
}

#[test]
fn a_healthy_disk_gets_its_upkeep_and_then_rests() {
    let home = Home::new();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let recent = home.trashed("new.txt", "2999-01-01T00:00:00");
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(!expired.exists(), "trash kept past 30 days goes in upkeep");
    assert!(recent.exists());
    assert!(cold.exists(), "scratch without a healthy window stays");
    assert_eq!(home.status()["filesystems"][0]["band"], "healthy");
    let later = home.trashed("later.txt", "2020-01-01T00:00:00");
    guard.step(&tick(), &CALM).unwrap();
    assert!(later.exists(), "upkeep isn't due again for six hours");
    // A guard starting again remembers when upkeep last ran.
    let mut again = home.guard(home.config("0%", "0%"));
    again.step(&tick(), &CALM).unwrap();
    assert!(later.exists());
}

/// A user config watching cargo builds under `trees`, each tree cut by a
/// broker whose records are in `cut`, and a healthy disk.
pub(crate) fn owned_trees(home: &Home) -> Config {
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
             "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                        "target": "0%" }},
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{
               "src": {{ "kind": "cargo", "roots": ["{0}/trees"] }},
               "trash": {{ "kind": "trash", "path": "{0}/Trash" }},
               "workspaces": {{ "kind": "workspaces", "path": "{0}/workspaces",
                                "quests": "{0}/quests", "trees": "{0}/cut" }} }} }}"#,
        home.root.display()
    ))
    .unwrap()
}

/// A tree with a cargo build in it, held by process `pid`, which runs: the
/// build's one file.
pub(crate) fn held_tree(home: &Home, pid: u32) -> PathBuf {
    let tree = home.root.join("trees/app");
    fs::create_dir_all(tree.join("src")).unwrap();
    fs::write(tree.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
    let target = tree.join("target");
    fs::create_dir_all(target.join("debug")).unwrap();
    fs::write(
        target.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n# created by cargo\n",
    )
    .unwrap();
    fs::write(target.join("debug/app"), "x".repeat(8192)).unwrap();
    fs::create_dir_all(home.root.join("workspaces")).unwrap();
    fs::create_dir_all(home.root.join("quests")).unwrap();
    fs::create_dir_all(home.root.join("cut")).unwrap();
    let start = 9_000;
    let boot = disk_guard::sys::boot(Path::new("/proc/stat")).unwrap();
    let started = (boot.wall + disk_guard::units::float(start) / boot.ticks) * 1000.0;
    fs::write(
        home.root.join("cut/app.json"),
        format!(
            r#"{{"path":"{}","owners":[{{"pid":{pid},"startedAt":{started}}}]}}"#,
            tree.display()
        ),
    )
    .unwrap();
    let proc = home.root.join("proc");
    let me = unsafe { libc::geteuid() };
    let at = |file: &str| format!("{pid}/{file}");
    crate::procs::text(&proc, &at("stat"), &crate::procs::stat(pid, "pi", 0, start));
    crate::procs::text(
        &proc,
        &at("status"),
        &format!("Name:\tpi\nUid:\t{me}\t{me}\t{me}\t{me}\n"),
    );
    crate::procs::text(&proc, &at("cmdline"), "pi\0");
    crate::procs::text(&proc, &at("maps"), "");
    crate::procs::link(&proc, &at("cwd"), home.root.to_str().unwrap());
    crate::procs::link(&proc, &at("exe"), "/bin/pi");
    fs::create_dir_all(proc.join(at("fd"))).unwrap();
    target.join("debug/app")
}

#[test]
fn a_trees_build_goes_within_a_minute_of_its_last_holder_ending() {
    // Upkeep comes every six hours, but what an owner leaves is spent the
    // moment it ends: waiting for routine upkeep kept 190 GiB of builds
    // whose sessions had ended for hours on 27 October.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert!(built.exists(), "a held tree's build stays through upkeep");
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3630.0), &CALM).unwrap();
    assert!(built.exists(), "owners are looked at once a minute");
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(!built.exists(), "the build goes once its holder has ended");
}

#[test]
fn a_build_whose_holder_ended_goes_within_a_minute_however_lately_a_survey_walked() {
    // Surveys are spaced up to three hours apart, but what an owner leaves
    // is spent the moment it ends, and waiting would keep it for hours.
    let home = Home::new();
    let built = held_tree(&home, 400);
    surveyed_before(&home, wall(), 3600.0);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a build whose holder ended waited out the survey's spacing"
    );
}

#[test]
fn a_trees_end_surveys_that_tree_alone_and_leaves_upkeep_when_it_was() {
    // On 2 December each session's end brought upkeep's survey of every
    // source, 12 GB read to free nothing, six of them in three hours.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    let upkept = home.memory()["upkept"].clone();
    let expired = home.trashed("later.txt", "2020-01-01T00:00:00");
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(!built.exists(), "the build goes once its holder has ended");
    assert!(
        expired.exists(),
        "a tree's end brought upkeep, which takes trash past its days"
    );
    assert_eq!(
        home.memory()["upkept"],
        upkept,
        "upkeep stays due when it was"
    );
    let ended = home
        .journal()
        .into_iter()
        .rfind(|line| line["event"] == "pass")
        .unwrap();
    assert_eq!(ended["why"], "ended", "{ended}");
    let walk = walks(&home, "ended");
    assert!(
        walk.is_empty(),
        "an ended tree's pass came with a walk: {walk:?}"
    );
}

/// A tree with a build in it whose holder has ended, noted as ended in
/// the memory a guard of `home` starts from, beside a survey just
/// made: the build.
pub(crate) fn ended_tree(home: &Home) -> PathBuf {
    let built = held_tree(home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let memory = disk_guard::state::Memory {
        surveyed: Some((wall(), 3600.0)),
        ended: [home.root.join("trees/app")].into(),
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
    built
}

#[test]
fn a_guard_restarted_before_an_ended_tree_s_pass_still_takes_its_build() {
    // The trees noted as ended are kept, as the next look finds none newly
    // ended, and the spacing would keep the build for hours.
    let home = Home::new();
    let built = ended_tree(&home);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !built.exists(),
        "the noted tree's build waited out the spacing"
    );
    assert_eq!(
        home.memory().get("ended"),
        None,
        "what was noted was judged"
    );
}

#[test]
fn a_stop_during_an_ended_tree_s_pass_leaves_the_tree_noted_for_the_next_guard() {
    // The pass may have left the tree's other builds, and the guard after
    // it, finding no owner newly ended, would leave them to upkeep.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let taken = built.clone();
    guard.stop_when(Box::new(move || !taken.exists()));
    // Whether the step ends in the stop is not what is asked here.
    let _ = guard.step(&tick_at(3661.0), &CALM);
    assert!(!built.exists(), "the pass took the build before the stop");
    let tree = fs::canonicalize(home.root.join("trees/app")).unwrap();
    assert_eq!(
        home.memory()["ended"][0].as_str(),
        tree.to_str(),
        "a pass a stop cut short forgot its tree"
    );
}

#[test]
fn a_stop_during_an_ended_tree_s_survey_saves_the_tree_noted_itself() {
    // A stop in the survey ends the step before its own save, so the pass
    // must save the tree it put back, or the next guard never judges it.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.stop_when(Box::new(|| true));
    let stepped = guard.step(&tick_at(3661.0), &CALM);
    assert_eq!(
        stepped.map_err(|error| error.kind()).err(),
        Some(std::io::ErrorKind::Interrupted),
        "the stop didn't end the step in the survey"
    );
    assert!(built.exists(), "a pass a stop cut short took the build");
    let tree = fs::canonicalize(home.root.join("trees/app")).unwrap();
    assert_eq!(
        home.memory()["ended"][0].as_str(),
        tree.to_str(),
        "a survey a stop cut short left its tree unsaved"
    );
    // Told at work from before its survey, so the stop leaves its start
    // with nothing after it, and the telling ended.
    let journal = home.journal();
    let started = journal
        .iter()
        .rposition(|line| line["event"] == "start" && line["why"] == "ended");
    assert!(
        started.is_some_and(|at| journal.len() == at + 1),
        "an ended tree's pass cut short journalled no start, or more after it: {journal:?}"
    );
    assert!(
        home.status()["passing"].is_null(),
        "an ended tree's pass cut short was still told at work: {}",
        home.status()["passing"]
    );
}

/// A tree whose owner ended with no builds left in it is surveyed and
/// runs no pass, which its journal says apart from a pass cut short.
#[test]
fn an_ended_tree_with_nothing_to_take_journals_its_walk() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(built.parent().unwrap().parent().unwrap()).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    let journal = home.journal();
    let started = journal
        .iter()
        .rposition(|line| line["event"] == "start" && line["why"] == "ended");
    let walked = journal
        .iter()
        .rposition(|line| line["event"] == "walk" && line["step"] == "ended");
    assert!(
        started.is_some_and(|at| walked > Some(at)),
        "an ended tree's survey that found nothing journalled no start and walk after it: \
         {journal:?}"
    );
    assert!(
        journal
            .iter()
            .all(|line| line["event"] != "pass" || line["why"] != "ended"),
        "an ended tree with nothing in it ran a pass: {journal:?}"
    );
    assert!(
        home.status()["passing"].is_null(),
        "an ended tree's survey that found nothing left its telling: {}",
        home.status()["passing"]
    );
}

#[test]
fn a_guard_restarted_before_an_ended_owner_s_builds_were_judged_still_takes_them() {
    // A stop cuts a survey short and saves the guard's memory, and the
    // guard after it, finding no owner newly ended, would otherwise wait
    // out the spacing with the builds still there.
    for spent_due in [true, false] {
        let home = Home::new();
        let built = held_tree(&home, 400);
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        let memory = disk_guard::state::Memory {
            surveyed: Some((wall(), 3600.0)),
            spent_due,
            ..Default::default()
        };
        disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
        let mut guard = home.guard(owned_trees(&home));
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            !spent_due,
            "with an ended owner's builds kept as due: {spent_due}"
        );
    }
}

#[test]
fn a_filling_disk_spaces_its_surveys_again_once_one_judged_what_an_owner_left() {
    // A disk past healthy never gets upkeep, so builds an owner left must
    // stop going past the spacing once a pass has judged them, or every
    // step would walk every source.
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let memory = disk_guard::state::Memory {
        surveyed: Some((wall(), 3600.0)),
        spent_due: true,
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
    let mut guard = home.guard(home.config("100%", "100%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        home.journal().iter().any(|line| line["event"] == "pass"),
        "builds an owner left waited out the spacing"
    );
    assert_eq!(
        home.memory()["spent_due"],
        false,
        "a filling disk's pass after a whole survey left what owners left due"
    );
}

#[test]
fn a_new_boot_makes_upkeep_due_and_a_restart_does_not() {
    // A boot ends every program, so what they left in temp is spent; a
    // guard merely restarting in the same boot ends nothing.
    let home = Home::new();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    assert!(!expired.exists(), "the first guard's upkeep");
    let later = home.trashed("later.txt", "2020-01-01T00:00:00");
    let mut again = home.guard(home.config("0%", "0%"));
    again.step(&tick(), &CALM).unwrap();
    assert!(later.exists(), "the same boot and guard owe no upkeep");
    let rebooted = Tick {
        boot: "another".into(),
        wall: wall() + 7200.0,
        ..tick()
    };
    let mut booted = home.guard(home.config("0%", "0%"));
    booted.step(&rebooted, &CALM).unwrap();
    assert!(!later.exists(), "a new boot makes upkeep due");
}

#[test]
fn upkeep_the_system_daemon_could_not_vouch_for_comes_again_soon() {
    // A switch restarts both guards, and on 28 October the user guard's
    // upkeep began in the seven seconds the system's was down: it kept
    // 3,036 temp entries for a process of root's it couldn't read, and
    // would have left them for six hours.
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let mut guard = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
    guard.step(&tick(), &CALM).unwrap();
    assert!(built.exists(), "kept while nothing vouches for process 300");
    let at = |seconds: f64| Tick {
        wall: wall() + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let _heard = fake_system(&socket, false);
    guard.step(&at(60.0), &CALM).unwrap();
    assert!(
        built.exists(),
        "an unheard system daemon costs a pass now and then, not every minute"
    );
    guard.step(&at(660.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "upkeep comes again once the system daemon can vouch"
    );
}

#[test]
fn a_tree_kept_for_its_use_is_explained_as_kept_and_why() {
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let target = deps.parent().unwrap().parent().unwrap().to_owned();
    // cargo, building in the checkout.
    let proc = home.root.join("proc");
    let me = unsafe { libc::geteuid() };
    crate::procs::text(&proc, "400/stat", &crate::procs::stat(400, "cargo", 0, 90));
    crate::procs::text(
        &proc,
        "400/status",
        &format!("Name:\tcargo\nUid:\t{me}\t{me}\t{me}\t{me}\n"),
    );
    crate::procs::text(&proc, "400/cmdline", "cargo\0build\0");
    crate::procs::text(&proc, "400/maps", "");
    crate::procs::link(&proc, "400/cwd", target.join("debug").to_str().unwrap());
    crate::procs::link(&proc, "400/exe", "/bin/cargo");
    fs::create_dir_all(proc.join("400/fd")).unwrap();
    let mut guard = home.guard(config);
    let inside = deps.join(format!("libapp-{OLD}.rlib"));
    let explained = guard.explain(&tick(), &inside).unwrap();
    assert_eq!(
        explained,
        Explained::Kept {
            path: target,
            used: disk_guard::activity::Use::Busy(400)
        }
    );
}

/// A committed checkout with a build, and a config whose predicate says
/// every checkout is finished, writing to the file returned each time
/// it's asked.
fn merged_app(home: &Home) -> (impl Fn() -> Config, PathBuf) {
    use crate::finished::git;
    use std::os::unix::fs::PermissionsExt;
    home.replaced_build("0%");
    let app = home.root.join("src/app");
    git(&app, &["init", "-q", "-b", "work"]);
    git(
        &app,
        &["remote", "add", "origin", "https://example.com/app.git"],
    );
    git(&app, &["add", "Cargo.toml"]);
    git(&app, &["commit", "-q", "-m", "one"]);
    let asked = home.root.join("asked");
    let predicate = home.root.join("merged");
    fs::write(
        &predicate,
        format!(
            "#!/bin/sh\necho asked >> {}\necho '{{\"finished\": true}}'\n",
            asked.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&predicate, fs::Permissions::from_mode(0o755)).unwrap();
    let root = home.root.clone();
    let config = move || {
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "notify": false,
                 "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                            "target": "0%" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{
                   "src": {{ "kind": "cargo", "roots": ["{0}/src"] }},
                   "merged": {{ "kind": "finished", "remote": "^https://example\\.com/",
                                "command": ["{1}"], "timeout": "5s" }} }} }}"#,
            root.display(),
            predicate.display()
        ))
        .unwrap()
    };
    (config, asked)
}

fn times_asked(asked: &Path) -> usize {
    fs::read_to_string(asked)
        .unwrap_or_default()
        .lines()
        .count()
}

#[test]
fn a_predicates_answer_is_kept_for_the_next_guard() {
    let home = Home::new();
    let (config, asked) = merged_app(&home);
    let mut first = home.guard(config());
    first.step(&tick(), &CALM).unwrap();
    assert_eq!(times_asked(&asked), 1, "routine upkeep asks once");
    drop(first);
    let mut second = home.guard(config());
    second
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    assert_eq!(times_asked(&asked), 1, "a finished head is known still");
}

#[test]
fn a_checkout_with_work_not_committed_is_never_finished() {
    // On 28 October a session went on editing a tree whose head had just
    // merged, and the guard took its packages from under it twice.
    let home = Home::new();
    let (config, asked) = merged_app(&home);
    let manifest = home.root.join("src/app/Cargo.toml");
    fs::write(&manifest, "[package]\nname = \"app2\"\n").unwrap();
    let mut guard = home.guard(config());
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(times_asked(&asked), 0, "its head isn't what's in it");
}

#[test]
fn a_held_snapshots_build_goes_an_hour_after_its_last_use() {
    // A gate's snapshot is held by the session that cut it, which goes on
    // working long after the gate: on 17 November 34 such snapshots held
    // 86 GiB of builds on a filling disk. A worktree held as long keeps its
    // build, since a person may come back to edit it.
    for shareable in [true, false] {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let record = home.root.join("cut/app.json");
        let body = fs::read_to_string(&record).unwrap().replacen(
            '{',
            &format!(r#"{{"identity":{{"key":"app","shareable":{shareable}}},"#),
            1,
        );
        fs::write(&record, body).unwrap();
        let mut guard = home.guard(owned_trees(&home));
        guard.step(&tick(), &CALM).unwrap();
        assert!(built.exists(), "a held tree's build stays while it's fresh");
        // Trash long expired goes at any upkeep, so whether it's still
        // there says whether one came.
        let probe = home.trashed("old.txt", "2001-09-09T01:46:40");
        let after = |seconds: f64| Tick {
            wall: tick().wall + seconds,
            monotonic: 3_600.0 + seconds,
            ..tick()
        };
        guard.step(&after(1_800.0), &CALM).unwrap();
        assert!(probe.exists(), "no upkeep comes before the hour");
        assert!(built.exists(), "half an hour unused, the build stays");
        guard.step(&after(3_700.0), &CALM).unwrap();
        if shareable {
            assert!(!probe.exists(), "the snapshot's hour made upkeep due");
            assert!(
                !built.exists(),
                "a snapshot's build goes after an idle hour"
            );
        } else {
            assert!(probe.exists(), "a worktree's build makes nothing due");
            guard.step(&after(7.0 * 3_600.0), &CALM).unwrap();
            assert!(!probe.exists(), "routine upkeep came");
            assert!(built.exists(), "a worktree's build stays through upkeep");
        }
    }
}

#[test]
fn a_builds_disk_past_its_budget_makes_upkeep_due_at_most_hourly() {
    // On 17 November a shared builds disk held 63 GiB against the 20 its
    // budget allows while the root disk was healthy, so no band, and no
    // holder's end, brought the upkeep that would hold it to its budget.
    for (budget, past) in [("1", true), (r#""100%""#, false)] {
        let home = Home::new();
        fs::create_dir_all(home.root.join("builds")).unwrap();
        let config = Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "notify": false,
                 "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                            "target": "0%" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{
                   "builds": {{ "kind": "cargo", "roots": ["{0}/builds"], "depth": 2,
                                "budget": {budget} }},
                   "trash": {{ "kind": "trash", "path": "{0}/Trash" }} }} }}"#,
            home.root.display()
        ))
        .unwrap();
        let mut guard = home.guard(config);
        let after = |seconds: f64| Tick {
            wall: tick().wall + seconds,
            monotonic: 3_600.0 + seconds,
            ..tick()
        };
        // Trash long expired goes at any upkeep, so whether it's still
        // there says whether one came.
        let probe = || home.trashed("old.txt", "2001-09-09T01:46:40");
        let first = probe();
        guard.step(&after(0.0), &CALM).unwrap();
        guard.step(&after(61.0), &CALM).unwrap();
        assert!(!first.exists(), "the guard's first upkeep ran");
        let within = probe();
        guard.step(&after(1_800.0), &CALM).unwrap();
        assert!(
            within.exists(),
            "a disk still past its budget asks again only an hour on"
        );
        guard.step(&after(3_800.0), &CALM).unwrap();
        assert_eq!(
            !within.exists(),
            past,
            "a disk past its budget makes upkeep due an hour on; one within it doesn't"
        );
    }
}

#[test]
fn a_snapshot_cut_since_the_last_survey_is_looked_at_an_hour_on() {
    // On 17 November a gate's snapshot was cut, and built in, after the
    // guard's upkeep, so no survey had timed its build's hour, and it
    // would have waited six for routine upkeep.
    let home = Home::new();
    let mut guard = home.guard(owned_trees(&home));
    let after = |seconds: f64| Tick {
        wall: tick().wall + seconds,
        monotonic: 3_600.0 + seconds,
        ..tick()
    };
    // The first step starts the guard; the second is its first upkeep,
    // which the probe's going shows.
    let probe = home.trashed("old.txt", "2001-09-09T01:46:40");
    guard.step(&after(0.0), &CALM).unwrap();
    guard.step(&after(61.0), &CALM).unwrap();
    assert!(!probe.exists(), "upkeep ran before the snapshot was cut");
    let built = held_tree(&home, 400);
    let record = home.root.join("cut/app.json");
    let body = fs::read_to_string(&record).unwrap().replacen(
        '{',
        r#"{"identity":{"key":"app","shareable":true},"#,
        1,
    );
    fs::write(&record, body).unwrap();
    guard.step(&after(122.0), &CALM).unwrap();
    assert!(built.exists(), "a fresh snapshot's build stays");
    guard.step(&after(3_900.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a snapshot cut after upkeep loses its idle build an hour on"
    );
}

#[test]
fn a_held_trees_build_stays_though_its_branch_merged() {
    // On 12 November a session merged its branch and went on in the tree
    // its broker recorded it holding, and twice the guard took the tree's
    // packages within the half hour after a merge.
    use crate::finished::git;
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let built = held_tree(&home, 400);
    let app = home.root.join("trees/app");
    git(&app, &["init", "-q", "-b", "work"]);
    git(
        &app,
        &["remote", "add", "origin", "https://example.com/app.git"],
    );
    git(&app, &["add", "Cargo.toml"]);
    git(&app, &["commit", "-q", "-m", "one"]);
    let predicate = home.root.join("merged");
    fs::write(&predicate, "#!/bin/sh\necho '{\"finished\": true}'\n").unwrap();
    fs::set_permissions(&predicate, fs::Permissions::from_mode(0o755)).unwrap();
    let mut config = owned_trees(&home);
    let merged = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{
               "merged": {{ "kind": "finished", "remote": "^https://example\\.com/",
                            "command": ["{1}"], "timeout": "5s" }} }} }}"#,
        home.root.display(),
        predicate.display()
    ))
    .unwrap();
    config.sources.extend(merged.sources);
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        built.exists(),
        "a tree held by a running process was taken as finished by its branch"
    );
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a merged tree's build stayed once its holder had ended"
    );
}

#[test]
fn a_preview_leaves_a_damaged_memory_as_it_found_it() {
    let home = Home::new();
    fs::write(home.root.join("state/memory.json"), "{ \"learned\": ").unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard
        .preview(&tick(), Some(Band::Filling), None, true)
        .unwrap();
    let kept = fs::read_to_string(home.root.join("state/memory.json")).unwrap();
    assert_eq!(kept, "{ \"learned\": ");
    assert!(!home.root.join("state/memory.json.damaged").exists());
}

#[test]
fn a_damaged_memory_is_set_aside_and_begun_afresh() {
    let home = Home::new();
    fs::write(home.root.join("state/memory.json"), "{ \"learned\": ").unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let kept = fs::read_to_string(home.root.join("state/memory.json.damaged")).unwrap();
    assert_eq!(kept, "{ \"learned\": ");
    let fresh: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(home.root.join("state/memory.json")).unwrap())
            .unwrap();
    assert_eq!(fresh["version"], 1);
}

#[test]
fn upkeep_waits_for_a_machine_that_can_spare_it() {
    let home = Home::new();
    let expired = home.trashed("old.txt", "2020-01-01T00:00:00");
    let mut guard = home.guard(home.config("0%", "0%"));
    let saving = Senses {
        saver: true,
        ..CALM
    };
    guard.step(&tick(), &saving).unwrap();
    assert!(expired.exists());
    guard.step(&tick(), &CALM).unwrap();
    assert!(!expired.exists());
}

/// A service manager that freezes nothing, saying what it was asked.
#[derive(Clone, Default)]
pub(crate) struct Manager {
    calls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// What each scope it was asked to freeze a writer in was described as.
    described: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// Whether what it froze stays frozen, until somebody thaws it.
    thawed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Whether its next freeze fails, the writer left in its scope.
    fails: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Whether it refuses every thaw.
    thaw_fails: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// How many questions of whether a unit is frozen it leaves unanswered.
    unanswering: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// The units it never says are frozen or not, nor thaws.
    silent: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<String>>>,
    /// The units it was asked whether frozen, in order.
    asked: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// Whether it fails to list the guard's scopes.
    unlisting: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// How many times it was asked to list them.
    listings: std::sync::Arc<std::sync::atomic::AtomicU32>,
    /// The units it froze and hasn't thawed.
    held: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<String>>>,
    /// The guard's scopes it has running, listed beside those it holds.
    running: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<String>>>,
    /// The units it calls thawing: not frozen, but maybe still stopped.
    thawing: std::sync::Arc<std::sync::Mutex<std::collections::BTreeSet<String>>>,
    /// The guard's memory file, and what it read there as it was asked to
    /// freeze, as the guard had saved it by then.
    memory: std::sync::Arc<std::sync::Mutex<(Option<PathBuf>, Option<String>)>>,
}

impl Manager {
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    /// Freezes `unit` unless it's to fail, reading the guard's memory first.
    fn frozen_now(&self, unit: &str) -> Result<(), String> {
        let mut memory = self.memory.lock().unwrap();
        if let Some(path) = memory.0.clone() {
            memory.1 = fs::read_to_string(path).ok();
        }
        if self.fails.swap(false, std::sync::atomic::Ordering::Relaxed) {
            return Err("Freeze cancelled".to_owned());
        }
        self.held.lock().unwrap().insert(unit.to_owned());
        Ok(())
    }
}

impl disk_guard::freezer::Freeze for Manager {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String> {
        self.described.lock().unwrap().push(description.to_owned());
        self.calls
            .lock()
            .unwrap()
            .push(format!("freeze {unit} {pids:?}"));
        self.frozen_now(unit)
    }

    fn freeze_in_place(&mut self, unit: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("in place {unit}"));
        self.frozen_now(unit)
    }

    fn thaw(&mut self, unit: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("thaw {unit}"));
        if self.thaw_fails.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(format!("Unit {unit} not loaded."));
        }
        if self.silent.lock().unwrap().contains(unit) {
            return Err("Connection reset by peer".to_owned());
        }
        self.held.lock().unwrap().remove(unit);
        Ok(())
    }

    fn frozen(&mut self, unit: &str) -> Result<bool, String> {
        self.asked.lock().unwrap().push(unit.to_owned());
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        let unanswering = &self.unanswering;
        let unanswered = unanswering.try_update(relaxed, relaxed, |left| left.checked_sub(1));
        if unanswered.is_ok() || self.silent.lock().unwrap().contains(unit) {
            return Err("Connection reset by peer".to_owned());
        }
        let thawed = self.thawed.load(std::sync::atomic::Ordering::Relaxed);
        Ok(!thawed && self.held.lock().unwrap().contains(unit))
    }

    fn may_be_frozen(&mut self, unit: &str) -> Result<bool, String> {
        let frozen = self.frozen(unit)?;
        Ok(frozen || self.thawing.lock().unwrap().contains(unit))
    }

    fn ours(&mut self) -> Result<Vec<String>, String> {
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        self.listings.fetch_add(1, relaxed);
        if self.unlisting.load(relaxed) {
            return Err("Connection reset by peer".to_owned());
        }
        // systemd lists a scope in every state it has, thawing among them.
        let held = self.held.lock().unwrap().clone();
        let running = self.running.lock().unwrap().clone();
        let thawing = self.thawing.lock().unwrap().clone();
        Ok(held.into_iter().chain(running).chain(thawing).collect())
    }
}

impl Home {
    /// A config whose disk is critically full, or healthy, with an empty scratch
    /// source on it, so a pass finds nothing to take.
    fn critically_full(&self, critically_full: bool) -> Config {
        let share = if critically_full { "100%" } else { "0%" };
        fs::create_dir_all(self.root.join("scratch")).unwrap();
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
                 "bands": {{ "filling": "{share}", "nearly_full": "{share}",
                            "critically_full": "{share}", "target": "{share}" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{ "scratch": {{ "kind": "scratch", "path": "{0}/scratch" }} }} }}"#,
            self.root.display()
        ))
        .unwrap()
    }

    /// A process of the account's in `cgroup`, with a child, writing a
    /// file on the guarded disk, having written `written` bytes so far.
    pub(crate) fn writer(&self, pid: u32, cgroup: &str, written: u64) {
        let proc = self.root.join("proc");
        let me = unsafe { libc::geteuid() };
        for (pid, parent, name) in [(pid, 1, "dd"), (pid + 1, pid, "dd-helper")] {
            let at = |file: &str| format!("{pid}/{file}");
            let mut fields = vec!["0".to_string(); 49];
            fields[0] = "S".into();
            fields[1] = parent.to_string();
            fields[19] = "500".into();
            crate::procs::text(
                &proc,
                &at("stat"),
                &format!("{pid} ({name}) {}\n", fields.join(" ")),
            );
            crate::procs::text(
                &proc,
                &at("status"),
                &format!("Name:\t{name}\nUid:\t{me}\t{me}\t{me}\t{me}\n"),
            );
            crate::procs::text(&proc, &at("cmdline"), name);
            crate::procs::text(&proc, &at("cgroup"), &format!("0::{cgroup}\n"));
            // The child writes nothing itself.
            let mine = if parent == 1 { written } else { 0 };
            crate::procs::text(&proc, &at("io"), &format!("write_bytes: {mine}\n"));
        }
        let out = self.root.join("filling");
        fs::write(&out, "x").unwrap();
        let fd = proc.join(format!("{pid}/fd/3"));
        if fd.symlink_metadata().is_err() {
            crate::procs::link(&proc, &format!("{pid}/fd/3"), out.to_str().unwrap());
        }
    }

    pub(crate) fn memory(&self) -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(self.root.join("state/memory.json")).unwrap())
            .unwrap()
    }

    /// What uses each source, as a guard started now would read what the
    /// last kept: the whole, and each change kept since.
    pub(crate) fn uses(&self) -> Uses {
        disk_guard::uses_kept::read(&self.root.join("state")).0
    }
}

fn uid() -> u32 {
    unsafe { libc::geteuid() }
}

fn app(uid: u32) -> String {
    format!("/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/app-kitty.scope")
}

const GIB: u64 = 1 << 30;

/// Steps `guard` as a runaway writer fills its disk: a step with nothing
/// to take, then one 30 seconds later after 2 GiB more.
fn running_away(home: &Home, guard: &mut Guard, cgroup: &str) {
    running_away_from(home, guard, cgroup, wall());
}

/// As `running_away`, its first step at the time `start`, so a case that
/// turns on the seconds between its steps gives them all.
fn running_away_from(home: &Home, guard: &mut Guard, cgroup: &str, start: f64) {
    home.writer(700, cgroup, 0);
    let first = Tick {
        wall: start,
        ..tick()
    };
    guard.step(&first, &CALM).unwrap();
    home.writer(700, cgroup, 2 * GIB);
    let later = Tick {
        wall: start + 30.0,
        monotonic: 3630.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
}

#[test]
fn critically_full_with_nothing_left_the_runaway_writer_is_frozen_with_its_children() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &app(uid()));
    assert_eq!(
        manager.calls(),
        ["freeze disk-guard-freeze-700.scope [700, 701]"]
    );
    let described = manager.described.lock().unwrap().clone();
    assert!(
        matches!(described.as_slice(), [scope] if scope.starts_with(
            "\"dd\" (pid 700), frozen by disk-guard for filling /"
        )),
        "the scope a writer is frozen in wasn't described by its name, quoted: {described:?}"
    );
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["name"], "dd", "{frozen}");
    assert_eq!(frozen[0]["unit"], "disk-guard-freeze-700.scope");
    assert!(
        home.journal().iter().any(|line| line["kind"] == "freeze"),
        "{:?}",
        home.journal()
    );
}

/// Each look a guard made of a file process 700 has open.
type FileLooks = std::sync::Arc<std::sync::Mutex<Vec<PathBuf>>>;

/// Has `guard` note each look it makes of a file process 700 has
/// open, the first of them answered as on another disk where
/// `elsewhere`: whichever file the folder lists first.
fn looks_at_its_files(home: &Home, guard: &mut Guard, elsewhere: bool) -> FileLooks {
    let looks = FileLooks::default();
    let (looked, files) = (looks.clone(), home.root.join("proc/700/fd"));
    guard.lookup_with(std::sync::Arc::new(move |path| {
        if !path.starts_with(&files) {
            return disk_guard::pool::pool(path);
        }
        let mut looked = looked.lock().unwrap();
        looked.push(path.to_owned());
        let other = elsewhere && looked.len() == 1;
        disk_guard::pool::pool(if other { Path::new("/dev/null") } else { path })
    }));
    looks
}

// The freeze is what a full disk waits for: the walk of the
// writer's files ends at the first on the disk full with nothing
// left. Walked whole first, a file past that one, on a disk that
// wouldn't answer, held the freeze off for as long as it didn't.
// Ended at its first file on any disk, a writer whose first is its
// terminal's was never frozen.
#[test]
fn a_runaway_is_frozen_at_the_first_of_its_files_on_the_full_disk() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    let (proc, filling) = (home.root.join("proc"), home.root.join("filling"));
    for more in ["700/fd/4", "700/fd/5"] {
        crate::procs::link(&proc, more, filling.to_str().unwrap());
    }
    let looks = looks_at_its_files(&home, &mut guard, true);
    running_away(&home, &mut guard, &app(uid()));
    let looks = looks.lock().unwrap().len();
    assert_eq!(
        (manager.calls().len(), looks),
        (1, 2),
        "a runaway with three files open, the first walked on another disk and the \
         rest on the full one, wasn't frozen; or was only after more of its files \
         were looked up than up to the first on the full disk"
    );
}

/// Two disks full with nothing left, the scratch folder's numbered
/// `scratch` and the one beside it `beside`, and a runaway with
/// three files open, the look of each answered as on the lower
/// numbered of the two where `lower` says so of how many looks
/// came before it. Answers how many disks the guard keeps, which
/// folder's disk the runaway is frozen for, none where it isn't
/// frozen, and how many of its files were looked up.
fn frozen_between(
    (scratch, beside): (u64, u64),
    lower: fn(usize) -> bool,
) -> (usize, Option<&'static str>, usize) {
    let home = Home::new();
    let manager = Manager::default();
    let folders = (home.root.join("scratch"), home.root.join("other"));
    let named = folders.clone();
    fs::create_dir_all(&folders.0).unwrap();
    fs::create_dir_all(&folders.1).unwrap();
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
             "bands": {{ "filling": "100%", "nearly_full": "100%",
                        "critically_full": "100%", "target": "100%" }},
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{ "scratch": {{ "kind": "scratch", "path": "{0}/scratch" }},
                          "other": {{ "kind": "scratch", "path": "{0}/other" }} }} }}"#,
        home.root.display()
    ))
    .unwrap();
    let mut guard = home.guard(config);
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    let (proc, filling) = (home.root.join("proc"), home.root.join("filling"));
    for more in ["700/fd/4", "700/fd/5"] {
        crate::procs::link(&proc, more, filling.to_str().unwrap());
    }
    let (looks, files) = (FileLooks::default(), proc.join("700/fd"));
    let looked = looks.clone();
    guard.lookup_with(std::sync::Arc::new(move |path| {
        if path.starts_with(&files) {
            let mut looked = looked.lock().unwrap();
            looked.push(path.to_owned());
            let lower = lower(looked.len() - 1);
            let (low, high) = (scratch.min(beside), scratch.max(beside));
            return Ok(if lower { low } else { high });
        }
        match path {
            path if path.starts_with(&folders.0) => Ok(scratch),
            path if path.starts_with(&folders.1) => Ok(beside),
            path => disk_guard::pool::pool(path),
        }
    }));
    running_away(&home, &mut guard, &app(uid()));
    let status = home.status();
    let disks = status["filesystems"].as_array().unwrap().len();
    let frozen = status["frozen"][0]["path"].as_str();
    let frozen = frozen.map(|path| match Path::new(path) {
        path if path == named.0 => "scratch",
        path if path == named.1 => "other",
        _ => "neither",
    });
    (disks, frozen, looks.lock().unwrap().len())
}

// Two disks full with nothing left: a runaway is frozen for the
// first of them, as the guard keeps its disks, that it has a file
// open on, whichever of its files the folder lists first, and its
// files are walked no further than the first on the first of the
// two. Frozen for the disk of the first file met, the disk a
// writer was thawed for went by the order its files were listed
// in; walked until a file was found on each, one on a disk that
// wouldn't answer held the freeze off; and looked for on the first
// alone, a runaway filling the second was never frozen.
#[test]
fn a_runaway_on_two_full_disks_is_frozen_for_the_first_the_guard_keeps() {
    // Numbers no device has, the scratch folder's the lower and
    // then the higher, so neither order is the machine's to give.
    let (low, high) = (u64::MAX - 2, u64::MAX - 1);
    let later_first: fn(usize) -> bool = |before| before > 0;
    let walks = [later_first, |_| true, |_| false];
    let read =
        [(low, high), (high, low)].map(|numbers| walks.map(|lower| frozen_between(numbers, lower)));
    assert_eq!(
        read,
        [
            [
                (2, Some("scratch"), 2),
                (2, Some("scratch"), 1),
                (2, Some("other"), 3)
            ],
            [
                (2, Some("other"), 2),
                (2, Some("other"), 1),
                (2, Some("scratch"), 3)
            ]
        ],
        "of two disks full with nothing left, a runaway whose first file walked is \
         on the later and the rest on the first wasn't frozen for the first at its \
         second file; or one with every file on the first wasn't at its first; or \
         one with every file on the later wasn't frozen for the later, all three \
         looked up; with the scratch folder's disk the first, and then the later"
    );
}

// A writer's files are walked for a freeze alone. On a disk short
// of room but not full with nothing left there is none to make,
// and walked all the same, a file of the writer's on a disk that
// wouldn't answer held a step that had nothing to ask of it.
#[test]
fn a_runaway_on_a_disk_not_yet_full_has_none_of_its_files_looked_up() {
    let home = Home::new();
    let manager = Manager::default();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(nearly_full(&home));
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    let looks = looks_at_its_files(&home, &mut guard, false);
    running_away(&home, &mut guard, &app(uid()));
    let writer = home.status()["writer"]["pid"].clone();
    assert_eq!(
        (writer, manager.calls().len(), looks.lock().unwrap().len()),
        (serde_json::json!(700), 0, 0),
        "a runaway on a disk nearly full wasn't told as who writes most, or was \
         frozen; or its files were looked up with no freeze to make"
    );
}

#[test]
fn a_writer_with_nothing_open_on_the_disk_or_writing_slowly_is_left_alone() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    // Its only file is on another filesystem.
    fs::remove_file(home.root.join("proc/700/fd/3")).unwrap();
    crate::procs::link(&home.root.join("proc"), "700/fd/3", "/dev/null");
    running_away(&home, &mut guard, &app(uid()));
    assert!(
        manager.calls().is_empty(),
        "another disk's: {:?}",
        manager.calls()
    );

    let home = Home::new();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    guard.step(&tick(), &CALM).unwrap();
    // 300 KiB in 30 seconds is nothing that fills a disk.
    home.writer(700, &app(uid()), 300 << 10);
    let later = Tick {
        wall: wall() + 30.0,
        monotonic: 3630.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
    assert!(
        manager.calls().is_empty(),
        "a slow one: {:?}",
        manager.calls()
    );
}

#[test]
fn the_status_names_who_writes_most_while_a_disk_is_short_freezing_or_not() {
    let home = Home::new();
    let mut guard = home.guard(home.critically_full(true));
    running_away(&home, &mut guard, &app(uid()));
    let writer = &home.status()["writer"];
    assert_eq!(writer["name"], "dd", "{writer}");
    assert_eq!(writer["pid"], 700);
    let mut calm = home.guard(home.critically_full(false));
    calm.step(&tick(), &CALM).unwrap();
    assert_eq!(home.status()["writer"], serde_json::Value::Null);
}

#[test]
fn nothing_in_a_session_is_ever_frozen() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    let session = format!(
        "/user.slice/user-{0}.slice/user@{0}.service/session.slice/foot.service",
        uid()
    );
    running_away(&home, &mut guard, &session);
    assert!(manager.calls().is_empty(), "{:?}", manager.calls());
}

#[test]
fn a_frozen_writer_is_thawed_once_the_disk_has_room() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &app(uid()));
    drop(guard);
    // The next guard, the disk now healthy, remembers what it froze.
    let mut guard = home.guard(home.critically_full(false));
    guard.freeze_with(Box::new(manager.clone()));
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(
        manager.calls().last().unwrap(),
        "thaw disk-guard-freeze-700.scope"
    );
    assert_eq!(home.memory()["frozen"], serde_json::json!([]));
}

#[test]
fn only_a_scope_named_as_the_guard_names_one_is_a_writers() {
    // A unit of another's named nearly so would have its pid's writer
    // taken as frozen.
    let pid_of = disk_guard::freeze::pid_of;
    let own = pid_of("disk-guard-freeze-700.scope");
    assert_eq!(own, Some(700), "not 700's");
    let others = [
        "disk-guard-freeze-+700.scope",
        "disk-guard-freeze-0700.scope",
        "disk-guard-freeze-700.service",
    ];
    for other in others {
        assert_eq!(pid_of(other), None, "{other} taken as a writer's");
    }
}

/// The cgroup of the scope a freeze of pid 700 moves it into.
pub(crate) fn its_scope() -> String {
    format!(
        "/user.slice/user-{0}.slice/user@{0}.service/app.slice/disk-guard-freeze-700.scope",
        uid()
    )
}

/// A guard whose freeze of pid 700 failed, so the writer is left behind.
fn left_by_a_failed_freeze(home: &Home, manager: &Manager) -> Guard {
    left_by_a_failed_freeze_from(home, manager, wall())
}

/// As `left_by_a_failed_freeze`, the writer first seen at the time
/// `start` and left behind half a minute on.
pub(crate) fn left_by_a_failed_freeze_from(home: &Home, manager: &Manager, start: f64) -> Guard {
    manager
        .fails
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away_from(home, &mut guard, &app(uid()), start);
    guard
}

impl Home {
    /// A guard on this home's disk with room, freezing through `manager`
    /// and remembering what the last guard here kept.
    pub(crate) fn roomy(&self, manager: &Manager) -> Guard {
        let mut guard = self.guard(self.critically_full(false));
        guard.freeze_with(Box::new(manager.clone()));
        guard
    }
}

#[test]
fn a_writer_a_failed_freeze_left_in_its_own_scope_is_frozen_there_a_minute_on() {
    let home = Home::new();
    let manager = Manager::default();
    let guard = left_by_a_failed_freeze(&home, &manager);
    assert_eq!(home.status()["frozen"], serde_json::json!([]));
    drop(guard);
    // A guard restarted at once, as at a switch, still knows the writer.
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    let freeze = "freeze disk-guard-freeze-700.scope [700, 701]";
    for (i, written) in [(1.0, 4 * GIB), (2.0, 6 * GIB)] {
        home.writer(700, &its_scope(), written);
        guard.step(&steps_on(i), &CALM).unwrap();
        if i < 2.0 {
            assert_eq!(manager.calls(), [freeze], "tried again within the minute");
        }
    }
    let in_place = "in place disk-guard-freeze-700.scope";
    assert_eq!(manager.calls(), [freeze, in_place]);
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["unit"], "disk-guard-freeze-700.scope", "{frozen}");
    assert_eq!(home.memory()["unfrozen"], serde_json::json!([]));
}

// A writer a failed freeze left behind is remembered while it lives,
// and frozen where it stands a minute on. A step that couldn't read
// its stat, though the stat was there, took it for gone: forgotten,
// and what it had written with it, it was never frozen there. The
// step unread is the one its look falls due at, so neither the look
// nor the step's own sample may take it for gone.
#[test]
fn a_writer_whose_stat_wont_read_for_a_step_isnt_forgotten_as_gone() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = left_by_a_failed_freeze(&home, &manager);
    let freeze = "freeze disk-guard-freeze-700.scope [700, 701]";
    home.writer(700, &its_scope(), 4 * GIB);
    guard.step(&steps_on(1.0), &CALM).unwrap();
    // A folder where the file belongs reads as neither text nor gone.
    let stat = home.root.join("proc/700/stat");
    fs::remove_file(&stat).unwrap();
    fs::create_dir(&stat).unwrap();
    guard.step(&steps_on(2.0), &CALM).unwrap();
    let left = home.memory()["unfrozen"].as_array().map(Vec::len);
    assert_eq!(left, Some(1), "a writer unread for a step was forgotten");
    assert_eq!(manager.calls(), [freeze], "and none is frozen at that step");
    fs::remove_dir(&stat).unwrap();
    home.writer(700, &its_scope(), 6 * GIB);
    guard.step(&steps_on(3.0), &CALM).unwrap();
    let in_place = "in place disk-guard-freeze-700.scope";
    assert_eq!(
        manager.calls(),
        [freeze, in_place],
        "what it wrote before the step unread counted for nothing"
    );
}

#[test]
fn a_freeze_a_stop_cut_short_is_taken_as_frozen_by_the_next_guard() {
    // A switch's stop can end the guard while it waits on systemd, after
    // the kernel froze the writer, so it's recorded before systemd is asked.
    let home = Home::new();
    let manager = Manager::default();
    let saved = cut_short(&home, &manager);
    let pid = &saved["unfrozen"][0][0];
    assert_eq!(pid, 700, "not saved before it was asked: {saved}");
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    for i in [1.0, 2.0] {
        // Frozen, it writes nothing more.
        home.writer(700, &its_scope(), 2 * GIB);
        guard.step(&steps_on(i), &CALM).unwrap();
        if i < 2.0 {
            let none = &home.status()["frozen"];
            assert_eq!(none, &serde_json::json!([]), "looked within the minute");
        }
    }
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["unit"], "disk-guard-freeze-700.scope", "{frozen}");
    assert_eq!(frozen[0]["name"], "dd", "{frozen}");
    assert_eq!(
        frozen[0]["unrecorded"], true,
        "a writer a freeze cut short left behind isn't marked as taken with no record, \
         so it would thaw by the one disk guessed: {frozen}"
    );
    assert_eq!(home.memory()["unfrozen"], serde_json::json!([]));
    let asked = ["freeze disk-guard-freeze-700.scope [700, 701]"];
    assert_eq!(manager.calls(), asked, "asked again, or thawed");
    drop(guard);
    // Taken as frozen, it's thawed once the disk has room.
    thawed_with_room(&home, &manager);
}

/// What a guard a stop cut short as it froze pid 700 through `manager`
/// had saved as it asked, left as all the next guard knows.
fn cut_short(home: &Home, manager: &Manager) -> serde_json::Value {
    let path = home.root.join("state/memory.json");
    manager.memory.lock().unwrap().0 = Some(path.clone());
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(home, &mut guard, &app(uid()));
    drop(guard);
    let read = manager.memory.lock().unwrap().1.clone();
    let saved: serde_json::Value = serde_json::from_str(&read.expect("no memory")).unwrap();
    fs::write(&path, saved.to_string()).unwrap();
    saved
}

/// The tick `i` half-minutes past the first a writer was seen running away.
fn steps_on(i: f64) -> Tick {
    Tick {
        wall: wall() + 30.0 + 30.0 * i,
        monotonic: 3630.0 + 30.0 * i,
        ..tick()
    }
}

/// A guard on a disk with room, freezing through `manager`, after a step.
fn roomy_stepped(home: &Home, manager: &Manager) {
    home.roomy(manager).step(&tick(), &CALM).unwrap();
}

/// That a guard on a disk with room thaws pid 700's scope at its step,
/// once, as remembered rather than taken up again, and then forgets it.
fn thawed_with_room(home: &Home, manager: &Manager) {
    roomy_stepped(home, manager);
    let calls = manager.calls();
    let thaws = calls.iter().filter(|call| call.starts_with("thaw"));
    let thaw = "thaw disk-guard-freeze-700.scope";
    assert_eq!(thaws.collect::<Vec<_>>(), [thaw], "{calls:?}");
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "kept once thawed: {frozen}");
}

/// Changes the memory `home`'s guard saved, as the next guard reads it.
fn memory_rewritten(home: &Home, change: impl FnOnce(&mut serde_json::Value)) {
    let path = home.root.join("state/memory.json");
    let mut saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    change(&mut saved);
    fs::write(&path, saved.to_string()).unwrap();
}

/// A guard measured and resting that froze pid 700 at `resting(30.0)`.
fn froze_a_writer(home: &Home, manager: &Manager) -> Guard {
    let mut guard = measured_and_resting(home, manager);
    home.writer(700, &app(uid()), 2 * GIB);
    guard.step(&resting(30.0), &CALM).unwrap();
    guard
}

#[test]
fn a_writer_frozen_with_no_record_is_taken_as_frozen_by_the_next_guard() {
    // A guard a switch stops while the full disk refuses every save of a
    // freeze leaves its writer frozen and remembered by nothing but systemd.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    // Measured first, so nothing saves the memory but the freeze. What's
    // left is older: a failed freeze of another writer with its pid.
    let (told, mut made) = (home.status()["frozen"][0].clone(), serde_json::Value::Null);
    memory_rewritten(&home, |saved| {
        made = saved["frozen"][0].clone();
        saved["frozen"] = serde_json::json!([]);
        saved["unfrozen"] = serde_json::json!([[700, 1, 0.0]]);
    });
    // A scope frozen with nothing of its own in it is left alone, though
    // its pid was reused outside it.
    let empty = "disk-guard-freeze-900.scope".to_owned();
    manager.held.lock().unwrap().insert(empty);
    home.writer(900, &app(uid()), 0);
    // One thawed and still running in its scope is the commonest of the
    // guard's scopes, and not frozen.
    let running = "disk-guard-freeze-800.scope";
    manager.running.lock().unwrap().insert(running.to_owned());
    let user = format!("/user.slice/user-{0}.slice/user@{0}.service", uid());
    home.writer(800, &format!("{user}/app.slice/{running}"), 0);
    home.writer(700, &its_scope(), 2 * GIB);
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    guard.step(&tick(), &CALM).unwrap();
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["unit"], "disk-guard-freeze-700.scope", "{frozen}");
    assert_eq!(frozen[0]["name"], "dd", "{frozen}");
    let each = frozen.as_array().unwrap();
    let pids: Vec<_> = each.iter().map(|one| &one["pid"]).collect();
    assert_eq!(pids, [700], "took one with no writer, or running: {frozen}");
    let taken = &home.memory()["frozen"];
    assert_eq!(taken[0]["pid"], 700, "taken, and unsaved: {taken}");
    // Which disk it was frozen for is a guess, and both say so; of
    // a freeze the guard made itself neither says anything, the
    // mark left out as it is of a record an older guard saved.
    let unmarked = |record: &serde_json::Value| {
        (record["pid"] == 700).then(|| record.get("unrecorded").cloned())
    };
    assert_eq!(
        (
            &taken[0]["unrecorded"],
            &frozen[0]["unrecorded"],
            unmarked(&made),
            unmarked(&told)
        ),
        (
            &serde_json::json!(true),
            &serde_json::json!(true),
            Some(None),
            Some(None)
        ),
        "a writer taken as frozen isn't saved and told as taken with no record, or one \
         the guard froze is, or wasn't saved and told at all: {taken} {frozen} {made} {told}"
    );
    drop(guard);
    thawed_with_room(&home, &manager);
}

// A frozen scope nothing remembers is taken up by its writer, found
// among who runs. A look that couldn't read its writer's stat, though
// the stat was there, said the scope held no writer and landed: never
// made again, it left the writer frozen with nothing to thaw it.
#[test]
fn a_look_that_couldnt_read_who_runs_is_made_again_and_takes_the_writer_up() {
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    memory_rewritten(&home, |saved| saved["frozen"] = serde_json::json!([]));
    home.writer(700, &its_scope(), 2 * GIB);
    // A folder where the file belongs reads as neither text nor gone.
    let stat = home.root.join("proc/700/stat");
    fs::remove_file(&stat).unwrap();
    fs::create_dir(&stat).unwrap();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    guard.step(&resting(0.0), &CALM).unwrap();
    let taken = home.memory()["frozen"].clone();
    assert_eq!(
        taken,
        serde_json::json!([]),
        "taken up with who runs unread"
    );
    fs::remove_dir(&stat).unwrap();
    home.writer(700, &its_scope(), 2 * GIB);
    guard.step(&resting(60.0), &CALM).unwrap();
    let taken = &home.memory()["frozen"];
    assert_eq!(taken[0]["pid"], 700, "the look wasn't made again: {taken}");
}

#[test]
fn a_failed_look_at_the_guards_own_scopes_is_tried_again_a_minute_on_then_longer() {
    // A guard a switch restarts as systemd is away for a moment must still
    // take up the writer nothing remembers, a while on.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    memory_rewritten(&home, |saved| saved["frozen"] = serde_json::json!([]));
    home.writer(700, &its_scope(), 2 * GIB);
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    let relaxed = std::sync::atomic::Ordering::Relaxed;
    manager.unlisting.store(true, relaxed);
    let listings = &manager.listings;
    listings.store(0, relaxed);
    let mut looks_by = |stepped: Tick| {
        guard.step(&stepped, &CALM).unwrap();
        listings.load(relaxed)
    };
    assert_eq!(looks_by(resting(0.0)), 1, "never looked");
    // Each wait twice the last, from a minute up to ten, on a clock that
    // a wall clock set forward doesn't move.
    let ahead = Tick {
        wall: wall() + 100.0,
        monotonic: 3659.0,
        ..tick()
    };
    assert_eq!(looks_by(ahead), 1, "looked again as the wall clock moved");
    let looks = [
        (60.0, 2),
        (179.0, 2),
        (180.0, 3),
        (419.0, 3),
        (420.0, 4),
        (899.0, 4),
        (900.0, 5),
        (1499.0, 5),
    ];
    for (seconds, expected) in looks {
        let looked = looks_by(resting(seconds));
        assert_eq!(looked, expected, "looks at {seconds} s");
    }
    // Listed, a writer's scope taken ahead of one unanswered, where the
    // look ends rather than wait out the manager's patience for each.
    let scope = |pid: &str| its_scope().replace("700", pid);
    home.writer(500, &scope("500"), 2 * GIB);
    let ahead_of_it = ["disk-guard-freeze-500.scope", "disk-guard-freeze-600.scope"];
    let mut held = manager.held.lock().unwrap();
    held.extend(ahead_of_it.map(str::to_owned));
    drop(held);
    let silent = &manager.silent;
    silent.lock().unwrap().insert(ahead_of_it[1].to_owned());
    manager.unlisting.store(false, relaxed);
    manager.asked.lock().unwrap().clear();
    let pids = |home: &Home| {
        let memory = home.memory();
        let frozen = memory["frozen"].as_array().unwrap();
        let its_pid = |writer: &serde_json::Value| writer["pid"].clone();
        frozen.iter().map(its_pid).collect::<Vec<_>>()
    };
    assert_eq!(looks_by(resting(1500.0)), 6, "not looked at ten minutes");
    let asked = manager.asked.lock().unwrap().clone();
    // The look's asks come first; the same step's walk over the writers
    // it keeps asks after each again, on a disk with no room.
    assert_eq!(asked[..2], ahead_of_it, "asked out of order: {asked:?}");
    let past = asked.contains(&"disk-guard-freeze-700.scope".to_owned());
    assert!(!past, "asked past the silence: {asked:?}");
    assert_eq!(pids(&home), [500], "not kept as the look ended");
    assert_eq!(looks_by(resting(2099.0)), 6, "looked again too soon");
    silent.lock().unwrap().clear();
    assert_eq!(looks_by(resting(2100.0)), 7, "never looked again");
    assert_eq!(pids(&home), [500, 700], "not taken once, at once");
    // A look that lands isn't made again.
    assert_eq!(looks_by(resting(2700.0)), 7, "looked again once landed");
}

#[test]
fn an_unanswered_writer_on_a_disk_with_room_is_asked_a_minute_on_and_thawed() {
    // With room a refused thaw is followed by a question, and a manager
    // that's away would have both wait out its patience at every step.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    let relaxed = std::sync::atomic::Ordering::Relaxed;
    manager.thaw_fails.store(true, relaxed);
    manager.unanswering.store(2, relaxed);
    let mut roomy = home.guard(home.critically_full(false));
    roomy.freeze_with(Box::new(manager.clone()));
    let mut thaws_by = |stepped: Tick| {
        roomy.step(&stepped, &CALM).unwrap();
        let calls = manager.calls();
        calls.iter().filter(|call| call.starts_with("thaw")).count()
    };
    assert_eq!(thaws_by(resting(40.0)), 1, "never thawed");
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go though unanswered: {frozen}");
    // Within the minute, however the wall clock moves.
    let ahead = Tick {
        wall: wall() + 140.0,
        monotonic: 3685.0,
        ..tick()
    };
    assert_eq!(thaws_by(resting(45.0)), 1, "thawed again too soon");
    assert_eq!(thaws_by(ahead), 1, "thawed again as the wall clock moved");
    let left = manager.unanswering.load(relaxed);
    assert_eq!(left, 1, "asked again within the minute");
    // The manager back, the thaw lands a minute on.
    manager.thaw_fails.store(false, relaxed);
    assert_eq!(thaws_by(resting(100.0)), 2, "not thawed a minute on");
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "kept once thawed: {frozen}");
}

#[test]
fn a_writer_systemd_wont_say_is_frozen_is_kept_and_asked_a_minute_on() {
    // systemd unreachable says nothing of whether the writer is frozen,
    // and one let go then would stay frozen with no record; asked at every
    // step, each would cost a call and a line for as long as that lasts.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = froze_a_writer(&home, &manager);
    let unanswering = &manager.unanswering;
    let relaxed = std::sync::atomic::Ordering::Relaxed;
    unanswering.store(1000, relaxed);
    home.writer(700, &its_scope(), 2 * GIB);
    guard.step(&resting(35.0), &CALM).unwrap();
    let told = &home.status()["frozen"];
    assert_eq!(told[0]["pid"], 700, "let go: {told}");
    guard.step(&resting(40.0), &CALM).unwrap();
    assert_eq!(unanswering.load(relaxed), 999, "asked again too soon");
    guard.step(&resting(95.0), &CALM).unwrap();
    assert_eq!(unanswering.load(relaxed), 998, "not asked a minute on");
    guard.step(&resting(100.0), &CALM).unwrap();
    assert_eq!(unanswering.load(relaxed), 998, "asked within the minute");
    // Saved, as five minutes on, and never spared.
    guard.step(&resting(340.0), &CALM).unwrap();
    assert_eq!(unanswering.load(relaxed), 997, "not asked again");
    let memory = home.memory();
    assert_eq!(memory["frozen"][0]["pid"], 700, "let go: {memory}");
    assert_eq!(memory["spared"], serde_json::json!([]), "spared: {memory}");
    // A guard started with room thaws it from the record, asking nothing.
    drop(guard);
    thawed_with_room(&home, &manager);
    assert_eq!(unanswering.load(relaxed), 997, "asked though recorded");
}

#[test]
fn a_writer_is_frozen_though_the_disk_refuses_the_record_saved_before() {
    // Freezing comes only on a critically full disk, where the record
    // saved before systemd is asked may well not save: the freeze matters
    // more, so it's asked for regardless, and the step goes on to tell of
    // it in the status, which isn't on that disk.
    let home = Home::new();
    let manager = Manager::default();
    let (_guard, writing) = frozen_unsaved(&home, &manager);
    let asked = ["freeze disk-guard-freeze-700.scope [700, 701]"];
    assert_eq!(manager.calls(), asked, "not asked to freeze");
    let unsaved = &home.memory()["frozen"];
    assert_eq!(unsaved, &serde_json::json!([]), "saved though refused");
    let told = &home.status()["frozen"];
    assert_eq!(told[0]["pid"], 700, "the status wasn't told: {told}");
    fs::remove_file(&writing).unwrap();
}

#[test]
fn a_freeze_the_disk_refused_to_save_is_saved_at_the_next_step_it_takes() {
    // Long before a save is due, and once only.
    let home = Home::new();
    let manager = Manager::default();
    let (mut guard, writing) = frozen_unsaved(&home, &manager);
    fs::remove_file(&writing).unwrap();
    home.writer(700, &its_scope(), 2 * GIB);
    guard.step(&resting(35.0), &CALM).unwrap();
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "unsaved with room: {frozen}");
    // A step that changes nothing frozen leaves the record be.
    let path = home.root.join("state/memory.json");
    let saved = fs::read_to_string(&path).unwrap();
    fs::write(&path, "untouched").unwrap();
    guard.step(&resting(40.0), &CALM).unwrap();
    let after = fs::read_to_string(&path).unwrap();
    assert_eq!(after, "untouched", "saved again with nothing changed");
    fs::write(&path, saved).unwrap();
}

#[test]
fn a_freeze_saved_where_the_rest_is_refused_is_saved_whole_at_the_next_step() {
    // The memory lands, and the answers don't: the record is on the
    // disk, and the rest is tried again a step on. The answers and not
    // what uses each source, which is written only where it changed.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = measured_and_resting(&home, &manager);
    let answers = home.root.join("state/finished.json");
    if answers.exists() {
        fs::remove_file(&answers).unwrap();
    }
    fs::create_dir(&answers).unwrap();
    home.writer(700, &app(uid()), 2 * GIB);
    guard.step(&resting(30.0), &CALM).unwrap();
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "the memory unsaved: {frozen}");
    fs::remove_dir(&answers).unwrap();
    home.writer(700, &its_scope(), 2 * GIB);
    guard.step(&resting(35.0), &CALM).unwrap();
    assert!(answers.is_file(), "the answers never saved");
}

#[test]
fn a_save_a_pass_asked_for_and_the_disk_refused_is_tried_again_a_step_on() {
    // A pass saves what it learned long before a routine save is due, and
    // one refused waited out the five minutes, lost to a guard stopped
    // meanwhile.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = measured_and_resting(&home, &manager);
    let writing = home.root.join("state/.writing");
    fs::remove_dir_all(&writing).unwrap();
    fs::write(&writing, "").unwrap();
    // Past the first pass's rest, so the step passes, and well within the
    // five minutes since the last save.
    guard.step(&resting(200.0), &CALM).unwrap();
    fs::remove_file(&writing).unwrap();
    let path = home.root.join("state/memory.json");
    fs::write(&path, "untouched").unwrap();
    guard.step(&resting(205.0), &CALM).unwrap();
    let after = fs::read_to_string(&path).unwrap();
    assert_ne!(after, "untouched", "a refused save waited five minutes");
}

/// A guard that has frozen pid 700 at `resting(30.0)` with its folder for
/// writing a file, so nothing of it was saved, and that folder's path.
fn frozen_unsaved(home: &Home, manager: &Manager) -> (Guard, PathBuf) {
    let mut guard = measured_and_resting(home, manager);
    let writing = home.root.join("state/.writing");
    fs::remove_dir_all(&writing).unwrap();
    fs::write(&writing, "").unwrap();
    home.writer(700, &app(uid()), 2 * GIB);
    guard.step(&resting(30.0), &CALM).unwrap();
    (guard, writing)
}

#[test]
fn a_refused_thaw_keeps_a_writer_still_frozen_and_lets_one_gone_go() {
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    let refusing = &manager.thaw_fails;
    refusing.store(true, std::sync::atomic::Ordering::Relaxed);
    roomy_stepped(&home, &manager);
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go though frozen: {frozen}");
    let thawed = last_thaw(&home);
    let outcome = &thawed["outcome"];
    assert_eq!(outcome, "failed", "a refused thaw said to work: {thawed}");
    // A bus that's down refuses the thaw and the question alike, and one
    // let go then would be frozen for good.
    let unanswering = &manager.unanswering;
    unanswering.store(1, std::sync::atomic::Ordering::Relaxed);
    roomy_stepped(&home, &manager);
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go though unanswered: {frozen}");
    let asked = unanswering.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(asked, 0, "never asked whether it was frozen");
    // Its writer ended, systemd collects its scope, and a thaw of it would
    // be refused at every step for good.
    let first = "disk-guard-freeze-700.scope";
    manager.held.lock().unwrap().remove(first);
    roomy_stepped(&home, &manager);
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "kept though gone: {frozen}");
    // The refusal is the only sign a thaw was tried, if systemd is wrong.
    let thawed = last_thaw(&home);
    let outcome = &thawed["outcome"];
    assert_eq!(outcome, "kept", "a refused thaw said to work: {thawed}");
    let reason = thawed["reason"].as_str().unwrap_or_default();
    let refusal = "its thaw was refused: Unit disk-guard-freeze-700.scope not loaded.";
    assert!(reason.ends_with(refusal), "the refusal unsaid: {thawed}");
}

/// Has `manager` call `unit` thawing: no longer frozen, but maybe stuck
/// under a frozen parent with its writer still stopped.
fn thawing(manager: &Manager, unit: &str) {
    manager.held.lock().unwrap().remove(unit);
    manager.thawing.lock().unwrap().insert(unit.to_owned());
}

#[test]
fn a_writer_thawing_after_a_refused_thaw_is_kept() {
    // Let go as not frozen, a writer stuck thawing would stay stopped
    // with nothing to thaw it.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    thawing(&manager, "disk-guard-freeze-700.scope");
    let refusing = &manager.thaw_fails;
    refusing.store(true, std::sync::atomic::Ordering::Relaxed);
    roomy_stepped(&home, &manager);
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go mid-thaw: {frozen}");
    let thawed = last_thaw(&home);
    let outcome = &thawed["outcome"];
    assert_eq!(outcome, "failed", "said done mid-thaw: {thawed}");
}

#[test]
fn a_writer_thawing_on_a_full_disk_is_kept_rather_than_spared() {
    // Spared as thawed already, a writer stuck thawing would never be
    // thawed, nor frozen, again.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    let mut guard = measured_and_resting(&home, &manager);
    thawing(&manager, "disk-guard-freeze-700.scope");
    guard.step(&resting(30.0), &CALM).unwrap();
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go mid-thaw: {frozen}");
    let spared = &home.memory()["spared"];
    let none = spared.as_array().is_none_or(Vec::is_empty);
    assert!(none, "spared though maybe frozen: {spared}");
}

#[test]
fn a_scope_thawing_that_nothing_remembers_is_not_taken_as_frozen() {
    // A scope thawing is one systemd is already bringing back to running,
    // so taken as frozen it would be journalled and shown as the guard's
    // freeze, which it isn't. One stuck thawing waits on a frozen parent,
    // which thawing the scope again can't end.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    manager.asked.lock().unwrap().clear();
    memory_rewritten(&home, |saved| saved["frozen"] = serde_json::json!([]));
    thawing(&manager, "disk-guard-freeze-700.scope");
    home.writer(700, &its_scope(), 2 * GIB);
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    guard.step(&tick(), &CALM).unwrap();
    // Nothing remembers it, so no thaw asks: this can only be the look.
    let asked = manager.asked.lock().unwrap().clone();
    let unit = "disk-guard-freeze-700.scope";
    let looked = asked.iter().any(|one| one == unit);
    assert!(looked, "never asked after its own scope: {asked:?}");
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "taken mid-thaw: {frozen}");
}

#[test]
fn a_freeze_cut_short_whose_scope_is_thawing_is_left_to_its_own_look() {
    // A guard stopped mid-freeze leaves a record a minute's look reads;
    // one thawing by then is on its way to running, so not taken.
    let home = Home::new();
    let manager = Manager::default();
    cut_short(&home, &manager);
    thawing(&manager, "disk-guard-freeze-700.scope");
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    for i in [1.0, 2.0] {
        home.writer(700, &its_scope(), 2 * GIB);
        guard.step(&steps_on(i), &CALM).unwrap();
    }
    // Asked once as listed at the start, and again by the minute's look.
    let asked = manager.asked.lock().unwrap().clone();
    let unit = "disk-guard-freeze-700.scope";
    let asks = asked.iter().filter(|one| *one == unit).count();
    assert!(asks >= 2, "the minute's look never asked: {asked:?}");
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "taken mid-thaw: {frozen}");
    let left = &home.memory()["unfrozen"];
    assert_eq!(left[0][0], 700, "not left to its own look: {left}");
}

/// The last thaw `home`'s journal holds.
fn last_thaw(home: &Home) -> serde_json::Value {
    let journal = home.journal();
    let mut thaws = journal.into_iter().filter(|line| line["kind"] == "thaw");
    thaws.next_back().expect("no thaw journalled")
}

#[test]
fn a_thaw_refused_of_a_writer_still_frozen_is_tried_a_minute_on() {
    // systemd may go on refusing to thaw a scope it calls frozen, as one
    // still freezing, and each try costs three calls and a journal line:
    // at every step, about 17,000 lines a day would push out the history.
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    let refusing = &manager.thaw_fails;
    let relaxed = std::sync::atomic::Ordering::Relaxed;
    refusing.store(true, relaxed);
    let mut roomy = home.guard(home.critically_full(false));
    roomy.freeze_with(Box::new(manager.clone()));
    let mut tries_by = |stepped: Tick| {
        roomy.step(&stepped, &CALM).unwrap();
        let calls = manager.calls();
        calls.iter().filter(|call| call.starts_with("thaw")).count()
    };
    assert_eq!(tries_by(resting(40.0)), 1, "never tried");
    let frozen = &home.status()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "let go though frozen: {frozen}");
    // The first refusal may be a scope still freezing, gone a step on.
    assert_eq!(tries_by(resting(45.0)), 2, "not tried again a step on");
    let ahead = Tick {
        wall: wall() + 140.0,
        monotonic: 3690.0,
        ..tick()
    };
    assert_eq!(tries_by(resting(50.0)), 2, "tried again too soon");
    assert_eq!(tries_by(ahead), 2, "tried again as the wall clock moved");
    let asks = manager.asked.lock().unwrap().len();
    assert_eq!(asks, 2, "asked after it between the tries");
    // A minute from the second refusal, not the first; and one that lasts
    // is tried once a minute for as long as it does.
    assert_eq!(tries_by(resting(104.0)), 2, "tried before the minute");
    assert_eq!(tries_by(resting(105.0)), 3, "not tried a minute on");
    assert_eq!(tries_by(resting(110.0)), 3, "tried again a step on");
    assert_eq!(tries_by(resting(164.0)), 3, "tried again in the minute");
    refusing.store(false, relaxed);
    assert_eq!(tries_by(resting(165.0)), 4, "not tried a minute on again");
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen, &serde_json::json!([]), "kept once thawed: {frozen}");
}

/// The guard of `home`, its memory holding `count` writers frozen in
/// scopes of their own, the 700 `froze_a_writer` left and then 800, 900
/// and on, all held by `manager`, and their units, in order.
fn frozen_writers(
    home: &Home,
    manager: &Manager,
    critically_full: bool,
    count: u32,
) -> (Guard, Vec<String>) {
    drop(froze_a_writer(home, manager));
    let pids: Vec<u32> = (0..count).map(|nth| 700 + 100 * nth).collect();
    let scope_of = |pid: &u32| format!("disk-guard-freeze-{pid}.scope");
    let units: Vec<_> = pids.iter().map(scope_of).collect();
    memory_rewritten(home, |saved| {
        let first = saved["frozen"][0].clone();
        for (pid, unit) in pids.iter().zip(&units).skip(1) {
            let mut writer = first.clone();
            writer["pid"] = (*pid).into();
            writer["unit"] = unit.as_str().into();
            saved["frozen"].as_array_mut().unwrap().push(writer);
        }
    });
    let held = &manager.held;
    held.lock().unwrap().extend(units[1..].iter().cloned());
    let mut guard = home.guard(home.critically_full(critically_full));
    guard.freeze_with(Box::new(manager.clone()));
    (guard, units)
}

#[test]
fn two_unanswered_asks_in_a_step_spare_the_writers_after_them_the_wait() {
    // Each ask of a manager that's away waits out its patience, so each
    // frozen writer would hold the step that much longer, room or not.
    // With room, the writer spared the wait is spared its thaw too.
    for critically_full in [true, false] {
        let home = Home::new();
        let manager = Manager::default();
        let (mut guard, units) = frozen_writers(&home, &manager, critically_full, 3);
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        manager.thaw_fails.store(true, relaxed);
        manager.unanswering.store(2, relaxed);
        let asked = &manager.asked;
        let mut asks_by = |seconds: f64| {
            guard.step(&resting(seconds), &CALM).unwrap();
            asked.lock().unwrap().len()
        };
        assert_eq!(asks_by(40.0), 2, "asked past the silence");
        let thawed = manager.calls().contains(&format!("thaw {}", units[2]));
        assert!(!thawed, "thawed past the silence");
        let frozen = &home.status()["frozen"];
        assert_eq!(frozen[2]["pid"], 900, "let go though unasked: {frozen}");
        assert_eq!(asks_by(69.0), 2, "asked again before its half minute");
        // The one put off is asked half a minute on, on its own.
        assert_eq!(asks_by(70.0), 3, "not asked half a minute on");
        let last = asked.lock().unwrap().last().cloned();
        assert_eq!(last.as_ref(), Some(&units[2]), "asked after another");
        assert_eq!(asks_by(100.0), 6, "not all asked a minute on");
    }
}

#[test]
fn writers_never_answered_hold_none_after_them_for_good() {
    // An error that stays with one unit isn't the manager's, so it holds
    // no other writer frozen on a disk with room; two such put the rest
    // off half a minute, and a step come late puts them off no longer,
    // nor behind the two owed longest once those answer, as an answer
    // costs no wait.
    for silent in [1, 2] {
        let home = Home::new();
        let manager = Manager::default();
        let (mut guard, units) = frozen_writers(&home, &manager, false, 5);
        let never_answering = &manager.silent;
        let quiet = units[..silent].iter().cloned();
        never_answering.lock().unwrap().extend(quiet);
        let refusing = &manager.thaw_fails;
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        refusing.store(true, relaxed);
        guard.step(&resting(40.0), &CALM).unwrap();
        let asked = manager.asked.lock().unwrap().clone();
        let due = if silent == 1 { &units[..] } else { &units[..2] };
        assert_eq!(asked, due, "asked past the silence, or short of it");
        refusing.store(false, relaxed);
        guard.step(&resting(100.0), &CALM).unwrap();
        let frozen = &home.status()["frozen"];
        let writers = frozen.as_array().unwrap();
        let pids: Vec<_> = writers.iter().map(|writer| &writer["pid"]).collect();
        let held = &[700, 800][..silent];
        assert_eq!(pids, held, "not thawed after the silent: {frozen}");
    }
}

#[test]
fn a_writer_put_off_is_reached_however_many_never_answer() {
    // Ten units that never answer make five silent pairs, and a writer
    // after them put off by each in turn would never be asked, and so
    // never thawed, room or not; nor would one served behind the owed
    // walked before it, who are owed again a minute and a half after
    // each ask. Owed its ask, it waits only for those owed longer.
    for critically_full in [true, false] {
        let home = Home::new();
        let manager = Manager::default();
        let (mut guard, units) = frozen_writers(&home, &manager, critically_full, 11);
        let never_answering = &manager.silent;
        let quiet = units[..10].iter().cloned();
        never_answering.lock().unwrap().extend(quiet);
        let (asked, thaw) = (&manager.asked, format!("thaw {}", units[10]));
        // With room the last is thawed at once, and on a full disk asked
        // whether it's frozen still.
        let reached_by = |seconds: f64| {
            guard.step(&resting(seconds), &CALM).unwrap();
            let thaws = manager.calls().iter().filter(|call| **call == thaw).count();
            let last = |unit: &&String| **unit == units[10];
            thaws + asked.lock().unwrap().iter().filter(last).count()
        };
        let reached = [40.0, 70.0, 100.0, 130.0, 160.0, 190.0].map(reached_by);
        let in_turn = [0, 0, 0, 0, 0, 1];
        assert_eq!(reached, in_turn, "not asked in turn behind ten silent");
        if !critically_full {
            let frozen = &home.status()["frozen"];
            let writers = frozen.as_array().unwrap();
            let pids: Vec<_> = writers.iter().map(|writer| &writer["pid"]).collect();
            let held: Vec<u32> = (0..10).map(|nth| 700 + 100 * nth).collect();
            assert_eq!(pids, held, "not thawed with room: {frozen}");
        }
    }
}

#[test]
fn a_step_waits_out_four_asks_at_most_however_many_writers_are_put_off() {
    // Every writer put off in a step is owed its ask at the same later
    // step, and a manager that's away would hold that step for each of
    // them: once two owed asks go unanswered, the rest are put off again.
    for critically_full in [true, false] {
        let home = Home::new();
        let manager = Manager::default();
        let (mut guard, units) = frozen_writers(&home, &manager, critically_full, 6);
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        manager.thaw_fails.store(true, relaxed);
        manager.unanswering.store(1000, relaxed);
        manager.calls.lock().unwrap().clear();
        let asked = &manager.asked;
        asked.lock().unwrap().clear();
        let asks_at = |seconds: f64| {
            let before = asked.lock().unwrap().len();
            guard.step(&resting(seconds), &CALM).unwrap();
            asked.lock().unwrap().len() - before
        };
        let asks = [40.0, 70.0, 100.0, 130.0, 160.0, 190.0].map(asks_at);
        let most = [2, 2, 4, 2, 2, 4];
        assert_eq!(asks, most, "asked past two, and two owed, in a step");
        let all_asked = asked.lock().unwrap().clone();
        let never = |unit: &&String| !all_asked.contains(unit);
        let unasked: Vec<_> = units.iter().filter(never).collect();
        assert!(unasked.is_empty(), "never asked: {unasked:?}");
        // With room each ask follows a thaw it refused, and none is tried
        // ahead of its turn.
        let calls = manager.calls();
        let thawing = |call: &&String| call.starts_with("thaw ");
        let thaws = calls.iter().filter(thawing).count();
        let tried = if critically_full { 0 } else { 16 };
        assert_eq!(thaws, tried, "thawed out of turn: {calls:?}");
    }
}

#[test]
fn a_freeze_the_journal_refuses_is_saved_and_told_at_once() {
    // The freeze's journal line comes after it's recorded, and a full disk
    // may refuse it where the step's save still lands: the line is told
    // of, and the freeze saved and in the status long before a save is due.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = measured_and_resting(&home, &manager);
    let journal = spoiled_journal(&home);
    home.writer(700, &app(uid()), 2 * GIB);
    guard.step(&resting(30.0), &CALM).unwrap();
    let asked = ["freeze disk-guard-freeze-700.scope [700, 701]"];
    assert_eq!(manager.calls(), asked, "not asked to freeze");
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 700, "unsaved: {frozen}");
    let told = &home.status()["frozen"];
    assert_eq!(told[0]["pid"], 700, "the status wasn't told: {told}");
    fs::remove_dir(&journal).unwrap();
}

#[test]
fn a_writer_let_go_as_another_is_frozen_is_saved_at_once() {
    // As many frozen after the step as before, and yet not the same.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = measured_and_resting(&home, &manager);
    home.writer(700, &app(uid()), 2 * GIB);
    home.writer(800, &app(uid()), 0);
    guard.step(&resting(30.0), &CALM).unwrap();
    // The first is thawed by hand as a second runs away.
    let first = "disk-guard-freeze-700.scope";
    manager.held.lock().unwrap().remove(first);
    home.writer(700, &its_scope(), 2 * GIB);
    home.writer(800, &app(uid()), 8 * GIB);
    guard.step(&resting(35.0), &CALM).unwrap();
    let froze = "freeze disk-guard-freeze-800.scope [800, 801]";
    assert_eq!(manager.calls().last().map(String::as_str), Some(froze));
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 800, "not the one frozen now: {frozen}");
}

#[test]
fn a_thaw_the_journal_refuses_forgets_no_writer_still_frozen() {
    // Letting go of a writer thawed by hand is journaled, and a line the
    // full disk refuses mustn't drop the others from the record, or the
    // next save leaves them frozen with nothing to thaw them.
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &app(uid()));
    drop(guard);
    // A second writer frozen beside it, as the next guard reads them.
    memory_rewritten(&home, |saved| {
        let mut other = saved["frozen"][0].clone();
        other["pid"] = 800.into();
        other["unit"] = "disk-guard-freeze-800.scope".into();
        saved["frozen"].as_array_mut().unwrap().push(other);
    });
    let unit = "disk-guard-freeze-800.scope".to_owned();
    manager.held.lock().unwrap().insert(unit);
    let mut guard = measured_and_resting(&home, &manager);
    // The first is thawed by hand, and its letting go isn't journaled.
    let first = "disk-guard-freeze-700.scope";
    manager.held.lock().unwrap().remove(first);
    let journal = spoiled_journal(&home);
    guard.step(&resting(30.0), &CALM).unwrap();
    let frozen = &home.memory()["frozen"];
    assert_eq!(frozen[0]["pid"], 800, "not the one still frozen: {frozen}");
    assert!(frozen[1].is_null(), "the thawed one kept: {frozen}");
    // Let go as thawed already, so never frozen again.
    let spared = &home.memory()["spared"];
    assert_eq!(spared[0][0], 700, "not spared: {spared}");
    fs::remove_dir(&journal).unwrap();
}

/// Makes the journal of `home` a folder, so no line is written to it,
/// answering where it is.
fn spoiled_journal(home: &Home) -> PathBuf {
    let journal = home.root.join("state/journal.jsonl");
    if journal.exists() {
        fs::remove_file(&journal).unwrap();
    }
    fs::create_dir(&journal).unwrap();
    journal
}

/// A guard freezing through `manager` on a critically full disk, whose
/// first pass found nothing, with pid 700 not yet writing, and whose
/// measure of what holds the disks has ended: that measure's thread
/// saves through the folder for writing, and its end forces a save, so
/// either would hide a save refused later.
fn measured_and_resting(home: &Home, manager: &Manager) -> Guard {
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    home.writer(700, &app(uid()), 0);
    // The measure runs at idle, which on a loaded builder has taken past
    // 30 s to start; the wait ends as soon as it's seen to finish, and
    // has the patience every wait on the same measure has.
    let mut waited = Waited::pausing(std::time::Duration::from_millis(50));
    let measured = |home: &Home| home.memory()["holders_measured"]["took"].as_f64() > Some(0.0);
    let mut stepped = false;
    // The step's monotonic clock, which times the rests, stays put however
    // long the measure takes, so the rest its first pass began holds over
    // every step a test takes next.
    while !(stepped && measured(home)) {
        guard.step(&tick(), &CALM).unwrap();
        stepped = true;
        waited.pauses(|| "the measure of holders to end".to_owned());
    }
    guard
}

/// A step `seconds` after `tick()`, within the first pass's rest, so
/// only what the step itself did decides whether it saves.
fn resting(seconds: f64) -> Tick {
    Tick {
        wall: wall() + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    }
}

#[test]
fn a_writer_the_guard_thawed_for_room_is_never_frozen_again() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &app(uid()));
    drop(guard);
    let mut roomy = home.guard(home.critically_full(false));
    roomy.freeze_with(Box::new(manager.clone()));
    roomy.step(&tick(), &CALM).unwrap();
    drop(roomy);
    // The disk fills again, the writer still in the scope it was thawed in.
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &its_scope());
    assert_eq!(
        manager.calls(),
        [
            "freeze disk-guard-freeze-700.scope [700, 701]",
            "thaw disk-guard-freeze-700.scope"
        ]
    );
}

// A writer let go as thawed already is journalled in the band its
// disk was judged in. One nothing has measured, as a guard just
// started finds a disk it can't measure, was written as healthy,
// the band it starts in, beside a writer held for it as for a full
// one.
#[test]
fn a_writer_let_go_on_a_disk_nothing_has_measured_is_journalled_as_on_a_full_one() {
    let (home, journal) = let_go_unmeasured(|_| {});
    assert_eq!(
        (
            thawed_in(&journal),
            home.status()["filesystems"].as_array().map(Vec::len)
        ),
        (vec![(Some("critically-full"), false)], Some(0)),
        "a writer somebody thawed, on a disk the guard has never measured, isn't let \
         go once, journalled as on a critically full disk: {journal:?}"
    );
}

// A disk the guard watches no longer is nobody's to fill: a writer
// held for one is thawed by the guard itself, whoever thawed it
// before, and journalled as on a healthy disk, not as on the full
// one an unmeasured disk is held as.
#[test]
fn a_writer_held_for_a_disk_watched_no_longer_is_thawed_and_journalled_as_on_a_healthy_one() {
    let (_, journal) = let_go_unmeasured(|saved| {
        saved["frozen"][0]["path"] = serde_json::json!("/watched/no/longer");
    });
    assert_eq!(
        thawed_in(&journal),
        [(Some("healthy"), true)],
        "a writer held for a disk the guard watches no longer isn't thawed once by the \
         guard, journalled as on a healthy disk: {journal:?}"
    );
}

// A writer taken with no record waits for every disk it has a file
// open on, so one whose record names a disk watched no longer is
// held on for the unmeasured disk its file is on, the record read
// back as saved. Thawed by hand meanwhile, as its owner may thaw one
// wrongly held, it is let go once, journalled as on the disk the
// record moved to, and spared a freeze after. The start its record
// keeps is the one a freeze sampled, and the one read back before
// its files are: no other case holds the two readers together.
#[test]
fn a_writer_taken_with_no_record_and_thawed_by_hand_is_let_go_as_on_the_disk_that_held_it() {
    let (home, journal) = let_go_unmeasured(taken_for_a_disk_watched_no_longer);
    let memory = home.memory();
    assert_eq!(
        (
            thawed_in(&journal),
            memory["frozen"].as_array().map(Vec::len),
            memory["spared"][0][0].as_u64()
        ),
        (vec![(Some("critically-full"), false)], Some(0), Some(700)),
        "a writer taken with no record, with a file open on a disk nothing has measured, \
         was thawed by the guard as its record's disk had room; or thawed by hand it \
         isn't let go once, journalled as on the disk that held it, and spared: \
         {journal:?} {memory}"
    );
}

/// Marks the writer `saved` holds frozen as taken with no record, for
/// a disk watched no longer.
fn taken_for_a_disk_watched_no_longer(saved: &mut serde_json::Value) {
    saved["frozen"][0]["path"] = serde_json::json!("/watched/no/longer");
    saved["frozen"][0]["unrecorded"] = serde_json::json!(true);
}

const HELD_ON_SAID: &str = "DISK_GUARD_TEST_HELD_ON_SAID";

// The log's line is the one thing that tells the owner of a writer
// held on why. It is said once, as the record moves, and of a disk
// nothing has measured it says the thaw waits for a measure: said to
// wait for room, a disk with room sent its owner looking for none.
#[test]
fn a_writer_held_on_for_a_disk_nothing_has_measured_is_said_once_to_wait_for_its_measure() {
    if std::env::var(HELD_ON_SAID).is_ok() {
        let_go_unmeasured(taken_for_a_disk_watched_no_longer);
        return;
    }
    let case = "daemon::a_writer_held_on_for_a_disk_nothing_has_measured_is_said_once_to_wait_for_\
                its_measure";
    let said = crate::said_in(case, HELD_ON_SAID, "1");
    let held = |line: &str| {
        let (unit, held) = line.split_once(", taken as frozen with no record, ")?;
        // Cut at what the line says after the disk's path, which
        // is the run's scratch folder and may hold a space.
        let held = held.strip_prefix("isn't thawed until /")?;
        let waits = " is measured and has room; ";
        let waits = held.find(waits).or_else(|| held.find(" has room; "))?;
        Some((unit.to_owned(), held[waits + 1..].to_owned()))
    };
    let held: Vec<_> = said.lines().filter_map(held).collect();
    let unit = "disk-guard-freeze-700.scope";
    let waits =
        format!("is measured and has room; `systemctl --user thaw {unit}` thaws it by hand");
    assert_eq!(
        held,
        [(format!("disk-guard: {unit}"), waits)],
        "a writer taken with no record and held on for a disk nothing has measured isn't \
         said so once, as waiting for the disk's measure, with how to thaw it by hand: {said}"
    );
}

/// The band each thaw in `journal` was journalled in, and whether
/// the guard made it, rather than letting go a writer thawed already.
fn thawed_in(journal: &[serde_json::Value]) -> Vec<(Option<&str>, bool)> {
    (journal.iter())
        .filter(|line| line["kind"] == "thaw")
        .map(|line| (line["band"].as_str(), line["outcome"] == "reclaimed"))
        .collect()
}

/// The home and the journal of a guard that froze a writer, whose
/// memory `kept` then rewrote, after the next guard, which can
/// measure nothing, stepped with the writer thawed by somebody.
fn let_go_unmeasured(kept: impl FnOnce(&mut serde_json::Value)) -> (Home, Vec<serde_json::Value>) {
    let home = Home::new();
    let manager = Manager::default();
    drop(froze_a_writer(&home, &manager));
    memory_rewritten(&home, kept);
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    guard.measure_with(std::sync::Arc::new(|_| {
        Err(std::io::Error::other("no room read"))
    }));
    manager
        .thawed
        .store(true, std::sync::atomic::Ordering::Relaxed);
    guard.step(&resting(60.0), &CALM).unwrap();
    let journal = home.journal();
    (home, journal)
}

#[test]
fn a_writer_thawed_by_hand_is_never_frozen_again() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(home.critically_full(true));
    guard.freeze_with(Box::new(manager.clone()));
    running_away(&home, &mut guard, &app(uid()));
    manager
        .thawed
        .store(true, std::sync::atomic::Ordering::Relaxed);
    for (i, written) in [(1.0, 4 * GIB), (2.0, 6 * GIB), (3.0, 8 * GIB)] {
        // Where a writer frozen and thawed sits.
        home.writer(700, &its_scope(), written);
        guard.step(&steps_on(i), &CALM).unwrap();
    }
    assert_eq!(
        manager.calls(),
        ["freeze disk-guard-freeze-700.scope [700, 701]"]
    );
    assert_eq!(home.status()["frozen"], serde_json::json!([]));
    // Once it's gone, there's nobody left to spare.
    fs::remove_dir_all(home.root.join("proc/700")).unwrap();
    let gone = Tick {
        wall: wall() + 1_000.0,
        monotonic: 4_600.0,
        ..tick()
    };
    guard.step(&gone, &CALM).unwrap();
    assert_eq!(home.memory()["spared"], serde_json::json!([]));
}

pub(crate) const OLD: &str = "1111111111111111";
pub(crate) const NEW: &str = "2222222222222222";

impl Home {
    /// A cargo source over `src`, whose app's target holds an older
    /// build of it, last written five days ago, beside the newest.
    /// A crate `name` under `src`, built twice, its older build five days
    /// old, answering its `deps` folder.
    pub(crate) fn replaced_crate(&self, name: &str) -> PathBuf {
        let app = self.root.join("src").join(name);
        fs::create_dir_all(app.join("src")).unwrap();
        fs::write(
            app.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n"),
        )
        .unwrap();
        let deps = app.join("target/debug/deps");
        fs::create_dir_all(&deps).unwrap();
        fs::write(
            app.join("target/CACHEDIR.TAG"),
            "Signature: 8a477f597d28d172789f06886806bc55\n# created by cargo\n",
        )
        .unwrap();
        for digest in [OLD, NEW] {
            fs::write(
                deps.join(format!("lib{name}-{digest}.rlib")),
                "x".repeat(4096),
            )
            .unwrap();
        }
        touch(
            &deps.join(format!("lib{name}-{OLD}.rlib")),
            crate::whole_seconds(wall()) - 5 * 86_400,
        );
        deps
    }

    pub(crate) fn replaced_build(&self, filling: &str) -> (Config, PathBuf) {
        let deps = self.replaced_crate("app");
        let config = Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
                 "bands": {{ "filling": "{filling}", "nearly_full": "0%", "critically_full": "0%",
                            "target": "{filling}" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{ "src": {{ "kind": "cargo", "roots": ["{0}/src"] }} }} }}"#,
            self.root.display()
        ))
        .unwrap();
        (config, deps)
    }
}

#[test]
fn a_replaced_build_unopened_for_days_goes_once_filling_and_the_newest_stays() {
    // A guard that never listened, as `plan` and `explain` don't, reads
    // what the daemon watched, so they say what it would take.
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    // Watched for three days, and nothing opened it.
    let mut uses = Uses::default();
    uses.watching(&deps, wall() - 3.0 * 86_400.0);
    disk_guard::state::save(&home.root.join("state/uses.json"), &uses).unwrap();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    assert!(!deps.join(format!("libapp-{OLD}.rlib")).exists());
    assert!(deps.join(format!("libapp-{NEW}.rlib")).exists());
    let taken = deps.join(format!("app-{OLD}"));
    assert!(
        home.journal()
            .iter()
            .any(|line| line["path"] == taken.to_string_lossy().as_ref()),
        "{:?}",
        home.journal()
    );
}

#[test]
fn a_reach_that_only_kept_teaches_nothing_of_how_long_a_pass_takes() {
    // A reach that judged its one build and kept it, as cargo held it,
    // ends in moments; learned, it drew the forecast's lead to its floor.
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    let lock_path = deps.parent().unwrap().join(".cargo-lock");
    fs::write(&lock_path, "").unwrap();
    let lock = fs::File::open(&lock_path).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockShared).unwrap();
    let mut uses = Uses::default();
    uses.watching(&deps, wall() - 3.0 * 86_400.0);
    disk_guard::state::save(&home.root.join("state/uses.json"), &uses).unwrap();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    let later = Tick {
        wall: wall() + 301.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
    let journal = home.journal();
    let actions: Vec<_> = journal
        .iter()
        .filter(|line| line["event"] == "action")
        .collect();
    assert!(
        !actions.is_empty() && actions.iter().all(|line| line["outcome"] == "kept"),
        "the reach didn't judge and keep alone, so this case tests nothing: {journal:?}"
    );
    assert_eq!(
        home.memory()["pass_seconds"],
        serde_json::Value::Null,
        "learned from a reach that only kept: {journal:?}"
    );
    drop(lock);
}

#[test]
fn a_pass_journals_how_many_replaced_builds_went_from_each_target_and_their_bytes() {
    // So whoever reads how fast a build fills sees what each sweep took
    // from it, not only a line per artifact.
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    // A second older build of the crate, so the line sums two.
    let second = deps.join("libapp-3333333333333333.rlib");
    fs::write(&second, "x".repeat(4096)).unwrap();
    touch(&second, crate::whole_seconds(wall()) - 5 * 86_400);
    // Another target, whose cargo holds its lock, so its older build is
    // kept and must not be counted as gone.
    let held = home.replaced_crate("held");
    let lock_path = held.parent().unwrap().join(".cargo-lock");
    fs::write(&lock_path, "").unwrap();
    let lock = fs::File::open(&lock_path).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockShared).unwrap();
    let mut uses = Uses::default();
    uses.watching(&deps, wall() - 3.0 * 86_400.0);
    uses.watching(&held, wall() - 3.0 * 86_400.0);
    disk_guard::state::save(&home.root.join("state/uses.json"), &uses).unwrap();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        held.join(format!("libheld-{OLD}.rlib")).exists(),
        "the build cargo's lock holds was taken, so this case tests nothing"
    );
    let target = deps.parent().unwrap().parent().unwrap();
    let journal = home.journal();
    let tried = held.join(format!("held-{OLD}"));
    assert!(
        journal.iter().any(|line| line["event"] == "action"
            && line["path"] == tried.to_string_lossy().as_ref()
            && line["outcome"] == "kept"),
        "the held build was never tried, so this case tests nothing: {journal:?}"
    );
    let swept: Vec<_> = journal
        .iter()
        .filter(|line| line["event"] == "replaced")
        .collect();
    assert_eq!(
        swept.len(),
        1,
        "a pass left other than one line for the one target it took from: {journal:?}"
    );
    assert_eq!(
        (&swept[0]["target"], &swept[0]["count"], &swept[0]["bytes"]),
        (
            &serde_json::json!(target),
            &serde_json::json!(2),
            &serde_json::json!(8192)
        ),
        "the target's line says the wrong target, count or bytes"
    );
    let passed = journal.iter().position(|line| line["event"] == "pass");
    let replaced = journal.iter().position(|line| line["event"] == "replaced");
    assert!(
        passed.is_some() && passed < replaced,
        "the replaced lines came before the pass's own: {journal:?}"
    );
    assert!(
        swept[0]["band"].is_string()
            && passed.is_some_and(|at| swept[0]["band"] == journal[at]["band"]),
        "a replaced line didn't name its pass's band: {journal:?}"
    );
}

#[test]
fn a_daemon_that_cant_hear_keeps_replaced_builds_and_forgets_what_was_watched() {
    // Earlier guards' dates stop where a daemon with no watch starts, so
    // trusting them would date a build by opens nobody heard.
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    let mut uses = Uses::default();
    uses.watching(&deps, wall() - 3.0 * 86_400.0);
    disk_guard::state::save(&home.root.join("state/uses.json"), &uses).unwrap();
    let mut guard = home.guard(config);
    guard.hears_nothing();
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        deps.join(format!("libapp-{OLD}.rlib")).exists(),
        "a daemon that can't hear took a replaced build by an earlier guard's dates"
    );
    let kept = home.uses();
    assert!(
        kept.watched.is_empty(),
        "a daemon that can't hear saved earlier guards' dates for the next: {kept:?}"
    );
}

#[test]
fn the_opens_a_watch_hears_are_kept_and_its_own_marks_heard() {
    let watch = crate::opens::watch();
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let mut guard = home.guard(config);
    guard.listen(std::sync::Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    let rlib = deps.join(format!("libapp-{OLD}.rlib"));
    // Every cargo opens its profile's lock, even one that writes nothing.
    let lock = deps.parent().unwrap().join(".cargo-build-lock");
    fs::write(&lock, "").unwrap();
    std::process::Command::new("cat")
        .arg(&rlib)
        .arg(&lock)
        .output()
        .unwrap();
    // Each step late enough after the last that the guard saves.
    let mut steps = 0.0;
    let mut later = || {
        steps += 1.0;
        Tick {
            wall: wall() + 400.0 * steps,
            ..tick()
        }
    };
    // Each look moves the guard's wall clock on, so they are few: a
    // tenth of a second apart at first and a quarter further each time.
    let mut waited = Waited::pausing(std::time::Duration::from_millis(100));
    let kept = loop {
        guard.step(&later(), &CALM).unwrap();
        let kept = home.uses();
        if kept.opened.contains_key(&rlib) && kept.opened.contains_key(&lock) {
            break kept;
        }
        waited.pauses(|| format!("both opens heard and kept: {kept:?}"));
    };
    assert!(kept.watched.contains_key(&deps), "{kept:?}");
    assert!(
        kept.watched.contains_key(deps.parent().unwrap()),
        "the profile, whose lock a fresh cargo opens, went unwatched: {kept:?}"
    );
    assert!(kept.opened.contains_key(&rlib), "{kept:?}");
    assert!(
        kept.opened.contains_key(&lock),
        "a cargo opening its profile's lock went unheard: {kept:?}"
    );
    let hears = guard.hears();
    assert!(
        hears.contains(&deps) && hears.contains(&deps.parent().unwrap().to_owned()),
        "the guard's marks on the profile and its deps weren't kept as heard: {hears:?}"
    );
}

/// How a listener's reads go, once a test says they start going wrong:
/// failing (`Err`), passing (`Ok`) or panicking, in turn, and then as the
/// last says for good.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Read {
    Fails,
    Passes,
    Panics,
}

/// A guard listening through reads that go as `reads` says once they turn,
/// its builds' deps, and how many reads went since they turned.
struct Listening {
    home: Home,
    guard: Guard,
    deps: PathBuf,
    read: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

/// Starts a guard on a real watch whose reads, after its first step has
/// marked the build, go as `reads` says.
fn listening(reads: &'static [Read]) -> Listening {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let watch = crate::opens::watch();
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let mut guard = home.guard(config);
    let turned = Arc::new(AtomicBool::new(false));
    let read = Arc::new(AtomicUsize::new(0));
    let (turns, reading) = (Arc::clone(&turned), Arc::clone(&read));
    guard.listen_to(Arc::new(watch), move |within| {
        // A read waits out its deadline as a quiet watch's does, at most 20 ms.
        std::thread::sleep(within.min(std::time::Duration::from_millis(20)));
        if !turns.load(Ordering::SeqCst) {
            return Ok(Vec::new());
        }
        let at = reading.fetch_add(1, Ordering::SeqCst);
        match reads[at.min(reads.len() - 1)] {
            Read::Fails => Err(std::io::Error::other("a read that fails")),
            Read::Passes => Ok(Vec::new()),
            Read::Panics => panic!("a read that panics"),
        }
    });
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        guard.hears().contains(&deps),
        "the guard didn't hear the deps it marked, before anything went wrong"
    );
    turned.store(true, Ordering::SeqCst);
    Listening {
        home,
        guard,
        deps,
        read,
    }
}

#[test]
fn a_guard_hears_through_failed_reads_that_pass_before_five() {
    // A read can fail and pass, as running short of memory does, so only
    // five failures in a row end the listener; each counts as lost events.
    use Read::{Fails, Passes};
    use std::sync::atomic::Ordering;
    static READS: [Read; 11] = [
        Fails, Fails, Fails, Fails, Passes, Fails, Fails, Fails, Fails, Passes, Passes,
    ];
    let started = wall();
    let listening = listening(&READS);
    // Eight failed reads pause a second each, and a loaded builder has
    // seen seven reads in twenty seconds: a listener that stopped
    // reading, though none failed five in a row, is taken as hung
    // here, which says how many reads it made.
    let made = || listening.read.load(Ordering::SeqCst);
    let mut waited = Waited::begun();
    while made() < READS.len() {
        let stopped = || format!("each of the listener's reads: it made {}", made());
        waited.pauses(stopped);
    }
    let hears = listening.guard.hears();
    assert!(
        hears.contains(&listening.deps),
        "failed reads that passed before five left the guard hearing nothing: {hears:?}"
    );
    assert!(
        listening.guard.lost_at() >= started,
        "a failed read didn't count as lost events"
    );
}

/// Checks a guard whose listener ended hears nothing, saves no watched
/// dates for the next guard, and marks nothing an hour on; answers how
/// many reads it made once they turned.
fn ends_deaf(reads: &'static [Read]) -> usize {
    let mut listening = listening(reads);
    // A failed read pauses a second, and longer on a loaded builder.
    let mut waited = Waited::begun();
    while !listening.guard.hears().is_empty() {
        let hears = listening.guard.hears();
        waited.pauses(|| format!("a guard whose listener ended ({reads:?}) deaf: {hears:?}"));
    }
    let later = Tick {
        wall: wall() + 3700.0,
        monotonic: 7300.0,
        ..tick()
    };
    listening.guard.step(&later, &CALM).unwrap();
    let kept = listening.home.uses();
    assert!(
        kept.watched.is_empty(),
        "a deaf guard saved what it watched for the next guard to trust: {kept:?}"
    );
    let hears = listening.guard.hears();
    assert!(
        hears.is_empty(),
        "a deaf guard marked its builds again an hour on: {hears:?}"
    );
    listening.read.load(std::sync::atomic::Ordering::SeqCst)
}

#[test]
fn a_guard_whose_reads_keep_failing_hears_nothing() {
    let reads = ends_deaf(&[Read::Fails]);
    assert_eq!(
        reads, 5,
        "the listener didn't stop at its fifth failed read"
    );
}

#[test]
fn a_guard_whose_listener_panicked_hears_nothing() {
    ends_deaf(&[Read::Panics]);
}

#[test]
fn a_deps_made_anew_is_marked_again_within_the_hour() {
    let watch = crate::opens::watch();
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let mut guard = home.guard(config);
    guard.listen(std::sync::Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    // Cleaned and built again: the old mark went with the old directory.
    fs::remove_dir_all(&deps).unwrap();
    home.replaced_build("0%");
    let at = |seconds: f64| Tick {
        wall: wall() + seconds,
        ..tick()
    };
    guard.step(&at(3601.0), &CALM).unwrap();
    let rlib = deps.join(format!("libapp-{NEW}.rlib"));
    std::process::Command::new("cat")
        .arg(&rlib)
        .output()
        .unwrap();
    // Few looks, as each moves the guard's wall clock on.
    let mut waited = Waited::pausing(std::time::Duration::from_millis(100));
    let mut seconds = 3601.0;
    loop {
        // Each step late enough after the last that the guard saves.
        seconds += 400.0;
        guard.step(&at(seconds), &CALM).unwrap();
        let kept = home.uses();
        if kept.opened.contains_key(&rlib) {
            break;
        }
        waited.pauses(|| format!("the open heard and kept: {kept:?}"));
    }
}

#[test]
fn marking_the_builds_journals_what_its_walk_read() {
    let watch = crate::opens::watch();
    let home = Home::new();
    let (config, _deps) = home.replaced_build("0%");
    let mut guard = home.guard(config);
    guard.listen(std::sync::Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "the marking walk wasn't journaled once: {walked:?}"
    );
    assert!(
        walked[0]["read"].is_u64(),
        "it didn't say what it read: {walked:?}"
    );
}
