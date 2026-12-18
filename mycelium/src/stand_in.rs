//! Programs the tests stand in for, put in place whole.
//!
//! A test that writes a program and then runs it races every other test
//! thread: one that forks while the file is still open for writing hands
//! its child that descriptor, and until the child runs its own program,
//! running the written one fails with "Text file busy". So a child
//! process writes it, and no descriptor open for writing it ever lives in
//! the tests' own process.
//!
//! And processes the tests stand up for a holder or its program, which
//! never outlive the test that started them ([`Process`]).
//!
//! And a folder short enough for the sockets a test binds beneath it,
//! wherever the test is run ([`short_folder`]).
//!
//! And a socket bound where a test names it, however long the path
//! to it ([`bound`]).
//!
//! And a pipe laid in a file's place with a read of it made apart,
//! for the cases of each reader that must wait on none ([`piped`]).
//!
//! And what the script of a stand-in holder ends with, so it stands
//! as a holder does while its program runs ([`HOLDS`]).
//!
//! And how a stand-in holder keeps the words it was given to hold,
//! the command whole whether its starter said it among its
//! arguments or handed it ([`keeps`]).
//!
//! And a shared quest's ledger as another process of the machine
//! finds it on the disk and keeps it ([`ledgers`]).
//!
//! And a folder set to a mode, with why this system lets no case be
//! judged by it where it doesn't ([`folder_set_to`]).
//!
//! And a folder that says nothing in it was written for an hour, as
//! one long unmoved says ([`stood_an_hour`]).

use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// The most Linux lets `/proc/sys/kernel/pid_max` be: no process has a
/// pid at or past it.
const PID_MAX_LIMIT: i32 = 1 << 22;

/// A pid no process has, the `nth` past all the kernel gives, for a
/// process a test writes into a stand-in for `/proc`. A test's own
/// process stands in such a folder too, under its real pid, as the
/// kernel names it at a socket, and a build's sandbox numbers its
/// processes from one: a test that named a small pid of its own
/// choosing was run as that very process once, and what it wrote for
/// another was read as itself.
#[must_use]
pub const fn pid(nth: i32) -> i32 {
    PID_MAX_LIMIT + nth
}

/// Holds what writes a stand-in for `/proc` to the pids [`pid`] makes.
///
/// # Panics
///
/// When a process can have `pid`, so a test that names such a one fails
/// wherever it runs, and not only where it runs as that process.
pub fn no_process_has(pid: i32) {
    assert!(
        pid >= PID_MAX_LIMIT,
        "{pid} is a pid a process can have, and this test's own could be it: name it by \
         stand_in::pid"
    );
}

/// `pid` as a hold's record says its program, held to the pids
/// [`pid`] makes as [`no_process_has`] holds one.
pub fn stands_in(pid: u32) -> u32 {
    no_process_has(pid.cast_signed());
    pid
}

/// A process a test starts, in a process group of its own, which it and
/// every process it started are killed with as this drops, a failed
/// assert's unwinding included. One left running past a failed test kept
/// the output the build reads from open, so the build waited on it for as
/// long as it slept. It is waited on as it ends, as a holder's parent
/// waits on it, so it never lingers as a zombie that still seems to run.
pub struct Process(u32, Option<std::thread::JoinHandle<()>>);

impl Process {
    /// Starts `command` with nothing to read, in a group of its own.
    ///
    /// # Panics
    ///
    /// When it can't be started, since a test without it proves nothing.
    pub fn start(command: &mut Command) -> Self {
        let child = command
            .stdin(Stdio::null())
            .process_group(0)
            .spawn()
            .expect("the stand-in process starts");
        Self::of(child)
    }

    /// Takes on `child`, started in a process group of its own, to wait
    /// on and to kill with its group as this drops.
    pub fn of(mut child: std::process::Child) -> Self {
        let pid = child.id();
        let waited = std::thread::spawn(move || drop(child.wait()));
        Self(pid, Some(waited))
    }

    /// Kills it now, its group with it, and waits until it has been
    /// waited on: whatever asks after finds no process under its
    /// number, as of a holder killed where it stood.
    pub fn end(mut self) {
        self.kill();
        if let Some(waited) = self.1.take() {
            let _ = waited.join();
        }
    }

    /// Kills it and every process of its group.
    fn kill(&self) {
        let group = i32::try_from(self.0)
            .ok()
            .and_then(rustix::process::Pid::from_raw);
        if let Some(group) = group {
            // A group already gone, as a test that ended it leaves it, is
            // nothing to kill.
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
    }

    /// Its process id, which is its group's too.
    #[must_use]
    pub const fn pid(&self) -> u32 {
        self.0
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.kill();
    }
}

/// What the script of a stand-in holder ends with: it says it holds,
/// then stands for 30 seconds, well past any test, as a holder stands
/// while its program runs. One that left as it said so has its node
/// told its hold ended, at a moment no test chose, and a test that
/// reads what the node keeps of its starts then reads one line more
/// or less by how its threads ran.
pub const HOLDS: &str = "echo held\nexec sleep 30 >/dev/null 2>&1\n";

/// The lines of a stand-in holder's script that keep what it was
/// given to hold at `given`, a line each word, as a holder started
/// with its command whole is given them: its own words, less the
/// one that says its command is handed to it, and after `--` the
/// command whole, read from its standard input where it was handed
/// there ([`crate::hold::hands`]) and from its arguments where not.
/// So a case reads what its node asked a starter to hold, however
/// the starter gave it to the holder. They are laid beside the file
/// and moved there, so whoever finds it reads it whole.
pub fn keeps(given: &Path) -> String {
    KEEPS.replace("GIVEN", &given.display().to_string())
}

/// [`keeps`], for the file `GIVEN`.
const KEEPS: &str = r#"{
handed= past=
for word; do
  if [ -z "$past" ] && [ "$word" = --handed ]; then handed=1; continue; fi
  printf '%s\n' "$word"
  if [ -z "$past" ] && [ "$word" = -- ]; then
    past=1
    [ -z "$handed" ] || break
  fi
done
[ -z "$handed" ] || tr '\0' '\n'
} > 'GIVEN.laid'
mv 'GIVEN.laid' 'GIVEN'
"#;

/// Puts a program saying `text` at `path`, runnable, written by a child.
/// Its `chmod` is given no `--`, which a Mac's takes for a file's name;
/// `path` is a test's own, never one starting with a dash.
///
/// # Panics
///
/// When the child can't be started or doesn't put it in place, since a
/// test without its stand-in proves nothing.
pub fn program(path: &Path, text: &str) {
    let mut child = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("a shell puts the stand-in in place");
    child
        .stdin
        .take()
        .expect("the shell's input")
        .write_all(text.as_bytes())
        .unwrap_or_else(|error| {
            panic!("the stand-in {} is told the shell: {error}", path.display())
        });
    let put = child.wait().expect("the shell ends");
    assert!(put.success(), "the stand-in {} is in place", path.display());
}

/// What names, to a run of the test program, the socket it listens at
/// as a holder would ([`listens`]).
const LISTENS_AT: &str = "MYCELIUM_TEST_LISTENS_AT";

/// A holder the kernel names at `socket`: this test program run again
/// as the test `test` alone, named as `module_path!` and its own name
/// say it, which listens there rather than test anything
/// ([`listening`]), once it says it does. One that is `deaf` is told
/// to end in vain, as the shell that started it had it be. A listener
/// bound in a test's own process would have the kernel name the tests
/// themselves.
///
/// # Panics
///
/// When it can't be started or never says it listens, since a test
/// without it proves nothing.
pub fn listens(socket: &Path, test: &str, deaf: bool) -> Process {
    use std::io::BufRead as _;
    let this = std::env::current_exe().expect("this test program");
    let (_, test) = test.split_once("::").expect("a test in a crate");
    let started = if deaf {
        r#"trap "" TERM; exec "$@""#
    } else {
        r#"exec "$@""#
    };
    let mut child = Command::new("sh")
        .args(["-c", started, "sh"])
        .arg(this)
        .args([test, "--exact"])
        .env(LISTENS_AT, socket)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("the holder's stand-in starts");
    let output = child.stdout.take().expect("its output");
    let running = Process::of(child);
    // The test harness says what it runs before the stand-in speaks.
    let ready = std::io::BufReader::new(output)
        .lines()
        .map_while(Result::ok)
        .any(|said| said.trim() == "ready");
    assert!(ready, "the holder's stand-in listens");
    running
}

/// Whether this run of the test program is a holder's stand-in
/// ([`listens`]): it then listens at the socket it was named, says so
/// past the harness, and stays until it is ended, or an hour. A test
/// that stands one in asks this first and ends where it says so.
///
/// # Panics
///
/// When it can't listen or say so, which fails the test that waits on
/// it.
pub fn listening() -> bool {
    use std::io::Write as _;
    let Some(at) = std::env::var_os(LISTENS_AT) else {
        return false;
    };
    let _answers = std::os::unix::net::UnixListener::bind(at).expect("its socket answers");
    std::io::stdout()
        .write_all(b"ready\n")
        .expect("it says it listens");
    std::thread::sleep(std::time::Duration::from_secs(3600));
    true
}

/// `running`, told of no hold it runs in. The words that cut a
/// start's tree ask the `mycelium` on their path to mark the hold
/// they run in, and heed that mark ([`crate::node`]'s cut): a test of
/// them run within a hold, as a session's own `cargo test` is, would
/// have that hold marked as begun with no tree, or read its mark as
/// the test's. So each test that runs them runs them through this.
pub fn in_no_hold(running: &mut Command) -> &mut Command {
    running
        .env_remove("MYCELIUM_STOOD")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_PARKED")
}

/// A temporary folder for a test that binds sockets beneath it, in
/// folders of its own naming: within the temporary folder this
/// process was given where that leaves a socket's path room, and
/// within `/tmp` otherwise, as tests/joined.rs makes its home. A
/// socket's path is 107 bytes at most, 103 on a Mac, and a build's
/// shell or a session's lane gives a temporary folder of sixty and
/// more: a test that bound one wherever it was given passed or failed
/// by where it was run, as four did (12 December 2026).
///
/// # Panics
///
/// When no folder can be made there.
#[must_use]
pub fn short_folder() -> tempfile::TempDir {
    const ROOMY: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= ROOMY)
        .unwrap_or_else(|| "/tmp".into());
    tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no temporary folder in {}: {error}", within.display()))
}

/// Binds a socket at `at` for a test that stands in for whoever
/// listens there, however long the path: as any socket is bound
/// where the path is one a socket's may be, and else through a link
/// of a short name to its folder, so the socket lies at `at` all the
/// same. A socket's path is 107 bytes at most, 103 on a Mac, and the
/// whole path of the temporary folder a run is given may alone be
/// longer; a link is followed on both, where a path through a
/// process's open files is Linux's alone. Whoever looks for the file
/// finds it at `at`. Nothing connects by a path that long, the code
/// a test asks no more than the test, so a case whose socket must be
/// reached makes its folder short instead ([`short_folder`]).
///
/// # Panics
///
/// When `at` names no file in a folder that is there, or no socket
/// can be bound at it.
#[must_use]
pub fn bound(at: &Path) -> std::os::unix::net::UnixListener {
    use std::os::unix::net::UnixListener;
    let refused = match UnixListener::bind(at) {
        Ok(bound) => return bound,
        Err(refused) => refused,
    };
    // A path past a socket's is refused so, before the system is
    // asked; any other refusal a link would meet too.
    assert_eq!(
        refused.kind(),
        std::io::ErrorKind::InvalidInput,
        "no socket is bound at {}: {refused}",
        at.display()
    );
    let (Some(folder), Some(name)) = (at.parent(), at.file_name()) else {
        panic!("{} names no file in a folder", at.display());
    };
    // A link names what it leads to from where the link lies, so it
    // is given the folder's whole path.
    let folder = std::fs::canonicalize(folder).expect("the socket's folder is there");
    let short = short_folder();
    let link = short.path().join("to");
    std::os::unix::fs::symlink(folder, &link).expect("a short link to the socket's folder");
    let through = link.join(name);
    let bound = UnixListener::bind(&through);
    // The link goes before the folder it lies in, so nothing that
    // takes that folder away is asked to pass through it.
    std::fs::remove_file(&link).expect("the short link is taken away");
    bound.unwrap_or_else(|error| {
        panic!(
            "no socket is bound at {} through {}: {error}",
            at.display(),
            through.display()
        )
    })
}

/// Has `folder` and every file in it say it was last written an hour
/// ago, the folder last since each file's time laid moves its own:
/// what a folder nothing came to, went from or was written in for an
/// hour says. A case that needs a folder long unmoved would else
/// wait out the clock; the time is each file's own word, which
/// whoever reads the folder goes by.
///
/// # Panics
///
/// When the folder can't be listed, or a file in it or the folder
/// itself can't be opened and given a time.
pub fn stood_an_hour(folder: &Path) {
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let written = |path: &Path| {
        let file = std::fs::File::open(path).expect("it opens");
        file.set_modified(hour_ago).expect("its time is set");
    };
    for entry in std::fs::read_dir(folder).expect("the folder lists") {
        written(&entry.expect("an entry of it").path());
    }
    written(folder);
}

/// Says, in `fds`, a stand-in for a process's `fd` folder, that the
/// process holds `file` open as its descriptor `nth`: a link to the
/// file's real path, which is how the kernel names each open file. A
/// stand-in that named a file through a link in the way would say what
/// no kernel does, and a reader of the name alone would rightly miss
/// it.
///
/// # Panics
///
/// When the file isn't there or the link can't be laid.
pub fn holds_open(fds: &Path, nth: &str, file: &Path) {
    std::fs::create_dir_all(fds).expect("its folder of open files is made");
    let real = std::fs::canonicalize(file).expect("the file's real path");
    std::os::unix::fs::symlink(real, fds.join(nth)).expect("it is held open");
}

/// Says, in `process`, a stand-in for a process's folder, that the
/// process holds `file` open as its descriptor `nth` and locked whole
/// through that opening, as `flock` locks one: the link [`holds_open`]
/// lays, in place of any that stood there, and the kernel's word of
/// the opening, which names the lock by the file's number.
///
/// # Panics
///
/// When the file isn't there or either can't be laid.
pub fn holds_locked(process: &Path, nth: &str, file: &Path) {
    use std::os::unix::fs::MetadataExt;
    let (fds, said) = (process.join("fd"), process.join("fdinfo"));
    let _ = std::fs::remove_file(fds.join(nth));
    holds_open(&fds, nth, file);
    let numbered = std::fs::metadata(file).expect("the file is read").ino();
    std::fs::create_dir_all(&said).expect("its folder of openings is made");
    let lock = format!(
        "pos:\t0\nflags:\t0100001\nmnt_id:\t29\nino:\t{numbered}\n\
         lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:{numbered} 0 EOF\n"
    );
    std::fs::write(said.join(nth), lock).expect("its lock is written");
}

/// Sets the folder at `path` to `mode`, and reads it back.
///
/// # Errors
///
/// Where `mode` holds the bit that passes a folder's group on and
/// this system refuses it, as a build's sandbox does, or takes the
/// call and keeps none, as a build's folder on a Mac does: why no
/// case is judged by that folder, for the case to say.
///
/// # Panics
///
/// Where the mode can't be set or read back for another cause, and
/// where the folder stands at another mode than was set.
pub fn folder_set_to(path: &Path, mode: u32) -> Result<(), &'static str> {
    use std::os::unix::fs::PermissionsExt;
    let passes_on = mode & 0o2000 != 0;
    let set = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    let refused = |error: &std::io::Error| error.kind() == std::io::ErrorKind::PermissionDenied;
    if passes_on && set.as_ref().is_err_and(refused) {
        return Err("this system refuses the setgid bit on a folder");
    }
    set.expect("the folder's mode set");
    let stands = std::fs::metadata(path).expect("the folder read");
    let stands = stands.permissions().mode() & 0o7777;
    if passes_on && stands == mode & !0o2000 {
        return Err("this system keeps no setgid bit on a folder");
    }
    assert_eq!(
        stands, mode,
        "the control: the folder stands at the mode set"
    );
    Ok(())
}

/// A pipe laid in a file's place and a read of it made apart, for the
/// cases of each reader that must wait on none.
pub mod piped {
    use std::path::Path;
    use std::process::Command;
    use std::sync::mpsc;
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use rustix::fs::{Mode, OFlags};

    /// Longer than reading a small file takes, so a case fails rather
    /// than hangs.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Lays a pipe at `file`, by the program that makes one on every
    /// system these cases run on.
    ///
    /// # Panics
    ///
    /// When that program can't be run or makes no pipe there.
    pub fn lay(file: &Path) {
        let made = Command::new("mkfifo")
            .arg(file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
    }

    /// What `read` gives of the pipe at `file`, read on a thread of
    /// its own, or nothing where it waited on the pipe past
    /// [`PATIENCE`]. A reader that did wait is let go before this
    /// returns, so its case fails and leaves no thread behind. One
    /// that answered in time is only joined: the pipe is opened by
    /// nothing but that reader.
    ///
    /// # Panics
    ///
    /// When the reader panics, or one that waited reads on past
    /// [`PATIENCE`] again though it was let go.
    pub fn read_apart<T: Send + 'static>(
        file: &Path,
        read: impl FnOnce(&Path) -> T + Send + 'static,
    ) -> Option<T> {
        let (says, heard) = mpsc::channel();
        let reading = std::thread::spawn({
            let file = file.to_owned();
            move || says.send(read(&file)).expect("its case listens")
        });
        let came = heard.recv_timeout(PATIENCE).ok();
        if came.is_none() {
            let_go(file, &reading);
        }
        reading.join().expect("the reader ends");
        came
    }

    /// Lets go a reader that waits on the pipe at `file`: both of the
    /// pipe's ends are opened at once, which waits on nobody, and
    /// closed, again until the reader has ended.
    fn let_go(file: &Path, reading: &JoinHandle<()>) {
        let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let until = Instant::now() + PATIENCE;
        while !reading.is_finished() {
            assert!(Instant::now() < until, "a reader let go reads on");
            let ends = rustix::fs::open(file, both, Mode::empty());
            drop(ends.expect("both of the pipe's ends open"));
            std::thread::yield_now();
        }
    }
}

/// A shared quest's ledger as another process of the machine finds it
/// and keeps it. A process keeps each ledger it read by the path it
/// lies at, so one read from a copy of its files in a folder of their
/// own is read as a process that never read it reads it: from the
/// disk alone, whatever files a ledger stands in.
pub mod ledgers {
    use std::fs;
    use std::path::Path;

    use crate::share::ledger::{Ledger, Ledgers};

    /// A folder of state holding a copy of each file the ledgers under
    /// `state` stand in, and each link there as a link to the same.
    pub fn copied(state: &Path) -> tempfile::TempDir {
        let other = tempfile::tempdir().expect("a temporary folder");
        let shared = other.path().join("shared");
        fs::create_dir_all(&shared).expect("its folder made");
        for entry in fs::read_dir(state.join("shared")).expect("the ledgers listed") {
            let entry = entry.expect("an entry of the folder");
            let copy = shared.join(entry.file_name());
            match fs::read_link(entry.path()) {
                Ok(to) => std::os::unix::fs::symlink(to, copy).expect("linked"),
                Err(_) => {
                    fs::copy(entry.path(), copy).expect("copied");
                }
            }
        }
        other
    }

    /// `quest`'s ledger as the disk under `state` holds it, read past
    /// all this process keeps of it, its journey with it: the copy it
    /// is read from goes as this returns, and a journey left in that
    /// copy's file with it.
    pub fn on_disk(state: &Path, quest: &str) -> Ledger {
        let other = copied(state);
        let read = Ledgers::in_state(other.path()).look(quest);
        let mut ledger = Ledger::clone(&read.expect("read from the disk"));
        let journey = ledger.journey.read().expect("its journey read");
        ledger.journey = journey.map(str::to_owned).into();
        ledger
    }

    /// Has another process hold `quest`'s ledger under `state`, have
    /// `change` change it, and keep it: each file the ledger stands
    /// in is then as that process left it, one it wrote put in place
    /// whole and one it took away gone.
    pub fn kept_by_another(state: &Path, quest: &str, change: impl FnOnce(&mut Ledger)) {
        let other = copied(state);
        let held = Ledgers::in_state(other.path()).hold(quest);
        let mut held = held.expect("held by another");
        change(&mut held.ledger);
        held.keep().expect("kept by another");
        drop(held);
        let json = format!("{quest}.json");
        let since = format!("{quest}.since");
        for name in [json.as_str(), since.as_str(), "ledgers.since"] {
            let ours = state.join("shared").join(name);
            let theirs = other.path().join("shared").join(name);
            if let Ok(to) = fs::read_link(&theirs) {
                if fs::read_link(&ours).ok().as_ref() != Some(&to) {
                    let _ = fs::remove_file(&ours);
                    std::os::unix::fs::symlink(to, &ours).expect("linked by another");
                }
                continue;
            }
            match fs::read(theirs) {
                Ok(text) if fs::read(&ours).ok().as_ref() != Some(&text) => {
                    let staged = ours.with_extension("another");
                    fs::write(&staged, text).expect("written by another");
                    fs::rename(staged, &ours).expect("put in its place");
                }
                Ok(_) => {}
                Err(_) => {
                    let _ = fs::remove_file(&ours);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_test_failing_while_its_process_runs_leaves_nothing_holding_its_output() {
        let (mut read, write) = std::io::pipe().expect("a pipe");
        let failed = std::panic::catch_unwind(move || {
            let _sleeping = Process::start(
                Command::new("sh")
                    .args(["-c", "sleep 1000 & wait"])
                    .stdout(write),
            );
            panic!("a test fails while its process runs");
        });
        assert!(failed.is_err(), "the test failed");
        let (closed, ends) = mpsc::channel();
        std::thread::spawn(move || {
            let mut rest = Vec::new();
            let _ = closed.send(read.read_to_end(&mut rest).is_ok());
        });
        assert_eq!(
            ends.recv_timeout(Duration::from_secs(5)),
            Ok(true),
            "the output the build reads from closes within 5 s, its holders all killed"
        );
    }

    // A session's own run of the tests is within a hold: its
    // environment names that hold's node and marks, which the words
    // that cut a tree would ask and heed as the test's own.
    #[test]
    fn a_test_runs_the_cuts_words_told_of_no_hold_it_runs_in() {
        let mut running = Command::new("true");
        running
            .env("MYCELIUM_STOOD", "1")
            .env("MYCELIUM_WORKER_SOCKET", "/run/held/worker.sock")
            .env("MYCELIUM_PARKED", "/run/held/h-1.parked");
        let told: Vec<_> = in_no_hold(&mut running)
            .get_envs()
            .map(|(name, said)| (name.to_string_lossy().into_owned(), said.is_some()))
            .collect();
        assert_eq!(
            told,
            [
                ("MYCELIUM_PARKED".to_owned(), false),
                ("MYCELIUM_STOOD".to_owned(), false),
                ("MYCELIUM_WORKER_SOCKET".to_owned(), false),
            ],
            "each is taken from what the words are told, said by this test or its runner"
        );
    }
}
