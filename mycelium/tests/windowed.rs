//! `mycelium attach --on MACHINE` as a hold's own program, which a
//! session carried to another machine leaves running in its hold here:
//! it joins the session there only while a terminal is joined to its
//! own hold. The holder there counts each join as a terminal, so a
//! join with nobody at it had a session no terminal ever joined read
//! as joined, and as a window lost once its hold here ended (9
//! December 2026). Each case runs a holder of its own, with stand-ins
//! for SSH and, where one is asked, for the node.
//!
//! Long because each case walks a holder, its join, a stand-in node
//! and a window through one path end to end.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use mycelium::hold::{Said, Size, socket};

mod timed;

/// How long anything here has to happen before the test gives up.
const PATIENCE: Duration = Duration::from_secs(20);

/// What a join that waits for a window says first.
const WAITS: &str = "No window is open here, so this isn't joined on skiff until one is.";

/// How long a process asked to end has to, before it is killed.
const ENDS_WITHIN: Duration = Duration::from_secs(5);

/// A process that is stopped when the test is done with it: asked
/// to end first, so that a holder ends what it started, which a
/// kill would leave running on the machine, and killed only where it
/// has not ended within [`ENDS_WITHIN`].
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop, and its number
        // may be another's by now.
        let pid = i32::try_from(self.0.id()).ok();
        let pid = pid.and_then(rustix::process::Pid::from_raw);
        if let (Ok(None), Some(pid)) = (self.0.try_wait(), pid) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
            let asked = Instant::now();
            while asked.elapsed() < ENDS_WITHIN && matches!(self.0.try_wait(), Ok(None)) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A temporary home short enough for the sockets kept under it, as a
/// holder's tests make one, and its account's alone, as a node makes
/// the folder of its socket: a join takes words said at no other.
fn short_home() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt as _;

    const ROOMY: usize = 50;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    let home = tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary home in {}: {error}", within.display()));
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o700))
        .expect("the home is made this account's alone");
    home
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
/// stays until it is ended, or, where it reads a terminal, until
/// that hangs up, when it ends what it started, as an SSH does: one
/// that read nothing stood on the machine after its join was ended.
fn ssh_that_stays(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo run >> '{asked}'\n\
             sh -c 'echo $$ > \"{below}\"; exec sleep 1000' &\n\
             echo 'far joined'\n\
             if [ -t 0 ]; then cat > /dev/null; kill $! 2> /dev/null; fi\n\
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

/// A window joined to the hold `id` kept in `held`, as a terminal's is:
/// it says its size.
fn window(held: &Path, id: &str) -> UnixStream {
    let mut window = UnixStream::connect(socket(held, id)).expect("a window joins");
    let size = Said::Size(Size { rows: 24, cols: 80 });
    window
        .write_all(&size.encode())
        .expect("the window says its size");
    window
}

/// Reads `window` until it has shown `wanted`, failing past the test's
/// patience with what it did show, and answers all it showed.
fn sees(window: &mut UnixStream, wanted: &str) -> String {
    let mut seen = String::new();
    let mut buffer = [0u8; 4096];
    while !seen.contains(wanted) {
        let read = timed::read(window, &mut buffer, PATIENCE);
        let Ok(read @ 1..) = read else {
            panic!("the window never showed {wanted:?}; it showed {seen:?}, its last read {read:?}")
        };
        seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
    }
    seen
}

/// Whether the process `pid` still runs.
fn runs(pid: &str) -> bool {
    let pid = pid.parse::<i32>().ok();
    let pid = pid.and_then(rustix::process::Pid::from_raw);
    let pid = pid.expect("a process's id");
    rustix::process::test_kill_process(pid) != Err(rustix::io::Errno::SRCH)
}

/// Whether the process `pid` has ended: gone, or ended and not yet
/// waited for by what it fell to.
fn ended(pid: &str) -> bool {
    let waited_for = || {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let state = stat.rsplit_once(')').map(|(_, after)| after.trim_start());
        state.is_some_and(|state| state.starts_with('Z'))
    };
    !runs(pid) || waited_for()
}

/// A process another started, killed when the test is done with it
/// where it still runs, so a case that fails leaves nothing behind.
/// One that ended is left be: its number may be another's by now.
struct Swept(String);

impl Drop for Swept {
    fn drop(&mut self) {
        if ended(&self.0) {
            return;
        }
        let pid = self.0.parse::<i32>().ok();
        if let Some(pid) = pid.and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
        }
    }
}

/// An `ssh` in `home` that says each run in `asked` and ends 7, as a
/// join there that ended so: no code a join ends with that says
/// more than that it failed, as 3 says its pi host let the
/// conversation go.
fn ssh_that_ends(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo run >> '{asked}'\nexit 7\n",
            asked = home.join("asked").display()
        ),
    );
}

/// An `ssh` in `home` that says each run in `asked`, shows `far
/// joined`, starts a program of its own below it that says its
/// process in `below`, and stays, reading nothing of its terminal
/// and ending for none that hangs up: an SSH whose terminal had hung
/// up, another started there after it too, ran on for as long as
/// each was read, 150 seconds (EBA482F1's measure of 10 December
/// 2026).
fn ssh_that_outlasts_its_terminal(home: &Path) {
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

/// An `ssh` in `home` that says each run in `asked` with the words it
/// was given and shows `far joined`. One asked for skiff then stays
/// until something is written to `ends` in `home`, which is made here
/// as a pipe, and ends well, as a join does whose far program ended.
/// One asked for any other machine stays as [`ssh_that_names`]'s
/// does.
fn ssh_that_ends_well_once_told(home: &Path) {
    let ends = home.join("ends");
    let made = Command::new("mkfifo").arg(&ends).status();
    assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
    program(
        home,
        "ssh",
        &format!(
            "echo \"run $*\" >> '{asked}'\necho 'far joined'\n\
             case \" $* \" in *' skiff '*) cat '{ends}' > /dev/null; exit 0 ;; esac\n\
             if [ -t 0 ]; then exec cat > /dev/null; fi\n\
             exec sleep 1000\n",
            asked = home.join("asked").display(),
            ends = ends.display(),
        ),
    );
}

/// Tells the `ssh` [`ssh_that_ends_well_once_told`] made in `home` to
/// end, from a thread nothing waits for: a write to its pipe waits
/// for a reader, and where none comes the case fails at what it
/// waits for next, by its patience.
fn ends_far(home: &Path) {
    let ends = home.join("ends");
    std::thread::spawn(move || fs::write(ends, "ended\n"));
}

/// A hold `id` in `home` of the shell's words `words`, a join of
/// skiff whose far program ends well once told ([`ends_far`]), with
/// one window on it that has shown `far joined`, the session its
/// node lists kept beside it: the node, the holder and the window.
fn open_on_skiff(home: &Path, id: &str, words: &str) -> (Node, Running, UnixStream) {
    ssh_that_ends_well_once_told(home);
    let node = node_saying(&home.join("node.sock"));
    let holder = holder_told(home, id, &["--never-joined"], words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.join("r/mycelium/harbour.held");
    let mut first = window(&held, id);
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join(format!("{id}.seat")).exists().then_some(())
    });
    (node, holder, first)
}

/// A carry of `session` from `from` to `to`, ordered at `at` and
/// standing as `state`, as a node lists one.
fn carry_of(at: &str, session: &str, from: &str, to: &str, state: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": "carry",
        "at": at,
        "by": "person",
        "session": session,
        "from": from,
        "to": to,
        "machine": from,
        "state": state,
    })
}

/// An `ssh` in `home` that says each run in `asked` and ends at
/// once as a dropped way does.
fn ssh_that_drops(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo run >> '{asked}'\nexit 255\n",
            asked = home.join("asked").display()
        ),
    );
}

/// The program of the hold `id` kept in `held`, by its record: ended
/// with the test if it stands then.
fn program_of(held: &Path, id: &str) -> Swept {
    let record = fs::read_to_string(held.join(format!("{id}.json"))).expect("the hold's record");
    let record: serde_json::Value = serde_json::from_str(&record).expect("a record");
    let program = record["pid"].as_u64().expect("the record says its program");
    Swept(program.to_string())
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
/// names as a holder tells them, its wake's among them, with `home`
/// first on its path, what it says kept in `home`'s `said`. It is
/// stopped when the test is done with it.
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
        .env("MYCELIUM_WAKE", held.join(format!("{id}.wake")))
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

    assert_eq!(ended.code(), Some(7), "ending as its join did");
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

// The case found on 9 December 2026: a session carried to another
// machine with no window on it here kept a join running in its hold
// here, which the holder there counted as a terminal. So the session
// read as joined, and as a window lost once its hold here ended,
// though no window of the person's was ever on it.
#[test]
fn a_join_that_is_its_holds_program_joins_nothing_while_no_window_is_on_its_hold() {
    let home = short_home();
    ssh_that_stays(home.path());
    let _holder = holder_told(
        home.path(),
        "never1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let record = home.path().join("r/mycelium/harbour.held/never1.json");

    until("the join says it waits for a window", || {
        (lines_of(&home.path().join("said"), WAITS) == 1).then_some(())
    });

    assert!(
        !home.path().join("asked").exists(),
        "no SSH was run, so the holder there counts no terminal"
    );
    let none = says(&record, |said| said["joined"] == 0);
    assert!(
        none.get("unjoined_since").is_none(),
        "and none ever left the hold here: {none}"
    );
}

// The other half of that case: a window that went while its hold here
// lived left the join running, so the holder there still counted a
// terminal and the session was never listed as one that lost a window.
// The join is held here with no shell between, as a carry's is: a
// holder's program leads a group and no terminal, and a shell before
// it may take the terminal, whose hang-up would then end what this
// test says the join ends (our council on this change, 000107).
#[test]
fn a_join_that_is_its_holds_program_joins_as_a_window_opens_and_ends_as_the_last_goes() {
    let home = short_home();
    ssh_that_stays(home.path());
    let node = home.path().join("node.sock");
    let (_says, watching) = node_watched(&node);
    let node = node.to_string_lossy();
    let join = [
        env!("CARGO_BIN_EXE_mycelium"),
        "--realm",
        "harbour",
        "--socket",
        &*node,
        "attach",
        "--on",
        "skiff",
        "5e55",
        "--first-wait",
        "5",
        "--",
        "ssh",
        "-t",
        "--",
        "skiff",
        "mycelium",
        "attach",
        "5e55",
    ];
    let _holder = holder_of(home.path(), "window1", &[], &join);
    let held = home.path().join("r/mycelium/harbour.held");
    // A join that waits for a window watches the node meanwhile.
    let waits = |what: &str| {
        let waited = watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join waits for a window");

    let mut first = window(&held, "window1");
    let shown = sees(&mut first, "far joined");
    assert!(
        shown.contains("Joining it on skiff."),
        "it says so to the window that opened: {shown:?}"
    );
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        1,
        "it joined once the window opened"
    );
    let below = until("what SSH started says its process", || {
        fs::read_to_string(home.path().join("below"))
            .ok()
            .filter(|pid| pid.ends_with('\n'))
    });
    assert!(
        runs(below.trim()),
        "what SSH started runs while it is joined"
    );

    drop(first);
    waits("the join waits for a window again");
    // The join hangs up its whole group at once and waits only for
    // the words it ran itself: what those started behind them is
    // hung up with them and gone a moment after, once whoever it
    // fell to has let it go, which a loaded machine makes longer.
    until("what SSH started has ended", || {
        (!runs(below.trim())).then_some(())
    });
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        1,
        "and nothing is joined while no window is open"
    );

    let mut second = window(&held, "window1");
    sees(&mut second, "far joined");
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        2,
        "a window opened later is joined as the first was"
    );
}

/// The session `0e50`, held as `5e55` on skiff and titled Harbour
/// work, as a node says it changed.
fn listed() -> String {
    let session = serde_json::json!({
        "id": "0e50",
        "address": "HARBOR",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
    });
    serde_json::json!({"SessionChanged": {"session": session}}).to_string()
}

/// That session as a node says it forgotten.
fn forgotten() -> String {
    serde_json::json!({"SessionForgotten": {"id": "0e50"}}).to_string()
}

/// What a node answers an ask it refuses with.
const REFUSED: &str =
    r#"{"id":1,"error":{"code":"refused","message":"the carries can't be read now"}}"#;

/// A node's answer to a list of its `carry` records that holds
/// `records`.
fn listing(records: &serde_json::Value) -> String {
    serde_json::json!({"id": 1, "records": records}).to_string()
}

/// A stand-in for this machine's node.
struct Node {
    /// Says to the watch asked last each run of lines sent, whole in
    /// one write.
    says: mpsc::Sender<String>,
    /// Told each time a watch is asked and answered, with how many
    /// lists the daemon interface had been asked for by then, the
    /// carries' and any it refuses: a watch asked before an ask for
    /// the carries is told apart from one asked after it, whenever
    /// the word of it is read.
    watching: mpsc::Receiver<usize>,
    /// What it answers a list of its `carry` records with: none of
    /// them at first ([`listing`]).
    carries: Arc<Mutex<String>>,
    /// What it answers a list of its carries with from the ask
    /// after the next, where any: taken as that next one is
    /// answered, so a case changes the answer on an ask and races
    /// no clock of the join's.
    then: Arc<Mutex<Option<String>>>,
    /// How many times its carries were asked for.
    asked: Arc<AtomicUsize>,
    /// What it lists as each watch begins, every session at once as
    /// a node does: the session [`listed`] says, at first. Where it
    /// is empty a watch is answered and no more, and a case says the
    /// listing after, in a write of its own as a node's is.
    lists: Arc<Mutex<String>>,
    /// Every watch asked of it that it has not hung up.
    watches: Arc<Mutex<Vec<UnixStream>>>,
}

impl Node {
    /// Hangs up every watch asked of it so far, as a node that goes
    /// does.
    fn hangs_up(&self) {
        self.watches.lock().expect("no thread panicked").clear();
    }
}

/// A node at `socket` that answers each watch asked of it with the
/// sessions it lists, each ask for its sessions with the same, and
/// each list of its carries with those it is given, none at first.
/// Each watch stays open until the test ends or hangs it up
/// ([`Node::hangs_up`]), so only what is said ends a join.
fn node_saying(socket: &Path) -> Node {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let (says, said) = mpsc::channel::<String>();
    let (watched, watching) = mpsc::channel::<usize>();
    let clients = Arc::new(Mutex::new(Vec::<UnixStream>::new()));
    let carries = Arc::new(Mutex::new(listing(&serde_json::json!([]))));
    let then = Arc::new(Mutex::new(None::<String>));
    let asked = Arc::new(AtomicUsize::new(0));
    let one: serde_json::Value = serde_json::from_str(&listed()).expect("a change");
    let all = serde_json::json!({"SessionsChanged": {
        "sessions": [one["SessionChanged"]["session"]],
    }});
    let lists = Arc::new(Mutex::new(all.to_string()));
    let begins = Arc::clone(&lists);
    let streams = Arc::clone(&clients);
    let (open, kept, next, count) = (
        Arc::clone(&clients),
        Arc::clone(&carries),
        Arc::clone(&then),
        Arc::clone(&asked),
    );
    std::thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            let mut reading = BufReader::new(&client);
            let mut ask = String::new();
            let _ = reading.read_line(&mut ask);
            if ask.trim().is_empty() {
                // A caller that hung up before it asked: a join
                // drops a watch it had only connected as its words
                // end at once, and as a waiting window's ask of the
                // carries comes due. A node passes such a caller
                // over. Taken for no watch, it ended this stand-in
                // at its assert, and whichever case it served then
                // waited out its patience (three gates and a set at
                // main, 10 December 2026).
                continue;
            }
            if ask.contains("hello") {
                // The daemon interface: a list of the carries follows,
                // and whatever else does is refused as a node does.
                let mut list = String::new();
                let _ = reading.read_line(&mut list);
                let list: serde_json::Value = serde_json::from_str(&list).unwrap_or_default();
                let records = kept.lock().expect("no thread panicked").clone();
                let answer = if list["ask"] == "list" && list["kind"] == "carry" {
                    records
                } else {
                    REFUSED.to_owned()
                };
                // Counted before it is answered, so a count read
                // once the answer was acted on is never behind.
                count.fetch_add(1, Ordering::SeqCst);
                if let Some(next) = next.lock().expect("no thread panicked").take() {
                    *kept.lock().expect("no thread panicked") = next;
                }
                let _ = (&client).write_all(format!("{answer}\n").as_bytes());
                continue;
            }
            let listed = begins.lock().expect("no thread panicked").clone();
            if ask.trim() == r#""Sessions""# {
                // Every session it lists, as a watch begins with.
                let all: serde_json::Value = serde_json::from_str(&listed).unwrap_or_default();
                let sessions = &all["SessionsChanged"]["sessions"];
                let answer = serde_json::json!({"Ok": {"Sessions": sessions}});
                let _ = (&client).write_all(format!("{answer}\n").as_bytes());
                continue;
            }
            assert!(ask.contains("Watch"), "the node is asked to watch: {ask}");
            let answer = serde_json::json!({"Ok": "Watching"});
            let first = if listed.is_empty() {
                format!("{answer}\n")
            } else {
                format!("{answer}\n{listed}\n")
            };
            let _ = (&client).write_all(first.as_bytes());
            open.lock().expect("no thread panicked").push(client);
            let _ = watched.send(count.load(Ordering::SeqCst));
        }
    });
    std::thread::spawn(move || {
        for lines in said {
            let clients = clients.lock().expect("no thread panicked");
            if let Some(mut last) = clients.last() {
                let _ = last.write_all(format!("{lines}\n").as_bytes());
            }
        }
    });
    Node {
        says,
        watching,
        carries,
        then,
        asked,
        lists,
        watches: streams,
    }
}

/// A stand-in at `socket` for a node that is away: it takes each ask
/// and hangs up unanswered, and says when each came, taken before
/// it hangs up.
fn node_hanging_up(socket: &Path) -> Arc<Mutex<Vec<Instant>>> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let came = Arc::new(Mutex::new(Vec::new()));
    let comes = Arc::clone(&came);
    std::thread::spawn(move || {
        for client in listener.incoming().map_while(Result::ok) {
            comes
                .lock()
                .expect("no thread panicked")
                .push(Instant::now());
            drop(client);
        }
    });
    came
}

/// A node at `socket` as [`node_saying`] makes one, by what says to
/// its newest watch and what is told of each watch asked.
fn node_watched(socket: &Path) -> (mpsc::Sender<String>, mpsc::Receiver<usize>) {
    let node = node_saying(socket);
    (node.says, node.watching)
}

/// An `ssh` in `home` that says each run in `asked` with the words it
/// was given, shows `far joined` and stays until it is ended, or,
/// where it reads a terminal, until that hangs up, as an SSH does:
/// one that read nothing stood on the machine after its join was
/// ended.
fn ssh_that_names(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "echo \"run $*\" >> '{asked}'\necho 'far joined'\n\
             if [ -t 0 ]; then exec cat > /dev/null; fi\n\
             exec sleep 1000\n",
            asked = home.join("asked").display()
        ),
    );
}

/// The words this machine's node says join the session held as `ke57`
/// on kestrel from a terminal here, asking the node at `home`'s
/// `node.sock`.
fn kestrel_words(home: &Path) -> Vec<String> {
    let node = home.join("node.sock");
    let node = node.to_string_lossy();
    [
        env!("CARGO_BIN_EXE_mycelium"),
        "--realm",
        "harbour",
        "--socket",
        &*node,
        "attach",
        "--on",
        "kestrel",
        "ke57",
        "--first-wait",
        "5",
        "--",
        "ssh",
        "-t",
        "--",
        "kestrel",
        "mycelium",
        "attach",
        "ke57",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Has the node say `lines` to its newest watch in one write.
fn says_all(says: &mpsc::Sender<String>, lines: &[&str]) {
    says.send(lines.join("\n"))
        .expect("the node says what it lists");
}

/// The session `id` as a node lists it on `machine`, held as `ke57`
/// there and standing as `state`, with the `words` that join it from
/// here.
fn session_on(machine: &str, id: &str, state: &str, words: &[String]) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "address": "HARBOR",
        "machine": machine,
        "title": "Harbour work",
        "groups": [],
        "state": state,
        "held": "ke57",
        "at": "2026-11-16T10:05:00Z",
        "attach": words,
    })
}

/// The session `id` as a node says it changed once it is listed on
/// kestrel ([`session_on`]).
fn on_kestrel(id: &str, state: &str, words: &[String]) -> String {
    let session = session_on("kestrel", id, state, words);
    serde_json::json!({"SessionChanged": {"session": session}}).to_string()
}

// A join that isn't there hears of no end from the session's machine,
// so one that waits for a window would wait in its hold for good once
// its session ended. It hears it of this machine's node instead, by a
// watch, which costs no ask while nothing changes.
#[test]
fn a_join_waiting_for_a_window_ends_its_hold_once_the_node_says_its_session_left() {
    let home = short_home();
    ssh_that_stays(home.path());
    let (says, watching) = node_watched(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "ended1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let said = home.path().join("said");
    let watched = watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    says.send(forgotten())
        .expect("the node says the session forgotten");

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    let gone = "Harbour work is listed on skiff no more, so it is taken to have ended.";
    assert_eq!(lines_of(&said, gone), 1, "saying which session left");
    assert!(
        !home.path().join("asked").exists(),
        "and it was never joined"
    );
}

// A node also lists no more a session that still runs, while its
// machine's node is replaced and until the session says its presence
// to the new one: on a forget alone the hold here would end with its
// session running (our council on this change, 000107). One listed
// again within the wait has not left, and is joined once a window
// opens.
#[test]
fn a_join_waiting_for_a_window_stays_where_its_session_is_forgotten_and_listed_again() {
    let home = short_home();
    ssh_that_stays(home.path());
    let (says, watching) = node_watched(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "back1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    // Forgotten and listed again, then forgotten for good: only the
    // second is an end, so the line it brings is said once.
    says.send(format!("{}\n{}", forgotten(), listed()))
        .expect("the node says it forgotten and listed again");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut opened = window(&held, "back1");
    sees(&mut opened, "far joined");

    let said = home.path().join("said");
    assert_eq!(
        lines_of(&said, "no more"),
        0,
        "nothing is said to have left"
    );
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        1,
        "and the window that opened is joined"
    );
}

// How a waiting join learns that a window opened: by its hold's
// record alone, heard of as the record is written and never read on
// a clock.
#[test]
fn a_join_waiting_for_a_window_joins_once_its_holds_record_says_one_is_joined() {
    let home = short_home();
    ssh_that_ends(home.path());
    let (held, _serving) = held_with(home.path(), "counted1");
    record(&held, "counted1", Some(0));
    let mut join = join_of(home.path(), &held, "counted1");
    until("the join says it waits for a window", || {
        (lines_of(&home.path().join("said"), WAITS) == 1).then_some(())
    });
    assert!(
        !home.path().join("asked").exists(),
        "and has joined nothing"
    );

    record(&held, "counted1", Some(1));

    let ended = until("the join ends", || join.0.try_wait().ok().flatten());
    assert_eq!(ended.code(), Some(7), "ending as its join did");
    assert_eq!(
        lines_of(&home.path().join("asked"), "run"),
        1,
        "it joined once the record said a window was there"
    );
}

// A carry starts its session's arrival on the machine it goes to
// before the session leaves the one it runs on, and may fail after:
// the session then still runs where it was. A store refuses a second
// machine's word of an id while the first's stands (its own tests
// hold that), so a node should never list the arrival; but each
// session's change is said by itself, and should one say the id on
// the other machine a moment before the hold's own session is said
// again, the join must not have gone. Said so, with the session then
// forgotten, it ends its hold as one whose session left, having
// named no other program for it.
#[test]
fn a_join_waiting_for_a_window_follows_no_session_said_in_its_hold_again_at_once() {
    let home = short_home();
    ssh_that_names(home.path());
    let (node, watching) = node_watched(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "stays1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let record = home.path().join("r/mycelium/harbour.held/stays1.json");
    let was = says(&record, |said| said["command"].is_array())["command"].clone();

    // In one write, so each is read before any wait is looked at.
    let arrival = on_kestrel("0e50", "idle", &kestrel_words(home.path()));
    says_all(&node, &[&arrival, &listed(), &forgotten()]);

    until("the hold ends as its program does", || {
        if let Ok(said) = fs::read(&record)
            && let Ok(said) = serde_json::from_slice::<serde_json::Value>(&said)
        {
            assert_eq!(said["command"], was, "the hold names no other program");
        }
        holder.0.try_wait().ok().flatten()
    });
    let said = home.path().join("said");
    let gone = "Harbour work is listed on skiff no more, so it is taken to have ended.";
    assert_eq!(
        (lines_of(&said, gone), lines_of(&said, "moved to")),
        (1, 0),
        "it is said to have left, and not to have moved"
    );
    assert!(
        !home.path().join("asked").exists(),
        "and nothing was joined"
    );
}

// A hold here that ended, its session taken to have ended, leaves
// nothing that stands in the way of a later hold of the same name
// whose program joins that session where it runs after all: the
// holder takes its record with it, and a holder started under that
// name holds, counts its windows and joins as any does.
#[test]
fn a_hold_that_ended_waiting_here_leaves_its_name_free_for_a_join_where_the_session_runs() {
    let home = short_home();
    ssh_that_names(home.path());
    let (says, watching) = node_watched(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "later1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    says.send(forgotten())
        .expect("the node says the session forgotten");
    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    let held = home.path().join("r/mycelium/harbour.held");
    until("the hold's record is taken away", || {
        (!held.join("later1.json").exists()).then_some(())
    });

    let words = format!("exec {}", kestrel_words(home.path()).join(" "));
    let _later = holder_told(home.path(), "later1", &["--never-joined"], &words);
    let mut opened = window(&held, "later1");
    sees(&mut opened, "far joined");

    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 0),
        "its window is joined where the session runs"
    );
}

// A node keeps one record of a session's id, so it lists a session on
// one machine alone: one it comes to list on another machine it lists
// no more on the first. Which of two machines' words of one id
// stands is the store's to say, not this map's.
#[test]
fn a_node_lists_a_session_on_one_machine_alone() {
    let on = |machine: &str| -> mycelium::record::Session {
        serde_json::from_value(serde_json::json!({
            "id": "0e50",
            "address": "HARBOR",
            "machine": machine,
            "groups": [],
            "state": "idle",
            "at": "2026-11-16T10:00:00Z",
        }))
        .expect("a session")
    };
    let mut state = mycelium::state::State::default();
    state.set_sessions(vec![on("skiff")]);

    state.set_moved(|_| true, vec![on("kestrel")]);
    let listed: Vec<String> = (state.sessions().into_iter())
        .map(|session| session.machine)
        .collect();
    assert_eq!(listed, ["kestrel"], "moved, it is listed where it moved to");

    state.set_sessions(vec![on("skiff"), on("kestrel")]);
    assert_eq!(
        state.sessions().len(),
        1,
        "and said of two, it is one record"
    );
}

// A node says each session's change by itself, so the arrival a
// carry started may be said on the machine it goes to in one write
// and the hold's own session in the next: a join that followed at
// the first would have left a session that still runs where it was. Nothing
// here follows inside the time a move must stand, half a minute in this
// case, so the session's end said next ends the hold as it always did,
// naming no other program for it. (A join that read both writes together
// would pass this whatever it waited; the writes are two, a channel apart.)
#[test]
fn a_join_waiting_for_a_window_follows_no_session_said_in_its_hold_again_a_write_later() {
    let home = short_home();
    ssh_that_names(home.path());
    let (node, watching) = node_watched(&home.path().join("node.sock"));
    // Thirty of these first waits are how long a session listed no
    // more is waited for here, and a three-hundredth of that how
    // long a move stands before it is followed.
    let words = join_words(home.path(), true).replace("--first-wait 5 ", "--first-wait 300000 ");
    assert!(words.contains("--first-wait 300000 "), "the wait is given");
    let mut holder = holder_told(home.path(), "stood1", &["--never-joined"], &words);
    let watched = watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let record = home.path().join("r/mycelium/harbour.held/stood1.json");
    let was = says(&record, |said| said["command"].is_array())["command"].clone();

    let arrival = on_kestrel("0e50", "idle", &kestrel_words(home.path()));
    node.send(arrival).expect("the node says the arrival");
    let mut ended: serde_json::Value = serde_json::from_str(&listed()).expect("a change");
    ended["SessionChanged"]["session"]["state"] = "ended".into();
    node.send(ended.to_string())
        .expect("the node says the session ended where it was");

    until("the hold ends as its program does", || {
        if let Ok(said) = fs::read(&record)
            && let Ok(said) = serde_json::from_slice::<serde_json::Value>(&said)
        {
            assert_eq!(said["command"], was, "the hold names no other program");
        }
        holder.0.try_wait().ok().flatten()
    });
    let said = home.path().join("said");
    assert_eq!(
        (
            lines_of(&said, "Harbour work has ended."),
            lines_of(&said, "moved to")
        ),
        (1, 0),
        "it is said to have ended, and not to have moved"
    );
}

// A carry takes a session from the machine it ran on to another, and
// the hold here went on naming the machine it left: its window, once
// one opened, joined a hold there that had ended, or showed the seat
// through the machine it left until that machine stopped (Joel, 9
// December 2026, of moving sessions before a cloud machine is turned
// down). A node keeps one record of a session's id, so the id this
// join saw in its hold, listed on another machine, is that session
// moved: the join names the node's own words that join it there as
// its hold's next program, and the hold's record says them from then
// on, however often the holder starts its program again.
#[test]
fn a_join_waiting_for_a_window_follows_its_session_to_the_machine_it_moved_to() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "moved1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");

    let words = kestrel_words(home.path());
    node.says
        .send(on_kestrel("0e50", "idle", &words))
        .expect("the node says the session moved");

    let held = home.path().join("r/mycelium/harbour.held");
    let pointed = says(&held.join("moved1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 0, "with no window on it: {pointed}");
    assert_eq!(
        lines_of(&home.path().join("said"), "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
    let asked = home.path().join("asked");
    assert!(!asked.exists(), "and nothing is joined while no window is");
    waits("the join of kestrel waits for a window");

    let mut first = window(&held, "moved1");
    let shown = sees(&mut first, "far joined");
    assert!(
        shown.contains("Joining it on kestrel."),
        "the window is told where it is joined: {shown:?}"
    );
    // The node lists no session in the hold on kestrel here, so the
    // join watches it for one while its window stays.
    waits("the join, a window on it, watches for a session in its hold");

    // The holder starting its program again, as it does once the last
    // window goes, changes nothing of where the hold points.
    drop(first);
    waits("the join started again waits for a window");
    let mut second = window(&held, "moved1");
    sees(&mut second, "far joined");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (2, 0),
        "each window is joined on kestrel and none on skiff"
    );
}

// Our council on the change that judged a socket by its folder
// (000103 of 9 December 2026): a hold whose node's socket stands in
// a folder others may open, as a login that names no runtime folder
// has it, followed its session nowhere, though the node that said
// where it went was its own account's. What says a session moved is
// judged by the account the system says it runs as, so a node of
// this account's is followed wherever its socket stands.
#[test]
fn a_join_waiting_for_a_window_follows_its_own_accounts_node_in_a_folder_others_may_open() {
    use std::os::unix::fs::PermissionsExt as _;

    let home = short_home();
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o755))
        .expect("the folder is opened to others");
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "moved8",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waited = node.watching.recv_timeout(PATIENCE);
    assert!(waited.is_ok(), "never: the join watches the node");

    let words = kestrel_words(home.path());
    node.says
        .send(on_kestrel("0e50", "idle", &words))
        .expect("the node says the session moved");

    let held = home.path().join("r/mycelium/harbour.held");
    let pointed = says(&held.join("moved8.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 0, "with no window on it: {pointed}");
    assert_eq!(
        lines_of(&home.path().join("said"), "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
}

// Only a session that runs where it is listed is followed there: one
// the node lists on another machine as ended has left the hold here
// and is nowhere to join.
#[test]
fn a_join_waiting_for_a_window_follows_no_session_listed_elsewhere_as_ended() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "ended2",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    node.says
        .send(on_kestrel("0e50", "ended", &kestrel_words(home.path())))
        .expect("the node says the session ended on kestrel");

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    let said = home.path().join("said");
    let gone = "Harbour work is listed on skiff no more, so it is taken to have ended.";
    assert_eq!(
        (lines_of(&said, gone), lines_of(&said, "moved to")),
        (1, 0),
        "it is said to have left, and not to have moved"
    );
    assert!(
        !home.path().join("asked").exists(),
        "and it was never joined"
    );
}

// A carry takes minutes, most of them its trees' bundles, and until
// the session is taken up where it goes the node lists it nowhere.
// The node keeps the carry all the while, its own or one the
// session's machine told it of: while that stands, the wait that
// would take the session to have ended is begun again, and the
// session is followed once it is listed where the carry took it.
#[test]
fn a_join_waiting_for_a_window_outwaits_a_carry_the_node_says_takes_its_session() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let carry = serde_json::json!([{
        "key": "carry:skiff:c0ffee",
        "kind": "carry",
        "at": "2026-11-16T10:04:00Z",
        "by": "person",
        "session": "0e50",
        "from": "skiff",
        "to": "kestrel",
        "machine": "skiff",
        "state": "carrying",
    }]);
    *node.carries.lock().expect("no thread panicked") = listing(&carry);
    let mut holder = holder_told(
        home.path(),
        "carried1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    node.says
        .send(forgotten())
        .expect("the node says the session forgotten");
    until("the wait runs out three times over", || {
        (node.asked.load(Ordering::SeqCst) >= 3).then_some(())
    });
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the hold stands while the carry does"
    );

    let words = kestrel_words(home.path());
    node.says
        .send(on_kestrel("0e50", "idle", &words))
        .expect("the node says the session arrived");
    let record = home.path().join("r/mycelium/harbour.held/carried1.json");
    says(&record, |said| said["command"] == serde_json::json!(words));
    assert_eq!(
        lines_of(&home.path().join("said"), "no more"),
        0,
        "and it was never said to have left"
    );
}

// Only the newest carry of that very session, by when it was
// ordered, holds a hold whose session is listed no more, and only
// where it takes the session away: one of another session, one
// that brought it to the machine joined, and one that stood
// carrying before a later one failed each leave the session taken
// to have ended, once the node was asked.
#[test]
fn a_join_waiting_for_a_window_ends_its_hold_where_no_carry_takes_its_session() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let carry = |at: &str, session: &str, from: &str, state: &str| {
        serde_json::json!({
            "kind": "carry",
            "at": at,
            "by": "person",
            "session": session,
            "from": from,
            "to": "kestrel",
            "machine": from,
            "state": state,
        })
    };
    // A node lists them by key or newest first, never oldest first.
    let carries = serde_json::json!([
        carry("2026-11-16T10:06:00Z", "0e50", "skiff", "failed"),
        carry("2026-11-16T10:04:00Z", "0e50", "skiff", "carrying"),
        carry("2026-11-16T10:07:00Z", "a771", "skiff", "carrying"),
        carry_of(
            "2026-11-16T10:08:00Z",
            "0e50",
            "osprey",
            "skiff",
            "carrying"
        ),
    ]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let mut holder = holder_told(
        home.path(),
        "failed1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    node.says
        .send(forgotten())
        .expect("the node says the session forgotten");

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    let gone = "Harbour work is listed on skiff no more, so it is taken to have ended.";
    assert_eq!(
        lines_of(&home.path().join("said"), gone),
        1,
        "it is said to have left"
    );
    assert!(
        node.asked.load(Ordering::SeqCst) >= 1,
        "once the node was asked for its carries"
    );
}

// A node that refuses to list its carries has said nothing of them,
// as one that answers nothing has: the wait is begun again, and the
// hold stands, since a hold ended under a session a carry is taking
// is the one way left to it gone.
#[test]
fn a_join_waiting_for_a_window_outwaits_a_node_that_refuses_to_say_its_carries() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    *node.carries.lock().expect("no thread panicked") = REFUSED.to_owned();
    let mut holder = holder_told(
        home.path(),
        "refused1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");

    node.says
        .send(forgotten())
        .expect("the node says the session forgotten");
    until("the wait runs out three times over", || {
        (node.asked.load(Ordering::SeqCst) >= 3).then_some(())
    });
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the hold stands while the node says nothing of its carries"
    );
    assert_eq!(
        lines_of(&home.path().join("said"), "no more"),
        0,
        "and it was never said to have left"
    );
}

// The words a node says of a session are run by the hold as its
// program, so few are taken. A node builds the words itself for
// every session it lists in a hold, and says a session's own text,
// which may spell anything, only of one it lists in none: so only
// words of a session listed in a hold are taken, where what follows
// their first `attach` is `--on`, the machine it is listed on and
// that hold, with words after a `--`. And the program they name
// first is never started: the hold goes on running its own. A
// session that moved where no such words are
// said is said so once each time it moves there, the hold naming the
// machine it knew, and is followed once the node says words that
// join it there.
#[test]
fn a_join_waiting_for_a_window_runs_no_words_but_a_join_of_where_its_session_moved() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "words1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    // Lists `seat`, as a change and as each watch begun after opens.
    let moves = |session: &serde_json::Value| {
        let all = serde_json::json!({"SessionsChanged": {"sessions": [session]}});
        *node.lists.lock().expect("no thread panicked") = all.to_string();
        let one = serde_json::json!({"SessionChanged": {"session": session}});
        node.says
            .send(one.to_string())
            .expect("the node says the session moved");
    };
    let said = home.path().join("said");
    let unreached = |machine: &str| {
        format!(
            "Harbour work moved to {machine}, and this machine's node says no words that \
             join it there from here."
        )
    };
    // Lists the session on `machine` with `words` that are no join of
    // it there, which is said for the `nth` time of that machine.
    let refused = |session: &serde_json::Value, nth: usize| {
        moves(session);
        let machine = session["machine"].as_str().expect("a machine");
        until("the words are said to be no join of it there", || {
            (lines_of(&said, &unreached(machine)) == nth).then_some(())
        });
        waits("the join watches on for words that join it");
    };
    let words = kestrel_words(home.path());
    let taken = home.path().join("taken");
    let shell = format!("echo taken >> '{}'", taken.display());
    let owned = |words: &[&str]| -> Vec<String> { words.iter().map(|&word| word.into()).collect() };

    // Its own text, spelling a join out after a program of its own.
    let spelt = ["sh", "-c", &shell, "attach", "--on", "kestrel", "--", "x"];
    refused(&session_on("kestrel", "0e50", "idle", &owned(&spelt)), 1);

    // A join of another machine than the one it is listed on.
    refused(&session_on("osprey", "0e50", "idle", &words), 1);

    // Words shaped as a node's, run by this very program, of a
    // session listed in no hold: a session's own text is said of
    // such alone.
    let this = env!("CARGO_BIN_EXE_mycelium");
    let unheld = [
        this, "attach", "--on", "kestrel", "ke57", "--", "sh", "-c", &shell,
    ];
    let mut session = session_on("kestrel", "0e50", "idle", &owned(&unheld));
    session.as_object_mut().expect("a session").remove("held");
    refused(&session, 2);

    // A join with no words to run after its `--`.
    let bare = [this, "attach", "--on", "osprey", "ke57", "--"];
    refused(&session_on("osprey", "0e50", "idle", &owned(&bare)), 2);

    // The node's words, naming another program than this one: they
    // are taken, and the program is not.
    let other = home.path().join("other");
    fs::create_dir(&other).expect("a folder of its own");
    program(&other, "mycelium", &shell);
    let mut named = words.clone();
    named[0] = other.join("mycelium").display().to_string();
    moves(&session_on("kestrel", "0e50", "idle", &named));
    let record = home.path().join("r/mycelium/harbour.held/words1.json");
    says(&record, |said| said["command"] == serde_json::json!(words));
    waits("the join of kestrel watches the node");

    assert_eq!(
        (
            lines_of(&said, &unreached("kestrel")),
            lines_of(&said, &unreached("osprey")),
            lines_of(&said, "Harbour work moved to kestrel.")
        ),
        (2, 2, 1),
        "each said once for each time it moved there"
    );
    assert!(!taken.exists(), "no words of another's choosing ever ran");
    assert!(
        !home.path().join("asked").exists(),
        "and nothing was joined while no window was"
    );
}

// The id a join follows was kept in its memory alone, and the join
// ends each time the last window on its hold goes, so that its
// holder starts it again to wait: a session a carry took while a
// window was on it was never followed once that window closed, and
// the window opened next joined the machine it had left (our council
// on the change before this one, 000111). The join now keeps the id
// beside its hold, where the join started in its place reads it.
#[test]
fn a_join_started_again_as_its_last_window_goes_follows_the_session_a_carry_took_meanwhile() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "taken1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "taken1");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("taken1.seat").exists().then_some(())
    });
    waits("the join, its window open, watches the node");

    // The carry: from here on the node lists the session on kestrel
    // alone, to whoever asks or watches.
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    drop(first);
    waits("the join started again watches the node");

    let pointed = says(&held.join("taken1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 0, "with no window on it: {pointed}");
    waits("the join of kestrel waits for a window");
    let mut second = window(&held, "taken1");
    let shown = sees(&mut second, "far joined");
    assert!(
        shown.contains("Joining it on kestrel."),
        "the window opened next is told where it is joined: {shown:?}"
    );
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 1),
        "the first window was joined on skiff and the next on kestrel"
    );
}

// A join whose words ran watched nothing, so a session a carry took
// while its window stood open was followed only once that window had
// closed: until then the window stayed on the machine the session
// had left, and went with that machine (Joel, 9 December 2026: "as
// long as we move sessions before turning down cloud machines it
// shouldn't matter. do we not have a way to do that yet?"). The join
// now watches its node while its words run and follows the session
// as the node lists it elsewhere, its window still open.
#[test]
fn a_join_with_a_window_open_follows_its_session_to_the_machine_a_carry_took_it_to() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "open1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "open1");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("open1.seat").exists().then_some(())
    });
    waits("the join, its window open, watches the node");

    // The carry: from here on the node lists the session on kestrel
    // alone, and says so to the watch that stands, its carry among
    // those it keeps.
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "arrived"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    node.says
        .send(on_kestrel("0e50", "idle", &words))
        .expect("the node says the session moved");

    sees(&mut first, "far joined");
    let pointed = says(&held.join("open1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
    assert_eq!(
        lines_of(&home.path().join("said"), "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 1),
        "the one window was joined on skiff and then on kestrel"
    );
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "and the hold stands throughout"
    );
}

// The far program of a session a carry takes may end before this
// machine's node lists the session where it went: a join whose words
// ended well ended its hold at once, and the window closed on a
// session that ran on elsewhere. A join whose words ended otherwise
// than as a dropped way does now asks its node whether a carry takes
// the session it saw, and where one does it waits, its window open,
// for the node to list the session, and follows it there.
#[test]
fn a_join_whose_words_ended_as_a_carry_took_its_session_waits_and_follows_it() {
    let home = short_home();
    ssh_that_ends_well_once_told(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "taken2",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "taken2");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("taken2.seat").exists().then_some(())
    });

    // The carry: the node says one takes the session and lists it
    // nowhere, and the far program ends.
    let carry = serde_json::json!([{
        "key": "carry:skiff:c0ffee",
        "kind": "carry",
        "at": "2026-11-16T10:04:00Z",
        "by": "person",
        "session": "0e50",
        "from": "skiff",
        "to": "kestrel",
        "machine": "skiff",
        "state": "carrying",
    }]);
    *node.carries.lock().expect("no thread panicked") = listing(&carry);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says it waits for where its session went", || {
        (lines_of(&said, "Harbour work is being carried from skiff.") == 1).then_some(())
    });
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the hold stands while the carry does"
    );

    // The session arrives: the node lists it on kestrel to each watch
    // that begins, and ends those that stood, as a node replaced does.
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    node.hangs_up();

    sees(&mut first, "far joined");
    let pointed = says(&held.join("taken2.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
    assert_eq!(
        lines_of(&said, "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 1),
        "the one window was joined on skiff and then on kestrel"
    );
}

// A join whose words ended otherwise than as a dropped way does asks
// its node once whether a carry takes the session it saw, and ends
// as it did before where none does: one of another session, and one
// of its own that stood carrying before a later one failed, hold no
// window (3FF1KI's rows on the change that brought the ask, 10
// December 2026).
#[test]
fn a_join_whose_words_ended_ends_its_hold_where_no_carry_takes_its_session() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, mut holder, _first) = open_on_skiff(home.path(), "plain1", &words);
    let carries = serde_json::json!([
        carry_of("2026-11-16T10:06:00Z", "0e50", "skiff", "kestrel", "failed"),
        carry_of(
            "2026-11-16T10:04:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "carrying"
        ),
        carry_of(
            "2026-11-16T10:07:00Z",
            "a771",
            "skiff",
            "kestrel",
            "carrying"
        ),
    ]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    ends_far(home.path());

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    assert_eq!(
        lines_of(&home.path().join("said"), "is being carried"),
        0,
        "nothing is said of a carry"
    );
    assert_eq!(
        node.asked.load(Ordering::SeqCst),
        1,
        "and the node was asked for its carries once"
    );
}

// The carry asked for was the newest of that session from the
// machine joined, whatever came after: a session carried away and
// back, by a later carry from the other machine, read as taken by
// the first for good, so its plain end left its window waiting on a
// carry long over (our council 000130, 10 December 2026). The newest
// carry of the session from any machine is read now, and one that
// brought it to the machine joined holds no window.
#[test]
fn a_join_whose_words_ended_ends_its_hold_though_an_older_carry_took_its_session_away() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, mut holder, _first) = open_on_skiff(home.path(), "back1", &words);
    let carries = serde_json::json!([
        carry_of(
            "2026-11-16T09:00:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "arrived"
        ),
        carry_of(
            "2026-11-16T09:30:00Z",
            "0e50",
            "kestrel",
            "skiff",
            "arrived"
        ),
    ]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    ends_far(home.path());

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    assert_eq!(
        lines_of(&home.path().join("said"), "is being carried"),
        0,
        "nothing is said of a carry"
    );
}

/// Types Ctrl+D at `window`, the end of what is typed at a terminal
/// read by the line.
fn closes_by_key(window: &mut UnixStream) {
    window
        .write_all(&Said::Typed(vec![4]).encode())
        .expect("Ctrl+D is typed");
}

/// What a window that waits on a carry says the keys do.
const CLOSES: &str = "Ctrl+C or Ctrl+D closes this window.";

// A window that waited on a carry waited for as long as the node
// said one took its session, with no end and no key heard: a carry
// that never lists the session left a window its person could do
// nothing at (Joel, 9 December 2026: "i need to intract with
// them"). It now waits twice as long as a session is given to
// return, says the session is still listed nowhere, and stays until
// a key closes it.
#[test]
fn a_join_that_waits_on_a_carry_that_never_lists_its_session_says_so_and_stays_for_a_key() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, mut holder, mut first) = open_on_skiff(home.path(), "never1", &words);
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says it is listed nowhere", || {
        (lines_of(&said, NOWHERE) == 1).then_some(())
    });
    until("it says again what the keys do", || {
        (lines_of(&said, CLOSES) == 2).then_some(())
    });
    assert_eq!(
        lines_of(&said, "No carry takes"),
        0,
        "and not that no carry takes it"
    );
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the window stays where its person can read it"
    );
    closes_by_key(&mut first);
    until("the hold ends at the key", || {
        holder.0.try_wait().ok().flatten()
    });
}

// A carry that failed while a window waited on it was noticed ten
// minutes on, and the window then said its session had ended and
// closed, though a node starts such a session again where it was.
// The node's carries are asked sooner now, from the join's wait and
// doubling, and once none takes the session the window says so and
// stays until a key closes it. The stand-in node says the carry
// failed from the ask after the first, so the case races no clock.
#[test]
fn a_join_that_waits_on_a_carry_that_failed_says_so_and_stays_for_a_key() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, mut holder, mut first) = open_on_skiff(home.path(), "failed2", &words);
    let taking = |state: &str| {
        let carry = carry_of("2026-11-16T10:04:00Z", "0e50", "skiff", "kestrel", state);
        listing(&serde_json::json!([carry]))
    };
    *node.carries.lock().expect("no thread panicked") = taking("carrying");
    *node.then.lock().expect("no thread panicked") = Some(taking("failed"));
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says it waits for where its session went", || {
        (lines_of(&said, "Harbour work is being carried from skiff.") == 1).then_some(())
    });

    let over = "No carry takes Harbour work from skiff any more, so this window waits for it \
                no more.";
    until("the join says no carry takes it", || {
        (lines_of(&said, over) == 1).then_some(())
    });
    assert_eq!(
        lines_of(&said, "is still listed nowhere"),
        0,
        "and not that it is listed nowhere"
    );
    assert_eq!(
        node.asked.load(Ordering::SeqCst),
        2,
        "told at the first ask after the one that began the wait"
    );
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the window stays where its person can read it"
    );
    closes_by_key(&mut first);
    until("the hold ends at the key", || {
        holder.0.try_wait().ok().flatten()
    });
}

// A join that is its hold's program reads no terminal of its own
// for signals, so while it waited on a carry no key closed its
// window. It hears Ctrl+C and Ctrl+D as a window that stays does.
// Thirty first waits of 300 s are the join's wait here, so nothing
// but the key ends it within the test's patience.
#[test]
fn a_join_that_waits_on_a_carry_closes_its_window_at_a_key() {
    let home = short_home();
    let words = join_words(home.path(), true).replace("--first-wait 5 ", "--first-wait 300000 ");
    assert!(words.contains("--first-wait 300000 "), "the wait is given");
    let (node, mut holder, mut first) = open_on_skiff(home.path(), "key1", &words);
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says what the keys do as it waits", || {
        (lines_of(&said, CLOSES) == 1).then_some(())
    });
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the hold stands while the carry does"
    );
    closes_by_key(&mut first);
    until("the hold ends at the key", || {
        holder.0.try_wait().ok().flatten()
    });
}

// A join that waited on a carry kept nothing its watch came to see
// (KP0L6A's row of 10 December 2026): it ended with that wait, so
// another session its node listed in the hold meanwhile was known
// to nothing, and the join started next went by the older seat
// until its own node listed the newer. Here the session the window
// saw is carried away and the node lists another in its hold while
// the window waits: the seat comes to say that one. Thirty first
// waits of 300 s are the join's wait, so the window waits on
// throughout.
#[test]
fn a_join_that_waits_on_a_carry_keeps_another_session_its_node_lists_in_the_hold() {
    let home = short_home();
    let words = join_words(home.path(), true).replace("--first-wait 5 ", "--first-wait 300000 ");
    assert!(words.contains("--first-wait 300000 "), "the wait is given");
    let (node, mut holder, mut first) = open_on_skiff(home.path(), "kept1", &words);
    // The watch of the try stands, told what the node listed
    // till now, before the node lists another: one that began
    // after would hear that one as the words ran and keep it
    // itself, and no carry takes that one.
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the try's watch stands");
    let session = home.path().join("r/mycelium/harbour.held/kept1.seat");
    assert_eq!(
        fs::read_to_string(&session).ok().as_deref(),
        Some("0e50 skiff 5e55\n"),
        "the session the window saw is kept as its words run"
    );
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let mut another = session_on("skiff", "0e51", "idle", &[]);
    another["held"] = "5e55".into();
    let lists = serde_json::json!({"SessionsChanged": {"sessions": [another]}});
    *node.lists.lock().expect("no thread panicked") = lists.to_string();
    ends_far(home.path());

    until(
        "the join that waits on a carry keeps the session its node lists in the hold",
        || {
            let kept = fs::read_to_string(&session).ok();
            (kept.as_deref() == Some("0e51 skiff 5e55\n")).then_some(())
        },
    );
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "the window waits on"
    );
    closes_by_key(&mut first);
    until("the hold ends at the key", || {
        holder.0.try_wait().ok().flatten()
    });
}

/// What a window that waited on a carry as long as it does says of
/// a session still listed nowhere.
const NOWHERE: &str = "Harbour work is still listed nowhere. This window still follows it once \
                       this machine's node lists it.";

// A window whose wait on a carry was over watched its node no more,
// so a carry that listed its session later was never followed, and
// the case above that follows one raced that end by a few
// milliseconds (our council 000131, 10 December 2026). While a
// carry is still said to take the session the window follows it
// whenever the node lists it, its wait over or not.
#[test]
fn a_carry_that_lists_its_session_once_the_wait_is_over_is_followed_all_the_same() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, _holder, mut first) = open_on_skiff(home.path(), "late1", &words);
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says it is listed nowhere", || {
        (lines_of(&said, NOWHERE) == 1).then_some(())
    });

    // The session arrives: the node lists it on kestrel to each watch
    // that begins, and ends those that stood, as a node replaced does.
    let there = kestrel_words(home.path());
    let session = session_on("kestrel", "0e50", "idle", &there);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [session]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    // A watch asked as this is said may have been answered with the
    // old listing and not yet be among those hung up, and a window
    // that stays makes no other: each is hung up until one that
    // began after has said the move (our council 000132).
    until("the join says where its session went", || {
        node.hangs_up();
        (lines_of(&said, "Harbour work moved to kestrel.") == 1).then_some(())
    });

    sees(&mut first, "far joined");
    let held = home.path().join("r/mycelium/harbour.held");
    let pointed = says(&held.join("late1.json"), |said| {
        said["command"] == serde_json::json!(there)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
    assert_eq!(
        lines_of(&said, "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
}

/// The words of a join of `5e55` on skiff that is its hold's own
/// program, no shell before it, as a node's hold of a window runs
/// one: it asks the node at `home`'s `node.sock`, its first wait
/// `first_wait` milliseconds, and what it says shows in its window.
fn own_words(home: &Path, first_wait: &str) -> Vec<String> {
    let node = home.join("node.sock");
    let node = node.to_string_lossy();
    [
        env!("CARGO_BIN_EXE_mycelium"),
        "--realm",
        "harbour",
        "--socket",
        &*node,
        "attach",
        "--on",
        "skiff",
        "5e55",
        "--first-wait",
        first_wait,
        "--",
        "ssh",
        "-t",
        "--",
        "skiff",
        "mycelium",
        "attach",
        "5e55",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// Types Ctrl+C at `window`.
fn interrupts(window: &mut UnixStream) {
    window
        .write_all(&Said::Typed(vec![3]).encode())
        .expect("Ctrl+C is typed");
}

// A hold's own program has no terminal that sends it signals, and a
// terminal an SSH that ended put back takes Ctrl+C as its signal's
// key and hands no byte on: at a window that waited on a carry,
// which says Ctrl+C closes it, Ctrl+C did nothing (our council
// 000131, 10 December 2026). The cases before this one ran the join
// under a shell and typed Ctrl+D alone. The wait now has its
// terminal hand each key over as it is typed.
#[test]
fn a_join_that_is_its_holds_own_program_closes_its_waiting_window_at_ctrl_c() {
    let home = short_home();
    ssh_that_ends_well_once_told(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "300000");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "ctrlc1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "ctrlc1");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("ctrlc1.seat").exists().then_some(())
    });
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    sees(&mut first, CLOSES);
    interrupts(&mut first);
    until("the hold ends at Ctrl+C", || {
        holder.0.try_wait().ok().flatten()
    });
}

// The same held of a window that stays on a join that ended while
// its session runs on: it says Ctrl+C closes it, and at a hold's
// own program Ctrl+C did nothing.
#[test]
fn a_window_that_stays_on_its_holds_own_join_closes_at_ctrl_c() {
    let home = short_home();
    ssh_that_ends(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "ctrlc2", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "ctrlc2");

    sees(&mut first, CLOSES);
    interrupts(&mut first);
    until("the hold ends at Ctrl+C", || {
        holder.0.try_wait().ok().flatten()
    });
}

// Ctrl+D closes such a window too, as it did where the terminal was
// read by the line: handed over as typed, it is the one byte 4
// (3FF1KI's row on the change that had the terminal hand keys over,
// 10 December 2026).
#[test]
fn a_window_that_stays_on_its_holds_own_join_closes_at_ctrl_d() {
    let home = short_home();
    ssh_that_ends(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "ctrld1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "ctrld1");

    sees(&mut first, CLOSES);
    closes_by_key(&mut first);
    until("the hold ends at Ctrl+D", || {
        holder.0.try_wait().ok().flatten()
    });
}

/// Whether `modes`, as `stty -a` says a terminal's, are of one
/// read by the line that takes its signals' keys and echoes: each
/// of the three said as set, a word of its own, and none as unset.
fn by_the_line(modes: &str) -> bool {
    each_set(modes, &["icanon", "isig", "echo"])
}

/// Whether `modes` are of a terminal read by the line that takes
/// its signals' keys, whatever its echo: what a holder's start
/// after its hold's first leaves a join. A holder on Linux sets
/// the echo off at such a start, since keys typed while a program
/// started again begins were shown as stray words in the person's
/// window (10 December 2026), and leaves the rest as opened; a
/// Mac's sets none, so the echo isn't asked either way.
fn by_the_line_at_a_start_again(modes: &str) -> bool {
    each_set(modes, &["icanon", "isig"])
}

/// Whether `modes`, as `stty -a` says a terminal's, say each of
/// `asked` as set, a word of its own, and none of them as unset.
fn each_set(modes: &str, asked: &[&str]) -> bool {
    let said = |mode: &str| {
        modes
            .split(|at: char| at.is_whitespace() || at == ';')
            .any(|word| word == mode)
    };
    asked
        .iter()
        .all(|mode| said(mode) && !said(&format!("-{mode}")))
}

/// An `ssh` in `home` that says each run in `asked` and the modes
/// of the terminal it reads in `modes`, a line `--` after each, and
/// ends 7, as a join there that ended so.
fn ssh_that_says_its_terminal(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "stty -a >> '{modes}' 2>&1\necho -- >> '{modes}'\necho run >> '{asked}'\nexit 7\n",
            modes = home.join("modes").display(),
            asked = home.join("asked").display()
        ),
    );
}

// A hold's own join that had its terminal hand keys over as typed
// left it so, and the SSH it ran next started on a terminal that
// takes no key for a signal's and echoes none: a Ctrl+C typed
// between tries was kept and handed to that SSH, so it reached the
// far session, and the far terminal began with the same modes (our
// council 000132, 10 December 2026). The terminal is now put back
// as it was, what was typed and not read dropped, before the words
// run again.
#[test]
fn a_join_run_again_at_return_starts_its_words_on_the_terminal_as_it_was() {
    let home = short_home();
    ssh_that_says_its_terminal(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let _holder = holder_of(home.path(), "again1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "again1");

    sees(&mut first, CLOSES);
    first
        .write_all(&Said::Typed(vec![b'\r']).encode())
        .expect("Return is typed");
    let modes = home.path().join("modes");
    until("the words run again", || {
        (lines_of(&modes, "--") == 2).then_some(())
    });
    let said = fs::read_to_string(&modes).expect("the modes are said");
    let (first_run, again) = said.split_once("--").expect("two runs");
    assert!(
        by_the_line(first_run),
        "the first run reads its terminal by the line: {first_run}"
    );
    assert!(
        by_the_line(again),
        "and so does the run after Return: {again}"
    );
}

/// An `ssh` in `home` as [`ssh_that_says_its_terminal`]'s, which
/// leaves the terminal it reads handing each key over as typed,
/// echoing none and taking none for a signal's, as an SSH that was
/// killed leaves it.
fn ssh_that_leaves_its_terminal_raw(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "stty -a >> '{modes}' 2>&1\necho -- >> '{modes}'\necho run >> '{asked}'\n\
             stty raw -echo\nexit 7\n",
            modes = home.join("modes").display(),
            asked = home.join("asked").display()
        ),
    );
}

// What a join put back was what its terminal had as it first heard
// keys: after an SSH that died putting nothing back, as one that is
// killed does, that was the SSH's own modes, and the words run
// again at Return started on a terminal that read no line, took no
// key for a signal's and echoed none (our council 000135, 10
// December 2026). It is now put back as it was as the command
// began.
#[test]
fn a_join_run_again_after_an_ssh_that_left_the_terminal_raw_starts_on_it_as_it_began() {
    let home = short_home();
    ssh_that_leaves_its_terminal_raw(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let _holder = holder_of(home.path(), "raw1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "raw1");

    sees(&mut first, CLOSES);
    first
        .write_all(&Said::Typed(vec![b'\r']).encode())
        .expect("Return is typed");
    let modes = home.path().join("modes");
    until("the words run again", || {
        (lines_of(&modes, "--") == 2).then_some(())
    });
    let said = fs::read_to_string(&modes).expect("the modes are said");
    let (first_run, again) = said.split_once("--").expect("two runs");
    assert!(
        by_the_line(first_run),
        "the first run reads its terminal by the line: {first_run}"
    );
    assert!(
        by_the_line(again),
        "and so does the run after an SSH that left it raw: {again}"
    );
}

/// An `ssh` in `home` as [`ssh_that_says_its_terminal`]'s, whose
/// first run leaves the terminal it reads as
/// [`ssh_that_leaves_its_terminal_raw`]'s does and ends as a link
/// that dropped does, 255.
fn ssh_that_drops_leaving_its_terminal_raw(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "stty -a >> '{modes}' 2>&1\necho -- >> '{modes}'\necho run >> '{asked}'\n\
             if [ \"$(($(wc -l < '{asked}')))\" -le 1 ]; then\n\
             stty raw -echo\nexit 255\nfi\nexit 7\n",
            modes = home.join("modes").display(),
            asked = home.join("asked").display()
        ),
    );
}

// A join put its terminal back only where it had set it itself, as
// a window that stayed does. After a link that dropped it sets
// nothing, so where what it ran had put nothing back as it ended
// so, the try after it began on a terminal that read no line,
// took no key for a signal's and echoed none, and the SSH run
// then handed those modes on to the far session (our council
// 000145, 10 December 2026). It is now put back as each try
// begins wherever it reads other than it did as the command began.
#[test]
fn a_join_tried_again_after_an_ssh_that_dropped_leaving_the_terminal_raw_starts_as_it_began() {
    let home = short_home();
    ssh_that_drops_leaving_its_terminal_raw(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let _holder = holder_of(home.path(), "drop1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let _first = window(&held, "drop1");

    let modes = home.path().join("modes");
    until("the words run again", || {
        (lines_of(&modes, "--") == 2).then_some(())
    });
    let said = fs::read_to_string(&modes).expect("the modes are said");
    let (first_run, again) = said.split_once("--").expect("two runs");
    assert!(
        by_the_line(first_run),
        "the first run reads its terminal by the line: {first_run}"
    );
    assert!(
        by_the_line(again),
        "and so does the try after an SSH that dropped leaving it raw: {again}"
    );
}

/// An `ssh` in `home` that says each run in `asked` with the words
/// it was given and shows `far joined`. One asked for skiff then
/// stays until something is written to `ends` in `home`, made here
/// as a pipe, and ends well. One asked for any other machine says
/// the modes of the terminal it reads in `modes`, a line `--`
/// after, and stays as [`ssh_that_names`]'s does.
fn ssh_that_says_its_terminal_elsewhere(home: &Path) {
    let ends = home.join("ends");
    let made = Command::new("mkfifo").arg(&ends).status();
    assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
    program(
        home,
        "ssh",
        &format!(
            "echo \"run $*\" >> '{asked}'\n\
             case \" $* \" in *' skiff '*)\n\
             echo 'far joined'; cat '{ends}' > /dev/null; exit 0 ;; esac\n\
             stty -a >> '{modes}' 2>&1\necho -- >> '{modes}'\necho 'far joined'\n\
             if [ -t 0 ]; then exec cat > /dev/null; fi\n\
             exec sleep 1000\n",
            asked = home.join("asked").display(),
            ends = ends.display(),
            modes = home.join("modes").display(),
        ),
    );
}

// The other way a hold's own join had its terminal hand keys over
// as typed is a wait on a carry: the join that follows the session
// is started by the holder in this one's place, on the same
// terminal, which is found as it was (3FF1KI's row on the change
// that put it back, 10 December 2026) but for its echo, which a
// holder's start again may have set off.
#[test]
fn a_join_that_follows_from_a_wait_on_a_carry_starts_on_the_terminal_as_it_was() {
    let home = short_home();
    ssh_that_says_its_terminal_elsewhere(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let _holder = holder_of(home.path(), "carry1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "carry1");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("carry1.seat").exists().then_some(())
    });

    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());
    sees(&mut first, "Harbour work is being carried from skiff.");
    sees(&mut first, CLOSES);

    let there = kestrel_words(home.path());
    let session = session_on("kestrel", "0e50", "idle", &there);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [session]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    let modes = home.path().join("modes");
    until("the session is joined where it went", || {
        node.hangs_up();
        (lines_of(&modes, "--") == 1).then_some(())
    });
    let said = fs::read_to_string(&modes).expect("the modes are said");
    assert!(
        by_the_line_at_a_start_again(&said),
        "the join on kestrel reads its terminal by the line: {said}"
    );
}

/// An `ssh` in `home` that says each run in `asked` and the modes
/// of the terminal it reads in `modes`, a line `--` after each, and
/// ends its first run 79, as a join there whose far program quit
/// unasked, and each run after 7.
fn ssh_that_quits_unasked_once(home: &Path) {
    program(
        home,
        "ssh",
        &format!(
            "stty -a >> '{modes}' 2>&1\necho -- >> '{modes}'\necho run >> '{asked}'\n\
             if [ \"$(wc -l < '{asked}')\" -eq 1 ]; then exit 79; fi\nexit 7\n",
            modes = home.join("modes").display(),
            asked = home.join("asked").display()
        ),
    );
}

// The terminal was put back only by the process that had set it,
// before its own next words. A join that ended while it heard keys
// and was started again by its holder, as one whose far program
// quit unasked is, began anew with nothing kept to put back, and
// ran its SSH on a terminal that took no key for a signal's: the
// far side chose that end (our council 000133, 10 December 2026).
// The terminal is put back as the command ends, by whichever end
// it comes to itself; under a join that is killed, a holder on
// Linux sets the terminal's modes before each start, its echo off
// at each after the first.
#[test]
fn a_join_started_again_by_its_holder_starts_its_words_on_the_terminal_as_it_was() {
    let home = short_home();
    ssh_that_quits_unasked_once(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    // The node lists no such session, so the window does not stay:
    // the join hears keys only until the node has said so.
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    let words = own_words(home.path(), "5");
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let _holder = holder_of(home.path(), "quit1", &["--never-joined"], &words);
    let held = home.path().join("r/mycelium/harbour.held");
    let _first = window(&held, "quit1");

    let modes = home.path().join("modes");
    until("the holder starts the join again and its words run", || {
        (lines_of(&modes, "--") == 2).then_some(())
    });
    let said = fs::read_to_string(&modes).expect("the modes are said");
    let (first_run, again) = said.split_once("--").expect("two runs");
    assert!(
        by_the_line(first_run),
        "the first run reads its terminal by the line: {first_run}"
    );
    assert!(
        by_the_line_at_a_start_again(again),
        "and so does the run of the join its holder started again: {again}"
    );
}

/// An `ssh` in `home` that says each run in `asked` with the words
/// it was given. One asked for skiff shows `far joined` and stays
/// until something is written to `ends` in `home`, made here as a
/// pipe, then ends as a dropped way does; once `down` is in `home`
/// it ends so at once, as of a machine turned down. One asked for
/// any other machine stays as [`ssh_that_names`]'s does.
fn ssh_to_a_skiff_that_goes_down(home: &Path) {
    let ends = home.join("ends");
    let made = Command::new("mkfifo").arg(&ends).status();
    assert!(made.is_ok_and(|made| made.success()), "a pipe is made");
    program(
        home,
        "ssh",
        &format!(
            "echo \"run $*\" >> '{asked}'\n\
             case \" $* \" in *' skiff '*)\n\
             if [ -e '{down}' ]; then exit 255; fi\n\
             echo 'far joined'; cat '{ends}' > /dev/null; exit 255 ;; esac\n\
             echo 'far joined'\n\
             if [ -t 0 ]; then exec cat > /dev/null; fi\n\
             exec sleep 1000\n",
            asked = home.join("asked").display(),
            down = home.join("down").display(),
            ends = ends.display(),
        ),
    );
}

/// A hold `id` in `home` of a join of skiff that is its own
/// program, its first wait `first_wait` milliseconds, with one
/// window on it that has shown `far joined`, the session its node
/// lists kept beside it, skiff being one that goes down
/// ([`ssh_to_a_skiff_that_goes_down`]): the node, the holder and
/// the window.
fn open_on_a_skiff_that_goes_down(
    home: &Path,
    id: &str,
    first_wait: &str,
) -> (Node, Running, UnixStream) {
    ssh_to_a_skiff_that_goes_down(home);
    let node = node_saying(&home.join("node.sock"));
    let words = own_words(home, first_wait);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let holder = holder_of(home, id, &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.join("r/mycelium/harbour.held");
    let mut first = window(&held, id);
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join(format!("{id}.seat")).exists().then_some(())
    });
    (node, holder, first)
}

/// Turns skiff down in `home`: the way joined drops, and every try
/// after drops at once.
fn skiff_goes_down(home: &Path) {
    fs::write(home.join("down"), "").expect("skiff is marked down");
    ends_far(home);
}

// A session's id is its own presence's word, so a seat on another
// machine may say the id of a session that still runs where it is
// joined. While this machine's node lists that session running in
// the hold joined, no drop of the way moves its window: the join
// tries skiff again, as it always did (HBZALA's row of 10 December
// 2026).
#[test]
fn a_window_whose_way_drops_stays_while_its_session_is_listed_where_it_is_joined() {
    let home = short_home();
    let (node, mut holder, _first) = open_on_a_skiff_that_goes_down(home.path(), "claim1", "5");
    let words = kestrel_words(home.path());
    let one: serde_json::Value = serde_json::from_str(&listed()).expect("a change");
    let claimed = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {
        "sessions": [one["SessionChanged"]["session"], claimed],
    }});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    skiff_goes_down(home.path());

    let asked = home.path().join("asked");
    until("the join has tried skiff four times more", || {
        (lines_of(&asked, " skiff ") >= 5).then_some(())
    });
    assert_eq!(
        lines_of(&asked, " kestrel "),
        0,
        "the window is joined nowhere else"
    );
    assert!(
        holder.0.try_wait().ok().flatten().is_none(),
        "and the hold stands"
    );
}

// A machine turned down once its sessions were carried off drops
// every try at once. The watch a try keeps stood only while its
// words ran, and a move stood two seconds before it was followed,
// so a window on such a machine tried it for good and never went
// where its session had (our council 000130; Joel, 9 December 2026:
// "as long as we move sessions before turning down cloud machines
// it shouldn't matter. do we not have a way to do that yet?"). The
// ask made after each drop now notes where the node lists the
// session, and the try that follows goes there at once where the
// node's carries say one took it.
#[test]
fn a_window_on_a_machine_gone_down_follows_its_session_where_a_carry_took_it() {
    let home = short_home();
    let (node, _holder, mut first) = open_on_a_skiff_that_goes_down(home.path(), "down1", "2000");
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "arrived"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    skiff_goes_down(home.path());

    sees(&mut first, "Harbour work moved to kestrel.");
    sees(&mut first, "far joined");
    let held = home.path().join("r/mycelium/harbour.held");
    let pointed = says(&held.join("down1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 1),
        "skiff, once down, was tried no more"
    );
}

// With no carry on record the node's listing alone moves a window
// whose way dropped, as it moves a join that waits for a window,
// but only once two asks in a row, each after a drop, found no
// session running in the hold joined: a carry's record may be gone
// by then, or the node started again since.
#[test]
fn a_window_on_a_machine_gone_down_follows_a_session_no_carry_records_at_its_second_ask() {
    let home = short_home();
    let (node, _holder, mut first) = open_on_a_skiff_that_goes_down(home.path(), "down2", "2000");
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    skiff_goes_down(home.path());

    sees(&mut first, "Harbour work moved to kestrel.");
    sees(&mut first, "far joined");
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 2),
        "skiff was tried once more, and then the session was followed"
    );
}

// After a drop a carry on record had the window follow at once
// wherever the node listed its session. Where the carries lead to
// another machine than the one listed they say nothing of that
// listing, and the window follows as with no carry on record: at
// its second ask.
#[test]
fn a_window_on_a_machine_gone_down_follows_at_its_second_ask_where_its_carries_lead_elsewhere() {
    let home = short_home();
    let (node, _holder, mut first) = open_on_a_skiff_that_goes_down(home.path(), "down3", "2000");
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "tern",
        "carrying"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    skiff_goes_down(home.path());

    sees(&mut first, "Harbour work moved to kestrel.");
    sees(&mut first, "far joined");
    let asked = home.path().join("asked");
    assert_eq!(
        (lines_of(&asked, " kestrel "), lines_of(&asked, " skiff ")),
        (1, 2),
        "skiff was tried once more, and then the session was followed"
    );
}

// A window whose words ran was moved by the node's listing alone:
// a seat on any linked machine that said the id of a quiet session
// had that session's live window hung up and started on the seat's
// own hold (HBZALA's row of 10 December 2026). A live window is now
// moved only where the node's carries say one takes the session
// away, and the node is watched again after a wait, so a carry
// recorded later is followed then.
#[test]
fn a_join_with_a_window_open_follows_no_session_listed_elsewhere_until_a_carry_says_so() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "claim2",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "claim2");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("claim2.seat").exists().then_some(())
    });
    waits("the join, its window open, watches the node");

    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    node.says
        .send(on_kestrel("0e50", "idle", &words))
        .expect("the node says the session is listed on kestrel");
    let asked = home.path().join("asked");
    until("the join asks for the carries, or follows", || {
        let carries = node.asked.load(Ordering::SeqCst);
        (carries >= 1 || lines_of(&asked, " kestrel ") >= 1).then_some(())
    });
    assert_eq!(
        lines_of(&asked, " kestrel "),
        0,
        "no carry on record, the window is not moved"
    );

    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "arrived"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    sees(&mut first, "far joined");
    let pointed = says(&held.join("claim2.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
    assert_eq!(
        lines_of(&home.path().join("said"), "Harbour work moved to kestrel."),
        1,
        "saying where it went"
    );
}

/// Opens a window on a join of skiff whose words run, has the node
/// keep `carries` and list the session on kestrel with words that
/// join it there, and answers whether the join followed it there,
/// once it has asked for its carries and then either watched the
/// node again or followed. A join that follows says its session
/// moved to kestrel before it ends, and only once it has ended is
/// the join in its place started, whose words say they ran: so
/// what the join said is read, and not the hold's record, which
/// the holder writes after it has started the join in its place,
/// whose own watch may be told before that (our council 000161).
/// A watch is the join watching again, or that of the join in its
/// place, only where it was asked after the carries were, counted
/// from where the listing is laid: the watch that hears of
/// kestrel may be told late, where a window opened before its
/// join had read the node's listing and that join watched once
/// more to learn its session. Taken for the join watching again,
/// it answered that a join still on its way to kestrel had stayed
/// (a gate of 11 December 2026, at a load of 58). A watch told
/// late is said the session's place again: asked as the listing
/// was laid, it may have been answered with the one that stood
/// and kept only after the word of kestrel went to the watch
/// before it, and would hear of kestrel never.
fn follows_to_kestrel_on(name: &str, carries: &serde_json::Value) -> bool {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        name,
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, name);
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join(format!("{name}.seat")).exists().then_some(())
    });
    waits("the join, its window open, watches the node");

    *node.carries.lock().expect("no thread panicked") = listing(carries);
    // How often the carries were asked for before the listing is
    // laid: a watch told with no more was asked before any ask the
    // listing leads to.
    let before = node.asked.load(Ordering::SeqCst);
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    let says_kestrel = || {
        node.says
            .send(on_kestrel("0e50", "idle", &words))
            .expect("the node says the session is listed on kestrel");
    };
    says_kestrel();
    let (said, asked) = (home.path().join("said"), home.path().join("asked"));
    let followed = || {
        lines_of(&said, "Harbour work moved to kestrel.") >= 1 || lines_of(&asked, " kestrel ") >= 1
    };
    let mut again = false;
    until("the join asks for the carries, or follows", || {
        match node.watching.try_recv() {
            Ok(asks) if asks > before => again = true,
            Ok(_) => says_kestrel(),
            Err(_) => {}
        }
        let asks = node.asked.load(Ordering::SeqCst);
        (again || asks > before || followed()).then_some(())
    });
    until("the join watches the node again, or follows", || {
        again = again || node.watching.try_recv().is_ok_and(|asks| asks > before);
        (again || followed()).then_some(())
    });
    followed()
}

// A session carried on reads to its node as taken by its newest
// carry, the first one stuck: a node judges how a carry stands
// from where it sees the session run, so once the session is on a
// third machine the carry that took it from the first never reads
// arrived (our council 000138 of 10 December 2026). A window
// follows it where the carries lead, through both.
#[test]
fn a_join_with_a_window_open_follows_a_session_carried_on_to_where_its_carries_lead() {
    let carries = serde_json::json!([
        carry_of("2026-11-16T09:00:00Z", "0e50", "skiff", "tern", "stuck"),
        carry_of("2026-11-16T10:04:00Z", "0e50", "tern", "kestrel", "arrived"),
    ]);
    assert!(
        follows_to_kestrel_on("chain0", &carries),
        "the carries lead from skiff through tern to kestrel"
    );
}

// A session carried to kestrel and back runs on skiff. A session on kestrel
// that says its id has the node judge the carry away as arrived and the one
// back as back, since it judges each from the listing: the newest takes the
// session nowhere, and its window stays.
#[test]
fn a_join_with_a_window_open_follows_no_session_its_carries_brought_back() {
    let carries = serde_json::json!([
        carry_of(
            "2026-11-16T09:00:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "arrived"
        ),
        carry_of("2026-11-16T09:30:00Z", "0e50", "kestrel", "skiff", "back"),
    ]);
    assert!(
        !follows_to_kestrel_on("chain5", &carries),
        "the carries lead back to skiff, the window is not moved"
    );
}

// The newest carry of a session's id decided whichever machines it
// ran between: a seat on kestrel that said a quiet session's id,
// with a carry of that id from a third machine on record, drew the
// session's live window to itself (HBZALA's row of 10 December
// 2026, read at #2293). A window follows only where the carries
// lead from the machine joined.
#[test]
fn a_join_with_a_window_open_follows_no_carry_that_never_left_the_machine_it_joins() {
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "osprey",
        "kestrel",
        "arrived"
    )]);
    assert!(
        !follows_to_kestrel_on("chain1", &carries),
        "no carry leads from skiff, the window is not moved"
    );
}

// A carry on record moved a live window wherever the node listed
// the session, though the record named another machine: one that
// takes it to tern had the window follow a listing on kestrel.
#[test]
fn a_join_with_a_window_open_follows_its_session_only_where_its_carries_lead() {
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "tern",
        "carrying"
    )]);
    assert!(
        !follows_to_kestrel_on("chain2", &carries),
        "the carry leads to tern, the window is not moved to kestrel"
    );
}

// A session carried to kestrel and on to tern is listed on kestrel
// again where a session left there says its id, and the node then judges
// the carry on as ordered. A window is moved at once only to where its
// carries end, never to a machine they led it through: one whose session
// has yet to leave kestrel follows it by the slower roads.
#[test]
fn a_join_with_a_window_open_follows_its_session_to_no_machine_its_carries_led_it_through() {
    let carries = serde_json::json!([
        carry_of(
            "2026-11-16T09:00:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "arrived"
        ),
        carry_of("2026-11-16T10:04:00Z", "0e50", "kestrel", "tern", "ordered"),
    ]);
    assert!(
        !follows_to_kestrel_on("chain3", &carries),
        "the carries end on tern, the window is not moved to kestrel"
    );
}

// A carry ordered later from a machine the carries show the
// session went on from moves no window, though it is to where the
// node lists the session: a seat left on tern that says the id,
// orders a carry of it to kestrel and is listed there draws no
// window to itself (our council 000140 of 10 December 2026).
#[test]
fn a_join_with_a_window_open_follows_no_carry_from_a_machine_its_session_went_on_from() {
    let carries = serde_json::json!([
        carry_of("2026-11-16T09:00:00Z", "0e50", "skiff", "tern", "stuck"),
        carry_of("2026-11-16T09:20:00Z", "0e50", "tern", "osprey", "stuck"),
        carry_of("2026-11-16T09:40:00Z", "0e50", "osprey", "wren", "stuck"),
        carry_of("2026-11-16T10:04:00Z", "0e50", "tern", "kestrel", "arrived"),
    ]);
    assert!(
        !follows_to_kestrel_on("chain7", &carries),
        "the carries lead on from tern to wren, the window is not moved"
    );
}

// Nor does one ordered later from a machine the session came back
// from, whatever the node lists.
#[test]
fn a_join_with_a_window_open_follows_no_carry_from_a_machine_its_session_came_back_from() {
    let carries = serde_json::json!([
        carry_of("2026-11-16T09:00:00Z", "0e50", "skiff", "tern", "stuck"),
        carry_of("2026-11-16T09:20:00Z", "0e50", "tern", "skiff", "stuck"),
        carry_of("2026-11-16T10:04:00Z", "0e50", "tern", "kestrel", "arrived"),
    ]);
    assert!(
        !follows_to_kestrel_on("chain8", &carries),
        "the carries lead back to skiff, the window is not moved"
    );
}

// Two carries of one session were ordered from tern and it went
// by the first. The one never used reads carrying for half an
// hour, since its node sees the session on neither of its
// machines, and as the newest from where the carries stood it led
// them to osprey: a window two machines behind stayed until its
// words ended, though the node listed the session where the first
// took it (our council 000144 of 10 December 2026). Where none of
// the carries from one machine led on, the one that is to where
// the node lists the session leads.
#[test]
fn a_join_with_a_window_open_follows_the_carry_that_is_to_where_its_session_is_listed() {
    let carries = serde_json::json!([
        carry_of("2026-11-16T09:00:00Z", "0e50", "skiff", "tern", "stuck"),
        carry_of("2026-11-16T10:04:00Z", "0e50", "tern", "kestrel", "arrived"),
        carry_of("2026-11-16T10:05:00Z", "0e50", "tern", "osprey", "carrying"),
    ]);
    assert!(
        follows_to_kestrel_on("chain6", &carries),
        "the carry to kestrel is where the session is listed, the window follows"
    );
}

// A carry its session refused took it nowhere, whatever a newer
// carry between other machines says of the id.
#[test]
fn a_join_with_a_window_open_follows_no_carry_its_session_refused() {
    let carries = serde_json::json!([
        carry_of(
            "2026-11-16T09:00:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "refused"
        ),
        carry_of(
            "2026-11-16T10:04:00Z",
            "0e50",
            "osprey",
            "kestrel",
            "arrived"
        ),
    ]);
    assert!(
        !follows_to_kestrel_on("chain4", &carries),
        "the carry from skiff was refused, the window is not moved"
    );
}

// A watch that ended as the node said the session had left was the
// last a window whose words ran made: a carry that had its source
// say the session ended, and listed it where it went a moment
// later, was never followed (our council 000130). The node is
// watched again after the join's wait.
#[test]
fn a_join_with_a_window_open_watches_its_node_again_after_it_said_the_session_left() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "left1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "left1");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        held.join("left1.seat").exists().then_some(())
    });
    waits("the join, its window open, watches the node");

    // Whatever watch begins from here on is told the session is on
    // kestrel, its carry on record; the one that stands is told it
    // ended on skiff.
    let carries = serde_json::json!([carry_of(
        "2026-11-16T10:04:00Z",
        "0e50",
        "skiff",
        "kestrel",
        "arrived"
    )]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    node.says
        .send(listed().replace("\"idle\"", "\"ended\""))
        .expect("the node says the session ended on skiff");

    sees(&mut first, "far joined");
    let pointed = says(&held.join("left1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 1, "its window still on it: {pointed}");
}

// The carry read was the newest of the session only where it left
// the machine joined: a session carried on from where it went, by a
// later carry from that machine to a third, read as taken by none,
// and its window's hold ended under it (our council 000131). The
// newest carry takes the session away wherever it is from, unless
// it brings it to the machine joined.
#[test]
fn a_join_whose_words_ended_waits_where_a_carry_takes_its_session_on_from_where_it_went() {
    let home = short_home();
    let words = join_words(home.path(), true);
    let (node, mut holder, _first) = open_on_skiff(home.path(), "onward1", &words);
    let carries = serde_json::json!([
        carry_of(
            "2026-11-16T09:00:00Z",
            "0e50",
            "skiff",
            "kestrel",
            "arrived"
        ),
        carry_of(
            "2026-11-16T09:30:00Z",
            "0e50",
            "kestrel",
            "tern",
            "carrying"
        ),
    ]);
    *node.carries.lock().expect("no thread panicked") = listing(&carries);
    let unlisted = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = unlisted.to_string();
    ends_far(home.path());

    let said = home.path().join("said");
    until("the join says it waits, or its hold ends", || {
        let waits = lines_of(&said, "Harbour work is being carried from skiff.") == 1;
        (waits || holder.0.try_wait().ok().flatten().is_some()).then_some(())
    });
    assert_eq!(
        lines_of(&said, "Harbour work is being carried from skiff."),
        1,
        "the join waits for where its session is carried on to"
    );
}

// A join whose try begins with a window on its hold asked the node
// once which session the hold lists, so one the node came to list a
// moment later was never learnt while that window stayed, and a
// carry that took it then was not followed once the window closed
// (Joel's two cloud sessions, 9 December 2026). The join is now told
// by its node as the session comes to be listed, on no clock.
#[test]
fn a_window_opened_before_its_session_is_listed_is_told_it_once_it_is_and_follows_it() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let empty = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = empty.to_string();
    let _holder = holder_told(
        home.path(),
        "late1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "late1");
    sees(&mut first, "far joined");
    waits("the join, a window on it and no session seen, is to be told of one");
    assert!(
        !held.join("late1.seat").exists(),
        "no session is kept before the node lists one"
    );
    node.says
        .send(listed())
        .expect("the node says the session is listed");
    let kept = until("the join keeps the session the node came to list", || {
        fs::read_to_string(held.join("late1.seat"))
            .ok()
            .filter(|kept| kept.ends_with('\n'))
    });
    assert_eq!(kept, "0e50 skiff 5e55\n", "the session, where it was seen");
    waits("the join, its session known, watches the node as its words run");

    // The carry: from here on the node lists the session on kestrel
    // alone, to whoever asks or watches.
    let words = kestrel_words(home.path());
    let there = session_on("kestrel", "0e50", "idle", &words);
    let all = serde_json::json!({"SessionsChanged": {"sessions": [there]}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    drop(first);
    waits("the join started again watches the node");

    let pointed = says(&held.join("late1.json"), |said| {
        said["command"] == serde_json::json!(words)
    });
    assert_eq!(pointed["joined"], 0, "with no window on it: {pointed}");
}

// Home's node is replaced at each deploy, and every watch of it ends
// then. A join with a window on its hold and no session seen let its
// watch end so and learnt nothing after while that window stayed: a
// session the node started next came to list was not followed once a
// carry took it (our council 000119 on the change before this one).
// The join now watches again, and keeps none but its hold's own.
#[test]
fn a_join_whose_watch_for_its_session_ended_watches_again_and_keeps_its_holds_own() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let empty = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = empty.to_string();
    let _holder = holder_told(
        home.path(),
        "again1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "again1");
    sees(&mut first, "far joined");
    waits("the join, a window on it and no session seen, watches for one");

    node.hangs_up();
    waits("the join watches again once its watch has ended");

    // Neither is its hold's: one of another hold of that machine,
    // and one of a hold of that id on another.
    let mut far = session_on("kestrel", "0e52", "idle", &[]);
    far["held"] = "5e55".into();
    for session in [session_on("skiff", "0e51", "idle", &[]), far] {
        let change = serde_json::json!({"SessionChanged": {"session": session}});
        node.says
            .send(change.to_string())
            .expect("the node says a session of another hold");
    }
    node.says
        .send(listed())
        .expect("the node says the session is listed");
    let kept = until("the join keeps the session the node came to list", || {
        fs::read_to_string(held.join("again1.seat"))
            .ok()
            .filter(|kept| kept.ends_with('\n'))
    });
    assert_eq!(kept, "0e50 skiff 5e55\n", "its hold's own, and no other");
}

// Our councils on the watch made again (000122 to 000124): the case
// above has the node hang up one watch and serve the next at once,
// so a join that watched again only once, or with no wait between,
// passed it. Here the node stays away through two asks, each hung up
// unanswered, and each comes no sooner than the wait the join was
// given after the one before: thirty first waits of 5 ms. Then the
// node is back, lists the session as a watch begins, and the join
// keeps it.
#[test]
fn a_join_whose_node_stays_away_watches_it_again_no_sooner_than_its_wait_until_it_is_back() {
    let home = short_home();
    ssh_that_names(home.path());
    let socket = home.path().join("node.sock");
    let node = node_saying(&socket);
    let empty = serde_json::json!({"SessionsChanged": {"sessions": []}});
    *node.lists.lock().expect("no thread panicked") = empty.to_string();
    let _holder = holder_told(
        home.path(),
        "away1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "away1");
    sees(&mut first, "far joined");
    waits("the join, a window on it and no session seen, watches for one");

    // The node goes: what stands at its socket now hangs up each ask
    // unanswered. An ask's time is taken before it is hung up, so
    // the join begins its wait after it.
    fs::remove_file(&socket).expect("the node's socket goes");
    let came = node_hanging_up(&socket);
    let went = Instant::now();
    node.hangs_up();
    let asks = until("the join asks a node that stays away a second time", || {
        let came = came.lock().expect("no thread panicked").clone();
        (came.len() >= 2).then_some(came)
    });
    let wait = Duration::from_millis(150);
    assert!(
        asks[0].duration_since(went) >= wait,
        "the first ask comes no sooner than the wait after the watch ended: {asks:?}"
    );
    assert!(
        asks[1].duration_since(asks[0]) >= wait,
        "and the second no sooner than the wait after the first: {asks:?}"
    );

    // The node is back, and lists the session as each watch begins.
    fs::remove_file(&socket).expect("the stand-in's socket goes");
    let back = node_saying(&socket);
    let watched = back.watching.recv_timeout(PATIENCE);
    assert!(
        watched.is_ok(),
        "never: the join watches the node that is back"
    );
    let kept = until("the join keeps the session the node lists", || {
        fs::read_to_string(held.join("away1.seat"))
            .ok()
            .filter(|kept| kept.ends_with('\n'))
    });
    assert_eq!(kept, "0e50 skiff 5e55\n", "the session of its hold");
}

// Our councils 000122 and 000125: a session seen at a moment its
// seat could not be written was known to that join alone and written
// no more, so once a carry took it the join started next knew none
// and joined where the session no longer was. The join writes it
// again after its wait, of the id it has in hand and asking its node
// nothing, while a window stays. Here a folder stands where the seat
// is kept as the window opens, so the keep made then fails. The
// folder goes, and the seat is kept: no sooner than the wait after
// the window opened, thirty first waits of 5 ms, which load can
// only lengthen.
#[test]
fn a_join_that_cant_keep_the_session_it_saw_writes_it_again_after_its_wait_once_it_can() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "unkept1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let session = held.join("unkept1.seat");
    fs::create_dir(&session).expect("a folder where the seat is kept");
    let opened = Instant::now();
    let mut first = window(&held, "unkept1");
    sees(&mut first, "far joined");

    fs::remove_dir(&session).expect("the folder goes");
    let kept = until("the join keeps the session once it can", || {
        fs::read_to_string(&session)
            .ok()
            .filter(|kept| kept.ends_with('\n'))
    });
    let after = opened.elapsed();
    assert_eq!(kept, "0e50 skiff 5e55\n", "the session of its hold");
    assert!(
        after >= Duration::from_millis(150),
        "written again no sooner than the wait after the window opened: {after:?}"
    );
}

// WT3NC4 counted, and Z3U3FS passed on (10 December 2026), joins left
// running on a room after these tests: 588 stood on one. A holder's
// program leads a session of its own with no terminal that is its
// own, so a holder killed outright hangs nobody up, and a join that
// waits for a window reads nothing that would tell it: it stood for
// ever, on a person's machine as here, for each holder killed while
// its window was closed. It ends once its own terminal has hung up,
// on Linux alone, as what tells it is: elsewhere it waits as before.
#[cfg(target_os = "linux")]
#[test]
fn a_join_waiting_for_a_window_ends_once_its_holder_is_killed() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    // The join itself is the hold's program, as a hold a node starts
    // for a session elsewhere has it: a shell that became the join
    // would have taken the terminal as its own on its way, and been
    // hung up with it.
    let words = kestrel_words(home.path());
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "killed1", &["--never-joined"], &words);
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches as it waits");
    let held = home.path().join("r/mycelium/harbour.held");
    let record = fs::read_to_string(held.join("killed1.json")).expect("the hold's record");
    let record: serde_json::Value = serde_json::from_str(&record).expect("a record");
    let join = record["pid"].as_u64().expect("the record says its program");
    let join = Swept(join.to_string());
    assert!(runs(&join.0), "the join runs while its holder does");

    // Killed, not asked to end: it ends nothing it started.
    holder.0.kill().expect("the holder is killed");
    holder.0.wait().expect("the holder has ended");
    until("the join ends, its holder killed", || {
        ended(&join.0).then_some(())
    });
}

// A holder killed outright while a window is open hangs up the
// terminal its program reads and signals nobody, where that program
// took no terminal as its own: the join there went on waiting for
// the SSH it had started, which ends for no terminal's hang-up, so
// both stood for ever and the far seat stayed joined (the measure
// of 10 December 2026: on Joel's home a shell on the join's way had
// taken the terminal, and the kernel hung both up; here, as where
// the join is the hold's program itself, nothing did). The join
// ends once its own terminal has hung up, ending what it started,
// on Linux alone, as what tells it is.
#[cfg(target_os = "linux")]
#[test]
fn a_join_with_a_window_open_ends_once_its_holder_is_killed() {
    let home = short_home();
    ssh_that_outlasts_its_terminal(home.path());
    let _node = node_saying(&home.path().join("node.sock"));
    let words = kestrel_words(home.path());
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "killed2", &[], &words);
    let held = home.path().join("r/mycelium/harbour.held");
    let mut first = window(&held, "killed2");
    sees(&mut first, "far joined");
    let join = program_of(&held, "killed2");
    let below = Swept(until("what the SSH started says its process", || {
        let said = fs::read_to_string(home.path().join("below")).ok()?;
        said.ends_with('\n').then(|| said.trim().to_owned())
    }));
    assert!(runs(&join.0), "the join runs while its holder does");
    assert!(runs(&below.0), "what its SSH started runs too");

    // Killed, not asked to end: it ends nothing it started.
    holder.0.kill().expect("the holder is killed");
    holder.0.wait().expect("the holder has ended");
    until("the join ends, its holder killed", || {
        ended(&join.0).then_some(())
    });
    until("what the join's SSH started ends with it", || {
        ended(&below.0).then_some(())
    });
}

// The same holder killed once its join's first try has dropped, as
// the way to the far machine does: the join tried again for as long
// as its node listed the session, each try an SSH started on a
// terminal nobody reads. It ends with no other try, on Linux alone,
// wherever the kill finds it: as its SSH ends, as it asks its node,
// or as it waits to try again.
#[cfg(target_os = "linux")]
#[test]
fn a_join_whose_try_dropped_ends_once_its_holder_is_killed_and_tries_no_more() {
    let home = short_home();
    ssh_that_drops(home.path());
    let _node = node_saying(&home.path().join("node.sock"));
    // Its first wait is longer than the test's patience, so a join
    // that ends here did not end by trying again.
    let mut words = kestrel_words(home.path());
    let given = words.iter().position(|word| word == "--first-wait");
    let wait = given.and_then(|given| words.get_mut(given + 1));
    "300000".clone_into(wait.expect("the words give a first wait"));
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut holder = holder_of(home.path(), "killed3", &[], &words);
    let held = home.path().join("r/mycelium/harbour.held");
    let _first = window(&held, "killed3");
    let asked = home.path().join("asked");
    until("the join's first try drops", || {
        (lines_of(&asked, "run") == 1).then_some(())
    });
    let join = program_of(&held, "killed3");
    assert!(runs(&join.0), "the join runs while its holder does");

    holder.0.kill().expect("the holder is killed");
    holder.0.wait().expect("the holder has ended");
    until("the join ends, its holder killed", || {
        ended(&join.0).then_some(())
    });
    assert_eq!(lines_of(&asked, "run"), 1, "it tried no more");
}

// Our council 000126: where an older session's seat was still kept
// beside the hold, a newer one seen as its seat could not be written
// was written no more, any seat kept being taken for the one in
// hand; the join started next then followed the older session. Here
// a seat of another id stands as the window opens, and a folder
// stands at the name a seat is written under first, so the keep made
// then fails with the older seat left whole. The folder goes, and
// the seat comes to say the session the join saw.
#[test]
fn a_join_writes_the_session_it_saw_again_over_an_older_listing_once_it_can() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let _holder = holder_told(
        home.path(),
        "older1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let watched = node.watching.recv_timeout(PATIENCE);
    assert!(watched.is_ok(), "never: the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let session = held.join("older1.seat");
    fs::write(&session, "0e4f skiff 5e55\n").expect("an older seat is kept");
    let writing = held.join(".older1.seat");
    fs::create_dir(&writing).expect("a folder where a seat is written first");
    let mut first = window(&held, "older1");
    sees(&mut first, "far joined");
    assert_eq!(
        fs::read_to_string(&session).ok().as_deref(),
        Some("0e4f skiff 5e55\n"),
        "the keep made as the window opened failed, the older seat left whole"
    );

    fs::remove_dir(&writing).expect("the folder goes");
    until(
        "the join writes the session it saw over the older seat",
        || {
            let kept = fs::read_to_string(&session).ok();
            (kept.as_deref() == Some("0e50 skiff 5e55\n")).then_some(())
        },
    );
}

// A node answers a watch and then lists its sessions, two writes
// with its own work between (KP0L6A's row of 10 December 2026), so
// a window can open on a join that has its node's answer and no
// listing yet. That join goes on knowing no session, and where an
// older session's seat was kept beside the hold it went by that
// one: the watch its try made heard the hold's session listed and
// kept it in hand alone, so the seat beside the hold named the
// older session while the window stayed, and a join started in this
// one's place followed that. Here the node answers each watch and
// no more, an older seat stands, and the listing comes in a write
// of its own once the window is open: the seat comes to say the
// session listed.
#[test]
fn a_window_opened_before_its_node_listed_keeps_the_session_listed_over_an_older_listing() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let all = std::mem::take(&mut *node.lists.lock().expect("no thread panicked"));
    let _holder = holder_told(
        home.path(),
        "apart1",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let session = held.join("apart1.seat");
    fs::write(&session, "0e4f skiff 5e55\n").expect("an older seat is kept");
    let mut first = window(&held, "apart1");
    sees(&mut first, "far joined");
    waits("the join, its window open, watches the node as its words run");
    assert_eq!(
        fs::read_to_string(&session).ok().as_deref(),
        Some("0e4f skiff 5e55\n"),
        "the older seat stands while the node has listed nothing"
    );

    node.says.send(all).expect("the node lists its sessions");
    until(
        "the join keeps the session its node listed over the older seat",
        || {
            let kept = fs::read_to_string(&session).ok();
            (kept.as_deref() == Some("0e50 skiff 5e55\n")).then_some(())
        },
    );
}

// A hold a carry leaves here is given the join as its program while
// the person's window is on it, so that join starts joined: it never
// waits and sees no session in its hold as one that waited does. It
// watches the node until the hold lists a session, and keeps that:
// the last listed there that hasn't ended, and none of another hold
// of that machine or of a hold of that id on another.
#[test]
fn a_join_started_with_a_window_on_its_hold_keeps_the_session_the_node_lists_there() {
    let home = short_home();
    ssh_that_stays(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let in_its_hold = |id: &str, state: &str| {
        let mut session = session_on("skiff", id, state, &[]);
        session["held"] = "5e55".into();
        session
    };
    let mut far = session_on("kestrel", "0e52", "idle", &[]);
    far["held"] = "5e55".into();
    let sessions = [
        in_its_hold("0e4e", "idle"),
        in_its_hold("0e50", "idle"),
        in_its_hold("0e4f", "ended"),
        session_on("skiff", "0e51", "idle", &[]),
        far,
    ];
    let all = serde_json::json!({"SessionsChanged": {"sessions": sessions}});
    *node.lists.lock().expect("no thread panicked") = all.to_string();
    let (held, _serving) = held_with(home.path(), "open1");
    record(&held, "open1", Some(1));

    let _join = join_of(home.path(), &held, "open1");
    // The SSH it starts reads no terminal here, so nothing but this
    // ends what that started.
    let _below = Swept(until("the SSH says what it started", || {
        fs::read_to_string(home.path().join("below"))
            .ok()
            .filter(|below| below.ends_with('\n'))
            .map(|below| below.trim().to_owned())
    }));

    let kept = until("the join keeps the session the node lists", || {
        fs::read_to_string(held.join("open1.seat"))
            .ok()
            .filter(|kept| kept.ends_with('\n'))
    });
    assert_eq!(
        kept, "0e50 skiff 5e55\n",
        "by its id, with the machine and the hold it was seen in"
    );
}

// What a join keeps beside its hold says nothing once the hold has
// ended, and would be read by whatever is held by that name after.
#[test]
fn a_hold_that_ends_takes_the_session_its_join_kept_with_it() {
    let home = short_home();
    ssh_that_names(home.path());
    let node = node_saying(&home.path().join("node.sock"));
    let mut holder = holder_told(
        home.path(),
        "ended3",
        &["--never-joined"],
        &join_words(home.path(), true),
    );
    let waits = |what: &str| {
        let waited = node.watching.recv_timeout(PATIENCE);
        assert!(waited.is_ok(), "never: {what}");
    };
    waits("the join watches the node");
    let held = home.path().join("r/mycelium/harbour.held");
    let kept = held.join("ended3.seat");
    let mut first = window(&held, "ended3");
    sees(&mut first, "far joined");
    until("the join keeps the session it saw", || {
        kept.exists().then_some(())
    });
    waits("the join, its window open, watches the node");
    drop(first);
    waits("the join started again watches the node");

    let mut over = session_on("skiff", "0e50", "ended", &[]);
    over["held"] = "5e55".into();
    let change = serde_json::json!({"SessionChanged": {"session": over}});
    node.says
        .send(change.to_string())
        .expect("the node says the session ended");

    until("the hold ends as its program does", || {
        holder.0.try_wait().ok().flatten()
    });
    assert!(!kept.exists(), "and what its join kept is gone with it");
}

/// A window read while other threads start and end children is read
/// to what it shows: a read that a signal's word interrupts is read
/// again ([`timed::read`]), not taken for the window's end. Children
/// are started here several at a stroke and waited for after, so
/// that some end while the thread that started them starts the
/// next, which is when their end's word wakes another thread; what
/// the window is to show is written only after many strokes, so the
/// read stands through them.
#[test]
fn a_window_read_that_a_signal_interrupts_is_read_again() {
    /// How many strokes of children the read stands through.
    const STROKES: usize = 15;
    let (mut window, mut far) = UnixStream::pair().expect("a window and its far end");
    let starts: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..STROKES {
                    let started: Vec<_> = (0..8)
                        .map(|_| Command::new("true").spawn().expect("true starts"))
                        .collect();
                    for mut child in started {
                        child.wait().expect("true ends");
                    }
                }
            })
        })
        .collect();
    let shows = std::thread::spawn(move || {
        for start in starts {
            start.join().expect("no thread panicked");
        }
        far.write_all(b"shown at last").expect("the far end writes");
        far
    });

    let all = sees(&mut window, "shown at last");
    assert_eq!(all, "shown at last", "all it showed, and once");
    let _far = shows.join().expect("no thread panicked");
}

/// A stand-in for a window whose reads end in turn as it was
/// scripted, each after `each`, and interrupted from then on,
/// keeping every wait it was set. As a socket does, it refuses a
/// wait of no time; and it fails the case at more reads than
/// [`Ends::MOST`], so a read that lost its bound goes red where it
/// would be made again for ever.
struct Ends {
    scripted: std::collections::VecDeque<Result<&'static [u8], std::io::ErrorKind>>,
    each: Duration,
    waits: Vec<Duration>,
    reads: usize,
}

impl Ends {
    /// The most reads a case makes of one: several times what any
    /// case here makes where its read keeps its bound.
    const MOST: usize = 64;

    /// One whose reads end as `ends` says, each after `each`.
    fn of(ends: &[Result<&'static [u8], std::io::ErrorKind>], each: Duration) -> Self {
        Self {
            scripted: ends.iter().copied().collect(),
            each,
            waits: Vec::new(),
            reads: 0,
        }
    }
}

impl Read for Ends {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.reads += 1;
        assert!(
            self.reads <= Self::MOST,
            "a read is made again within its wait, not {} times: it set {:?}",
            self.reads,
            self.waits
        );
        std::thread::sleep(self.each);
        let end = self.scripted.pop_front();
        let shown = end.unwrap_or(Err(std::io::ErrorKind::Interrupted))?;
        buffer[..shown.len()].copy_from_slice(shown);
        Ok(shown.len())
    }
}

impl timed::Timed for Ends {
    fn waits(&mut self, left: Duration) -> std::io::Result<()> {
        self.waits.push(left);
        if left.is_zero() {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Ok(())
    }
}

/// A read that was interrupted is made again for what is left of
/// its wait, and the window is left waiting as long as it was: made
/// again for the whole wait each time, a look's patience bounded
/// nothing where reads were interrupted (our council 000150). Each
/// wait is shorter than the one before by at least the time a read
/// took, which a wait begun anew at each interrupt, less the little
/// its setting takes, is not. It needs no signal, so it holds
/// wherever the case above shows nothing.
#[test]
fn a_read_interrupted_is_made_again_for_what_is_left_of_its_wait() {
    let within = Duration::from_secs(10);
    let each = Duration::from_millis(5);
    let interrupted = Err(std::io::ErrorKind::Interrupted);
    let ends = [interrupted, interrupted, Ok(&b"shown"[..])];
    let mut window = Ends::of(&ends, each);
    let mut buffer = [0u8; 16];

    let read = timed::read(&mut window, &mut buffer, within).expect("the third read's end");

    assert_eq!(&buffer[..read], b"shown", "what the third read showed");
    let [first, second, third, last] = window.waits[..] else {
        panic!("four waits are set: {:?}", window.waits)
    };
    assert_eq!(first, within, "the whole wait first");
    assert!(
        second <= within.saturating_sub(each) && third <= second.saturating_sub(each),
        "then what is left of it, less each read's time: {second:?}, {third:?}"
    );
    assert_eq!(last, within, "and the window is left waiting as it was");
}

/// A read that ends is answered as it ended, its wait set once:
/// with what it showed, with nothing as a window that closed, with
/// `WouldBlock` as a socket ends a patience that ran out, or by any
/// other error. Only an interrupted read is made again, so no real
/// end is hidden by it.
#[test]
fn a_read_that_ends_is_answered_as_it_ended() {
    let within = Duration::from_secs(10);
    let ends = [
        Ok(&b"shown"[..]),
        Ok(&b""[..]),
        Err(std::io::ErrorKind::WouldBlock),
        Err(std::io::ErrorKind::ConnectionReset),
    ];
    for end in ends {
        let mut window = Ends::of(&[end], Duration::ZERO);
        let mut buffer = [0u8; 16];

        let read = timed::read(&mut window, &mut buffer, within);

        let read = read.map_err(|error| error.kind());
        assert_eq!(read, end.map(<[u8]>::len), "as it ended");
        assert_eq!(window.waits, [within], "its wait set once");
    }
}

/// A read interrupted until its wait is over ends timed out, by the
/// read's own word and not a socket's, and no sooner than that wait.
/// It never sets a wait of no time, which the stand-in refuses as a
/// socket does; and one that lost its bound fails at the stand-in's
/// count of reads, where it would hang.
#[test]
fn a_read_interrupted_until_its_wait_is_over_ends_timed_out() {
    let within = Duration::from_millis(40);
    let mut window = Ends::of(&[], Duration::from_millis(5));
    let mut buffer = [0u8; 16];
    let began = Instant::now();

    let read = timed::read(&mut window, &mut buffer, within);

    let read = read.map_err(|error| error.kind());
    assert_eq!(read, Err(std::io::ErrorKind::TimedOut), "its wait is over");
    assert!(began.elapsed() >= within, "and no sooner than that");
    assert_eq!(window.waits.last(), Some(&within), "left waiting as it was");
    assert!(
        window.waits.iter().all(|wait| !wait.is_zero()),
        "no wait of no time is set: {:?}",
        window.waits
    );
}

/// A read of a socket that says nothing ends as the socket ends a
/// patience that ran out, having waited for it, and leaves the
/// socket waiting that long; what its far end says then is read.
/// The pins above read a stand-in, so only this one shows the wait
/// reaching a socket at all. The socket waits longer to begin with,
/// so a wait that never reached it ends the case red, not never.
#[test]
fn a_read_of_a_silent_socket_ends_once_its_patience_runs_out() {
    let (mut near, mut far) = UnixStream::pair().expect("a pair of sockets");
    let within = Duration::from_millis(100);
    near.set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a longer wait to begin with");
    let mut buffer = [0u8; 16];
    let began = Instant::now();

    let read = timed::read(&mut near, &mut buffer, within);

    let read = read.map_err(|error| error.kind());
    assert_eq!(read, Err(std::io::ErrorKind::WouldBlock), "by the socket");
    assert!(began.elapsed() >= within / 2, "having waited for it");
    let left = near.read_timeout().expect("the socket says its wait");
    assert_eq!(left, Some(within), "and left waiting that long");
    far.write_all(b"shown").expect("the far end writes");
    let read = timed::read(&mut near, &mut buffer, within).expect("the far end's words");
    assert_eq!(&buffer[..read], b"shown", "what the far end said");
}
