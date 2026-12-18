//! The warm before a swap: each live pi run once on the version to come,
//! before `current` moves, a failure said and the swap going ahead, a
//! hold put meanwhile standing, and a removed version's cache entries
//! going with it.

mod common;
mod running;
mod tree;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use common::{Fixture, program};
use pi_packages::environment;
use pi_packages::guard::Guard;
use pi_packages::hold::{self, Hold};
use pi_packages::jiti;
use pi_packages::loaded::Pi;
use pi_packages::run::{self, Done};
use pi_packages::version::Place;
use pi_packages::warm;
use running::Running;
use serde_json::{Value, json};
use tree::files;

/// A process that says, through a file like a pi's, that it loaded `root`
/// and which pi it is. It ends with the test.
fn saying(place: &Place, root: &Path, pi: &Value) -> Running {
    let sleeping = Running(
        Command::new("sleep")
            .arg("600")
            .spawn()
            .expect("a process starts"),
    );
    fs::create_dir_all(place.loaded()).expect("the loaded folder");
    let file = place.loaded().join(sleeping.0.id().to_string());
    fs::write(&file, json!({ "root": root, "pi": pi }).to_string()).expect("what it loaded");
    sleeping
}

/// A pi that writes down what it was given into `seen`, and when it ran,
/// where `current` led, then runs `then` and ends with `code`.
///
/// Its node is the shell itself and its `cli.js` the script the shell
/// reads, so nothing a test writes is ever run as a program. A program
/// written here could still be open for writing when the warm ran it:
/// each test is a thread of one process, and a child another thread
/// forks holds every file this process has open until it execs its own
/// program, which the kernel refuses the run for as a text file busy.
/// It failed so once, on a machine of 88 cores under a whole zone's
/// checks. A script the shell only reads can't.
struct FakePi {
    _scratch: tempfile::TempDir,
    seen: PathBuf,
    said: Value,
}

impl FakePi {
    fn new(place: &Place, code: u8, then: &str) -> Self {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let seen = scratch.path().join("seen");
        let bundle = scratch.path().join("bundle");
        let tmp = scratch.path().join("tmp");
        for folder in [&seen, &bundle, &tmp] {
            fs::create_dir_all(folder).expect("a folder");
        }
        let node = program("sh");
        // The shell names the script it reads as `$0`, where a program
        // would find it first among what it was given. A word the warm
        // gave before the script isn't written down: the shell takes it
        // as an option of its own, and ends the run on one it doesn't
        // know.
        let script = format!(
            "echo \"$0\" \"$@\" > {seen}/args\n\
             {cp} \"$PI_CODING_AGENT_DIR/settings.json\" {seen}/settings.json\n\
             echo \"$TMPDIR\" > {seen}/tmp\n\
             {readlink} {current} > {seen}/current\n\
             {then}\n\
             exit {code}\n",
            // The warm's PATH is the installer's, with no coreutils.
            cp = program("cp").display(),
            readlink = program("readlink").display(),
            seen = seen.display(),
            current = place.current().display(),
        );
        fs::write(bundle.join("cli.js"), script).expect("pi's entry");
        let said = json!({ "node": node, "bundle": bundle, "tmp": tmp });
        Self {
            _scratch: scratch,
            seen,
            said,
        }
    }

    fn saw(&self, what: &str) -> Option<String> {
        fs::read_to_string(self.seen.join(what))
            .ok()
            .map(|text| text.trim().to_owned())
    }

    fn tmp(&self) -> PathBuf {
        PathBuf::from(self.said["tmp"].as_str().expect("a folder"))
    }

    /// The pi as a live record names it.
    fn pi(&self) -> Pi {
        let path = |key: &str| PathBuf::from(self.said[key].as_str().expect("a path"));
        Pi {
            node: path("node"),
            bundle: path("bundle"),
            tmp: path("tmp"),
        }
    }
}

/// Warm `pi` alone for the version `current` leads to, as an update would.
fn warm_current(fixture: &Fixture, pi: &FakePi) -> Vec<String> {
    let version = fs::canonicalize(fixture.place().current()).expect("current resolves");
    warm::warm(
        &fixture.config,
        &fixture.config.packages[0],
        &version,
        &[pi.pi()],
        &environment::build_env(&fixture.config),
    )
}

/// Whether a process is still running, a zombie counting as ended.
fn running(pid: &str) -> bool {
    fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        stat.rsplit(')')
            .next()
            .is_some_and(|rest| !rest.trim_start().starts_with('Z'))
    })
}

#[test]
fn a_live_pi_is_warmed_on_the_version_to_come_before_the_swap() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let before = fs::read_link(place.current()).expect("current");
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, "");
    let _live = saying(&place, &old, &pi.said);

    let outcome = fixture.advance("second");

    let Done::Moved { to, .. } = &outcome.done else {
        panic!("current did not move: {outcome:?}");
    };
    assert_eq!(outcome.unwarmed, Vec::<String>::new(), "{outcome:?}");
    let bundle = pi.said["bundle"].as_str().expect("a bundle");
    assert_eq!(
        pi.saw("args").as_deref(),
        Some(format!("{bundle}/cli.js --mode rpc --no-session").as_str()),
        "pi was not run in RPC mode from its bundle"
    );
    assert_eq!(
        pi.saw("current").map(PathBuf::from),
        Some(before),
        "the warm ran after the swap"
    );
    let settings: Value =
        serde_json::from_str(&pi.saw("settings.json").expect("its settings")).expect("JSON");
    let new = fs::canonicalize(place.versions().join(to)).expect("the new version");
    // The neighbour has no version yet, so the warm can't name it.
    assert_eq!(fixture.neighbour().current_commit(), None);
    assert_eq!(
        settings["packages"],
        json!([new]),
        "the warm didn't load the version to come"
    );
    assert_eq!(
        pi.saw("tmp").map(PathBuf::from),
        Some(pi.tmp()),
        "the warm wrote somewhere the pi doesn't read"
    );
    assert!(
        !place.dir.join(".warming").exists(),
        "the scratch state was kept"
    );
}

#[test]
fn a_failed_warm_is_said_and_the_swap_goes_ahead() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 3, "");
    let _live = saying(&place, &old, &pi.said);

    let outcome = fixture.advance("second");

    assert_eq!(outcome.unwarmed.len(), 1, "{outcome:?}");
    assert!(
        outcome.unwarmed[0].contains("exit status: 3"),
        "{:?}",
        outcome.unwarmed
    );
}

#[test]
fn a_pi_whose_bundle_is_gone_is_not_run() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, "");
    let mut said = pi.said.clone();
    said["bundle"] = json!("/nowhere/at/all");
    let _live = saying(&place, &old, &said);

    let outcome = fixture.advance("second");

    // A shell run on a script that isn't there writes nothing down and
    // fails, so a pi run all the same shows as one left unwarmed.
    assert_eq!(
        outcome.unwarmed,
        Vec::<String>::new(),
        "a pi that isn't there was run: {outcome:?}"
    );
}

#[test]
fn a_hold_put_while_the_warm_runs_stands() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let before = place.current_commit();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let hold = Hold {
        why: "a drill".to_owned(),
        until: None,
    };
    hold::put(&fixture.config, &hold).expect("a hold");
    let aside = fixture.config.root.join("hold-aside");
    fs::rename(hold::file(&fixture.config), &aside).expect("put aside");
    let pi = FakePi::new(
        &place,
        0,
        &format!(
            "{} {} {}",
            program("mv").display(),
            aside.display(),
            hold::file(&fixture.config).display()
        ),
    );
    let _live = saying(&place, &old, &pi.said);
    fixture.change("second");

    let outcome = fixture.update();

    assert!(matches!(outcome.done, Done::OnHold { .. }), "{outcome:?}");
    assert_eq!(place.current_commit(), before, "current moved under a hold");
}

#[test]
fn what_a_guard_waits_on_that_came_back_while_the_warm_ran_holds_the_swap() {
    // The warm takes minutes on a machine with many pis, so the guard
    // is asked again after it: an answer from before it lets nothing go.
    let fixture = Fixture::new();
    let place = fixture.place();
    let back = fixture.config.root.join("someone-back");
    let mut config = fixture.config.clone();
    config.packages.truncate(1);
    let waits = json!({
        "command": ["sh", "-c", format!("test -e {}", back.display())],
        "why": "someone came back",
    });
    config.packages[0].guard =
        Some(Guard::from_json(&json!({ "waitsWhile": [waits] })).expect("a guard"));
    let update = || {
        run::update_one(&config, &config.packages[0], SystemTime::now(), None).expect("an update")
    };
    update();
    let before = place.current_commit();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, &format!("echo back > {}", back.display()));
    let _live = saying(&place, &old, &pi.said);
    fixture.change("second");

    let outcome = update();

    assert!(
        matches!(outcome.done, Done::Waits { .. }),
        "a swap went on what its guard said before the warm: {outcome:?}"
    );
    assert_eq!(place.current_commit(), before, "current moved under a wait");
}

#[test]
fn a_removed_version_takes_its_cache_entries_with_it() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let commit = place.current_commit().expect("a commit");
    let first = fs::canonicalize(place.current()).expect("current resolves");
    fixture.advance("second");
    let hour_ago = SystemTime::now() - Duration::from_secs(3_600);
    File::options()
        .write(true)
        .open(place.retired().join(&commit))
        .and_then(|open| open.set_modified(hour_ago))
        .expect("retired an hour ago");
    let second = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, "");
    let _live = saying(&place, &second, &pi.said);
    let cache = jiti::cache_of(&pi.tmp());
    fs::create_dir_all(&cache).expect("a cache");
    let entry_of = |version: &Path| jiti::entry_names(&version.join("extension.ts"))[0].clone();
    let (gone, kept) = (entry_of(&first), entry_of(&second));
    for name in [&gone, &kept] {
        fs::write(cache.join(name), "").expect("an entry");
    }

    let third = fixture.advance("third");

    assert_eq!(third.removed, 1, "{third:?}");
    assert_eq!(fixture.versions().len(), 2, "only the first version went");
    assert!(
        !cache.join(&gone).exists(),
        "a removed version's entry was kept"
    );
    assert!(cache.join(&kept).exists(), "a kept version's entry went");
}

#[test]
fn a_warm_leaves_the_real_home_as_it_was() {
    let fixture = Fixture::new();
    fixture.update();
    let (_, home) = fixture
        .config
        .env
        .iter()
        .find(|(key, _)| key == "HOME")
        .expect("a home");
    let home = PathBuf::from(home);
    // Where an extension that builds its own path from the home folder
    // would write: its state, and the home it saw.
    let pi = FakePi::new(
        &fixture.place(),
        0,
        &format!(
            "{mkdir} -p \"$HOME/.local/state/pi\" && echo here > \"$HOME/.local/state/pi/presence\"\n\
             echo \"$HOME\" > \"$TMPDIR/home\"",
            mkdir = program("mkdir").display(),
        ),
    );
    let before = files(&home);

    let unwarmed = warm_current(&fixture, &pi);

    assert_eq!(unwarmed, Vec::<String>::new(), "the warm failed");
    let seen = fs::read_to_string(pi.tmp().join("home")).expect("the fake said its home");
    assert_ne!(
        PathBuf::from(seen.trim()),
        home,
        "the warm ran in the real home"
    );
    assert_eq!(files(&home), before, "the warm changed the real home");
}

#[test]
fn nothing_a_warm_started_outlives_it() {
    let fixture = Fixture::new();
    fixture.update();
    let pi = FakePi::new(
        &fixture.place(),
        0,
        &format!(
            "{sleep} 600 &\necho $! > \"$TMPDIR/child\"",
            sleep = program("sleep").display(),
        ),
    );

    let unwarmed = warm_current(&fixture, &pi);

    assert_eq!(unwarmed, Vec::<String>::new(), "the warm failed");
    let child = fs::read_to_string(pi.tmp().join("child")).expect("the fake started a child");
    let child = child.trim();
    let deadline = Instant::now() + Duration::from_secs(5);
    while running(child) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!running(child), "a child the warm started outlived it");
}

#[test]
fn a_pi_whose_process_ended_is_not_warmed() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, "");
    // As a warm stopped at its longest leaves its record: the process
    // is killed, and nothing takes the file back.
    drop(saying(&place, &old, &pi.said));

    let outcome = fixture.advance("second");

    assert_eq!(pi.saw("args"), None, "a pi whose process ended was warmed");
    assert_eq!(outcome.unwarmed, Vec::<String>::new(), "{outcome:?}");
}

#[test]
fn a_pi_whose_pid_was_given_again_is_not_warmed() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fixture.update();
    let old = fs::canonicalize(place.current()).expect("current resolves");
    let pi = FakePi::new(&place, 0, "");
    let live = saying(&place, &old, &pi.said);
    // Written before the process now holding its pid started, as when the
    // system gives a dead warm's pid to another program.
    let hour_ago = SystemTime::now() - Duration::from_secs(3_600);
    File::options()
        .write(true)
        .open(place.loaded().join(live.0.id().to_string()))
        .and_then(|open| open.set_modified(hour_ago))
        .expect("written an hour ago");

    let outcome = fixture.advance("second");

    assert_eq!(
        pi.saw("args"),
        None,
        "a pi whose pid was given again was warmed"
    );
    assert_eq!(outcome.unwarmed, Vec::<String>::new(), "{outcome:?}");
}
