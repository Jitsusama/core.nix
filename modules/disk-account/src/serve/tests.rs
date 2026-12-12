//! The daemon's cases, each asked over a socket as a page asks: what a
//! record holds, when a disk is read again and when it isn't, what a
//! watch hears, what health says of a disk that won't read, and which
//! paths it serves at all. Each serves a folder of its own for a disk,
//! with every place the guards keep things under it, and sets what its
//! daemon reads: the time, what a disk holds at a glance, and where the
//! case is of when a disk is read rather than of what it says, the
//! account itself.

use std::collections::BTreeSet;
use std::sync::Weak;
use std::sync::mpsc::RecvTimeoutError;

use daemon_client::Client;
use tempfile::TempDir;

use super::*;

mod asked;
mod looks;
mod tells;

/// A day's swap peaks, as the account's guard keeps them.
const PEAKS: &str = r#"{"2026-12-10":{"used":1,"on_disk":1}}"#;

/// How long a case's daemon says its start took: past a second, and
/// nearer the next millisecond than the one it is in.
const TOOK: Duration = Duration::from_micros(1_037_900);

/// What a disk of a case holds at a glance, unless the case says.
const HELD: u64 = 50 * MOVED;

/// Where a case's guards keep things: every place under `root`.
fn places(root: &Path) -> Env {
    Env {
        config: root.join("config.json"),
        state: root.join("state"),
        status: root.join("status.json"),
        system_config: root.join("system-config.json"),
        system_state: root.join("system-state"),
        system_status: root.join("system-status.json"),
        system_socket: root.join("system.sock"),
        processes: root.join("proc"),
        boot: None,
    }
}

/// What a case sets of what its daemon reads, and what it counts.
struct Set {
    /// The time, and how far each reading of it moves it on.
    now: f64,
    step: f64,
    /// What a disk that is there holds at a glance; none asks the disk.
    used: Option<u64>,
    /// What a whole read answers of a disk; none asks the guard's code.
    answer: Option<Value>,
    /// Whether a whole read fails.
    fails: bool,
    /// A kept file the next whole read finds written as it reads.
    writes: Option<PathBuf>,
    /// How many disks were read whole.
    reads: usize,
    /// The daemon the case serves, once it does, and how often it read
    /// the time with its last whole read's lock free.
    holder: Weak<Holder>,
    unheld: usize,
}

impl Set {
    /// What a case begins with: the clock at a hundred seconds, a disk
    /// holding `HELD` at a glance, read whole by the guard's own code.
    fn of_a_disk() -> Arc<Mutex<Set>> {
        Arc::new(Mutex::new(Set {
            now: 100.0,
            step: 0.0,
            used: Some(HELD),
            answer: None,
            fails: false,
            writes: None,
            reads: 0,
            holder: Weak::new(),
            unheld: 0,
        }))
    }
}

/// A daemon serving a folder of the case's own, and what the case sets.
struct Served {
    root: TempDir,
    env: Env,
    socket: PathBuf,
    holder: Arc<Holder>,
    wakes: Receiver<()>,
    set: Arc<Mutex<Set>>,
    /// What it said as it started.
    said: String,
}

/// What a case's daemon reads by: `set`, and the guard's own code where
/// it sets none.
fn reads(set: &Arc<Mutex<Set>>) -> Reads {
    let (whole, used, clock) = (Arc::clone(set), Arc::clone(set), Arc::clone(set));
    Reads {
        whole: Box::new(move |env, disk| {
            let answer = {
                let mut set = locked(&whole);
                set.reads += 1;
                if set.fails {
                    return Err(io::Error::other("/hidden/kept.json: the case has it fail"));
                }
                if let Some(kept) = set.writes.take() {
                    std::fs::write(kept, PEAKS)?;
                }
                set.answer.clone()
            };
            match answer {
                Some(answer) if disk.exists() => Ok(answer),
                _ => cli::account_answer(env, disk),
            }
        }),
        used: Box::new(move |disk| match locked(&used).used {
            Some(held) if disk.exists() => Ok(held),
            _ => cli::used_at_a_glance(disk),
        }),
        clock: Box::new(move || {
            let mut set = locked(&clock);
            // Whoever reads the time holds the last whole read's lock,
            // so it can't be taken here: where it can, the reading was
            // taken before the lock was.
            let free = |holder: Arc<Holder>| holder.last.try_lock().is_ok();
            if set.holder.upgrade().is_some_and(free) {
                set.unheld += 1;
            }
            let now = set.now;
            set.now += set.step;
            now
        }),
    }
}

impl Served {
    /// Serves the case's folder as its one disk, and each of `more`
    /// under it too: the clock at a hundred seconds, each disk holding
    /// `HELD` at a glance, read whole by the guard's own code.
    fn disks(more: &[&str]) -> Served {
        let root = tempfile::tempdir().expect("the case has a folder");
        let env = places(root.path());
        std::fs::create_dir_all(&env.state).expect("the state folder is made");
        std::fs::create_dir_all(&env.system_state).expect("the machine's state is made");
        let mut disks = vec![root.path().to_owned()];
        disks.extend(more.iter().map(|name| root.path().join(name)));
        let set = Set::of_a_disk();
        let socket = root.path().join("daemons/disk-account.sock");
        let mut said = Vec::new();
        let (shared, holder, wakes) = serving(env.clone(), disks, reads(&set));
        locked(&set).holder = Arc::downgrade(&holder);
        listening(shared, &socket, || TOOK, &mut said)
            .unwrap_or_else(|failure| panic!("the socket is bound: {failure:?}"));
        Served {
            root,
            env,
            socket,
            holder,
            wakes,
            set,
            said: String::from_utf8(said).expect("its lines are text"),
        }
    }

    /// As `disks`, each whole read answering `said` of a disk in place
    /// of the guard's own account.
    fn saying(more: &[&str], said: &Value) -> Served {
        let served = Served::disks(more);
        served.set(|set| set.answer = Some(said.clone()));
        served
    }

    fn client(&self) -> Client {
        Client::connect(&self.socket)
    }

    /// Sets what the daemon reads from here on.
    fn set(&self, how: impl FnOnce(&mut Set)) {
        how(&mut locked(&self.set));
    }

    /// Sets the clock an ask's read, or a look, is timed by.
    fn at(&self, now: f64) {
        self.set(|set| set.now = now);
    }

    /// Looks once at `now`, and says whether the look read whole.
    fn looked(&self, now: f64) -> bool {
        self.at(now);
        self.holder.look()
    }

    /// How many disks were read whole so far.
    fn reads(&self) -> usize {
        locked(&self.set).reads
    }

    /// The key of the case's own disk.
    fn key(&self) -> String {
        format!("disk-account:{}", self.root.path().display())
    }

    /// The records a list answers.
    fn listed(&self) -> Vec<Value> {
        let answer = self.client().ask(&json!({"id": 1, "ask": "list"}));
        answer["records"]
            .as_array()
            .unwrap_or_else(|| panic!("a list answered no records: {answer}"))
            .clone()
    }

    /// What health answers.
    fn health(&self) -> Value {
        self.client().ask(&json!({"id": 2, "ask": "health"}))
    }
}

/// A log that asks the daemon's socket for its list as its first words
/// are written, and keeps how many records answered beside the words.
struct Asking<'a> {
    socket: &'a Path,
    answered: Option<usize>,
    said: Vec<u8>,
}

impl io::Write for Asking<'_> {
    fn write(&mut self, words: &[u8]) -> io::Result<usize> {
        if self.answered.is_none() {
            let answer = Client::connect(self.socket).ask(&json!({"id": 1, "ask": "list"}));
            self.answered = answer["records"].as_array().map(Vec::len);
        }
        self.said.extend_from_slice(words);
        Ok(words.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Health times a restart to the line a daemon says once it's ready
// (`ready`, then `in N ms`), and one that says none only to its start:
// fifteen restarts in a day of switches were so timed. The line is its
// only one, says how long the start took, and comes once an ask is
// answered, with no disk read whole for it.
#[test]
fn it_says_it_is_ready_once_its_socket_answers_and_nothing_where_it_cant_listen() {
    let daemon = Served::disks(&[]);
    let ready = "disk-account: ready in 1037 ms\n";
    assert_eq!(daemon.said, ready, "its one line as it started");
    assert_eq!(daemon.reads(), 0, "it read a disk whole before an ask");
    // A second one, whose log asks its socket as the line is written.
    let serves = || {
        let disks = vec![daemon.root.path().to_owned()];
        let (shared, ..) = serving(daemon.env.clone(), disks, reads(&Set::of_a_disk()));
        shared
    };
    let socket = daemon.root.path().join("daemons/another.sock");
    let mut log = Asking {
        socket: &socket,
        answered: None,
        said: Vec::new(),
    };
    // Its clock asks the socket too: the time is taken once asks are
    // accepted, and not before.
    let took = || {
        Client::connect(&socket).ask(&json!({"id": 2, "ask": "health"}));
        TOOK
    };
    let started = listening(serves(), &socket, took, &mut log);
    assert_eq!(started, Ok(()), "a socket that can be bound starts");
    let said = String::from_utf8_lossy(&log.said).into_owned();
    assert_eq!(
        (said.as_str(), log.answered),
        (ready, Some(1)),
        "the socket answered as the line was written"
    );
    // A socket under a file can't be listened on: no line says ready.
    let under_a_file = daemon.root.path().join("config.json/disk-account.sock");
    std::fs::write(daemon.root.path().join("config.json"), "{}").expect("a file is written");
    let mut said = Vec::new();
    let failure = listening(serves(), &under_a_file, || TOOK, &mut said).err();
    assert_eq!(
        failure.map(|failure| failure.exit),
        Some(Exit::Failed),
        "a socket that can't be listened on fails the start"
    );
    assert_eq!(String::from_utf8_lossy(&said), "", "it said ready unserved");
}

#[test]
fn a_record_is_what_the_command_answers_less_its_path_with_its_key_and_when_it_was_read() {
    let served = Served::disks(&[]);
    served.set(|set| set.used = None);
    let disk = served.root.path();
    let before = cli::account_answer(&served.env, disk).expect("the command answers");
    let records = served.listed();
    let after = cli::account_answer(&served.env, disk).expect("the command answers again");
    let [record] = records.as_slice() else {
        panic!("one disk served is one record, not {records:?}");
    };
    let fields = |said: &Value| -> BTreeSet<String> {
        said.as_object()
            .expect("an account is an object")
            .keys()
            .cloned()
            .collect()
    };
    // Of a disk nothing was counted on, the command names one place,
    // the disk's own path, which the record's key says, and its schema,
    // which a record of another shape doesn't claim. A field the
    // command comes to answer fails here until `told` names how it's
    // told, or this case names it as left out. The schema is the one
    // the table was written against: under another, a field may mean
    // something else by the same name, which no list of names shows.
    assert_eq!(
        before["schema"], "disk-guard.account/2",
        "the command's schema moved: read src/serve/told.rs against what each field \
         means now, then name the new schema here"
    );
    let mut wanted = fields(&before);
    for untold in ["path", "schema"] {
        assert!(
            wanted.remove(untold),
            "the command no longer says its {untold}"
        );
    }
    wanted.extend(["key", "kind", "read_at", "budgets_unread"].map(str::to_owned));
    assert_eq!(
        fields(record),
        wanted,
        "the record's fields aren't the command's less its path and schema, whether its \
         budgets were read and the daemon's three"
    );
    // Every case of this binary makes and drops its folder on the one
    // filesystem, so what the disk holds moves between any two reads,
    // and a page written and a page dropped cancel out between the
    // command's two while the record's, read between them, differs:
    // on 11 December `divided_bytes` did. The sizes that follow the
    // disk's use are held by the cases over a fixed answer; here each
    // other field is held to the command's where the command said it
    // the same before and after. A count's notes are told as how many
    // they are.
    let (before, after) = (
        told::told(&before, &told::ACCOUNT),
        told::told(&after, &told::ACCOUNT),
    );
    let moves = [
        "free_bytes",
        "used_bytes",
        "divided_bytes",
        "uncounted_bytes",
        "lines",
    ];
    for (name, said) in before.as_object().expect("an account is an object") {
        if after[name] == *said && !moves.contains(&name.as_str()) {
            assert_eq!(&record[name], said, "{name} isn't as the command says it");
        }
    }
    assert_eq!(
        (&record["size_bytes"], &record["count_notes"]),
        (&before["size_bytes"], &json!(0)),
        "the disk's size isn't the command's, or the notes of no count aren't none"
    );
    assert_eq!(
        (&record["key"], &record["kind"], &record["read_at"]),
        (&json!(served.key()), &json!("disk-account"), &json!(100.0)),
        "the record's own fields aren't its key, its kind and when it was read"
    );
    assert!(
        DOMAIN
            .kinds
            .contains(&record["kind"].as_str().unwrap_or("")),
        "the record's kind is none the domain declares"
    );
}

#[test]
fn asks_in_a_burst_read_the_disk_once_a_second() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let asked_at = |now: f64| {
        served.at(now);
        served.listed();
        (served.reads(), served.health()["read_at"].clone())
    };
    let read: Vec<(usize, Value)> = [100.0, 100.5, 100.99, 101.0, 50.0, 50.25]
        .into_iter()
        .map(asked_at)
        .collect();
    let wanted = [
        (1, 100.0),
        (1, 100.0),
        (1, 100.0),
        (2, 101.0),
        (3, 50.0),
        (3, 50.0),
    ]
    .map(|(reads, at)| (reads, json!(at)));
    assert_eq!(
        read, wanted,
        "asks within a second of a whole read weren't answered from it, or one a second \
         on, or after the clock was set back, wasn't read again"
    );
}

// A read that takes seconds is timed by when it ended, so an ask
// within a second of that end is answered from it and not by a read
// of its own. No ask waits on the read here: that one which did is
// timed only once it holds what the read left is the case below's.
#[test]
fn asks_soon_after_a_slow_read_ended_are_answered_from_it() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    // The read begins at 100 and ends at 103.
    served.set(|set| set.step = 3.0);
    served.listed();
    served.set(|set| (set.now, set.step) = (103.5, 0.0));
    served.listed();
    assert_eq!(
        served.reads(),
        1,
        "an ask half a second after a three-second read ended read the disk again"
    );
    served.at(104.0);
    served.listed();
    assert_eq!(
        served.reads(),
        2,
        "an ask a second after the read ended was answered from it"
    );
}

// Read before the lock was held, the time of an ask that waited on a
// read of seconds was from before that read, so the ask read the disk
// again, one read for each that waited. The case's clock tries the
// lock at every reading: taken, the reading came before it was held.
#[test]
fn the_time_is_read_only_once_the_last_whole_read_is_held() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.listed();
    served.set(|set| set.used = Some(HELD + MOVED));
    assert!(
        served.looked(160.0),
        "a disk that moved wasn't read at the look"
    );
    served.at(200.0);
    served.listed();
    assert_eq!(
        (served.reads(), locked(&served.set).unheld),
        (3, 0),
        "of two asks' reads and a look's, some read the time with the lock free"
    );
}

// A clock before the epoch says no time: no read is then within a second
// of another, and each ask reads whole rather than none ever again.
#[test]
fn a_clock_that_says_no_time_has_each_ask_read_whole() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.at(f64::NAN);
    let reads: Vec<usize> = (0..3)
        .map(|_| {
            served.listed();
            served.reads()
        })
        .collect();
    assert_eq!(
        reads,
        [1, 2, 3],
        "an ask timed by no clock was answered from the read before it"
    );
    assert_eq!(
        served.health()["read_at"],
        json!(null),
        "a read timed by no clock is dated"
    );
}

// A whole read that finds a disk saying the same to the byte hands on
// the record as it was, dated as it was, so a watch isn't told a record
// that didn't move; health says when the last whole read was.
#[test]
fn a_disk_that_says_the_same_keeps_its_records_time_and_tells_no_watch() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let mut watching = served.client();
    watching.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
    assert!(
        served.looked(200.0),
        "a look that saw a kept file move didn't read the disk whole"
    );
    let mut told = Vec::new();
    let health = watching.ask_hearing(&json!({"id": 8, "ask": "health"}), |said| {
        told.push(said.clone());
    });
    assert_eq!(
        (told.len(), &health["read_at"]),
        (0, &json!(200.0)),
        "a read that found the disk saying the same told the watch, or health doesn't \
         date it: {told:?}"
    );
    assert_eq!(
        served.listed()[0]["read_at"],
        json!(100.0),
        "a record that says the same isn't dated as it was"
    );
    served.set(|set| set.answer = Some(json!({"used_bytes": 2})));
    std::fs::write(served.env.state.join("swap.json"), "{}").expect("the peaks are kept");
    assert!(
        served.looked(300.0),
        "a look that saw the file move again didn't read the disk whole"
    );
    let moved = watching.changed(&served.key());
    assert_eq!(
        (&moved["used_bytes"], &moved["read_at"]),
        (&json!(2), &json!(300.0)),
        "a record that moved wasn't told as read when it moved: {moved}"
    );
}

// Health is asked by what restarts a daemon that doesn't answer, so it
// answers while a disk is being read, which holds what the last read
// left for as long as the read takes.
#[test]
fn health_answers_while_a_disk_is_being_read() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.listed();
    let reading = locked(&served.holder.last);
    let (said, heard) = mpsc::channel();
    let mut client = served.client();
    std::thread::spawn(move || {
        // The case that gave up waiting is gone, and nothing hears it.
        let _ = said.send(client.ask(&json!({"id": 3, "ask": "health"})));
    });
    let health = heard.recv_timeout(Duration::from_secs(10));
    drop(reading);
    assert_eq!(
        health.map(|health| health["read_at"].clone()),
        Ok(json!(100.0)),
        "health waited on a whole read to answer"
    );
}

// Health says the kind of a failure and the kernel's number for it,
// whole: words after either would be the guard's, which may name a
// kept file or a folder.
#[test]
fn why_a_disk_gave_nothing_is_said_by_its_kind_and_the_kernels_number_alone() {
    let hidden = "/hidden/kept.json: expected a value";
    let said = [
        (io::Error::from_raw_os_error(2), "isn't there (os error 2)"),
        (
            io::Error::from_raw_os_error(13),
            "may not be read (os error 13)",
        ),
        (
            io::Error::from_raw_os_error(5),
            "couldn't be read (os error 5)",
        ),
        (
            io::Error::new(io::ErrorKind::InvalidData, hidden),
            "says no account",
        ),
        (
            io::Error::new(io::ErrorKind::NotFound, hidden),
            "isn't there",
        ),
        (
            io::Error::new(io::ErrorKind::PermissionDenied, hidden),
            "may not be read",
        ),
        (io::Error::other(hidden), "couldn't be read"),
    ];
    for (why, reason) in said {
        assert_eq!(unread(&why), reason, "of {why:?}");
    }
}

#[test]
fn a_disk_that_isnt_there_has_no_record_and_health_says_why() {
    let served = Served::disks(&["gone"]);
    let records = served.listed();
    let keys: Vec<&Value> = records.iter().map(|record| &record["key"]).collect();
    assert_eq!(
        keys,
        [&json!(served.key())],
        "only the disk that reads should have a record"
    );
    let gone = served.root.path().join("gone").display().to_string();
    let here = served.root.path().display().to_string();
    let health = served.health();
    assert_eq!(
        (
            &health["sources"][&here]["state"],
            &health["sources"][&gone]["state"]
        ),
        (&json!("answering"), &json!("not answering")),
        "health doesn't say which disk answers and which doesn't: {health}"
    );
    // Whole, the kernel's number having come through the guard's own
    // read: words after it would be the guard's.
    assert_eq!(
        health["sources"][&gone]["reason"],
        json!("isn't there (os error 2)"),
        "the reason doesn't say the disk isn't there, by its kind and the kernel's number"
    );
    std::fs::create_dir(served.root.path().join("gone")).expect("the disk comes");
    assert!(
        served.looked(160.0),
        "a disk that began answering wasn't read at the next look"
    );
    // Health reads no disk, where a list would: what it says is of the
    // look alone.
    let health = served.health();
    assert_eq!(
        (&health["sources"][&gone]["state"], &health["read_at"]),
        (&json!("answering"), &json!(160.0)),
        "the look didn't read the disk that came: {health}"
    );
    assert_eq!(
        served.listed().len(),
        2,
        "a disk that came should have a record from then on"
    );
}

#[test]
fn a_disk_that_stops_answering_goes_from_a_watch_and_health_says_so() {
    let served = Served::disks(&["more"]);
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    let mut watching = served.client();
    let answer = watching.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    assert_eq!(
        answer["records"].as_array().map(Vec::len),
        Some(2),
        "two disks that read are two records: {answer}"
    );
    std::fs::remove_dir(&more).expect("the second disk goes");
    assert!(
        served.looked(160.0),
        "a disk that stopped answering wasn't read at the next look"
    );
    let key = format!("disk-account:{}", more.display());
    assert_eq!(
        watching.gone(),
        [json!(key)],
        "the watch wasn't told the record of the disk that went is gone"
    );
    let health = served.health();
    assert_eq!(
        health["sources"][more.display().to_string()]["state"],
        json!("not answering"),
        "health doesn't say the disk that went no longer answers: {health}"
    );
    assert!(
        !served.looked(220.0),
        "a disk that still doesn't answer was read again at each look"
    );
}

// A whole read that fails, as a guard's kept file half-written does it,
// leaves a disk with no record. The disk still says what it holds at a
// glance, and nothing moves, so the next look reads it again rather
// than leaving it unsaid until something does.
#[test]
fn a_disk_whose_whole_read_failed_is_read_again_at_the_next_look() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.set(|set| set.fails = true);
    assert!(
        served.listed().is_empty(),
        "a read that failed left a record"
    );
    served.set(|set| set.fails = false);
    assert!(
        served.looked(160.0),
        "a disk that answers the look, and gave the last whole read nothing, wasn't read"
    );
    let here = served.root.path().display().to_string();
    let health = served.health();
    assert_eq!(
        (&health["sources"][&here]["state"], &health["read_at"]),
        (&json!("answering"), &json!(160.0)),
        "health doesn't say the disk answers once it was read: {health}"
    );
    assert!(
        !served.looked(220.0),
        "a disk that was read whole was read again with nothing moved"
    );
}

#[test]
fn a_watch_is_told_what_moved_with_nobody_asking() {
    let served = Served::disks(&[]);
    let key = served.key();
    let health = served.health();
    assert_eq!(
        (&health["looked_at"], &health["watched"], &health["disks"]),
        (&json!(null), &json!(false), &json!([served.root.path()])),
        "with no watch open health should say no look, no watch and its disk: {health}"
    );
    let mut watching = served.client();
    watching.ask(&json!({"id": 7, "ask": "watch", "keys": [&key]}));
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
    let Served {
        root: _root,
        holder,
        wakes,
        ..
    } = served;
    // The loop goes on looking past the case's end: its channel's other
    // end lives as long as the daemon's threads do.
    std::thread::spawn(move || looking(&holder, &wakes, Duration::from_millis(20)));
    let told = watching.changed(&key);
    assert_eq!(
        told["swap_peaks"][0]["day"],
        json!("2026-12-10"),
        "the watch wasn't told the day kept while it was open: {told}"
    );
}

#[test]
fn it_is_watched_only_while_a_watch_of_a_disk_it_serves_is_open() {
    let served = Served::disks(&[]);
    let woken = || served.wakes.recv_timeout(Duration::from_secs(10));
    assert!(
        !served.holder.watched(),
        "nobody watches a daemon nobody asked"
    );
    let mut by_kind = served.client();
    by_kind.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    assert_eq!(woken(), Ok(()), "a watch beginning didn't wake the loop");
    assert!(served.holder.watched(), "a watch by kind isn't seen as one");
    by_kind.ask(&json!({"id": 7, "ask": "unwatch"}));
    assert_eq!(woken(), Ok(()), "a watch ending didn't wake the loop");
    assert!(
        !served.holder.watched(),
        "a watch that ended is still seen as one"
    );
    // A record's place is where its disk is mounted.
    let here = served.root.path().display().to_string();
    let mut elsewhere = served.client();
    elsewhere.ask(&json!({"id": 8, "ask": "watch", "kind": "disk-account", "place": "/else"}));
    assert_eq!(
        woken(),
        Ok(()),
        "a watch of another place didn't wake the loop"
    );
    assert!(
        !served.holder.watched(),
        "a watch of a place it serves no disk at has it look"
    );
    let mut by_place = served.client();
    by_place.ask(&json!({"id": 8, "ask": "watch", "kind": "disk-account", "place": here}));
    assert_eq!(woken(), Ok(()), "a watch by place didn't wake the loop");
    assert!(
        served.holder.watched(),
        "a watch of a served disk's place isn't seen as one"
    );
    by_place.ask(&json!({"id": 8, "ask": "unwatch"}));
    assert_eq!(
        woken(),
        Ok(()),
        "the watch by place ending didn't wake the loop"
    );
    // A key is of the kind whatever disk it names, and one of a disk
    // it doesn't serve has no record to tell: a disk beneath the one
    // served, whose key begins with the served one's, nor the root,
    // whose key the served one's begins with.
    let beneath = format!("{}/else", served.key());
    let mut of_another = served.client();
    of_another.ask(&json!({"id": 9, "ask": "watch", "keys": [beneath, "disk-account:/"]}));
    assert_eq!(
        woken(),
        Ok(()),
        "a watch of another disk's key didn't wake the loop"
    );
    assert!(
        !served.holder.watched(),
        "a watch of the key of a disk it doesn't serve has it look"
    );
    let mut by_key = served.client();
    by_key.ask(&json!({"id": 9, "ask": "watch", "keys": [served.key()]}));
    assert_eq!(woken(), Ok(()), "a watch by key didn't wake the loop");
    assert!(served.holder.watched(), "a watch by key isn't seen as one");
    served.listed();
    assert_eq!(
        served
            .wakes
            .try_recv()
            .map_err(|_| RecvTimeoutError::Timeout),
        Err(RecvTimeoutError::Timeout),
        "a list woke the loop, which only a watch beginning or ending should"
    );
}
