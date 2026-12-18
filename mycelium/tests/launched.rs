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
//!
//! A start that cuts its tree, or makes a folder of its own, runs
//! words after the launcher's that name the program its machine
//! declares for that, and a launcher takes them only where the
//! program is the one it declares itself. So the cases below those of
//! the launcher alone hold words of that shape, a stand-in that
//! writes the program it was handed to a file as it runs, and a
//! holder told which word that is and the key it is declared under.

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
    written(home, "launched", runs)
}

/// The lines a stand-in wrote to `home`'s `file`, one to a run, once
/// it has run `runs` times.
fn written(home: &Path, file: &str, runs: usize) -> Vec<String> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let said = fs::read_to_string(home.join(file)).unwrap_or_default();
        let words: Vec<String> = said.lines().map(str::to_owned).collect();
        if words.len() >= runs {
            return words;
        }
        assert!(
            Instant::now() < deadline,
            "what writes {file} never ran {runs} times; it ran as {words:?}"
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

/// A program a machine declares for a session's tree, as a start's
/// words hold one after its launcher's.
struct Shape {
    /// The key of `trees` it is declared under.
    key: &'static str,
    /// The word a start's words say before it.
    word: &'static str,
    /// The words they say after it.
    names: &'static [&'static str],
}

/// A zone's cut, a repository's cut and a folder of a session's own.
const SHAPES: [Shape; 3] = [
    Shape {
        key: "cut",
        word: "cut",
        names: &["tree-1", "areas/rows"],
    },
    Shape {
        key: "repository",
        word: "cut",
        names: &["tree-1", "example.com:owner/skiff"],
    },
    Shape {
        key: "own",
        word: "own",
        names: &["sprout-1"],
    },
];

/// The program a machine declares for a session's tree on the `day`
/// named: a whole path nothing stands at, which the stand-ins only
/// write down.
fn program(home: &Path, day: &str) -> String {
    let named = home.join(format!("tree-program-{day}"));
    named.display().to_string()
}

/// As [`declares`], declaring `trees` beside the launcher: a way to
/// cut a zone's tree, without which none of them is read, and the
/// program `tree` names under its key, where it names one.
fn declares_trees(home: &Path, launcher: &[String], tree: Option<(&str, &str)>) -> PathBuf {
    let declared = home.join("declared.json");
    let mut trees = serde_json::json!({"cut": home.join("cuts-a-zone")});
    if let Some((key, program)) = tree {
        trees[key] = serde_json::json!(program);
    }
    let said = serde_json::json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "fence": {"fence": {"builders": [], "forges": [], "secrets": [], "runs": launcher}},
        "trees": trees,
    });
    fs::write(&declared, said.to_string()).expect("what the machine declares is written");
    declared
}

/// The words a start of `shape` runs after its launcher's, as its
/// node makes them with `program`: `sh -c WORDS WORD PROGRAM` and the
/// names. The words here write the word they were handed before the
/// program to `home`'s `tree-word` and the program to its `tree-by`,
/// a line each run, and run what follows the names.
fn tree_words(home: &Path, shape: &Shape, program: &str) -> Vec<String> {
    let runs = format!(
        "printf '%s\\n' \"$0\" >> '{}'; printf '%s\\n' \"$1\" >> '{}'; shift {}; exec \"$@\"",
        home.join("tree-word").display(),
        home.join("tree-by").display(),
        shape.names.len() + 1
    );
    let opens = ["sh", "-c", &runs, shape.word, program];
    let words = opens.into_iter().chain(shape.names.iter().copied());
    words.map(str::to_owned).collect()
}

/// As [`follows`], telling the holder too which word it runs within
/// is the program its machine declares for the session's tree, the
/// fifth after the launcher's, and the `key` of `trees` it is
/// declared under.
fn follows_tree(declared: &Path, words: usize, key: &str) -> String {
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    serde_json::json!({
        "file": declared, "declarers": declarers, "kind": "fence", "words": words,
        "tree": {"word": words + 4, "key": key},
    })
    .to_string()
}

/// The programs the stand-in words in `home` were handed, one to a
/// run, once they have run `runs` times.
fn tree_by(home: &Path, runs: usize) -> Vec<String> {
    written(home, "tree-by", runs)
}

/// The word the stand-in words in `home` were handed before the
/// program, one to a run, once they have run `runs` times.
fn tree_word_by(home: &Path, runs: usize) -> Vec<String> {
    written(home, "tree-word", runs)
}

/// The lines the holder in `home` said that hold `words`.
fn said_of(home: &Path, words: &str) -> Vec<String> {
    let said = fs::read_to_string(home.join("said")).expect("the holder's own words");
    let lines = said.lines().filter(|line| line.contains(words));
    lines.map(str::to_owned).collect()
}

// A session held through a lay of its machine that moves the program
// which cuts its tree is the case. Its holder read the launcher anew
// at each start and kept the words after it, so the launcher of the
// day met the program of the day the hold began, took it for no
// start of a session and ran the lot as a plain command, which ended
// the session at its first start after the lay. Told which word is
// that program and the key it is declared under, the holder reads it
// with the launcher as each start begins. It runs none of the words
// it was begun within that are the launcher's, so the hold here is
// begun within a launcher whose program stands nowhere, as one a
// machine has since cleared away doesn't, and starts all the same.
#[test]
fn a_program_begun_again_starts_with_the_tree_program_its_machine_declares_by_then() {
    for shape in &SHAPES {
        let key = shape.key;
        let home = short_home();
        let first = launcher(home.path(), "first");
        let began = program(home.path(), "first");
        let declared = declares_trees(home.path(), &first, Some((key, &began)));
        let mut gone = first.clone();
        gone[0] = home.path().join("no-launcher").display().to_string();
        let within = [gone.clone(), tree_words(home.path(), shape, &began)].concat();
        let follows = follows_tree(&declared, first.len(), key);
        let held = beginning_again(home.path(), 1);
        let told = ["--within-follows", follows.as_str()];
        let _holder = holder(home.path(), &within, &told, &held);
        assert_eq!(
            (launched(home.path(), 1), tree_by(home.path(), 1)),
            (vec!["first".to_owned()], vec![began.clone()]),
            "{key}: its first start runs within the launcher and with the program declared \
             as its hold begins"
        );

        let moved = program(home.path(), "second");
        let second = launcher(home.path(), "second");
        declares_trees(home.path(), &second, Some((key, &moved)));
        begins_again(home.path());

        assert_eq!(
            launched(home.path(), 2),
            ["first", "second"],
            "{key}: its next start runs within the launcher declared by then"
        );
        assert_eq!(
            (tree_by(home.path(), 2), tree_word_by(home.path(), 2)),
            (
                vec![began.clone(), moved.clone()],
                vec![shape.word.to_owned(); 2]
            ),
            "{key}: and with the program declared by then, the one that launcher takes, \
             the word before it as begun"
        );
        let file = declared.display();
        let said = format!("hold launch1 starts its program within the launcher {file} declares");
        assert_eq!(
            said_of(home.path(), "starts its program within the launcher"),
            [
                format!("{said} now, {first:?}, where its node began it within {gone:?}"),
                format!("{said} now, {second:?}, where its last start ran within {first:?}"),
            ],
            "{key}: the holder says each start within another launcher once, as ever"
        );
        let with = format!(
            "hold launch1 starts its program with the `trees.{key}` program {file} declares \
             now, {moved:?}, where its last start ran with {began:?}"
        );
        assert_eq!(
            said_of(home.path(), "starts its program with the `trees."),
            [with],
            "{key}: and the start with another program once, where its node's log is"
        );
    }
}

/// The lines the holder in `home` said of a start that ran with the
/// program its last start ran with, for want of one it could read
/// under `key`.
fn said_it_kept_its_last_program(home: &Path, key: &str) -> Vec<String> {
    let kept = format!("with the `trees.{key}` program its last start ran with");
    said_of(home, &kept)
}

/// A hold begun in `home` within the first day's launcher and the
/// words of `shape`, its holder told which of them is its tree's
/// program, with a program that is begun again `times` times: the
/// holder, the file its machine declares in and the program it was
/// begun with, once its first start has run with that program.
fn held_in_a_tree(home: &Path, shape: &Shape, times: usize) -> (Running, PathBuf, String) {
    let first = launcher(home, "first");
    let began = program(home, "first");
    let declared = declares_trees(home, &first, Some((shape.key, &began)));
    let within = [first.clone(), tree_words(home, shape, &began)].concat();
    let follows = follows_tree(&declared, first.len(), shape.key);
    let held = beginning_again(home, times);
    let told = ["--within-follows", follows.as_str()];
    let holder = holder(home, &within, &told, &held);
    assert_eq!(
        tree_by(home, 1),
        [began.as_str()],
        "its first start runs with the program declared as its hold begins"
    );
    (holder, declared, began)
}

// A start that can read no launcher keeps the pair its last start ran
// with, the launcher and the program it takes, though the file
// declares another program by then: the two are of one reading. The
// start still runs, and the holder says so of the program where its
// node's log is, once for as long as that is why, as it does of the
// launcher, and once more where the launcher is read and the program
// alone isn't. A start once both are read runs with what the file
// declares by then.
#[test]
fn a_program_begun_again_while_no_tree_program_can_be_read_starts_with_its_last() {
    // A zone's cut is declared wherever a tree is, so the program that
    // can be left out beside a launcher is one of the other two.
    let shape = &SHAPES[2];
    let home = short_home();
    let (_holder, declared, began) = held_in_a_tree(home.path(), shape, 4);

    // A launcher that doesn't end with `--` is read as none, beside
    // trees that are read.
    let first = launcher(home.path(), "first");
    let (_, unended) = first.split_last().expect("a launcher has words");
    let other = program(home.path(), "other");
    declares_trees(home.path(), unended, Some((shape.key, &other)));
    begins_again(home.path());
    assert_eq!(
        (launched(home.path(), 2), tree_by(home.path(), 2)),
        (vec!["first".to_owned(); 2], vec![began.clone(); 2]),
        "a start that reads no launcher runs within and with what its last start did, \
         whatever program is declared beside none"
    );
    fs::write(&declared, "{ this declares nothing").expect("the declaration is spoilt");
    begins_again(home.path());
    assert_eq!(
        (launched(home.path(), 3), tree_by(home.path(), 3)),
        (vec!["first".to_owned(); 3], vec![began.clone(); 3]),
        "and so does the one after it, the declaration unread"
    );
    let said = said_it_kept_its_last_program(home.path(), shape.key);
    assert_eq!(
        said.len(),
        1,
        "the holder says so of the program once for both, where its node's log is: {said:?}"
    );
    assert!(
        said[0].contains("launch1") && said[0].contains(&declared.display().to_string()),
        "naming its hold and the file that can't be read: {said:?}"
    );

    declares_trees(home.path(), &launcher(home.path(), "second"), None);
    begins_again(home.path());
    assert_eq!(
        (
            launched(home.path(), 4).pop(),
            tree_by(home.path(), 4).pop()
        ),
        (Some("second".to_owned()), Some(began.clone())),
        "a start that reads a launcher and no program runs within it, with its last program"
    );
    let said = said_it_kept_its_last_program(home.path(), shape.key);
    assert_eq!(
        said.len(),
        2,
        "and the holder says so once more, since why none is read is another: {said:?}"
    );
    assert!(
        said[1].ends_with("its `trees.own` names no program by a whole path"),
        "saying why: {said:?}"
    );

    let moved = program(home.path(), "third");
    let third = launcher(home.path(), "third");
    declares_trees(home.path(), &third, Some((shape.key, &moved)));
    begins_again(home.path());
    assert_eq!(
        (
            launched(home.path(), 5).pop(),
            tree_by(home.path(), 5).pop()
        ),
        (Some("third".to_owned()), Some(moved)),
        "and a start once both are read runs within and with what the file declares by then"
    );
}

// A machine laid so that it declares a launcher and no longer the
// program a hold's tree was cut by leaves that hold nothing to read
// for the word: its start still runs, within the launcher declared
// by then and with the program of its last start, parking and ending
// nothing, and the holder says so once until the machine declares
// one again.
#[test]
fn a_program_begun_again_while_its_machine_declares_no_such_tree_program_starts_with_its_last() {
    let shape = &SHAPES[1];
    let home = short_home();
    let (_holder, declared, began) = held_in_a_tree(home.path(), shape, 3);

    for (runs, day) in [(2, "second"), (3, "third")] {
        declares_trees(home.path(), &launcher(home.path(), day), None);
        begins_again(home.path());
        assert_eq!(
            (
                launched(home.path(), runs).pop(),
                tree_by(home.path(), runs)
            ),
            (Some(day.to_owned()), vec![began.clone(); runs]),
            "start {runs} runs within the launcher declared by then, with its last program"
        );
    }
    let said = said_it_kept_its_last_program(home.path(), shape.key);
    assert_eq!(
        said.len(),
        1,
        "the holder says so once for both starts, where its node's log is: {said:?}"
    );
    assert!(
        said[0].contains("launch1") && said[0].contains(&declared.display().to_string()),
        "naming its hold and the file that declares none: {said:?}"
    );
    assert!(
        said[0].ends_with("its `trees.repository` names no program by a whole path"),
        "and why none is read: {said:?}"
    );

    let moved = program(home.path(), "fourth");
    let fourth = launcher(home.path(), "fourth");
    declares_trees(home.path(), &fourth, Some((shape.key, &moved)));
    begins_again(home.path());
    assert_eq!(
        (
            launched(home.path(), 4).pop(),
            tree_by(home.path(), 4).pop()
        ),
        (Some("fourth".to_owned()), Some(moved)),
        "and a start once the machine declares one again runs with it"
    );
}

/// What a holder is told beside the words of a start that cuts a
/// zone's tree, of which `words` are its launcher's, in each way that
/// names it no tree's program it reads: nothing to follow at all;
/// where its launcher is declared and no more; and a tree's program
/// said under a key it doesn't know, in no shape of one, at a place
/// past its words, at a word that is no whole path, and among its
/// launcher's own. Each is none where it is told nothing to follow,
/// and else what it is told as `tree`, null where that isn't said.
fn told_of_none(words: usize) -> Vec<(&'static str, Option<serde_json::Value>)> {
    use serde_json::json;
    vec![
        ("nothing to follow", None),
        ("no tree's program", Some(json!(null))),
        (
            "one under a key it doesn't know",
            Some(json!({"word": words + 4, "key": "later"})),
        ),
        ("one in no shape it reads", Some(json!("cut"))),
        (
            "one past every word it runs within",
            Some(json!({"word": 99, "key": "cut"})),
        ),
        (
            "one at a word that is no whole path",
            Some(json!({"word": words + 3, "key": "cut"})),
        ),
        (
            "one among its launcher's own words",
            Some(json!({"word": 0, "key": "cut"})),
        ),
    ]
}

// What stays as it was. A holder told nothing to follow starts its
// program within and with the words it was begun with. One told
// where its launcher is declared and of no tree's program follows the
// launcher and keeps the words after it. And one told of a tree's
// program it can't read, as a holder from before any was said is of
// every one, or at a place where none could stand, reads past it and
// does the same: it holds, its program starts each time, and no word
// after its launcher's is changed.
#[test]
fn a_holder_told_of_no_tree_program_it_reads_starts_with_the_one_it_was_begun_with() {
    let shape = &SHAPES[0];
    let words = launcher(Path::new("/"), "first").len();
    for (told_of, told) in told_of_none(words) {
        let home = short_home();
        let first = launcher(home.path(), "first");
        let began = program(home.path(), "first");
        let declared = declares_trees(home.path(), &first, Some((shape.key, &began)));
        let within = [first.clone(), tree_words(home.path(), shape, &began)].concat();
        let follows = told.as_ref().map(|tree| {
            let mut said: serde_json::Value =
                serde_json::from_str(&follows(&declared, first.len())).expect("it is JSON");
            if !tree.is_null() {
                said["tree"] = tree.clone();
            }
            said.to_string()
        });
        let told: Vec<&str> = (follows.iter())
            .flat_map(|follows| ["--within-follows", follows.as_str()])
            .collect();
        let held = beginning_again(home.path(), 1);
        let _holder = holder(home.path(), &within, &told, &held);
        assert_eq!(
            tree_by(home.path(), 1),
            [began.as_str()],
            "told {told_of}, its first start runs with the program it was begun with"
        );

        let moved = program(home.path(), "second");
        let second = launcher(home.path(), "second");
        declares_trees(home.path(), &second, Some((shape.key, &moved)));
        begins_again(home.path());

        let day = if follows.is_some() { "second" } else { "first" };
        assert_eq!(
            launched(home.path(), 2),
            ["first", day],
            "told {told_of}, its next start runs within the launcher it did before this"
        );
        assert_eq!(
            (tree_by(home.path(), 2), tree_word_by(home.path(), 2)),
            (vec![began; 2], vec![shape.word.to_owned(); 2]),
            "told {told_of}, and with the program it was begun with, the word before it as begun"
        );
    }
}

// A program is never put blind in a word's place. A holder told that
// a word names its tree's program where no whole path stands, as the
// word before the program is none, follows its launcher, changes no
// word after it, and says so once where its node's log is, however
// often its program starts.
#[test]
fn a_holder_told_of_a_tree_program_where_no_whole_path_stands_says_so_once() {
    let shape = &SHAPES[0];
    let home = short_home();
    let first = launcher(home.path(), "first");
    let began = program(home.path(), "first");
    let declared = declares_trees(home.path(), &first, Some((shape.key, &began)));
    let within = [first.clone(), tree_words(home.path(), shape, &began)].concat();
    let mut follows: serde_json::Value =
        serde_json::from_str(&follows_tree(&declared, first.len(), shape.key)).expect("it is JSON");
    let place = first.len() + 3;
    follows["tree"]["word"] = serde_json::json!(place);
    let follows = follows.to_string();
    let held = beginning_again(home.path(), 2);
    let told = ["--within-follows", follows.as_str()];
    let _holder = holder(home.path(), &within, &told, &held);
    for (runs, day) in [(2, "second"), (3, "third")] {
        let moved = program(home.path(), day);
        declares_trees(
            home.path(),
            &launcher(home.path(), day),
            Some((shape.key, &moved)),
        );
        begins_again(home.path());
        assert_eq!(
            (
                launched(home.path(), runs).pop(),
                tree_by(home.path(), runs)
            ),
            (Some(day.to_owned()), vec![began.clone(); runs]),
            "start {runs} runs within the launcher declared by then, with the program as begun"
        );
        assert_eq!(
            tree_word_by(home.path(), runs),
            vec![shape.word; runs],
            "start {runs} runs with the word it was told of as begun, no program in its place"
        );
    }
    let told = format!("is told word {place} of those it runs within is its `trees.cut` program");
    let lines = said_of(home.path(), &told);
    assert_eq!(
        lines.len(),
        1,
        "the holder says once that no program stands where it was told one does: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| line.contains("launch1")),
        "naming its hold: {lines:?}"
    );
}
