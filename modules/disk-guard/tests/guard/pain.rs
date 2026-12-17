//! The scenarios of `src/pain.rs` and `src/daemon/pained.rs`: when the
//! account's guard says a disk past its bound into the count of the
//! machine's own pains, what it runs to say it, and what a saying that
//! fails costs the guard, which is nothing.

use crate::daemon::{CALM, Home, tick_at};
use crate::garbage::script;
use disk_guard::band::{Band, Space};
use disk_guard::commands::{Output, Ran};
use disk_guard::config::Config;
use disk_guard::daemon::Guard;
use disk_guard::pain::{FILE, NAME, Pain, Past, Read, Starts, WITHIN, WORDS, unsaid};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

/// The megabytes free of a hundred that each band of a case's disk
/// reads at: healthy and clear of filling, healthy within the margin a
/// band is left by, filling and nearly full.
const CLEAR: u64 = 50;
const WITHIN_MARGIN: u64 = 25;
const FILLING: u64 = 20;
const NEARLY_FULL: u64 = 8;

/// The line the stand-in for node logs of a pain said as the guard
/// says its own.
const SAID: &str = "disk-bound: A disk past its bound";

/// An account whose one disk, of a hundred megabytes, reads as many
/// free as a case stores, with a stand-in for the harness's script and
/// for node, which logs each pain it is given.
struct Account {
    home: Home,
    free: Arc<AtomicU64>,
    script: PathBuf,
    node: PathBuf,
    log: PathBuf,
}

impl Account {
    /// An account whose node logs each pain said and then does
    /// `after`, a line of shell.
    fn whose_node(after: &str) -> Account {
        let home = Home::new();
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let (script, node) = (home.root.join("own-pain.ts"), home.root.join("node"));
        let log = home.root.join("said.log");
        fs::write(&script, "").unwrap();
        // Any line but the harness's own is refused before anything.
        script_as_node(&node, &script, &log, after);
        Account {
            home,
            free: Arc::new(AtomicU64::new(CLEAR)),
            script,
            node,
            log,
        }
    }

    fn new() -> Account {
        Account::whose_node("")
    }

    /// The account's config, told to say its pain by the account's
    /// script and node, where `pained`.
    fn config(&self, pained: bool) -> Config {
        let pain = if pained {
            format!(
                r#""pain": {{ "script": "{}", "node": "{}" }},"#,
                self.script.display(),
                self.node.display()
            )
        } else {
            String::new()
        };
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "user", "status_file": true, {pain}
                 "bands": {{ "filling": "25%", "nearly_full": "10%", "critically_full": "4%",
                            "target": "35%" }},
                 "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
                 "sources": {{ "scratch": {{ "kind": "scratch", "path": "{0}/scratch" }} }} }}"#,
            self.home.root.display()
        ))
        .unwrap()
    }

    /// A guard of the account's, as one started: its disk reads what
    /// the case stores, and each saying runs where it is asked for, so
    /// it has ended by the time the step that made it has. With it,
    /// how many sayings were started.
    fn guard(&self) -> (Guard, Arc<AtomicUsize>) {
        let mut guard = self.unstarted(true);
        let (starts, started) = inline();
        guard.pain_started_by(starts);
        (guard, started)
    }

    /// A guard of the account's whose sayings its own thread runs.
    fn unstarted(&self, pained: bool) -> Guard {
        let mut guard = self.home.guard(self.config(pained));
        let read = Arc::clone(&self.free);
        guard.measure_with(Arc::new(move |_| {
            Ok(Space {
                total: 100 << 20,
                free: read.load(Ordering::Relaxed) << 20,
                btrfs: None,
            })
        }));
        guard
    }

    /// The `nth` step of `guard`, its disk reading `free` megabytes.
    fn step(&self, guard: &mut Guard, nth: u32, free: u64) -> io::Result<()> {
        self.free.store(free, Ordering::Relaxed);
        guard.step(&tick_at(3600.0 + 5.0 * f64::from(nth)), &CALM)
    }

    /// Each line the stand-in for node logged.
    fn said(&self) -> Vec<String> {
        let said = fs::read_to_string(&self.log).unwrap_or_default();
        said.lines().map(str::to_owned).collect()
    }

    /// Each line the guard journalled of a pain said.
    fn journalled(&self) -> Vec<serde_json::Value> {
        let pains = |line: &serde_json::Value| line["event"] == "pain";
        self.home.journal().into_iter().filter(pains).collect()
    }

    /// Whether the guard keeps which disks are past their bound.
    fn keeps(&self) -> bool {
        self.home.root.join("state").join(FILE).exists()
    }
}

/// Writes a stand-in for node at `node` that refuses any line but the
/// harness's own for `script`, logs the pain it is given in `log` and
/// then does `after`. What asks whether it can be run yet is refused
/// unlogged, as it is no line of a guard's.
fn script_as_node(node: &Path, script_path: &Path, log: &Path, after: &str) {
    script(
        node,
        &format!(
            "[ \"$*\" = --are-you-busy ] && exit 64\n\
             [ \"$#\" = 6 ] && [ \"$1\" = --disable-warning=MODULE_TYPELESS_PACKAGE_JSON ] \\\n  \
             && [ \"$2\" = '{script}' ] && [ \"$3 $4\" = 'met failed' ] \\\n  \
             || {{ echo \"not the harness's line: $*\" >> '{log}'; exit 64; }}\n\
             echo \"$5: $6\" >> '{log}'\n{after}\n",
            script = script_path.display(),
            log = log.display(),
        ),
    );
}

/// A starter that runs each saying where it is asked for, on no
/// thread, and how many it was asked for.
fn inline() -> (Starts, Arc<AtomicUsize>) {
    let started = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&started);
    let starts: Starts = Arc::new(move |saying| {
        count.fetch_add(1, Ordering::Relaxed);
        saying();
        std::thread::Builder::new().spawn(|| {})
    });
    (starts, started)
}

#[test]
fn a_disk_leaving_healthy_is_said_once_in_the_guards_own_words_and_journalled() {
    let account = Account::new();
    let (mut guard, started) = account.guard();
    account.step(&mut guard, 0, CLEAR).unwrap();
    assert_eq!(
        (account.said(), account.journalled().len(), account.keeps()),
        (Vec::new(), 0, false),
        "a healthy disk had a pain said, journalled or kept"
    );
    account.step(&mut guard, 1, FILLING).unwrap();
    assert_eq!(
        account.said(),
        [SAID],
        "the step that read the disk filling didn't say the one line: the name and the \
         words, as one word each"
    );
    assert_eq!(started.load(Ordering::Relaxed), 1, "sayings started");
    let status = account.home.status();
    let disk = &status["filesystems"][0]["path"];
    let journalled = account.journalled();
    assert_eq!(
        journalled
            .iter()
            .map(|line| (&line["name"], &line["band"], &line["path"]))
            .collect::<Vec<_>>(),
        [(
            &serde_json::json!(NAME),
            &serde_json::json!("filling"),
            disk
        )],
        "the journal should hold one line of the pain said: its name, the band the disk \
         left healthy for and the disk as the status names it"
    );
    assert!(account.keeps(), "which disk is past its bound wasn't kept");
}

#[test]
fn a_disk_that_stays_past_healthy_is_not_said_again_however_deep_it_goes_or_eases() {
    let account = Account::new();
    let (mut guard, started) = account.guard();
    let frees = [FILLING, FILLING, NEARLY_FULL, FILLING, WITHIN_MARGIN];
    for (nth, free) in (0..).zip(frees) {
        account.step(&mut guard, nth, free).unwrap();
    }
    assert_eq!(
        (
            account.said(),
            started.load(Ordering::Relaxed),
            account.journalled().len()
        ),
        (vec![SAID.to_owned()], 1, 1),
        "a disk read filling, filling, nearly full, filling and then within the margin \
         its band is left by was said, started and journalled other than once"
    );
}

#[test]
fn a_disk_is_said_again_only_after_a_step_read_it_healthy_and_clear() {
    let account = Account::new();
    let (mut guard, _) = account.guard();
    account.step(&mut guard, 0, FILLING).unwrap();
    account.step(&mut guard, 1, CLEAR).unwrap();
    assert_eq!(
        account.said(),
        [SAID],
        "a disk easing to healthy said a pain"
    );
    account.step(&mut guard, 2, FILLING).unwrap();
    assert_eq!(
        (account.said(), account.journalled().len()),
        (vec![SAID.to_owned(); 2], 2),
        "a disk that left healthy a second time, a step having read it healthy between, \
         wasn't said and journalled a second time"
    );
}

#[test]
fn a_guard_started_again_says_nothing_of_a_disk_the_last_guard_said() {
    let account = Account::new();
    let (mut guard, _) = account.guard();
    account.step(&mut guard, 0, FILLING).unwrap();
    drop(guard);
    // A guard started knows no band to hold the disk to, so it reads
    // one within the margin as healthy: it is past its bound still.
    let (mut again, started) = account.guard();
    account.step(&mut again, 1, WITHIN_MARGIN).unwrap();
    account.step(&mut again, 2, FILLING).unwrap();
    assert_eq!(
        (account.said(), started.load(Ordering::Relaxed)),
        (vec![SAID.to_owned()], 0),
        "a guard started over a disk the last guard said, which read within the margin \
         and then filling, said it again"
    );
    drop(again);
    let (mut third, _) = account.guard();
    account.step(&mut third, 3, CLEAR).unwrap();
    account.step(&mut third, 4, FILLING).unwrap();
    assert_eq!(
        account.said(),
        [SAID; 2],
        "a guard started over a disk it then read healthy and clear didn't say it as it \
         left healthy again"
    );
}

#[test]
fn where_the_script_is_no_file_nothing_is_said_started_journalled_or_kept() {
    let account = Account::new();
    fs::remove_file(&account.script).unwrap();
    // A folder of the script's name is no script either.
    for folder in [false, true] {
        if folder {
            fs::create_dir(&account.script).unwrap();
        }
        let (mut guard, started) = account.guard();
        account.step(&mut guard, 0, FILLING).unwrap();
        assert_eq!(
            (
                account.said(),
                started.load(Ordering::Relaxed),
                account.journalled().len(),
                account.keeps()
            ),
            (Vec::new(), 0, 0, false),
            "with no file at the script's path (a folder there: {folder}) a pain was said, \
             started, journalled or kept"
        );
    }
    fs::remove_dir(&account.script).unwrap();
    fs::write(&account.script, "").unwrap();
    let (mut guard, _) = account.guard();
    account.step(&mut guard, 1, FILLING).unwrap();
    assert_eq!(
        account.said(),
        [SAID],
        "the first step to find the script a file didn't say the disk past its bound by then"
    );
}

#[test]
fn a_guard_told_of_no_script_keeps_and_journals_nothing_of_a_pain() {
    let account = Account::new();
    let mut guard = account.unstarted(false);
    account.step(&mut guard, 0, FILLING).unwrap();
    assert_eq!(
        (account.said(), account.journalled().len(), account.keeps()),
        (Vec::new(), 0, false),
        "a guard whose config names no pain said, journalled or kept one"
    );
}

/// Whether the journal holds a pass that ended.
fn passed(home: &Home) -> bool {
    home.journal().iter().any(|line| line["event"] == "pass")
}

#[test]
fn a_saying_that_fails_fails_no_step_and_no_pass_and_is_not_tried_again() {
    // A node that takes the line and fails, as one that can't load the
    // script does, and a node that isn't there.
    for (what, node) in [
        ("fails", Some("echo no >&2; exit 1")),
        ("isn't there", None),
    ] {
        let account = node.map_or_else(Account::new, Account::whose_node);
        if node.is_none() {
            fs::remove_file(&account.node).unwrap();
        }
        let (mut guard, started) = account.guard();
        let stepped = account.step(&mut guard, 0, FILLING);
        assert!(
            stepped.is_ok(),
            "a step whose saying's node {what} failed: {stepped:?}"
        );
        assert!(
            passed(&account.home),
            "the filling disk's pass didn't go at the step whose saying's node {what}"
        );
        account.step(&mut guard, 1, FILLING).unwrap();
        assert_eq!(
            (started.load(Ordering::Relaxed), account.journalled().len()),
            (1, 1),
            "a saying whose node {what} should be started and journalled once, and not \
             tried again while the disk stays past healthy"
        );
    }
}

#[test]
fn a_thread_that_wont_start_fails_no_step_and_journals_no_pain_said() {
    let account = Account::new();
    let mut guard = account.unstarted(true);
    let tries = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&tries);
    guard.pain_started_by(Arc::new(move |_| {
        count.fetch_add(1, Ordering::Relaxed);
        Err(io::Error::from_raw_os_error(libc::EAGAIN))
    }));
    let stepped = account.step(&mut guard, 0, FILLING);
    assert!(
        stepped.is_ok(),
        "a step whose saying no thread would start for failed: {stepped:?}"
    );
    assert!(
        passed(&account.home),
        "the filling disk's pass didn't go at the step no thread would start at"
    );
    assert_eq!(
        (
            tries.load(Ordering::Relaxed),
            account.said(),
            account.journalled().len()
        ),
        (1, Vec::new(), 0),
        "a thread refused once should be tried once, with nothing said and no pain \
         journalled as said"
    );
    // The refused thread left nothing going: a second leaving is tried.
    account.step(&mut guard, 1, CLEAR).unwrap();
    account.step(&mut guard, 2, FILLING).unwrap();
    assert_eq!(
        tries.load(Ordering::Relaxed),
        2,
        "a thread was tried for the disk's second leaving other than once"
    );
}

#[test]
fn a_step_never_waits_for_the_saying_which_its_own_thread_runs() {
    let home = Home::new();
    let fifo = home.root.join("held");
    let named = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: a valid, NUL-ended path, and a mode.
    assert_eq!(unsafe { libc::mkfifo(named.as_ptr(), 0o600) }, 0);
    // The node waits to read a line from the case before it ends.
    let held = format!(
        "read -r _ < '{0}'\necho ended >> '{1}'",
        fifo.display(),
        "$LOG"
    );
    let account = Account {
        free: Arc::new(AtomicU64::new(CLEAR)),
        script: home.root.join("own-pain.ts"),
        node: home.root.join("node"),
        log: home.root.join("said.log"),
        home,
    };
    fs::create_dir_all(account.home.root.join("scratch")).unwrap();
    fs::write(&account.script, "").unwrap();
    let held = held.replace("$LOG", &account.log.display().to_string());
    script_as_node(&account.node, &account.script, &account.log, &held);
    let mut guard = account.unstarted(true);
    account.step(&mut guard, 0, FILLING).unwrap();
    // The step is over and the node can't have ended: only a line from
    // here lets it.
    assert!(
        !account.said().contains(&"ended".to_owned()),
        "the node ended with nothing to read: {:?}",
        account.said()
    );
    assert_eq!(
        account.journalled().len(),
        1,
        "the step didn't journal the pain it handed its thread"
    );
    // A second leaving while the first is still being said is dropped.
    account.step(&mut guard, 1, CLEAR).unwrap();
    account.step(&mut guard, 2, FILLING).unwrap();
    assert_eq!(
        account.journalled().len(),
        1,
        "a pain met while the last was still being said was journalled as said"
    );
    // Opened without waiting, which fails until the node reads.
    crate::waiting::until("the stand-in for node to read its line", || {
        let mut unwaited = fs::File::options();
        let opened = unwaited
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&fifo);
        opened.is_ok_and(|mut held| held.write_all(b"go\n").is_ok())
    });
    crate::waiting::until("the saying to end once its node may", || {
        account.said().contains(&"ended".to_owned())
    });
    assert_eq!(
        account.said(),
        [SAID, "ended"],
        "one node should have run, for the first leaving alone"
    );
}

#[test]
fn the_command_is_the_harnesss_own_line_ended_past_ten_seconds() {
    let account = Account::new();
    let config = account.config(true);
    let by = config.pain.expect("a config naming a pain keeps it");
    let pain = Pain::by(by);
    let job = pain
        .job()
        .expect("a script that is a file is one to say a pain by");
    assert_eq!(
        job.argv,
        [
            account.node.as_os_str(),
            OsStr::new("--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"),
            account.script.as_os_str(),
            OsStr::new("met"),
            OsStr::new("failed"),
            OsStr::new("disk-bound"),
            OsStr::new("A disk past its bound"),
        ],
        "node is given the harness's own line: the script, then met failed, the name and \
         the words as one word"
    );
    assert_eq!(
        (job.timeout, WITHIN, job.idle, job.env.len()),
        (Duration::from_secs(10), Duration::from_secs(10), false, 0),
        "the command is ended past ten seconds, at the guard's own priority and in its \
         own environment"
    );
    assert_eq!(
        (NAME, WORDS),
        ("disk-bound", "A disk past its bound"),
        "the name and the words the count keeps the guard's pain by"
    );
    // A script gone since a step found it is none to say a pain by.
    fs::remove_file(&account.script).unwrap();
    assert!(
        pain.job().is_none() && !pain.say(),
        "a script that is no file was one to say a pain by"
    );
}

#[test]
fn what_left_a_pain_unsaid_is_said_in_one_line_and_a_line_kept_says_nothing() {
    let node = Path::new("/a/node");
    let ended = |status: Option<i32>, stderr: &str| {
        Ok(Ran::Finished(Output {
            status,
            stderr: stderr.as_bytes().to_vec(),
            ..Output::default()
        }))
    };
    let cases = [
        (ended(Some(0), ""), None),
        (ended(Some(0), " \n"), None),
        (Ok(Ran::Stopped), None),
        (
            ended(Some(0), "kept nothing: the folder\nis another's\n"),
            Some("the count says: kept nothing: the folder\\nis another\\'s"),
        ),
        (
            ended(Some(2), "asked wrongly"),
            Some("/a/node ended with 2: asked wrongly"),
        ),
        (ended(None, ""), Some("/a/node was ended by a signal: ")),
        (
            Ok(Ran::TimedOut),
            Some("/a/node was ended, not done within 10 s"),
        ),
        (
            Err(io::Error::other("no such file")),
            Some("/a/node wouldn't start: no such file"),
        ),
    ];
    for (ran, meant) in cases {
        let ran_as = format!("{ran:?}");
        assert_eq!(
            unsaid(node, ran).as_deref(),
            meant,
            "what is said of a command that ran as {ran_as}"
        );
    }
}

#[test]
fn two_disks_leaving_healthy_at_one_step_are_one_pain_the_deeper_named() {
    let home = Home::new();
    let mut past = Past::kept_in(&home.root);
    let read = |path: &'static str, band: Band, clear: bool| Read {
        path: Path::new(path),
        band,
        clear,
    };
    let both = [
        read("/one", Band::Filling, false),
        read("/two", Band::NearlyFull, false),
        read("/three", Band::Healthy, true),
    ];
    // Whether a pain can be said is asked only where a disk left
    // healthy, and where it can't none is taken as having left.
    let asked = std::cell::Cell::new(0);
    let can_say = |can: bool| {
        let asked = &asked;
        move || {
            asked.set(asked.get() + 1);
            can
        }
    };
    assert_eq!(
        (past.read(both, can_say(false)), asked.get()),
        (None, 1),
        "two disks leaving healthy where no pain can be said, and how often that was asked"
    );
    assert!(
        !home.root.join(FILE).exists(),
        "a disk was kept as past its bound where no pain could be said of it"
    );
    assert_eq!(
        past.read(both, can_say(true)),
        Some((PathBuf::from("/two"), Band::NearlyFull)),
        "of two disks that left healthy at one step, the deeper is the one named"
    );
    assert_eq!(
        (past.read(both, can_say(true)), asked.get()),
        (None, 2),
        "two disks said at one step were said again at the next, or whether a pain can be \
         said was asked with none to say"
    );
    // A disk another left healthy beside stays as it was, and one no
    // step reads is held as it was last read.
    let third = [
        read("/one", Band::Healthy, true),
        read("/three", Band::CriticallyFull, false),
    ];
    assert_eq!(
        past.read(third, || true),
        Some((PathBuf::from("/three"), Band::CriticallyFull)),
        "a third disk leaving healthy while another eases"
    );
    let kept = fs::read_to_string(home.root.join(FILE)).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert_eq!(
        kept,
        serde_json::json!({ "version": 1, "past": ["/three", "/two"] }),
        "what is kept of the disks past their bound"
    );
    assert_eq!(
        Past::kept_in(&home.root).read([read("/two", Band::Filling, false)], || true),
        None,
        "a disk kept as past its bound was said again by what read the keeping"
    );
}

#[test]
fn a_keeping_that_wont_read_or_write_says_a_disk_again_and_stops_nothing() {
    let home = Home::new();
    fs::write(home.root.join(FILE), "not json").unwrap();
    let filling = || {
        [Read {
            path: Path::new("/one"),
            band: Band::Filling,
            clear: false,
        }]
    };
    assert_eq!(
        Past::kept_in(&home.root).read(filling(), || true),
        Some((PathBuf::from("/one"), Band::Filling)),
        "a keeping that won't read is read as no disk past its bound"
    );
    // A folder where the keeping goes refuses each write of it.
    let refusing = home.root.join("refusing");
    fs::create_dir_all(refusing.join(FILE).join("x")).unwrap();
    let mut past = Past::kept_in(&refusing);
    assert_eq!(
        (past.read(filling(), || true), past.read(filling(), || true)),
        (Some((PathBuf::from("/one"), Band::Filling)), None),
        "a keeping that won't write still holds the disk as said while its guard runs"
    );
}

#[test]
fn only_the_accounts_guard_is_told_to_say_a_pain_and_by_plain_paths() {
    let config = |scope: &str, more: &str, script: &str, node: &str| {
        Config::parse(&format!(
            r#"{{ "version": 1, "scope": "{scope}", {more} "sources": {{}},
                 "pain": {{ "script": "{script}", "node": "{node}" }} }}"#
        ))
        .map(|config| config.pain)
    };
    let (script, node) = ("/home/someone/own-pain.ts", "/nix/store/node");
    let told = config("user", "", script, node).expect("an account's guard takes a pain");
    assert_eq!(
        told.map(|by| (by.script, by.node)),
        Some((PathBuf::from(script), PathBuf::from(node))),
        "the script and the node an account's config names"
    );
    let refusals = [
        (
            config("system", r#""boot": "/boot","#, script, node),
            "pain belongs to the user daemon",
        ),
        (
            config("user", "", "own-pain.ts", node),
            "own-pain.ts is not a plain absolute path",
        ),
        (
            config("user", "", script, "/nix/../node"),
            "/nix/../node is not a plain absolute path",
        ),
    ];
    for (parsed, meant) in refusals {
        assert_eq!(
            parsed.err().as_deref(),
            Some(meant),
            "why a config naming a pain is refused"
        );
    }
    let untold = Config::parse(r#"{ "version": 1, "scope": "user", "sources": {}, "pain": null }"#);
    assert_eq!(
        untold.map(|config| config.pain),
        Ok(None),
        "a pain set to nothing is none"
    );
}
