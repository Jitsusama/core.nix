//! The launcher a held program starts within, as its machine declares
//! it at each start: a holder outlives what its machine is laid with,
//! and its program is started again many times in one hold, so a
//! holder told where its launcher is declared reads it there as each
//! start begins.
//!
//! Each case runs the real holder, a `mycelium` process of its own,
//! told a launcher's stand-in and the file that declares it. The
//! stand-in writes the word it was declared with to a file as it
//! runs, then runs what it was given. The program held quits to be
//! started again each time the case says so, as a pi asked to begin
//! again does, and stays the last time.

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(60);

/// A process that is stopped when the test is done with it.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // Waited for only where it was told to stop.
        let _ = self.0.kill().and_then(|()| self.0.wait());
    }
}

/// A temporary home short enough for the socket kept under it, as a
/// held session's own temporary folder may not be.
fn short_home() -> tempfile::TempDir {
    /// The longest temporary folder a home is still made under.
    const LONGEST: usize = 50;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= LONGEST)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

/// The words of a launcher's stand-in declared with `word`: a shell
/// in the store that writes `word` to `home`'s `launched`, a line
/// each run, and then runs what it was given.
fn launcher(home: &Path, word: &str) -> Vec<String> {
    let sh = std::env::split_paths(&std::env::var_os("PATH").expect("a PATH"))
        .map(|folder| folder.join("sh"))
        .find(|sh| sh.is_file())
        .expect("sh is on the PATH");
    let runs = format!(
        "printf '%s\\n' \"$0\" >> '{}'; shift; exec \"$@\"",
        home.join("launched").display()
    );
    [&sh.display().to_string(), "-c", &runs, word, "--"]
        .map(ToOwned::to_owned)
        .to_vec()
}

/// The file in `home` that declares what a machine does, declaring
/// `launcher` as what its fenced sessions run within.
fn declares(home: &Path, launcher: &[String]) -> PathBuf {
    let declared = home.join("declared.json");
    let said = serde_json::json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "fence": {"fence": {"builders": [], "forges": [], "secrets": [], "runs": launcher}},
    });
    fs::write(&declared, said.to_string()).expect("what the machine declares is written");
    declared
}

/// What a holder is told of where the launcher it was begun within
/// is declared: the file, the accounts that may write it, the fence
/// it is declared for and how many words of its `--within` it is.
fn follows(declared: &Path, words: usize) -> String {
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    serde_json::json!({"file": declared, "declarers": declarers, "kind": "fence", "words": words})
        .to_string()
}

/// A program that begins again `times`: each run of it but the last
/// waits until `home`'s `go` is written to, made here as a pipe, and
/// then quits as one that is to start again at once does; the last
/// stays.
fn beginning_again(home: &Path, times: usize) -> String {
    let made = Command::new("mkfifo").arg(home.join("go")).status();
    assert!(
        made.is_ok_and(|made| made.success()),
        "a pipe the program waits on is made"
    );
    format!(
        "echo ran >> '{ran}'; [ \"$(wc -l < '{ran}')\" -le {times} ] || exec sleep 1000; \
         read go < '{go}'; : > \"$MYCELIUM_WAKE\"; exit 75",
        ran = home.join("ran").display(),
        go = home.join("go").display()
    )
}

/// A holder of `program` in `home`, each start of it within `within`
/// and told `told` beside that, its own words kept in `home`'s
/// `said`: answered once it says it holds.
fn holder(home: &Path, within: &[String], told: &[&str], program: &str) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = fs::File::create(home.join("said")).expect("where its own words go");
    let within = serde_json::to_string(within).expect("a launcher's words are JSON");
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        // Nothing of the session the tests run in, whose node's worker
        // socket would be asked where no node is here.
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "harbour", "holder", "--id", "launch1"])
        .args(["--within", &within])
        .args(told)
        .arg("--folder")
        .arg(home)
        .args(["--", "sh", "-c", program])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(said)
        .spawn()
        .expect("the holder starts");
    let mut held = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut held)
        .expect("the holder says how it went");
    let said = fs::read_to_string(home.join("said")).unwrap_or_default();
    assert_eq!(
        held.trim(),
        "held",
        "the holder holds its program; it said {said:?}"
    );
    Running(holder)
}

/// The words the launcher's stand-in in `home` ran declared with,
/// one to a run, once it has run `runs` times.
fn launched(home: &Path, runs: usize) -> Vec<String> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let said = fs::read_to_string(home.join("launched")).unwrap_or_default();
        let words: Vec<String> = said.lines().map(str::to_owned).collect();
        if words.len() >= runs {
            return words;
        }
        assert!(
            Instant::now() < deadline,
            "the launcher never ran {runs} times; it ran as {words:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Lets the program waiting in `home` go on, to quit and be started
/// again, from a thread nothing waits for: a write to its pipe waits
/// for a reader, and where none comes the case fails at what it
/// waits for next, by its patience.
fn begins_again(home: &Path) {
    let go = home.join("go");
    std::thread::spawn(move || fs::write(go, "go\n"));
}

// A session held through a switch of its machine's system is the
// case. Its holder kept the launcher's words it was begun with, a
// path in the store, and ran each later start of its program within
// that launcher: the pi and the tools that launcher names, from
// before the switch, for as long as the session was held, however
// often it began again. Told where its launcher is declared, the
// holder reads it as each start begins.
#[test]
fn a_program_begun_again_runs_within_the_launcher_its_machine_declares_by_then() {
    let home = short_home();
    let first = launcher(home.path(), "first");
    let declared = declares(home.path(), &first);
    let follows = follows(&declared, first.len());
    let program = beginning_again(home.path(), 1);
    let told = ["--within-follows", follows.as_str()];
    let _holder = holder(home.path(), &first, &told, &program);
    assert_eq!(
        launched(home.path(), 1),
        ["first"],
        "its first start runs within the launcher declared as its hold begins"
    );

    declares(home.path(), &launcher(home.path(), "second"));
    begins_again(home.path());

    assert_eq!(
        launched(home.path(), 2),
        ["first", "second"],
        "and its next start within the one declared by then, in the same hold"
    );
}

// A holder told nothing of where its launcher is declared follows
// none, as a hold from a terminal and one a pi fences for itself are:
// each start of its program runs within the words it was begun with,
// whatever a file beside it declares.
#[test]
fn a_program_whose_holder_follows_nothing_starts_within_the_words_it_was_begun_with() {
    let home = short_home();
    let first = launcher(home.path(), "first");
    declares(home.path(), &launcher(home.path(), "second"));
    let program = beginning_again(home.path(), 1);
    let _holder = holder(home.path(), &first, &[], &program);
    assert_eq!(
        launched(home.path(), 1),
        ["first"],
        "its first start runs within the words its hold was begun with"
    );

    begins_again(home.path());

    assert_eq!(
        launched(home.path(), 2),
        ["first", "first"],
        "and so does its next, told nothing to follow"
    );
}

/// The lines the holder in `home` said of a start that ran within the
/// launcher its last start ran within, for want of one it could read.
fn said_it_kept_its_last(home: &Path) -> Vec<String> {
    let said = fs::read_to_string(home.join("said")).expect("the holder's own words");
    let kept = said
        .lines()
        .filter(|line| line.contains("within the launcher its last start ran within"));
    kept.map(str::to_owned).collect()
}

// A declaration that can't be read as a start begins parks nothing
// and ends nothing: the program starts within the launcher its last
// start ran within, and the holder says so where its node's log is,
// once for as long as it can't be read. A start once it reads again
// runs within what it declares by then.
#[test]
fn a_program_begun_again_while_no_launcher_can_be_read_runs_within_its_last() {
    let home = short_home();
    let first = launcher(home.path(), "first");
    let declared = declares(home.path(), &first);
    let follows = follows(&declared, first.len());
    let program = beginning_again(home.path(), 3);
    let told = ["--within-follows", follows.as_str()];
    let _holder = holder(home.path(), &first, &told, &program);
    assert_eq!(
        launched(home.path(), 1),
        ["first"],
        "its first start runs within the launcher declared as its hold begins"
    );

    fs::write(&declared, "{ this declares nothing").expect("the declaration is spoilt");
    begins_again(home.path());
    assert_eq!(
        launched(home.path(), 2),
        ["first", "first"],
        "its next start runs within the launcher its last start ran within"
    );
    begins_again(home.path());
    assert_eq!(
        launched(home.path(), 3),
        ["first", "first", "first"],
        "and so does the one after it, the declaration still unread"
    );
    let said = said_it_kept_its_last(home.path());
    assert_eq!(
        said.len(),
        1,
        "the holder says so once for both, where its node's log is: {said:?}"
    );
    assert!(
        said[0].contains("launch1") && said[0].contains(&declared.display().to_string()),
        "naming its hold and the file that can't be read: {said:?}"
    );

    declares(home.path(), &launcher(home.path(), "second"));
    begins_again(home.path());
    assert_eq!(
        launched(home.path(), 4),
        ["first", "first", "first", "second"],
        "and a start once it reads again runs within what it declares by then"
    );
}
