//! Running a command on this machine for someone waiting on it, here or on
//! another machine of the realm: its output is handed on as it comes, a
//! bounded piece at a time, so a command writing faster than its reader
//! takes is slowed by its own pipes rather than growing the node, and its
//! exit comes last. A reader that lets go stops it, and everything it
//! started, with the terminate signal, and kills what outlives that by
//! [`GRACE`]. Each run is kept in a record of runs, a line as it starts
//! and a line as it ends, on each machine it crosses.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use rustix::io::Errno;
use rustix::process::{Pid, Signal};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::mpsc;

use crate::wire::{By, Ran};

/// How long what a run started has to end once asked to stop, before it
/// is killed.
pub const GRACE: Duration = Duration::from_secs(10);

/// What a run is told names the session proved to ask for it.
const SESSION: &str = "PI_SESSION_ID";

/// What a run is told names its temporary folder.
const TEMPORARY: &str = "TMPDIR";

/// How often a stopped run is looked at while it has yet to end.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// Where a node keeps its record of runs, and the accounts whose files may
/// say how a fenced command runs (`declared::launcher`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    /// The record of runs, a JSON line each as a run starts and ends.
    pub journal: PathBuf,
    /// The accounts trusted to declare a fence's launcher: root alone, as
    /// the node's command sets it, so nothing an agent can write does.
    pub declarers: Vec<u32>,
    /// Where the work broker cuts its trees and records who holds each,
    /// which says which tree a run from another machine stands in.
    pub trees: crate::node::Trees,
}

impl Given {
    /// What a node keeping its state in `state` is given, knowing no work
    /// trees.
    #[must_use]
    pub fn at(state: &Path) -> Self {
        Self {
            journal: state.join("runs.jsonl"),
            declarers: vec![0],
            trees: crate::node::Trees {
                root: PathBuf::from("/nowhere/trees"),
                records: PathBuf::from("/nowhere/cut"),
                sessions: PathBuf::from("/nowhere/sessions"),
            },
        }
    }

    /// What it is given, knowing the work broker's `trees`.
    #[must_use]
    pub fn knowing(self, trees: crate::node::Trees) -> Self {
        Self { trees, ..self }
    }
}

impl Default for Given {
    fn default() -> Self {
        Self::at(Path::new("/nowhere"))
    }
}

/// Why runs here are told no session, said once for each reason in its
/// own line of the node's log; each run's start record, which the log
/// shows too, still carries its own reason as `untold`. Each
/// `mycelium run` asks as a process of its own, so a reason is kept
/// rather than its asker; a reason names its host's process and how many
/// sessions share it, so a host restarted, or one more session, is said
/// anew. At most [`UNTOLD_KEPT`] are kept, all forgotten once that many
/// are, so a node running for weeks never grows with them.
#[derive(Debug, Default)]
pub struct Untold(Mutex<BTreeSet<String>>);

/// How many reasons for telling a run no session are kept, so each is
/// said once.
const UNTOLD_KEPT: usize = 256;

impl Untold {
    /// Whether `why` is said for the first time.
    pub fn first(&self, why: &str) -> bool {
        let mut said = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if said.len() >= UNTOLD_KEPT && !said.contains(why) {
            said.clear();
        }
        said.insert(why.to_owned())
    }
}

/// The most of one word of a run's command the record of runs keeps
/// whole. A lent job's command carries its whole script: a tenth of one
/// node's record held 1,053 starts of about 94 KB each, the record grew
/// to 932 MB in ten days, and the machine's journal took each again.
pub const WORD_KEPT: usize = 512;

/// `command` as the record of runs keeps it: each word past
/// [`WORD_KEPT`] bytes cut to its start and said by its length and its
/// BLAKE3 hash, so two runs of one script still read alike and a script
/// can still be matched to its runs.
#[must_use]
pub fn kept_command(command: &[String]) -> Vec<String> {
    command
        .iter()
        .map(|word| {
            if word.len() <= WORD_KEPT {
                return word.clone();
            }
            let mut cut = WORD_KEPT;
            while !word.is_char_boundary(cut) {
                cut -= 1;
            }
            format!(
                "{}... ({} bytes, blake3 {})",
                &word[..cut],
                word.len(),
                blake3::hash(word.as_bytes()).to_hex()
            )
        })
        .collect()
}

/// Keeps `line` in the record of runs at `journal`, and tells the
/// machine's journal of it too.
pub fn journal(journal: &Path, line: &Value) {
    // As JSON escapes it, so a reader still parses it.
    crate::lines::say_json("run: ", line);
    let kept = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(journal)
        // One write a line, so two runs kept at once never interleave.
        .and_then(|mut kept| kept.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = kept {
        said!("the run isn't kept in {}: {error}", journal.display());
    }
}

/// Hands on what run `id` says, from `said`, and keeps how it ended in the
/// record of runs at `file`: as it said, or stopped once its reader let go.
#[must_use]
pub fn journaled(file: PathBuf, id: String, mut said: mpsc::Receiver<Ran>) -> mpsc::Receiver<Ran> {
    let (ran, heard) = mpsc::channel(BACKLOG);
    tokio::spawn(async move {
        let hung_up = json!({"Stopped": "its asker let go"});
        let ended = loop {
            let next = tokio::select! {
                next = said.recv() => next.unwrap_or_else(|| {
                    Ran::Failed("the run ended without saying how".to_owned())
                }),
                () = ran.closed() => break hung_up,
            };
            let ends = next.ends().then(|| json!(next));
            if ran.send(next).await.is_err() {
                break hung_up;
            }
            if let Some(ended) = ends {
                break ended;
            }
        };
        let at = jiff::Timestamp::now().to_string();
        journal(&file, &json!({"run": id, "at": at, "ended": ended}));
    });
    heard
}

/// The most of a command's output one [`Ran`] carries.
pub const PIECE: usize = 64 * 1024;

/// How many [`Ran`]s wait between a run and its reader at most, at each
/// step from the command to whoever asked for it.
pub const BACKLOG: usize = 4;

/// Which shell a run's command goes through.
#[derive(Clone, Copy, Debug)]
pub enum Shell<'a> {
    /// The person's login shell, reading their profile.
    Login,
    /// A shell reading no profile, with no folder of `home`, the home the
    /// run is in, nor one its user could write or replace, on its path
    /// ([`crate::hold::start::plain_run`]).
    Plain {
        /// The home the node runs the command in.
        home: &'a Path,
    },
}

/// The variables that have what a program starts load code of its
/// choosing, or that make a shell read a file as it starts: a library
/// preloaded or looked for first, a module path, a startup script or a
/// tool's own options. A service's environment needn't name any, and one
/// that does may name an agent-written home's own files, as its path may.
/// It holds each a pi host is refused for (`node::asker`'s own), and more,
/// since a plain run may start any program, not node alone, with each
/// sibling a program reads before one or once one is gone: perl reads
/// `PERLLIB` only where `PERL5LIB` is unset, and Lua reads its version's
/// own name before the plain one. It is what the node takes away, not
/// every way a program may come to load code.
pub const LOADS_CODE: [&str; 41] = [
    "LD_PRELOAD",
    "LD_AUDIT",
    "LD_LIBRARY_PATH",
    "GCONV_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "DYLD_FALLBACK_LIBRARY_PATH",
    "DYLD_FALLBACK_FRAMEWORK_PATH",
    "BASH_ENV",
    "ENV",
    "NODE_OPTIONS",
    "NODE_PATH",
    "NODE_COMPILE_CACHE",
    "OPENSSL_CONF",
    "OPENSSL_MODULES",
    "PYTHONPATH",
    "PYTHONHOME",
    "PYTHONSTARTUP",
    "PERL5LIB",
    "PERLLIB",
    "PERL5OPT",
    "RUBYLIB",
    "RUBYOPT",
    "GEM_PATH",
    "GEM_HOME",
    "LUA_INIT",
    "LUA_INIT_5_2",
    "LUA_INIT_5_3",
    "LUA_INIT_5_4",
    "LUA_PATH",
    "LUA_PATH_5_2",
    "LUA_PATH_5_3",
    "LUA_PATH_5_4",
    "LUA_CPATH",
    "LUA_CPATH_5_2",
    "LUA_CPATH_5_3",
    "LUA_CPATH_5_4",
    "JAVA_TOOL_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "_JAVA_OPTIONS",
];

impl Shell<'_> {
    /// The node's variables a run through this shell starts without:
    /// none for the login shell, whose profile sets its own, and for a
    /// plain run each that loads code ([`LOADS_CODE`]). They are taken
    /// away as the node starts it, not by the shell, since the loader
    /// reads them as it starts the launcher and the shell themselves.
    #[must_use]
    pub fn unsets(self) -> &'static [&'static str] {
        match self {
            Self::Login => &[],
            Self::Plain { .. } => &LOADS_CODE,
        }
    }
}

/// The words that run `command` here in `realm`: through `launcher`, a
/// fence's words or none for a person, then the `shell`, with the realm's
/// `kit` first on its path where there is one, then the command. What an
/// ask says comes only after both, and a
/// launcher's words end with `--` ([`crate::declared::launcher`] takes
/// no other), so none of it is read as the launcher's own options where
/// the launcher reads `--` as their end, as pi-fence does: no ask spares
/// itself a shared tree.
#[must_use]
pub fn words(
    launcher: Vec<String>,
    realm: &str,
    kit: Option<&Path>,
    command: Vec<String>,
    shell: Shell<'_>,
) -> Vec<String> {
    let mut words = launcher;
    words.extend(match shell {
        Shell::Login => crate::hold::start::login_run(realm, kit),
        Shell::Plain { home } => crate::hold::start::plain_run(realm, kit, home),
    });
    words.extend(command);
    words
}

/// Where a run starts.
#[derive(Debug)]
pub enum Folder {
    /// The folder at a path, entered by it.
    At(PathBuf),
    /// A folder the node opened to judge where the run stands, entered as
    /// it is opened, wherever its path now leads.
    Opened(std::os::fd::OwnedFd),
}

impl From<PathBuf> for Folder {
    fn from(path: PathBuf) -> Self {
        Self::At(path)
    }
}

/// Runs `words`, the first the program, in `folder`, as `session` where
/// the node proved that session asks, signing as `by` asks, handing what
/// it says to `ran` as it says it and then how it ended; stops it once
/// `ran`'s reader lets go. It has the node's own environment.
pub async fn here(
    words: Vec<String>,
    folder: impl Into<Folder>,
    session: Option<String>,
    by: By,
    ran: mpsc::Sender<Ran>,
) {
    here_without(words, folder, (session, None), by, &[], false, ran).await;
}

/// Runs `words` as [`here`] does, but with none of the node's variables
/// `unset` names, as [`Shell::unsets`] says for the shell it goes through,
/// and `told` its session and, where there is one, the temporary folder
/// that is its `TMPDIR`. Where `whole`, what it started and left going
/// in its process group as it ended goes with it, and it has ended
/// only once nothing of that group is left ([`gone`]), however it
/// ended: so its end is the end of all it began here, as a count of
/// runs going or a bound on one needs. What left that group is its
/// fence's to end.
pub async fn here_without(
    words: Vec<String>,
    folder: impl Into<Folder>,
    told: (Option<String>, Option<PathBuf>),
    by: By,
    unset: &[&str],
    whole: bool,
    ran: mpsc::Sender<Ran>,
) {
    let told = (told.0.as_deref(), told.1.as_deref());
    let ended =
        match command(&words, folder.into(), told, by, unset).and_then(|mut run| run.spawn()) {
            Ok(child) => follow(child, &ran, whole).await,
            Err(error) => Some(Ran::Failed(format!("it didn't start: {error}"))),
        };
    if let Some(ended) = ended {
        // A reader that let go meanwhile hears nothing.
        let _ = ran.send(ended).await;
    }
}

/// Runs `words` exactly, the first the program, as an act a machine
/// declares is run ([`crate::acts`]): in the root folder, with nothing
/// on its standard input and no variable of the node's environment or
/// of anyone's, through no shell and no launcher, handing what it says
/// to `ran` as it says it and then how it ended. Once `ran`'s reader
/// lets go it stops those words, in the process group they lead; what
/// they started as another account, as root where they reach it, is
/// not the node's to signal, and runs on.
pub async fn declared(words: Vec<String>, ran: mpsc::Sender<Ran>) {
    let ended = match alone(&words).and_then(|mut run| run.spawn()) {
        Ok(child) => follow(child, &ran, false).await,
        Err(error) => Some(Ran::Failed(format!("it didn't start: {error}"))),
    };
    if let Some(ended) = ended {
        // A reader that let go meanwhile hears nothing.
        let _ = ran.send(ended).await;
    }
}

/// `words` to start as [`declared`] runs them: in a process group of
/// its own, in the root folder, its environment empty.
fn alone(words: &[String]) -> io::Result<tokio::process::Command> {
    let (program, arguments) = words
        .split_first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "nothing to run"))?;
    let mut command = tokio::process::Command::new(program);
    // An act is given the limit on open files the node was started with.
    crate::open_files::as_started(command.as_std_mut());
    command
        .args(arguments)
        .current_dir("/")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    Ok(command)
}

/// `words` to start in a process group of its own, so a stop reaches all
/// it starts, with nothing on its standard input. Its `PI_SESSION_ID`,
/// which a fence's launcher reads to know whose work trees the run may
/// stand in, is `session` alone, never the node's own. An agent's run
/// signs over ssh as a held session does, through the agents' proxy
/// ([`crate::hold::holder::agents`]), named again after any profile the
/// shell [`words`] puts it through reads, whether or not its session
/// was proved and wherever it was asked from; only a person's run keeps
/// the person's agent. It starts with none of the variables `unset`
/// names. It is `told` its session, and its `TMPDIR` is the temporary
/// folder `told` names where it names one, as pi-fence reads it to know
/// the quest whose scratch it may write, else the node's own.
fn command(
    words: &[String],
    folder: Folder,
    told: (Option<&str>, Option<&Path>),
    by: By,
    unset: &[&str],
) -> io::Result<tokio::process::Command> {
    let (session, temporary) = told;
    let (program, arguments) = words
        .split_first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "nothing to run"))?;
    let mut command = tokio::process::Command::new(program);
    // A run is given the limit on open files the node was started with.
    crate::open_files::as_started(command.as_std_mut());
    match folder {
        Folder::At(path) => {
            command.current_dir(path);
        }
        Folder::Opened(opened) => {
            // The child enters the folder by what was opened, between its
            // fork and its exec, so a link swapped since the node judged
            // the folder leads it nowhere else. fchdir is one system call,
            // safe there: it takes no lock and allocates nothing.
            #[expect(
                unsafe_code,
                reason = "a child enters an opened folder only between fork and exec"
            )]
            unsafe {
                command.pre_exec(move || rustix::process::fchdir(&opened).map_err(io::Error::from));
            }
        }
    }
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    for variable in unset {
        command.env_remove(variable);
    }
    match session {
        Some(session) => command.env(SESSION, session),
        None => command.env_remove(SESSION),
    };
    if let Some(temporary) = temporary {
        command.env(TEMPORARY, temporary);
    }
    if let By::Agent(_) = by {
        let proxy = crate::hold::holder::agents_proxy_here();
        for (variable, value) in crate::hold::holder::agents(proxy.as_deref(), true) {
            match value {
                Some(value) => command.env(variable, value),
                None => command.env_remove(variable),
            };
        }
    }
    Ok(command)
}

/// Hands on what `child` says until it ends, and answers how it did, or
/// nothing once `ran`'s reader has let go and it is stopped. Where
/// `whole`, what it left going in the group it leads is killed as
/// `child` ends, whether or not that holds its outputs open still,
/// and this answers only once nothing of the group is left
/// ([`here_without`], [`gone`]).
async fn follow(
    mut child: tokio::process::Child,
    ran: &mpsc::Sender<Ran>,
    whole: bool,
) -> Option<Ran> {
    let mut group = Group(
        child
            .id()
            .and_then(|group| i32::try_from(group).ok())
            .and_then(Pid::from_raw),
    );
    let (mut out, mut err) = (child.stdout.take(), child.stderr.take());
    let (mut out_piece, mut err_piece) = (vec![0; PIECE], vec![0; PIECE]);
    // How a whole run's leader ended, and the group it led, killed as
    // it did, so nothing it left going holds its outputs open.
    let mut ended = None;
    let mut heard = true;
    while out.is_some() || err.is_some() {
        let said = tokio::select! {
            read = read_some(&mut out, &mut out_piece) => {
                let Some(read) = read else { out = None; continue };
                Ran::Out(STANDARD.encode(read))
            },
            read = read_some(&mut err, &mut err_piece) => {
                let Some(read) = read else { err = None; continue };
                Ran::Err(STANDARD.encode(read))
            },
            () = ran.closed() => { heard = false; break },
            status = child.wait(), if whole && ended.is_none() => {
                ended = Some((status, group.killed()));
                continue;
            },
        };
        if ran.send(said).await.is_err() {
            heard = false;
            break;
        }
    }
    let (status, led) = match ended {
        Some(ended) => ended,
        None if !heard => return stop(group, child, whole).await,
        None => tokio::select! {
            status = child.wait() => (status, whole.then(|| group.killed()).flatten()),
            () = ran.closed() => return stop(group, child, whole).await,
        },
    };
    // One not whole leaves what it left behind be.
    group.ended();
    gone(led, GRACE).await;
    heard.then(|| match status {
        Ok(status) => Ran::Exited(code(status)),
        Err(error) => Ran::Failed(format!("its end couldn't be told: {error}")),
    })
}

/// The process group a run leads, stopped once this is dropped, unless
/// the run ended on its own: so a run whose task is cut short leaves
/// nothing running.
struct Group(Option<Pid>);

impl Group {
    /// The run ended on its own, so what it left behind is left be.
    fn ended(mut self) {
        self.0 = None;
    }

    /// The run's leader ended on its own and it is to leave nothing
    /// going: what it started and left behind in its group is killed,
    /// once, and this answers the group to wait out ([`gone`]). It
    /// is signalled no more after, by this or its drop, since its id
    /// is its own only for as long as one of it is left.
    fn killed(&mut self) -> Option<Pid> {
        let led = self.0.take();
        if let Some(group) = led {
            let _ = rustix::process::kill_process_group(group, Signal::KILL);
        }
        led
    }
}

/// Waits until nothing of the process group `led` is left. One this
/// process may not signal, as another account's, was not killed and
/// is still there, so it is waited out however long it goes. One
/// that answers still `within` of this was killed by then, as its
/// leader ended or by the task a stopped group leaves, so it holds
/// only the dead their parent has yet to reap, which hold nothing,
/// and is taken as gone: a parent that left the group may never reap
/// them. A group of both answers as the second.
async fn gone(led: Option<Pid>, within: Duration) {
    let Some(group) = led else { return };
    let dead_by = tokio::time::Instant::now() + within;
    loop {
        match rustix::process::test_kill_process_group(group) {
            Err(Errno::SRCH) => return,
            Ok(()) if tokio::time::Instant::now() >= dead_by => return,
            Ok(()) | Err(_) => tokio::time::sleep(LOOKS_EVERY).await,
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        let Some(group) = self.0 else { return };
        // A group that has already ended has nothing to stop.
        let _ = rustix::process::kill_process_group(group, Signal::TERM);
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        runtime.spawn(async move {
            let killed_at = tokio::time::Instant::now() + GRACE;
            // Looked at only while it lasts, so a group id used again
            // long after is never killed.
            while rustix::process::test_kill_process_group(group).is_ok() {
                if tokio::time::Instant::now() >= killed_at {
                    let _ = rustix::process::kill_process_group(group, Signal::KILL);
                    return;
                }
                tokio::time::sleep(LOOKS_EVERY).await;
            }
        });
    }
}

/// What a pipe says next, or nothing once it has closed or there is none.
async fn read_some<'a>(
    pipe: &mut Option<impl AsyncRead + Unpin>,
    piece: &'a mut [u8],
) -> Option<&'a [u8]> {
    let Some(pipe) = pipe else {
        return std::future::pending().await;
    };
    match pipe.read(piece).await {
        Ok(0) | Err(_) => None,
        Ok(read) => Some(&piece[..read]),
    }
}

/// Stops `group`, which `child` leads, and waits for `child` to end so it
/// leaves no zombie, and where `whole` for all the group to, which is
/// killed a [`GRACE`] on if it goes on.
async fn stop(group: Group, mut child: tokio::process::Child, whole: bool) -> Option<Ran> {
    let led = group.0;
    drop(group);
    let _ = child.wait().await;
    if whole {
        gone(led, GRACE * 2).await;
    }
    None
}

/// The exit code a shell would say for `status`: its own, or 128 and the
/// signal that ended it.
fn code(status: ExitStatus) -> i32 {
    status
        .code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .unwrap_or(255)
}

/// The bytes a piece of output carries.
///
/// # Errors
///
/// When it isn't base64.
pub fn bytes(piece: &str) -> Result<Vec<u8>, base64::DecodeError> {
    STANDARD.decode(piece)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a test waits on a run before failing.
    const PATIENCE: Duration = Duration::from_secs(10);

    // #711's round (C2): a run's line in the log is JSON a reader parses,
    // and the log's own escapes, such as `\u{2028}`, aren't JSON's, so a
    // command holding one broke the line.
    #[test]
    fn a_run_line_said_stays_json() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let line = serde_json::json!({"command": ["echo", "a\u{2028}b\u{7f}c\u{202e}d"]});
        journal(&dir.path().join("runs.jsonl"), &line);
        let said = crate::lines::said();
        let read: Value = serde_json::from_str(
            said[0]
                .strip_prefix("run: ")
                .unwrap_or_else(|| panic!("a run's line: {said:?}")),
        )
        .unwrap_or_else(|error| panic!("JSON: {error}: {said:?}"));
        assert_eq!(read, line, "it reads back as it was");
    }

    #[test]
    fn a_long_word_is_kept_by_its_start_length_and_hash() {
        // Two bytes a character after the first, so the bound falls
        // inside one.
        let script = format!("a{}", "é".repeat(WORD_KEPT));
        let command = vec!["sh".to_owned(), "-c".to_owned(), script.clone()];
        let kept = kept_command(&command);

        assert_eq!(kept[..2], command[..2], "short words are kept whole");
        let hash = blake3::hash(script.as_bytes()).to_hex();
        assert_eq!(
            kept[2],
            format!(
                "a{}... ({} bytes, blake3 {hash})",
                "é".repeat(WORD_KEPT / 2 - 1),
                WORD_KEPT * 2 + 1
            ),
            "a long one is cut on a character's edge, its length and hash said"
        );
        let at_most = "a".repeat(WORD_KEPT);
        assert_eq!(
            kept_command(std::slice::from_ref(&at_most)),
            [at_most],
            "a word of just the bound is kept whole"
        );
    }

    #[test]
    fn why_a_run_is_told_no_session_is_said_once_for_each_reason() {
        let untold = Untold::default();
        let why = "this asks from a process 2 sessions share";

        assert!(untold.first(why), "its first run");
        assert!(
            !untold.first(why),
            "nor the next run's, though each run asks as its own process"
        );
        assert!(untold.first("no session here claims it"), "another reason");
    }

    #[test]
    fn reasons_said_are_kept_only_up_to_a_bound() {
        let untold = Untold::default();
        for each in 0..UNTOLD_KEPT {
            assert!(untold.first(&format!("reason {each}")), "each new reason");
        }
        assert!(
            untold.first("one more"),
            "one past the bound, said once the rest are forgotten"
        );
        assert!(
            untold.first("reason 0"),
            "so an old reason is said again rather than kept for ever"
        );
    }

    #[test]
    fn an_ask_never_says_the_fences_words() {
        let launcher: Vec<String> = ["/nix/store/pi-fence/bin/pi-fence", "--kind", "strict", "--"]
            .map(str::to_owned)
            .to_vec();
        let asked: Vec<String> = [
            "--shared-tree",
            "--folder",
            "/home/kestrel/trees/another-quests",
            "--",
            "sh",
            "-c",
            "true",
        ]
        .map(str::to_owned)
        .to_vec();
        let words = words(launcher.clone(), "work", None, asked.clone(), Shell::Login);
        let options = words
            .iter()
            .position(|word| word == "--")
            .map(|at| &words[..=at]);
        assert_eq!(
            options,
            Some(&launcher[..]),
            "the fence's options are its own: {words:?}"
        );
        assert!(
            words.ends_with(&asked),
            "the ask runs as it was said, after the fence and the shell: {words:?}"
        );
        assert_eq!(
            words[launcher.len()..words.len() - asked.len()],
            crate::hold::start::login_run("work", None),
            "the login shell stands between them"
        );
        let home = Path::new("/home/kestrel");
        let plain = super::words(
            launcher.clone(),
            "work",
            None,
            asked.clone(),
            Shell::Plain { home },
        );
        assert_eq!(
            plain[launcher.len()..plain.len() - asked.len()],
            crate::hold::start::plain_run("work", None, home),
            "or, with no profile, a shell reading none"
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn an_agents_run_is_told_the_agents_proxy_and_a_persons_keeps_its_own() {
        let told = |session, by| {
            let run = command(
                &sh("true"),
                std::env::temp_dir().into(),
                (session, None),
                by,
                &[],
            )
            .expect("the run is made");
            run.as_std()
                .get_envs()
                .map(|(name, value)| {
                    let shown = |said: &std::ffi::OsStr| said.to_string_lossy().into_owned();
                    (shown(name), value.map(shown))
                })
                .filter(|(name, _)| name.contains("AGENT") || name.contains("AUTH_SOCK"))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        // Worked out here, apart from the lookup under test: the proxy's
        // socket in the node's own runtime folder, at its old place only
        // where that alone is there, none where the node has no folder.
        let proxy = std::env::var("XDG_RUNTIME_DIR")
            .ok()
            .filter(|runtime| !runtime.is_empty())
            .map(|runtime| {
                let (own, old) = (
                    Path::new(&runtime).join("pi-agent/agent.sock"),
                    Path::new(&runtime).join("pi-agent.sock"),
                );
                let alone = own.symlink_metadata().is_err() && old.symlink_metadata().is_ok();
                if alone { old } else { own }.display().to_string()
            });
        let agents = std::collections::BTreeMap::from([
            (
                "MYCELIUM_AGENT".to_owned(),
                Some(proxy.clone().unwrap_or_default()),
            ),
            ("SSH_AUTH_SOCK".to_owned(), proxy),
            ("SSH_TPM_AUTH_SOCK".to_owned(), None),
        ]);
        let agent = By::Agent(crate::declared::Kind::Fence);
        assert_eq!(
            told(Some("s-harbour"), agent),
            agents,
            "a session's run is told the proxy, again for after the profile, and no other"
        );
        assert_eq!(
            told(None, agent),
            agents,
            "so is an agent's run with no session proved, or one asked from elsewhere"
        );
        assert_eq!(
            told(None, By::Person),
            std::collections::BTreeMap::new(),
            "a person's run is left as the person's session has it"
        );
    }

    fn sh(script: &str) -> Vec<String> {
        vec!["/bin/sh".to_owned(), "-c".to_owned(), script.to_owned()]
    }

    /// Everything a run says, its output and errors joined, and its end.
    async fn all_of(words: Vec<String>) -> (Vec<u8>, Vec<u8>, Ran) {
        let (ran, mut said) = mpsc::channel(BACKLOG);
        let folder = std::env::temp_dir();
        tokio::spawn(here(words, folder, None, By::Person, ran));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        loop {
            let next = tokio::time::timeout(PATIENCE, said.recv())
                .await
                .expect("the run says more")
                .expect("the run ends with its end");
            match next {
                Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
                Ran::Err(piece) => err.extend(bytes(&piece).expect("base64")),
                ended => return (out, err, ended),
            }
        }
    }

    #[tokio::test]
    async fn a_run_hands_on_its_output_and_errors_apart_then_its_own_exit_code() {
        let (out, err, ended) = all_of(sh("echo said; echo wrong >&2; exit 3")).await;
        assert_eq!(out, b"said\n");
        assert_eq!(err, b"wrong\n");
        assert_eq!(ended, Ran::Exited(3), "its exit code is its own");
    }

    #[tokio::test]
    async fn a_run_reads_nothing_and_a_signal_that_ends_it_says_so_as_a_shell_would() {
        let (out, _, ended) = all_of(sh("cat; echo read")).await;
        assert_eq!(out, b"read\n", "its input is empty, so it reads nothing");
        assert_eq!(ended, Ran::Exited(0));
        let (_, _, killed) = all_of(sh("kill -KILL $$")).await;
        assert_eq!(killed, Ran::Exited(128 + 9));
    }

    /// What a run's own environment says `PI_SESSION_ID` is, as `session`
    /// asks it, "none" where it's unset.
    async fn its_session(session: Option<&str>) -> Vec<u8> {
        let (ran, mut said) = mpsc::channel(BACKLOG);
        tokio::spawn(here(
            sh("printf %s \"${PI_SESSION_ID-none}\""),
            std::env::temp_dir(),
            session.map(str::to_owned),
            By::Person,
            ran,
        ));
        let mut out = Vec::new();
        loop {
            match tokio::time::timeout(PATIENCE, said.recv())
                .await
                .expect("the run says more")
                .expect("the run ends with its end")
            {
                Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
                Ran::Exited(0) => return out,
                other => panic!("it says its session and ends: {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn a_run_is_told_the_session_proved_to_ask_and_no_other() {
        assert_eq!(
            its_session(Some("s-proved")).await,
            b"s-proved",
            "the session proved to ask is the run's own"
        );
        assert_eq!(
            its_session(None).await,
            b"none",
            "where none was proved, the run names none"
        );
    }

    #[test]
    fn a_run_never_inherits_the_nodes_own_session() {
        let words = sh("true");
        let envs = |session| {
            let run = command(
                &words,
                Folder::At(std::env::temp_dir()),
                (session, None),
                By::Person,
                &[],
            )
            .expect("words to run");
            run.as_std()
                .get_envs()
                .filter(|(key, _)| *key == "PI_SESSION_ID")
                .map(|(_, value)| value.map(ToOwned::to_owned))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            envs(None),
            [None],
            "whatever session the node was started in, a run unproved is told none"
        );
        assert_eq!(
            envs(Some("s-proved")),
            [Some("s-proved".into())],
            "and one proved is told only its own"
        );
    }

    #[test]
    fn a_run_is_told_its_temporary_folder_where_it_has_one_and_else_keeps_the_nodes() {
        let told = |temporary: Option<&Path>| {
            let run = command(
                &sh("true"),
                Folder::At(std::env::temp_dir()),
                (None, temporary),
                By::Agent(crate::declared::Kind::Strict),
                &[],
            )
            .expect("words to run");
            run.as_std()
                .get_envs()
                .filter(|(key, _)| *key == "TMPDIR")
                .map(|(_, value)| value.map(ToOwned::to_owned))
                .collect::<Vec<_>>()
        };
        let scratch = Path::new("/scratch/QEST-20261201-HARBOR/tmp");
        assert_eq!(
            told(Some(scratch)),
            [Some(scratch.into())],
            "a run is told the temporary folder of its quest's scratch"
        );
        assert_eq!(
            told(None),
            Vec::<Option<std::ffi::OsString>>::new(),
            "and with none, keeps the node's own"
        );
    }

    #[test]
    fn a_plain_run_starts_without_the_variables_that_load_code() {
        // What the run starts without, which the node takes away itself,
        // so neither a launcher nor the shell is ever started with one.
        let taken = |shell: Shell<'_>| {
            let run = command(
                &sh("true"),
                Folder::At(std::env::temp_dir()),
                (Some("s-harbour"), None),
                By::Person,
                shell.unsets(),
            )
            .expect("words to run");
            run.as_std()
                .get_envs()
                .filter(|(_, value)| value.is_none())
                .map(|(name, _)| name.to_string_lossy().into_owned())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            taken(Shell::Plain {
                home: Path::new("/home/kestrel")
            }),
            LOADS_CODE
                .map(str::to_owned)
                .into_iter()
                .collect::<BTreeSet<_>>(),
            "a plain run starts without each variable that loads code"
        );
        assert_eq!(
            taken(Shell::Login),
            BTreeSet::new(),
            "a login run keeps them, since its profile says its own"
        );
    }

    #[tokio::test]
    async fn a_program_that_isnt_there_says_it_didnt_start() {
        let (_, _, ended) = all_of(vec!["/nowhere/at/all".to_owned()]).await;
        assert!(
            matches!(&ended, Ran::Failed(why) if why.starts_with("it didn't start")),
            "{ended:?}"
        );
    }

    #[tokio::test]
    async fn a_run_in_an_opened_folder_starts_there_wherever_its_path_now_leads() {
        use rustix::fs::{Mode, OFlags};
        use std::fs;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let judged = dir.path().join("judged");
        fs::create_dir(&judged).expect("made");
        let opened = rustix::fs::open(
            &judged,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .expect("opened");
        // Its path now leads elsewhere, as a swapped link would leave it.
        let moved = dir.path().join("moved");
        fs::rename(&judged, &moved).expect("moved");
        fs::create_dir(&judged).expect("made again");
        let (ran, mut said) = mpsc::channel(BACKLOG);
        tokio::spawn(here(
            sh("pwd -P"),
            Folder::Opened(opened),
            None,
            By::Person,
            ran,
        ));
        let mut out = Vec::new();
        loop {
            match tokio::time::timeout(PATIENCE, said.recv())
                .await
                .expect("the run says more")
                .expect("the run ends with its end")
            {
                Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
                Ran::Exited(0) => break,
                other => panic!("it ran amiss: {other:?}"),
            }
        }
        assert_eq!(
            String::from_utf8_lossy(&out),
            format!("{}\n", moved.canonicalize().expect("it resolves").display()),
            "it started in the folder opened, not the one its path now names"
        );
    }

    #[tokio::test]
    async fn a_flood_of_output_comes_whole_in_bounded_pieces() {
        let (ran, mut said) = mpsc::channel(BACKLOG);
        tokio::spawn(here(
            sh("head -c 8388608 /dev/zero"),
            std::env::temp_dir(),
            None,
            By::Person,
            ran,
        ));
        let mut got = 0;
        loop {
            match tokio::time::timeout(PATIENCE, said.recv())
                .await
                .expect("the run says more")
                .expect("the run ends with its end")
            {
                Ran::Out(piece) => {
                    let piece = bytes(&piece).expect("base64");
                    assert!(piece.len() <= PIECE, "no piece is larger than {PIECE}");
                    got += piece.len();
                }
                Ran::Exited(code) => {
                    assert_eq!(code, 0);
                    break;
                }
                other => panic!("nothing else is said: {other:?}"),
            }
        }
        assert_eq!(got, 8 * 1024 * 1024, "all of it comes");
    }

    #[tokio::test]
    async fn a_reader_that_lets_go_stops_the_run_and_all_it_started() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let mark = folder.path().join("pid");
        let (ran, mut said) = mpsc::channel(BACKLOG);
        // A child of the shell, in its group, says its pid, then sleeps.
        let script = format!(
            "sleep 600 & echo $! > {}; echo started; wait",
            mark.display()
        );
        let run = tokio::spawn(here(
            sh(&script),
            folder.path().to_owned(),
            None,
            By::Person,
            ran,
        ));
        let first = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says something");
        assert!(matches!(first, Some(Ran::Out(_))), "{first:?}");
        let pid: i32 = std::fs::read_to_string(&mark)
            .expect("its child said its pid")
            .trim()
            .parse()
            .expect("a pid");
        drop(said);
        tokio::time::timeout(PATIENCE, run)
            .await
            .expect("the run stops once its reader lets go")
            .expect("the run ends cleanly");
        let pid = Pid::from_raw(pid).expect("a real pid");
        tokio::time::timeout(PATIENCE, async {
            while rustix::process::test_kill_process(pid).is_ok() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("its child is stopped too");
    }

    /// Starts `script` in `folder`, whose child writes its pid to `mark`,
    /// and waits for it to say it started: its reader, its task and the
    /// child's pid.
    async fn started(
        script: &str,
        folder: &Path,
    ) -> (mpsc::Receiver<Ran>, tokio::task::JoinHandle<()>, Pid) {
        let mark = folder.join("pid");
        let script = script.replace("MARK", &mark.display().to_string());
        let (ran, mut said) = mpsc::channel(BACKLOG);
        let run = tokio::spawn(here(sh(&script), folder.to_owned(), None, By::Person, ran));
        let first = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says something");
        assert!(matches!(first, Some(Ran::Out(_))), "{first:?}");
        let pid: i32 = std::fs::read_to_string(&mark)
            .expect("its child said its pid")
            .trim()
            .parse()
            .expect("a pid");
        (said, run, Pid::from_raw(pid).expect("a real pid"))
    }

    /// Waits up to `within` for `pid` to end.
    async fn ends(pid: Pid, within: Duration) {
        tokio::time::timeout(within, async {
            while rustix::process::test_kill_process(pid).is_ok() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("it ends in time");
    }

    #[tokio::test]
    async fn what_a_stop_doesnt_end_is_killed_once_its_grace_is_up() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        // Its child ignores the terminate signal, as the shell does.
        let (said, run, pid) = started(
            "trap '' TERM; sleep 600 & echo $! > MARK; echo started; wait",
            folder.path(),
        )
        .await;
        let asked = tokio::time::Instant::now();
        drop(said);
        ends(pid, GRACE + PATIENCE).await;
        assert!(
            asked.elapsed() >= GRACE.saturating_sub(Duration::from_secs(1)),
            "the terminate signal alone didn't end it"
        );
        tokio::time::timeout(PATIENCE, run)
            .await
            .expect("the run stops")
            .expect("the run ends cleanly");
    }

    #[tokio::test]
    async fn a_run_cut_short_stops_all_it_started() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let (_said, run, pid) = started(
            "sleep 600 & echo $! > MARK; echo started; wait",
            folder.path(),
        )
        .await;
        run.abort();
        ends(pid, PATIENCE).await;
    }
}
