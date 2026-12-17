//! A machine that builds for itself runs `there --changed` and `there
//! --run` here: it evaluates and builds what it would have sent, or runs
//! the command, in a checkout of the commit apart from the tree, as a
//! lent builder's shell does, and the pass is kept as one sent is.
//!
//! A machine in the cloud has cores and memory of its own and nobody
//! sitting at it, so nothing it runs has to leave it. Until 4 December
//! one's gate went nowhere: with no builder lent it, `there --changed`
//! ended 75, and changed-checks ran only with `--here`, which keeps no
//! pass, so `merge-net ready` let none of its changes merge until the
//! machine that lends had run the same gate again.
//!
//! The machine says so itself, with a file, since a machine someone sits
//! at with its lender stopped looks the same from here: on 8 November an
//! evaluation left to run where it was asked built for three hours beside
//! the person's work.
//!
//! What the file grants is the whole of it. The shell runs as whoever
//! asked, with what that account reaches, where a lent builder trusts no
//! account; and on a machine with no keeper (`keep.rs`) that account
//! writes the record of what passed too. So the file outranks
//! `--lent-only`, which exists to keep a commit off a machine that holds
//! a person's things: a machine with the file is the builder, and the
//! file belongs only on one whose every session is trusted with its
//! account. It's read from an absolute folder alone, so no tree can hold
//! one that says so for the machine.
//!
//! Three things a lent builder's shell had are made here: none of the
//! variables that point git at a repository, which a caller run from a
//! hook carries; a folder of the run's own for its checkout, since the
//! sessions of one machine share `/tmp` and each may count its processes
//! from 1; and output read as bytes. A fourth is its caller's to take: a
//! turn at evaluating, of the machine's four (`turns.rs`), which the
//! run gives back once it says it has evaluated (`turns/back.rs`).
//!
//! A lent builder's sshd ended the shell's session when the link went,
//! and its sweep took the checkout. Here a process of the run's own
//! does both, its ender (`ends_with`): a run killed, as a harness's
//! deadline or a closing session kills one, can end nothing itself, and
//! nothing sweeps a folder whose name never recurs. The shell runs in a
//! process group of its own, which the ender ends once this process is
//! gone without having said the shell was done, and then it takes the
//! folder away. It's told over a pipe that only this process holds the
//! writing end of, so however this process ends, the ender reads it.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use terminal_kit::Failure;

use super::turns::back::{self, Back};
use crate::ended::usage;
use crate::there::{self, Sending};

/// The file under XDG's config folder whose being there says this
/// machine builds for itself.
pub const NAMED: &str = "nix-offload/builds-itself";

/// The shell that runs what a builder's would have been sent.
const SHELL: &str = "sh";

/// The variable naming the folder a checkout is made under, where that
/// isn't `/tmp` (`changed::UNDER`).
pub const CHECKOUTS: &str = "NIX_OFFLOAD_CHECKOUTS";

/// The variables that point git at a repository other than the one its
/// folder is in, as `git rev-parse --local-env-vars` lists them. A lent
/// builder's shell had none; a caller that git ran, a hook or an alias,
/// carries them, and the checkout's git would then read and write the
/// caller's repository rather than its own.
pub const GITS: [&str; 15] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_CONFIG",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_PARAMETERS",
    "GIT_DIR",
    "GIT_GRAFT_FILE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
    "GIT_WORK_TREE",
];

/// Whether this machine builds for itself, as XDG's config folder,
/// `config`, says. A folder that isn't absolute says nothing: with no
/// home it's read from wherever the run stands, which is a tree a commit
/// can put the file in.
pub fn builds_itself(config: &Path) -> bool {
    config.is_absolute() && config.join(NAMED).exists()
}

/// Where a run this machine has no room for goes instead, as the first
/// line of the machine's own file under `config` says, or nothing where
/// it says none: the machine's to name, since no code knows which others
/// build for themselves. Its words are said to a person, so they're cut
/// to a line of what prints.
pub fn elsewhere(config: &Path) -> Option<String> {
    // No file read is no word of where, and the caller says the words a
    // machine that names none is given.
    let words = fs::read_to_string(config.join(NAMED)).ok()?;
    let line: String = words
        .lines()
        .next()?
        .trim()
        .chars()
        .filter(|letter| !letter.is_control())
        .take(200)
        .collect();
    (!line.is_empty()).then_some(line)
}

/// The word that runs a run's ender: `nix-offload ends-with FOLDER HOW`.
pub const ENDS_WITH: &str = "ends-with";

/// What each folder of a run's own is named by, before its numbers.
const APART: &str = "nix-offload-here-";

/// How the folder of a run that ended unsaid is taken away.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Gone {
    /// At once: what `--changed` started is ended with its shell.
    Now,
    /// Once it holds no file: a `--run`'s command runs in a session of
    /// its own, in a checkout there, until its watch sees nothing follow
    /// it (`command.rs`), and takes its checkout away itself.
    Hollow,
}

impl Gone {
    /// The word the ender is given for it.
    const fn word(self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::Hollow => "hollow",
        }
    }
}

/// How long the ender gives what a run started to end on TERM before
/// it's killed.
const ENDING: Duration = Duration::from_secs(10);

/// How long the ender waits for a `--run`'s command to take its checkout
/// away before taking the folder regardless: past the 120 s its watch
/// waits unfollowed, and the 10 s it gives the command to end.
const HOLLOWING: Duration = Duration::from_secs(300);

/// A folder of one run's own, under the temporary folder, for the
/// checkout its shell makes, gone when this is dropped unless it's
/// `left` to the run's ender.
struct Apart {
    folder: PathBuf,
    left: bool,
}

impl Apart {
    /// Made for this account alone, and never one that's there already:
    /// a process in another session of this machine may have this one's
    /// number. A temporary folder that isn't absolute would put it in
    /// the caller's working folder, where the shell's own tidying, run
    /// from inside the checkout, finds nothing, so it falls to `/tmp`,
    /// as the shell's does.
    fn new() -> io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos());
        let under = Some(std::env::temp_dir())
            .filter(|under| under.is_absolute())
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        Self::at(under.join(format!("nix-offload-here-{}-{nanos}", std::process::id())))
    }

    /// `folder` made, closed to every other account, and refused where
    /// something is there already.
    fn at(folder: PathBuf) -> io::Result<Self> {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(|error| {
                at(
                    &format!("the folder for its checkout, {}", folder.display()),
                    &error,
                )
            })?;
        Ok(Self {
            folder,
            left: false,
        })
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        if !self.left {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }
}

/// `error` with the step it came at ahead of it. A run here that can't
/// start ends as one nothing took, which its callers ask again, so a
/// cause that isn't passing (a temporary folder gone or full, no shell)
/// loops with one line as the only clue: the line names the step and
/// its path.
fn at(step: &str, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{step}: {error}"))
}

/// A run's ender, started before its shell: this program again, reading
/// a pipe only this process writes to.
struct Ender {
    ender: Child,
    told: ChildStdin,
}

impl Ender {
    /// Started to take `folder` away as `gone` says. It's in a process
    /// group of its own, so a signal sent to this run's group, as a
    /// terminal's interrupt is, leaves it to do its work.
    fn new(folder: &Path, gone: Gone) -> io::Result<Self> {
        let mut ender = Command::new(std::env::current_exe()?)
            .arg(ENDS_WITH)
            .arg(folder)
            .arg(gone.word())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        let told = ender
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("the run's ender takes no word"))?;
        Ok(Self { ender, told })
    }

    /// Tells it the shell's number, whose process group it ends.
    fn watches(&mut self, shell: u32) -> io::Result<()> {
        writeln!(self.told, "{shell}")
    }

    /// Tells it the shell is done, so it ends nothing and leaves the
    /// folder to this process, and waits for it to go.
    fn done(mut self) {
        let _ = writeln!(self.told, "{DONE}");
        drop(self.told);
        let _ = self.ender.wait();
    }
}

/// What the ender is told once the shell is done.
const DONE: &str = "done";

/// Whether `folder` is one a run here made for itself, as its name and
/// being absolute say: the ender removes nothing else, whoever runs it.
fn ours(folder: &Path) -> bool {
    folder.is_absolute()
        && folder
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(APART))
}

/// Whether `folder` holds no file, only folders that hold none, or isn't
/// there: what a `--run`'s command leaves of it once its checkout is
/// taken away.
fn hollow(folder: &Path) -> bool {
    let Ok(within) = fs::read_dir(folder) else {
        return !folder.exists();
    };
    within.flatten().all(|entry| {
        entry
            .file_type()
            .is_ok_and(|kind| kind.is_dir() && hollow(&entry.path()))
    })
}

/// Whether the process group `group` still holds a process.
fn stands(group: i32) -> bool {
    // SAFETY: signal 0 only asks whether the group can be signalled.
    unsafe { libc::killpg(group, 0) == 0 }
}

/// Waits, up to `longest`, a `step` at a time, until `done` says so.
fn waits(longest: Duration, step: Duration, done: impl Fn() -> bool) {
    let until = Instant::now() + longest;
    while !done() && Instant::now() < until {
        std::thread::sleep(step);
    }
}

/// Ends the process group `group`, a run's shell and what it started:
/// TERM, then KILL for what's still there once `ending` has passed.
fn ends(group: i32, ending: Duration) {
    // SAFETY: killpg signals a group and touches nothing here.
    unsafe { libc::killpg(group, libc::SIGTERM) };
    waits(ending, Duration::from_millis(100), || !stands(group));
    if stands(group) {
        // SAFETY: as above.
        unsafe { libc::killpg(group, libc::SIGKILL) };
    }
}

/// `nix-offload ends-with FOLDER HOW`: a run's ender, which that run
/// starts and nobody calls. It reads the shell's number, then waits for
/// its input to end. Told `done` first, the run saw its shell out and it
/// does nothing. Otherwise the run is gone, killed or ended by a signal,
/// so it ends the shell's process group and takes `FOLDER` away: at
/// once for `now`, and for `hollow` once the folder holds no file or
/// `HOLLOWING` has passed. It ignores the signals a session's end sends,
/// since that end is what it's for.
///
/// # Errors
///
/// When it isn't given a folder a run here made and how it's taken away,
/// or is given an option, of which it has none: its run then reads a
/// closed pipe and says so, rather than going on with no ender.
pub fn ends_with(arguments: &[String]) -> Result<(), Failure> {
    if let Some(option) = arguments.iter().find(|word| word.starts_with('-')) {
        return Err(usage(format!(
            "ends-with takes no option, and {option} is one"
        )));
    }
    let [folder, how] = arguments else {
        return Err(usage(
            "ends-with takes a run's folder and how it's taken away",
        ));
    };
    if ![Gone::Now.word(), Gone::Hollow.word()].contains(&how.as_str()) {
        return Err(usage(format!(
            "ends-with takes a folder away {} or {}, not {how}",
            Gone::Now.word(),
            Gone::Hollow.word()
        )));
    }
    let folder = Path::new(folder);
    if !ours(folder) {
        return Err(usage(format!(
            "ends-with takes away only a folder a run here made, named by its whole path, and \
             {} isn't one",
            folder.display()
        )));
    }
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGPIPE] {
        // SAFETY: ignoring a signal has no preconditions.
        unsafe { libc::signal(signal, libc::SIG_IGN) };
    }
    let mut told = io::stdin().lock().lines().map_while(Result::ok);
    let shell = told
        .next()
        .and_then(|number| number.trim().parse::<i32>().ok())
        .filter(|number| *number > 1);
    if told.next().is_some_and(|word| word.trim() == DONE) {
        return Ok(());
    }
    if let Some(shell) = shell {
        ends(shell, ENDING);
    }
    if how == Gone::Hollow.word() {
        waits(HOLLOWING, Duration::from_secs(1), || hollow(folder));
    }
    let _ = fs::remove_dir_all(folder);
    Ok(())
}

/// A run's shell, not yet started, with the folder its checkout goes
/// under and the ender that sees to both.
struct Shell {
    command: Command,
    apart: Apart,
    ender: Ender,
}

/// A run's shell, started.
struct Running {
    shell: Child,
    apart: Apart,
    ender: Ender,
}

impl Shell {
    /// Starts it, and tells its ender which it is.
    fn started(mut self) -> io::Result<Running> {
        let shell = self
            .command
            .spawn()
            .map_err(|error| at(&format!("its shell, {SHELL}"), &error))?;
        let mut ender = self.ender;
        // An ender that can't be told ends nothing, so the run doesn't go
        // on without one: the shell is ended here, while this can.
        if let Err(error) = ender.watches(shell.id()) {
            ends(shell.id().cast_signed(), Duration::ZERO);
            return Err(error);
        }
        Ok(Running {
            shell,
            apart: self.apart,
            ender,
        })
    }
}

impl Running {
    /// Waits for the shell and gives its status. One that ended itself is
    /// done, and its folder goes here; one a signal ended is left to the
    /// ender, with what it started and its folder, as a run killed is,
    /// and is a run that couldn't be made, as one that never started is:
    /// it vouches for nothing it ran, and a status of 1 is what checks
    /// that failed end with, which the merge train reads as a gate that
    /// ran whole and drops its riders for. Only the shell's own end by a
    /// signal is told apart so: a signal ending what it ran comes back as
    /// a status, 128 and the signal's number from the shell or whatever
    /// the program between made of it, which a check a test killed ends
    /// with too, so it still reads as a failure.
    fn ended(mut self) -> io::Result<i32> {
        let ended = self.shell.wait()?;
        let Some(status) = ended.code() else {
            self.apart.left = true;
            let signal = ended.signal().map_or_else(
                || "a signal".to_owned(),
                |signal| format!("signal {signal}"),
            );
            return Err(io::Error::other(format!(
                "its shell was ended by {signal}, so nothing it ran is vouched for"
            )));
        };
        self.ender.done();
        Ok(status)
    }
}

/// The shell that runs what `sending` would have a builder's shell run,
/// here, its bundle on its standard input, the folder its checkout goes
/// under, and the ender that takes that away as `gone` says. The shell
/// is told to end when this process does, and leads a process group of
/// its own, which is how its ender ends what it started.
fn shell(sending: &Sending, gone: Gone) -> io::Result<Shell> {
    let apart = Apart::new()?;
    let ender = Ender::new(&apart.folder, gone)?;
    let mut command = Command::new(SHELL);
    command.arg("-c").arg(&sending.command);
    command.env(CHECKOUTS, &apart.folder);
    command.process_group(0);
    for name in GITS {
        command.env_remove(name);
    }
    untold(&mut command);
    match &sending.bundle {
        Some(bundle) => command.stdin(
            fs::File::open(bundle)
                .map_err(|error| at(&format!("its bundle, {}", bundle.display()), &error))?,
        ),
        None => command.stdin(Stdio::null()),
    };
    there::dies_with_run(&mut command);
    Ok(Shell {
        command,
        apart,
        ender,
    })
}

/// Runs what `sending` would have a builder's shell run, here, what it
/// says going where this process's goes, and gives its status.
pub fn ran(sending: &Sending) -> io::Result<i32> {
    shell(sending, Gone::Hollow)?.started()?.ended()
}

/// Runs what `sending` would have a builder's shell run, here, passing on
/// each line it prints as it comes, and gives its status and what it
/// printed. A line is passed on as the bytes it is and kept with what
/// isn't UTF-8 replaced: read as text, one such byte ended the reading
/// with the shell still running. Its `turn` here is given back once the
/// run says it has evaluated, on a pipe in its own folder, and as this
/// returns where it says nothing.
pub fn run(sending: &Sending, turn: Vec<fs::File>) -> io::Result<(i32, String)> {
    let mut shell = shell(sending, Gone::Now)?;
    // Held to the end of this, whatever the run says: dropped sooner,
    // the turn would be back before the shell had evaluated anything.
    let mut turn = told(&mut shell.command, &shell.apart.folder, turn);
    shell.command.stdout(Stdio::piped());
    let mut running = shell.started()?;
    turn.began();
    let mut printed = Vec::new();
    if let Some(out) = running.shell.stdout.take() {
        let (mut out, mut here) = (BufReader::new(out), io::stdout());
        let mut line = Vec::new();
        // Read until it ends or can't be read; either way its output is
        // closed after, and the shell waited on below.
        while out.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
            if line.last() != Some(&b'\n') {
                line.push(b'\n');
            }
            let _ = here.write_all(&line).and_then(|()| here.flush());
            printed.append(&mut line);
        }
    }
    Ok((
        running.ended()?,
        String::from_utf8_lossy(&printed).into_owned(),
    ))
}

/// Takes from `command` the pipe this process was told of. No shell
/// here is told of it, a `--run`'s no more than a gate's: a letter
/// written there would be read as another run's, and give back a turn
/// that run still evaluates under. One whose own turn is watched is
/// told of its own pipe after this ([`told`]).
fn untold(command: &mut Command) {
    command.env_remove(back::NAMED);
}

/// `turn`, watched for the word of the run `command` starts, which is
/// told where to say it on a pipe made in `folder`. A run with no turn
/// watched is told of no pipe, as its shell was made ([`shell`]).
fn told(command: &mut Command, folder: &Path, turn: Vec<fs::File>) -> Back {
    let turn = Back::watched(folder, turn);
    if let Some(pipe) = turn.named() {
        command.env(back::NAMED, pipe);
    }
    turn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ender_takes_away_only_a_folder_a_run_here_made() {
        for (folder, taken) in [
            ("/tmp/nix-offload-here-4242-17", true),
            ("/var/tmp/deep/nix-offload-here-1-0", true),
            // One named from wherever the ender stands.
            ("nix-offload-here-4242-17", false),
            ("./nix-offload-here-4242-17", false),
            // Another's folder, or a run's own with more named after it.
            ("/tmp/nix-offload-changed-4242", false),
            ("/tmp/nix-offload-here-4242-17/..", false),
            ("/home/someone", false),
            ("/", false),
        ] {
            assert_eq!(ours(Path::new(folder)), taken, "{folder}");
        }
    }

    #[test]
    fn the_variables_taken_from_the_shell_are_the_ones_git_names() {
        // The list was copied by hand from one git. A git that learns
        // another leaves the checkout's git reading the caller's
        // repository again, and nothing said the list had fallen behind.
        let said = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .expect("git couldn't be run");
        let said = String::from_utf8(said.stdout).expect("git named a variable that isn't text");
        let mut said: Vec<&str> = said.lines().collect();
        said.sort_unstable();
        assert_eq!(said, GITS, "git names other variables than the shell loses");
    }

    #[test]
    fn a_run_that_says_it_has_evaluated_gives_its_turn_back_before_it_ends() {
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path().join("turn");
        let held = fs::File::create(&at).unwrap();
        held.try_lock().expect("a turn nobody holds yet");
        let asked = fs::File::open(&at).unwrap();
        // It says so by the name it is told, then goes on until the case
        // writes to its gate, so the turn is asked after while it still
        // runs. The gate is a pipe this case holds open both ways: what
        // it writes there waits on no reader, so a run that never reads
        // fails the case rather than holding it.
        let gate = folder.path().join("gate");
        let made = Command::new("mkfifo").arg(&gate).status().unwrap();
        assert!(made.success(), "the gate's pipe");
        let mut gate_held = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&gate)
            .unwrap();
        let mut command = Command::new(SHELL);
        command.arg("-c").arg(format!(
            "printf e > \"${}\"; read -r word < '{}'; test \"$word\" = build",
            back::NAMED,
            gate.display()
        ));
        let turn = told(&mut command, folder.path(), vec![held]);
        let mut going = command.spawn().unwrap();
        let given = crate::testing::soon(|| !there::taken_elsewhere(&asked));
        let still = going.try_wait().unwrap().is_none();
        gate_held.write_all(b"build\n").unwrap();
        assert!(going.wait().unwrap().success(), "the run's own end");
        assert!(given, "the turn was held until the run ended");
        assert!(still, "the run ended before its turn was asked after");
        drop(turn);
    }

    #[test]
    fn a_run_with_no_turn_is_told_of_no_pipe() {
        // That a starter's own pipe never reaches the run is `shell()`'s,
        // held by `a_run_here_gets_a_builders_shell_rather_than_its_callers`
        // (tests/there.rs); this holds only that none is named here.
        let folder = tempfile::tempdir().unwrap();
        let mut command = Command::new(SHELL);
        let turn = told(&mut command, folder.path(), Vec::new());
        assert_eq!(turn.named(), None, "a pipe for a turn nobody holds");
        let named = command
            .get_envs()
            .any(|(name, value)| name == back::NAMED && value.is_some());
        assert!(!named, "a run nobody watches was told of a pipe");
    }

    #[test]
    fn a_runs_folder_is_its_own_and_never_one_thats_there() {
        // #8071's review, F17: nothing showed two runs get two folders,
        // or that one already there is refused rather than shared.
        use std::os::unix::fs::PermissionsExt;
        let (first, second) = (Apart::new().unwrap(), Apart::new().unwrap());
        assert_ne!(first.folder, second.folder, "two runs took one folder");
        let mode = fs::metadata(&first.folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "the folder is open to another account");
        let taken = Apart::at(first.folder.clone()).map(|apart| apart.folder.clone());
        assert_eq!(
            taken.as_ref().map_err(io::Error::kind),
            Err(io::ErrorKind::AlreadyExists),
            "a folder that was there already was taken: {taken:?}"
        );
        assert!(first.folder.is_dir(), "refusing a folder took it away");
        let folder = first.folder.clone();
        drop(first);
        assert!(!folder.exists(), "a run's folder outlived it");
    }

    #[test]
    fn a_folder_is_hollow_once_it_holds_no_file_however_deep() {
        let folder = tempfile::tempdir().unwrap();
        let under = folder.path().join("under");
        assert!(hollow(&under), "a folder that isn't there holds something");
        fs::create_dir_all(under.join("a/b")).unwrap();
        fs::create_dir_all(under.join("c")).unwrap();
        assert!(hollow(&under), "empty folders read as something held");
        fs::write(under.join("a/b/file"), "").unwrap();
        assert!(!hollow(&under), "a file two folders down wasn't seen");
        fs::remove_file(under.join("a/b/file")).unwrap();
        std::os::unix::fs::symlink("nowhere", under.join("c/link")).unwrap();
        assert!(!hollow(&under), "a link read as a folder holding nothing");
    }
}
