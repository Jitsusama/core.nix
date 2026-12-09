//! `mycelium attach --on MACHINE` as a hold's own program, which a
//! session carried to another machine leaves running in its hold here:
//! it joins the session there only while a terminal is joined to its
//! own hold. The holder there counts each join as a terminal, so a
//! join with nobody at it had a session no terminal ever joined read
//! as joined, and as a window lost once its hold here ended (9
//! December 2026). Each case runs a holder of its own, with stand-ins
//! for SSH and, where one is asked, for the node.

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use mycelium::hold::socket;

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(20);

/// A process that is stopped when the test is done with it.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A temporary home short enough for the sockets kept under it, as a
/// holder's tests make one.
fn short_home() -> tempfile::TempDir {
    const ROOMY: usize = 50;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()))
}

/// Puts `body` in place as the program `name` in `dir`, by a child
/// process, since another test's fork holding the file open for writing
/// would keep it from running.
fn program(dir: &Path, name: &str, body: &str) {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
}

/// An `ssh` in `home` that says each run in `asked`, shows `far
/// joined`, starts a program of its own below it that says its
/// process in `below`, as a provider's program starts an SSH, and
/// stays until it is ended.
fn ssh_that_stays(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo run >> '{asked}'\n\
             sh -c 'echo $$ > \"{below}\"; exec sleep 1000' &\n\
             echo 'far joined'\n\
             wait\n",
            asked = home.join("asked").display(),
            below = home.join("below").display(),
        ),
    );
}

/// The words a holder in `home` runs as its program, a shell's: the
/// join of `5e55` on skiff, asking the node at `home`'s `node.sock`,
/// what it says kept in `said`. `as_its_program` has the shell become
/// the join, as a holder's own program is; otherwise the shell starts
/// it and waits, as a program held starts one.
fn join_words(home: &Path, as_its_program: bool) -> String {
    format!(
        "{how} '{mycelium}' --realm harbour --socket '{node}' attach --on skiff 5e55 \
         --first-wait 5 -- ssh -t -- skiff mycelium attach 5e55 2>> '{said}'{after}",
        how = if as_its_program { "exec" } else { "" },
        after = if as_its_program { "" } else { "; true" },
        mycelium = env!("CARGO_BIN_EXE_mycelium"),
        node = home.join("node.sock").display(),
        said = home.join("said").display(),
    )
}

/// A holder of the shell's words `program` as the hold `id`, as
/// [`holder_of`] starts one.
fn holder_told(home: &Path, id: &str, told: &[&str], program: &str) -> Running {
    holder_of(home, id, told, &["sh", "-c", program])
}

/// A holder of the program `words` as the hold `id`, run as a machine
/// whose runtime folder is under `home` with `home` first on its
/// path, told `told`, answering once it says it holds.
fn holder_of(home: &Path, id: &str, told: &[&str], words: &[&str]) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let path = format!(
        "{}:{}",
        home.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut holder = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .env("HOME", home)
        .env("PATH", path)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        // Nothing of the session the tests run in, as a holder's tests
        // leave it out.
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .args(["--realm", "harbour", "holder", "--id", id])
        .args(told)
        .arg("--folder")
        .arg(home)
        .arg("--")
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the holder starts");
    let mut said = String::new();
    BufReader::new(holder.stdout.take().expect("its standard output"))
        .read_line(&mut said)
        .expect("the holder says how it went");
    assert_eq!(said.trim(), "held", "the holder holds its program");
    Running(holder)
}

/// Waits until `holds` answers something, failing past the test's
/// patience saying `what` was waited for.
fn until<T>(what: &str, mut holds: impl FnMut() -> Option<T>) -> T {
    let asked = Instant::now();
    loop {
        if let Some(held) = holds() {
            return held;
        }
        assert!(asked.elapsed() < PATIENCE, "never: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// How many lines of the file at `path` are `line`, none where it
/// isn't there.
fn lines_of(path: &Path, line: &str) -> usize {
    let said = fs::read_to_string(path).unwrap_or_default();
    said.lines().filter(|said| said.contains(line)).count()
}

/// What the record at `path` says, read as JSON, once `wanted` holds of
/// it.
fn says(path: &Path, wanted: impl Fn(&serde_json::Value) -> bool) -> serde_json::Value {
    until(
        &format!("{} says what was waited for", path.display()),
        || {
            fs::read(path)
                .ok()
                .and_then(|said| serde_json::from_slice::<serde_json::Value>(&said).ok())
                .filter(|said| wanted(said))
        },
    )
}

/// An `ssh` in `home` that says each run in `asked` and ends 3, as a
/// join there that ended so.
fn ssh_that_ends(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo run >> '{asked}'\nexit 3\n",
            asked = home.join("asked").display()
        ),
    );
}

/// Writes the record of the hold `id` in `held` as a holder of this
/// process's own would, whole under another name first, saying
/// `joined` terminals, or no count for none.
fn record(held: &Path, id: &str, joined: Option<u32>) {
    let mut said = serde_json::json!({
        "id": id,
        "command": ["mycelium"],
        "folder": held,
        "holder": std::process::id(),
        "pid": 1,
        "since": "2026-11-16T10:00:00Z",
    });
    if let Some(joined) = joined {
        said["joined"] = joined.into();
    }
    let writing = held.join(format!(".{id}.json"));
    fs::write(&writing, said.to_string()).expect("the record is written");
    fs::rename(&writing, held.join(format!("{id}.json"))).expect("the record is named");
}

/// The join of `5e55` on skiff run by this process as the program of
/// the hold `id` in `held`, a folder of `home`'s: told the hold's
/// names as a holder tells them, with `home` first on its path, what
/// it says kept in `home`'s `said`. It is stopped when the test is
/// done with it.
fn join_of(home: &Path, held: &Path, id: &str) -> Running {
    let said = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("said"))
        .expect("what it says is kept");
    let path = format!(
        "{}:{}",
        home.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut join = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    join.args(["--realm", "harbour", "--socket"])
        .arg(home.join("node.sock"))
        .args(["attach", "--on", "skiff", "5e55", "--first-wait", "5"])
        .args([
            "--", "ssh", "-t", "--", "skiff", "mycelium", "attach", "5e55",
        ])
        .env("PATH", path)
        .env("MYCELIUM_HELD", id)
        .env("MYCELIUM_PARKED", held.join(format!("{id}.parked")))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(said);
    Running(join.spawn().expect("mycelium runs"))
}

/// A folder of holds under `home` with the socket of the hold `id` in
/// it, which is kept as long as what this answers is.
fn held_with(home: &Path, id: &str) -> (std::path::PathBuf, UnixListener) {
    let held = home.join("held");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&held)
        .expect("the folder of holds is made");
    let serving = UnixListener::bind(socket(&held, id)).expect("the hold's socket");
    (held, serving)
}

// A holder from before the count says none, so a join can't tell by
// its word whether a window is on such a hold: it joins as it did
// before. What lists the holds fills a count in from the marks its
// joins left beside the record, which is no word of the holder's, so
// a mark there changes nothing (our council on this change, 000107).
#[test]
fn a_join_whose_holds_record_says_no_count_joins_at_once_whatever_marks_lie_beside_it() {
    let home = short_home();
    ssh_that_ends(home.path());
    let (held, _serving) = held_with(home.path(), "old1");
    record(&held, "old1", None);
    // The mark of a join that left, the time the node wrote in it.
    fs::write(held.join("old1.0a1b2c3d.join"), "2026-11-16T10:05:00Z\n")
        .expect("a join's mark is left");

    let mut join = join_of(home.path(), &held, "old1");
    let ended = until("the join ends", || join.0.try_wait().ok().flatten());

    assert_eq!(ended.code(), Some(3), "ending as its join did");
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        1,
        "it joined at once"
    );
}

// A window opened from a shell under some program's holder inherits
// that program's names, and is no program of the hold: whoever is at
// it is at its own terminal, which the hold's count says nothing of.
#[test]
fn a_join_a_held_program_starts_joins_though_no_window_is_on_that_hold() {
    let home = short_home();
    ssh_that_stays(home.path());
    let _holder = holder_told(
        home.path(),
        "below1",
        &["--never-joined"],
        &join_words(home.path(), false),
    );

    until("the join runs its SSH", || {
        (lines_of(&home.path().join("asked"), "run") == 1).then_some(())
    });

    let record = home.path().join("r/mycelium/harbour.held/below1.json");
    let none = says(&record, |said| said["joined"] == 0);
    assert_eq!(none["joined"], 0, "though no window is on the hold: {none}");
}
