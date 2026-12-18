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

use crate::placement::Work;
use crate::wire::{By, Ran, Run};

pub mod at_commit;
pub mod fed;
pub mod laid;
pub mod stranger;

/// How long what a run started has to end once asked to stop, before it
/// is killed.
pub const GRACE: Duration = Duration::from_secs(10);

/// The one system a run a worker asks of the machine that dialled it
/// is placed on, by a need of it that its link's end and that
/// machine's node each add. A strictly fenced command on a Mac has
/// written a session's files that the session's unfenced holder
/// then ran, and a session on a worker reads strangers' text, so
/// until a Mac's fence is read to close those files a worker's run
/// reaches no Mac: not the one that dialled it, and none that
/// machine reaches.
pub const A_WORKERS_SYSTEM: &str = "linux";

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
                told: None,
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

/// The most a record of runs holds before a line kept in it sets it
/// aside. Nothing cut the record: the person's machine held 27 days of
/// runs in one file of 940,542,583 bytes on 16 December 2026, and a
/// count that read it whole failed on it. One set aside takes the
/// place of the one before, so a machine keeps twice this at the most
/// and a line more: 128 MiB.
pub const RECORD_KEPT: u64 = 64 * 1024 * 1024;

/// How long a record of runs set aside is kept after its last line:
/// fourteen days. Its bound alone let it go only once the record
/// filled again, weeks on for a machine that runs little, and the
/// day's count of runs reads the day before and no further back.
pub const ASIDE_KEPT: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// Held while a record of runs is measured and set aside, so of two
/// lines kept at once only one sets it aside: the other would take the
/// record just begun for the full one and put it in its place.
static SETTING_ASIDE: Mutex<()> = Mutex::new(());

/// Where the record of runs at `journal` lies once it is set aside:
/// beside it, its name with `.1` after.
fn set_aside(journal: &Path) -> PathBuf {
    let mut aside = journal.as_os_str().to_owned();
    aside.push(".1");
    PathBuf::from(aside)
}

/// Lets go of the record of runs set aside at `aside` once it was
/// last written more than [`ASIDE_KEPT`] ago, saying so in the log
/// with its age. One that isn't there, or whose last write can't be
/// read or lies ahead of this machine's clock, is left.
fn let_go_once_old(aside: &Path) {
    let written = std::fs::metadata(aside).and_then(|kept| kept.modified());
    let Some(age) = written.ok().and_then(|at| at.elapsed().ok()) else {
        return;
    };
    if age <= ASIDE_KEPT {
        return;
    }
    let (path, days) = (aside.display(), age.as_secs() / (24 * 60 * 60));
    match std::fs::remove_file(aside) {
        Ok(()) => said!(
            "the record of runs set aside at {path} was last written {days} days ago, as \
             long as one is kept, so it is let go"
        ),
        Err(error) => said!(
            "the record of runs set aside at {path} was last written {days} days ago and \
             isn't let go, so it lies on: {error}"
        ),
    }
}

/// Sets the record of runs at `journal` aside whole where it is past
/// [`RECORD_KEPT`], in place of any set aside before, so the line kept
/// next begins a new one, and lets go of one set aside too long ago
/// ([`let_go_once_old`]). A record that can't be set aside is kept on
/// in, and the log says why.
fn keep_to_bound(journal: &Path) {
    let _one = SETTING_ASIDE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let_go_once_old(&set_aside(journal));
    // A record that isn't there, or can't be measured, is past nothing.
    if !std::fs::metadata(journal).is_ok_and(|kept| kept.len() > RECORD_KEPT) {
        return;
    }
    if let Err(error) = std::fs::rename(journal, set_aside(journal)) {
        said!(
            "the record of runs {} is past {RECORD_KEPT} bytes and isn't set aside, \
             so it grows on: {error}",
            journal.display()
        );
    }
}

/// Keeps `line` in the record of runs at `journal`, and tells the
/// machine's journal of it too. A record past [`RECORD_KEPT`] is set
/// aside first, its name with `.1` after, and the line begins a new one;
/// one set aside more than [`ASIDE_KEPT`] ago is let go.
pub fn journal(journal: &Path, line: &Value) {
    // As JSON escapes it, so a reader still parses it.
    crate::lines::say_json("run: ", line);
    keep_to_bound(journal);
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
/// record of runs at `file`: as it said, or stopped once its reader let go,
/// for the reason `let_go` gives then.
/// Where the run is fed, `input` counts the bytes of its input that went on
/// from here, and that line keeps how many had by then, never the bytes.
/// Taking the count for that line ends the taking: a piece that comes after
/// is handed to nobody and shuts the feed to whoever sends the next.
#[must_use]
pub fn journaled(
    file: PathBuf,
    (id, input): (String, Option<fed::Taken>),
    mut said: mpsc::Receiver<Ran>,
    let_go: impl Fn() -> &'static str + Send + 'static,
) -> mpsc::Receiver<Ran> {
    let (ran, heard) = mpsc::channel(BACKLOG);
    tokio::spawn(async move {
        let ended = loop {
            let next = tokio::select! {
                next = said.recv() => next.unwrap_or_else(|| {
                    Ran::Failed("the run ended without saying how".to_owned())
                }),
                () = ran.closed() => break json!({"Stopped": let_go()}),
            };
            let ends = next.ends().then(|| json!(next));
            if ran.send(next).await.is_err() {
                break json!({"Stopped": let_go()});
            }
            if let Some(ended) = ends {
                break ended;
            }
        };
        let at = jiff::Timestamp::now().to_string();
        let mut line = json!({"run": id, "at": at, "ended": ended});
        if let Some(input) = input {
            line["input"] = json!(input.ended());
        }
        journal(&file, &line);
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

/// A run of `command` for `work`, in `folder` where one is named, as
/// it is asked of a node, which judges who asks, where from and for
/// which quest: it says none of them.
#[must_use]
pub fn asked(work: Work, folder: Option<PathBuf>, command: Vec<String>) -> Run {
    Run {
        work,
        folder,
        command,
        by: None,
        from: None,
        asked_by: None,
        quest: None,
        proven: false,
        made: false,
        made_alike: false,
        act: None,
        fed: None,
        asked_on: None,
        commit: None,
        stranger: stranger::Whose::Own,
        laid: None,
        ran: None,
        cores: None,
    }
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
/// of anyone's but the one `given`, a folder under its name, through
/// no shell and no launcher, handing what it says
/// to `ran` as it says it and then how it ended. Once `ran`'s reader
/// lets go it stops those words, in the process group they lead; what
/// they started as another account, as root where they reach it, is
/// not the node's to signal, and runs on.
pub async fn declared(words: Vec<String>, given: Option<Variable>, ran: mpsc::Sender<Ran>) {
    let ended = match alone(&words, given.as_ref()).and_then(|mut run| run.spawn()) {
        Ok(child) => follow(child, &ran, false).await,
        Err(error) => Some(Ran::Failed(format!("it didn't start: {error}"))),
    };
    if let Some(ended) = ended {
        // A reader that let go meanwhile hears nothing.
        let _ = ran.send(ended).await;
    }
}

/// The one variable [`declared`] gives what it runs, and the folder
/// it holds.
pub type Variable = (&'static str, PathBuf);

/// `words` to start as [`declared`] runs them: in a process group of
/// its own, in the root folder, its environment `given` alone.
fn alone(words: &[String], given: Option<&Variable>) -> io::Result<tokio::process::Command> {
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
        .envs(given.map(|(name, folder)| (name, folder)))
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
mod tests;
