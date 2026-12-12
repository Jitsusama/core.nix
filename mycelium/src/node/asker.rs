//! Who asks the node to steer: whether the process at a client's end runs
//! as one of the machine's agents, which may say things to a session but
//! never as the person.
//!
//! Only the person's own login speaks as the person, but a steer names who
//! it is from itself, so any process of the person's account could claim
//! to be them. The kernel says which process is at a client's end; on
//! Linux its control group says which unit of the person's service
//! manager runs it, and the machine runs its agents in units of their own:
//! pi's hosts, each held session's scope, and the queues their commands
//! wait in. A process with pi among its forebears is an agent's too, as a
//! session started in a terminal rather than held is, and on a Mac, which
//! has no control groups, that is all there is to tell.
//!
//! This is a fence against habit and mistakes, not a boundary. Within one
//! account every check a process could make of another is forged by one
//! set on it: a command may move itself into a unit of its own, as
//! `systemd-run --user --scope` does, or fork twice so pi is no longer
//! among its forebears, or write a session's inbox itself. What keeps an
//! agent from the person's voice is what it can reach: commands fenced
//! away from the node's socket and the inboxes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::declared::Kind;
use crate::placement::DeclaredFence;
use crate::steer::claims_the_person;
use crate::wire::By;

/// How the names of the units the machine runs its agents in begin, below
/// the person's service manager's own unit: pi's hosts, the scope each
/// held session runs in, and the queues agents' commands wait their turn
/// in, here or for a builder elsewhere. The rest of `agents.slice` is the
/// person's as much as theirs: their own terminals, the node and its
/// links run there.
const AGENTS_UNITS: [&str; 4] = [
    "agents.slice/pi-host-",
    "agents.slice/mycelium-pi-",
    "jobs.slice/",
    "offload.slice/",
];

/// The name pi's own process goes by.
const PI: &str = "pi";

/// The name a pi host's process goes by where no agent's unit tells it,
/// as on a Mac, whose host launchd runs as the person's account, so its
/// conversations' commands are told by it as an agent's. Its runtime runs
/// it on a node of its own, kept in a folder of this name, so `ps` lists
/// it as that folder's `node` ([`listing`]).
const PI_HOST: &str = "pi-host";

/// How many forebears are looked through at most, so a chain the kernel
/// tells wrong can't hold a steer up for long.
const FOREBEARS: usize = 64;

/// Where `ps` is found under the folder a machine's tools are in.
const PS: &str = "bin/ps";

/// Where `lsof` is found under the folder a machine's tools are in.
const LSOF: &str = "usr/sbin/lsof";

/// How long a machine's tool is given, one still running then being
/// killed. `ps` and `lsof` answer in well under a second, and one
/// that answers
/// nothing would hold the thread that asked for as long as it ran.
/// It bounds a tool a kill ends. One the kernel can't end, as `lsof`
/// may be on a mount that answers nothing, holds whoever asked
/// [`KILLED_FOR`] longer and no more ([`left_at_its_time`]).
const PATIENCE: Duration = Duration::from_secs(5);

/// How long a tool that was killed is waited on to end before it is
/// left to a thread of its own. A kill the kernel can carry out ends
/// a tool well inside it.
const KILLED_FOR: Duration = Duration::from_secs(1);

/// How often a tool that has said all it will is looked at for
/// having ended.
const LOOKED_AT_EVERY: Duration = Duration::from_millis(5);

/// How many of one of a machine's tools, its `ps` or its `lsof`,
/// this node may have asked and not be done with at once
/// ([`Tools`]), those it left running past their time among them.
/// A machine in good health has a few for a moment; one whose tools
/// hang, as on a mount that answers nothing, would otherwise gain
/// two threads and a pipe's end for each ask with no bound.
const TOOLS_AT_MOST: usize = 64;

/// How often at most the log is told that a count of tools is full
/// ([`Tools::says_full`]), since each ask that meets it full would
/// otherwise write a line.
const FULL_SAID_EVERY: Duration = Duration::from_secs(60);

/// The tools this node has asked and isn't done with yet: each one
/// from before it is started until it was waited for and what reads
/// its output read it to the end, so one left running past its time
/// ([`left_at_its_time`]), or whose output something it started
/// still holds open, is counted for as long as it keeps a thread.
#[derive(Debug, Clone)]
struct Tools {
    /// Which tool it counts, as the log names it.
    of: &'static str,
    /// What it counts now.
    kept: Arc<Kept>,
    /// How many there may be.
    at_most: usize,
    /// How long an ask that finds as many waits for a place
    /// ([`Self::a_place`]).
    waits: Duration,
}

/// The node's one count of the tool named: a copy of it, which
/// counts with every other. Under test it is the thread's own.
macro_rules! node_counts {
    ($of:literal) => {{
        #[cfg(not(test))]
        {
            static TOOLS: std::sync::LazyLock<Tools> =
                std::sync::LazyLock::new(|| Tools::counting($of, TOOLS_AT_MOST, PATIENCE));
            TOOLS.clone()
        }
        #[cfg(test)]
        {
            thread_local! {
                static TOOLS: Tools = Tools::counting($of, TOOLS_AT_MOST, Duration::ZERO);
            }
            TOOLS.with(Clone::clone)
        }
    }};
}

/// What a node counts of its [`Tools`].
#[derive(Debug, Default)]
struct Kept {
    /// How many are asked and not done with.
    asked: AtomicUsize,
    /// How many of those it left running past their time
    /// ([`left_at_its_time`]).
    left: AtomicUsize,
    /// When the log was last told there were as many as may be.
    full_said: Mutex<Option<Instant>>,
}

impl Tools {
    /// A count of its own of the tool `of`, of `at_most` at once,
    /// where an ask that finds as many waits `waits` for a place.
    fn counting(of: &'static str, at_most: usize, waits: Duration) -> Self {
        Self {
            of,
            kept: Arc::default(),
            at_most,
            waits,
        }
    }

    /// A count of its own, of `at_most` tools at once, where an ask
    /// that finds as many waits for none.
    #[cfg(test)]
    fn at_most(at_most: usize) -> Self {
        Self::counting("tool", at_most, Duration::ZERO)
    }

    /// The node's count of the `ps` it asks, of [`TOOLS_AT_MOST`],
    /// where an ask waits [`PATIENCE`] for a place. Under test each
    /// thread has a count of its own that waits for none, so a case
    /// may fill it and no case meets another's.
    fn of_ps() -> Self {
        node_counts!("ps")
    }

    /// The node's count of the `lsof` it asks, of [`TOOLS_AT_MOST`]
    /// too and apart from that of `ps`: an `lsof` reads the files a
    /// process holds, so it is the one a mount that answers nothing
    /// hangs, and as many of them as may be left then leave `ps`,
    /// which reads no mount, asked as before.
    fn of_lsof() -> Self {
        node_counts!("lsof")
    }

    /// This count, counting with every copy of it as before, for an
    /// ask that waits for no place: one the node asks on its own
    /// thread, where a wait would hold its other work up.
    fn at_once(&self) -> Self {
        Self {
            waits: Duration::ZERO,
            ..self.clone()
        }
    }

    /// Counts one tool more, until what is answered and each copy of
    /// it is dropped: none where there are as many as may be.
    fn one_more(&self) -> Option<Arc<Counted>> {
        let mut asked = self.kept.asked.load(Ordering::SeqCst);
        while let Err(now) = self.kept.asked.compare_exchange(
            asked,
            (asked < self.at_most).then_some(asked + 1)?,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            asked = now;
        }
        Some(Arc::new(Counted(Arc::clone(&self.kept))))
    }

    /// Counts one tool more as [`Self::one_more`] does, waiting for
    /// a place where there are as many as may be: `rests` between
    /// two looks, for as long as this count waits, while any tool
    /// counted wasn't left yet, since one inside its time gives its
    /// place back or is left. So asks that come together wait their
    /// turn and aren't told nothing. None once the wait is over, and
    /// at once where every tool counted was left.
    fn a_place(&self, mut rests: impl FnMut()) -> Option<Arc<Counted>> {
        let asked = Instant::now();
        loop {
            if let Some(counted) = self.one_more() {
                return Some(counted);
            }
            let left = self.kept.left.load(Ordering::SeqCst);
            if left >= self.at_most || asked.elapsed() >= self.waits {
                return None;
            }
            rests();
        }
    }

    /// Tells the log that no tool more is asked, with how many are
    /// counted and how many of those were left running past their
    /// time: once in [`FULL_SAID_EVERY`].
    fn says_full(&self) {
        let mut last = self
            .kept
            .full_said
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if last.is_some_and(|at| at.elapsed() < FULL_SAID_EVERY) {
            return;
        }
        *last = Some(Instant::now());
        said!(
            "this node asks no {} just now: {} are asked and not done with, {} of them left \
             running past their time, and it asks no more than {} at once, so one more is told \
             nothing of until one of those ends. One left that nothing waits for ends only as \
             this node does",
            self.of,
            self.kept.asked.load(Ordering::SeqCst),
            self.kept.left.load(Ordering::SeqCst),
            self.at_most
        );
    }

    /// How many are counted now.
    #[cfg(test)]
    fn now(&self) -> usize {
        self.kept.asked.load(Ordering::SeqCst)
    }
}

/// One tool counted among [`Tools`], for as long as this is kept.
#[derive(Debug)]
struct Counted(Arc<Kept>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.asked.fetch_sub(1, Ordering::SeqCst);
    }
}

/// One counted tool left running past its time, for as long as this
/// is kept.
#[derive(Debug)]
struct Left(Arc<Counted>);

impl Left {
    /// `counted` as left, from now.
    fn of(counted: Arc<Counted>) -> Self {
        counted.0.left.fetch_add(1, Ordering::SeqCst);
        Self(counted)
    }
}

impl Drop for Left {
    fn drop(&mut self) {
        self.0.0.left.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What came of asking one of a machine's tools ([`asks`]).
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    /// It ended well inside its time, having written this.
    Wrote(Vec<u8>),
    /// It was asked and tells nothing: it couldn't be started, ended
    /// badly, or was cut off at its time.
    Nothing,
    /// It wasn't asked, or nothing could hear it: the node has as
    /// many tools as it may ([`Tools`]) and none gave its place back
    /// inside the wait for one, or no thread could be
    /// started to read what it wrote. That is the node's own lack
    /// and no word of the machine's, and it passes: asked again, the
    /// tool may tell.
    Unasked,
}

/// Where a tool's output goes once it is read to its end.
type Heard = std::sync::mpsc::Sender<std::io::Result<Vec<u8>>>;

/// The months, as `ps` names them where it is asked in the C locale.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// What an unattended machine tells of whoever asks: an agent, since no
/// person works there.
const UNATTENDED: &str = "a process on a machine no person works on";

/// Where a machine tells who runs each of its processes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Processes {
    /// Linux's `/proc`, or a stand-in for it: each process's control
    /// group, name and parent.
    Folder(PathBuf),
    /// What `ps` lists, as on a Mac, which has no `/proc`: each process's
    /// name and parent. It holds the folder the machine's tools are
    /// found under, `/` on a machine itself, so a stand-in can lay its
    /// own there.
    Listed(PathBuf),
    /// Those of a machine no person works on, as in a cell lent from a
    /// basin, which tells every process that asks as an agent's: the node
    /// there runs as fenced as the agents beside it, below no agent's
    /// unit, so nothing else would tell them from the person, who reaches
    /// it only over a link. What the kernel tells beyond who asks, such as
    /// when a process started, is read from those it holds.
    Unattended(Box<Processes>),
}

impl Processes {
    /// This machine's own.
    #[must_use]
    pub fn here() -> Self {
        if cfg!(target_os = "linux") {
            Self::Folder("/proc".into())
        } else {
            Self::Listed("/".into())
        }
    }

    /// These, on a machine no person works on.
    #[must_use]
    pub fn unattended(self) -> Self {
        match self {
            Self::Unattended(_) => self,
            kernel => Self::Unattended(Box::new(kernel)),
        }
    }

    /// Whether no person works on this machine.
    #[must_use]
    pub const fn is_unattended(&self) -> bool {
        matches!(self, Self::Unattended(_))
    }

    /// Where the kernel tells of these processes, whoever works here.
    #[must_use]
    pub fn kernel(&self) -> &Self {
        match self {
            Self::Unattended(kernel) => kernel.kernel(),
            kernel => kernel,
        }
    }

    /// Whether process `pid` is `forebear` or runs below it, as far as its
    /// forebears can be read.
    #[must_use]
    pub fn runs_below(&self, pid: i32, forebear: i32) -> bool {
        self.lineage(pid).contains(&forebear)
    }

    /// Whether process `pid` is one a pi started by itself and fenced
    /// in nothing: the kernel names its parent `pi`, so no shell,
    /// spawner or bubblewrap stands between them, and says it may
    /// still gain privileges, which no command the harness fences
    /// may, since bubblewrap and Landlock each bar that. False where
    /// either can't be read, where the kernel says nothing of
    /// privileges, and where the node reads no kernel's folder of
    /// processes, as on a Mac. A pi that is itself barred, as one a
    /// fence started whole, starts none that reads so. A command of a
    /// session whose commands run in no fence reads so where it takes
    /// its shell's place, and nothing holds such a session already.
    #[must_use]
    pub fn started_by_pi_unfenced(&self, pid: i32) -> bool {
        let Self::Folder(procs) = self.kernel() else {
            return false;
        };
        status_of(&procs.join(pid.to_string())).is_ok_and(|status| {
            let gains = status
                .lines()
                .find_map(|line| line.strip_prefix("NoNewPrivs:"))
                .is_some_and(|value| value.trim() == "0");
            gains && named(&status).is_some_and(|(_, parent)| named_pi(procs, parent))
        })
    }

    /// Those of `pids` that no process has, by the kernel's word: an
    /// id it keeps no folder for where it tells of each process in
    /// one, or one its `ps`, asked once for them all, lists others
    /// and not it. None where that folder is none, or the `ps` told
    /// of no process or wasn't asked, which says nothing of any; and
    /// one that runs with no forebear left is no less a process.
    #[must_use]
    pub fn gone(&self, pids: &[i32]) -> Vec<i32> {
        let unheld = |held: &dyn Fn(i32) -> bool| -> Vec<i32> {
            (pids.iter().copied()).filter(|pid| !held(*pid)).collect()
        };
        match self.kernel() {
            Self::Folder(procs) if procs.is_dir() => unheld(&|pid| {
                let none = fs::symlink_metadata(procs.join(pid.to_string()))
                    .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
                !none
            }),
            Self::Listed(root) => {
                let Some(mut ps) = tool(root, PS) else {
                    return Vec::new();
                };
                ps.args(["-axo", "pid=,ppid=,comm="]);
                let listed = wrote(ps).map(|wrote| listing(&String::from_utf8_lossy(&wrote)));
                match listed {
                    Ok(listed) if !listed.is_empty() => unheld(&|pid| listed.contains_key(&pid)),
                    _ => Vec::new(),
                }
            }
            Self::Folder(_) | Self::Unattended(_) => Vec::new(),
        }
    }

    /// Process `pid` and each of its forebears in turn, as far as can be
    /// read, nearest first: `pid` alone where its line wasn't
    /// listed ([`Self::line_asked`]).
    pub(super) fn lineage(&self, pid: i32) -> Vec<i32> {
        self.line_asked(pid).unwrap_or_else(|_| vec![pid])
    }

    /// Process `pid` and each of its forebears in turn, as far as can be
    /// read, nearest first.
    ///
    /// # Errors
    ///
    /// Where a machine that tells of its processes by its tools
    /// listed none of them: its `ps` was never asked
    /// ([`Lack::Unasked`]), the node's own lack, or it has none, or
    /// the one asked told nothing, or listed others and left `pid`
    /// itself out ([`Lack::Untold`]). None of them is a word that
    /// `pid` has no forebear.
    fn line_asked(&self, pid: i32) -> Result<Vec<i32>, Lack> {
        let walk = |process: &dyn Fn(i32) -> Option<i32>| {
            let mut lineage = vec![pid];
            let mut at = pid;
            while lineage.len() < FOREBEARS {
                match process(at) {
                    Some(parent) if parent > 1 => {
                        lineage.push(parent);
                        at = parent;
                    }
                    _ => break,
                }
            }
            lineage
        };
        Ok(match self.kernel() {
            Self::Folder(procs) => walk(&|process| {
                let status = status_of(&procs.join(process.to_string())).ok()?;
                named(&status).map(|(_, parent)| parent)
            }),
            Self::Listed(root) => {
                let mut ps = tool(root, PS).ok_or(Lack::Untold)?;
                ps.args(["-axo", "pid=,ppid=,comm="]);
                let listed = listing(&String::from_utf8_lossy(&wrote(ps)?));
                // A true listing holds the asker while its
                // connection lives.
                if !listed.contains_key(&pid) {
                    return Err(Lack::Untold);
                }
                walk(&|process| listed.get(&process).map(|(_, parent)| *parent))
            }
            Self::Unattended(_) => vec![pid],
        })
    }

    /// The session process `pid` says it runs for, as the harness tells
    /// each command it runs in its environment; a Mac's `ps` won't say.
    fn named_session(&self, pid: i32) -> Option<String> {
        let Self::Folder(procs) = self.kernel() else {
            return None;
        };
        began_with(procs, pid, b"PI_SESSION_ID=")
    }

    /// The session the host at process `host`, by its id and its start in
    /// ticks after boot, registered the spawner below it, in the lineage
    /// of `asker`, by its id and its start as read when the node took its
    /// connection, for,
    /// as [`Spawners::register`] took the host's word.
    ///
    /// A spawner's own process, its name or its command line, proves
    /// nothing: the host runs some commands an agent chose as its own
    /// children, which may run pi-spawner naming any session. So only
    /// the host's word counts, kept by the spawner's id and start. The
    /// host's and the asker's starts are read before and after, so a host
    /// gone and its id reused names nothing, nor does a connection held
    /// open past its process's end once another takes its id; and each
    /// process from the asker up started no earlier than its parent, so a
    /// forebear's id reused while the line was read breaks it.
    fn spawned_for(
        &self,
        asker: (i32, u64),
        host: (i32, u64),
        spawners: &Spawners,
    ) -> Option<String> {
        let Self::Folder(procs) = self else {
            return None;
        };
        // Read at each proof, not only as the host said it, since a spawner
        // taken while tracing was shut proves nothing once it opens.
        if tracing_open(procs).is_some() {
            return None;
        }
        let unchanged =
            || started(procs, host.0) == Some(host.1) && started(procs, asker.0) == Some(asker.1);
        let lineage = self.lineage(asker.0);
        let at = lineage.iter().position(|process| *process == host.0)?;
        let spawner = *lineage.get(at.checked_sub(1)?)?;
        let starts: Vec<u64> = lineage
            .get(..=at)?
            .iter()
            .map(|process| started(procs, *process))
            .collect::<Option<_>>()?;
        let in_order = starts.windows(2).all(|pair| pair[0] >= pair[1]);
        if !unchanged() || !in_order || starts.first() != Some(&asker.1) {
            return None;
        }
        let session = spawners.serves((spawner, starts[at - 1]), host)?;
        (started(procs, spawner) == Some(starts[at - 1]) && unchanged()).then_some(session)
    }

    /// Whether this node would take pi host `host`'s word for a spawner:
    /// only on a machine whose process folder it reads, neither a Mac nor
    /// one run unattended, and there only while none may trace another of
    /// its user and the host's own process stands closed: its command
    /// line and environment read, its inspector shut, and none of
    /// [`LOADS_CODE`] set to load code into it. Where such a
    /// machine's node wouldn't, no spawner is ever said for the host, so
    /// what runs below one is told the host's one session, as before
    /// spawners were said; a session a host holds on a Mac is told
    /// none.
    fn takes_word_of(&self, host: i32) -> bool {
        let Self::Folder(procs) = self else {
            return false;
        };
        tracing_open(procs).is_none() && inspector_open(procs, host).is_none()
    }

    /// Whether process `asker` runs below a `pi-spawner` that is a child of
    /// process `host`, read from the kernel, where only a process's own
    /// threads may change its name. None where it can't be told: the
    /// lineage, read again, no longer reaches the host, or that child's
    /// name can't be read. On a Mac or a machine run unattended, where no
    /// spawner is ever said, it is below none. It is asked only where this
    /// node takes the host's word, as [`Self::takes_word_of`] says what is
    /// told elsewhere.
    fn below_a_spawner(&self, asker: i32, host: i32) -> Option<bool> {
        let Self::Folder(procs) = self else {
            return Some(false);
        };
        let lineage = self.lineage(asker);
        let at = lineage.iter().position(|process| *process == host)?;
        let Some(child) = at.checked_sub(1).and_then(|below| lineage.get(below)) else {
            // The host asks for itself.
            return Some(false);
        };
        let status = status_of(&procs.join(child.to_string())).ok()?;
        named(&status).map(|(name, _)| name == SPAWNER)
    }

    /// What is told of process `pid`. Where the machine's tools list
    /// its processes, as on a Mac, no unit is read, so it is told by
    /// its forebears alone ([`forebears`]), and a `ps` that can't be
    /// run, or goes on past its time ([`ran`]), tells nothing. That
    /// is the Mac's known limit: a process an agent leaves behind,
    /// its parent gone and process 1 its parent now, has no pi among
    /// its forebears and is told as the person. Nothing there tells
    /// the person's own shell from such an orphan in a way a process
    /// of the account can't forge, and a mark that would (a terminal
    /// it leads, say) would refuse what the person starts from no
    /// terminal. On Linux the agents' unit is read first, so one
    /// left behind is still an agent's while it stays in its unit.
    fn tell(&self, pid: i32) -> Told {
        self.told(pid, &Tools::of_ps())
    }

    /// The agents' unit process `pid` runs in, as its control group
    /// names it ([`agents_unit`]): none where it names none or can't
    /// be read, and none on a machine that reads no control groups
    /// or that no person works on, where an asker is told as an
    /// agent's by other things than its unit.
    fn unit_of(&self, pid: i32) -> Option<String> {
        let Self::Folder(procs) = self else {
            return None;
        };
        let cgroup = fs::read_to_string(procs.join(pid.to_string()).join("cgroup")).ok()?;
        agents_unit(&cgroup)
    }

    /// What [`Self::tell`] tells of process `pid`, where a machine's
    /// `ps` is asked under the count `tools`.
    fn told(&self, pid: i32, tools: &Tools) -> Told {
        match self {
            Self::Folder(procs) => {
                let cgroup = fs::read_to_string(procs.join(pid.to_string()).join("cgroup")).ok();
                if let Some(unit) = cgroup.as_deref().and_then(agents_unit) {
                    return Told::Agent(unit);
                }
                forebears(pid, |process| {
                    let status = status_of(&procs.join(process.to_string())).ok()?;
                    named(&status).map(|(name, parent)| (name.to_owned(), parent))
                })
            }
            Self::Listed(root) => {
                let Some(mut ps) = tool(root, PS) else {
                    return Told::Untold;
                };
                ps.args(["-axo", "pid=,ppid=,comm="]);
                told_as_listed(pid, asks(ps, tools, read_apart))
            }
            Self::Unattended(_) => Told::Agent(UNATTENDED.to_owned()),
        }
    }
}

/// Who owns a session, as its presence claims it, which the session
/// writes itself and so proves nothing until the kernel and its host
/// back it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// The session's own id.
    pub session: String,
    /// The process it says owns it.
    pub pid: Option<i32>,
    /// When it says that process started, in the kernel's clock ticks
    /// since boot, which tells one process from a later one given its id.
    pub start_ticks: Option<u64>,
    /// When it says that process started, in milliseconds since 1970,
    /// which is all a presence says of it where the kernel counts no
    /// ticks, as on a Mac.
    pub started_at: Option<i64>,
    /// The pi host it says holds it, by its key, when one does.
    pub host: Option<String>,
}

impl Claim {
    /// The claim `presence`, filed under the session id `filed`, makes, if
    /// it names its session. Pi files each presence under its own
    /// session's id, so one filed under another names no owner: it is
    /// forged, though it still counts toward a session claimed twice.
    #[must_use]
    pub fn of(filed: &str, presence: &Value) -> Option<Self> {
        let session = presence.get("session")?.as_str()?.to_owned();
        let owner = presence.get("owner").filter(|_| session == filed);
        let field = |key: &str| owner.and_then(|owner| owner.get(key));
        Some(Self {
            session,
            pid: field("pid")
                .and_then(Value::as_i64)
                .and_then(|pid| i32::try_from(pid).ok()),
            start_ticks: field("startTicks").and_then(Value::as_u64),
            started_at: field("startedAt").and_then(Value::as_i64),
            host: field("host").and_then(Value::as_str).map(str::to_owned),
        })
    }
}

/// The owners `claims` prove, each session and its process, from records
/// no session writes. A claim counts only where its process started when
/// it says, as the kernel tells it, so a later process given the same id
/// isn't taken for it. One a pi host holds counts only where the host's
/// own record, in `hosts`, lists the session; one held by no host only
/// where its process is pi's own and no other session claims it. Either
/// way, its process must hold the session's log in `logs` open, as pi
/// does for each session it owns. Refused
/// outright when two claims name one session, as one forged to borrow
/// another's name would. Where the machine tells of its processes by
/// its tools, as a Mac does, whose kernel counts no ticks, a claim is
/// proved as [`proved_listed`] proves it.
///
/// Like [`session_of`], this fences habit: a session's own process may
/// write another's presence, with its process's start, and open its log,
/// while that one isn't running.
///
/// # Errors
///
/// When a session is claimed twice, or no claim can be proved here, as
/// where a Mac's processes can't be listed.
pub fn proved(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
) -> Result<Vec<(String, i32)>, String> {
    let mut seen = std::collections::BTreeSet::new();
    if let Some(twice) = claims
        .iter()
        .find(|claim| !seen.insert(claim.session.as_str()))
    {
        return Err(format!(
            "two presences here claim the session {}, so who owns it can't be told and no \
             carry is ordered",
            twice.session
        ));
    }
    let logs = fs::canonicalize(logs).unwrap_or_else(|_| logs.to_owned());
    let procs = match processes.kernel() {
        Processes::Folder(procs) => procs,
        Processes::Listed(root) => return proved_listed(claims, root, &logs),
        Processes::Unattended(_) => {
            return Err(
                "this machine can't say when a process started, so who owns a session can't \
                 be proved and no carry is ordered"
                    .to_owned(),
            );
        }
    };
    let unhosted = |pid: i32| {
        claims
            .iter()
            .filter(|claim| claim.host.is_none() && claim.pid == Some(pid))
            .count()
    };
    Ok(claims
        .iter()
        .filter_map(|claim| {
            let (pid, ticks) = (claim.pid?, claim.start_ticks?);
            if started(procs, pid)? != ticks {
                return None;
            }
            let held = match &claim.host {
                Some(host) => hosts_session(hosts, host, pid, ticks, &claim.session),
                None => named_pi(procs, pid) && unhosted(pid) == 1,
            };
            (held && holds_log(procs, pid, &logs, &claim.session))
                .then(|| (claim.session.clone(), pid))
        })
        .collect())
}

/// What the harness names a session's fence by, in the environment its
/// pi starts with.
const SANDBOX: &[u8] = b"PI_SANDBOX=";

/// The name the agent fence's bubblewrap runs as, below the pi whose
/// command it fences.
const BWRAP: &str = "bwrap";

/// The processes the agent fence's bubblewrap is started through below
/// the pi it fences: the host's spawner and the shell that runs each
/// command. A bubblewrap reached through anything else, such as a test
/// suite's own under a command the agent ran, is that command's, and
/// says nothing of the fence the agent runs in (85PKB2, 23 November).
/// This is the fence's contract with the node: a fence putting another
/// program before its bubblewrap reads its sessions unfenced (ISXEG8).
const FENCED_THROUGH: &[&str] = &[SPAWNER, "bash", "sh"];

/// How many processes are looked through at most for those below a pi,
/// in all, so a machine running a great many can't hold a carry up for
/// long.
const LOOKED_THROUGH: usize = 65_536;

/// How many times a process's threads are listed at most for one look
/// below it ([`listings_agreed`]).
const THREADS_LISTED: usize = 4;

/// How much a children file is asked for at each read. The kernel finds
/// each read's first child again by its place in the list, so a sibling
/// that ends between two reads can hide one after it. Std's reading of a
/// file that says it is empty starts with a read of 32 bytes, a few ids,
/// and asking for this much at once leaves that only to a process with
/// more children than the kernel gives in one read, a page of them.
const CHILDREN_READ: usize = 64 * 1024;

/// The fence `session` shows it runs in, by what its owner's process
/// holds, proved as [`proved`] proves it, and never by the session's own
/// presence: `PI_SANDBOX` in the environment that process began with,
/// which pi never changes there and no command it fences can reach; and,
/// where that pi owns this session alone, a bubblewrap started below it
/// through its spawner and shells alone ([`FENCED_THROUGH`]), as only the
/// agent fence starts one. The harness fences each command
/// rather than pi itself, so pi's own seccomp, `no_new_privs` and mount
/// namespace say nothing of the fence it gives its commands, and the
/// strict fence's Landlock leaves nothing past each command it runs. A
/// pi host's environment and commands are those of every session it
/// holds, so a hosted session's fence is the one its host's record
/// names for it, as [`hosted_fence`] reads it.
///
/// A pi that is itself fenced was started by something a fence held, as
/// a fenced session's command or a room's lane starts one, and its own
/// environment may name no fence. So the owner's line is read up as
/// [`judge`] reads an asker's ([`Line`]): a bubblewrap above it, being
/// barred from gaining privileges where the node isn't, and seeing
/// other mounts than the node each show a fence, and it is held to the
/// fence of the session proved on its forebear, the strictest of them
/// where that forebear is a pi host holding several. A bubblewrap
/// below such a session is at least the agent fence; any other mark,
/// or a bubblewrap no session stands above, is the strictest.
///
/// # Errors
///
/// Where who owns `session` can't be proved, or its process can't be
/// read, as on a Mac, whatever is proved of its owner there, or its
/// host's record names no fence for it, or a forebear or a
/// mark of its line can't be read, since then the fence it runs in
/// can't be told. So too where the look below its process couldn't
/// read all it had to ([`Tree::fences_below`]) and neither it nor its
/// line shows a fence otherwise, or where a session proved on a
/// forebear shows none by its own process and the look below that
/// couldn't.
pub fn shown_fence(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    session: &str,
) -> Result<Kind, String> {
    shown_fence_by(claims, processes, hosts, logs, session).map(|shown| shown.fence)
}

/// What one look proved as it told a session's fence
/// ([`shown_fence_by`], [`held_fence`]): one proof, so whoever needs
/// more than the fence reads all of it of one moment.
#[derive(Debug)]
pub struct Shown {
    /// The fence the session runs in.
    pub fence: Kind,
    /// The process proved to own the session, which that fence was
    /// read of.
    pub pid: i32,
    /// The processes the same proof proved to own the other sessions
    /// here.
    pub beside: Vec<i32>,
}

impl Shown {
    /// What the look proved: `fence`, read of the process `owners`
    /// names as owning `session`, `pid`.
    fn of(fence: Kind, pid: i32, owners: &[(String, i32)], session: &str) -> Self {
        let others = owners.iter().filter(|(owned, _)| owned != session);
        Self {
            fence,
            pid,
            beside: others.map(|(_, pid)| *pid).collect(),
        }
    }
}

/// The fence [`shown_fence`] tells of `session`, with the rest that
/// one proof proved ([`Shown`]).
///
/// # Errors
///
/// Wherever [`shown_fence`] says.
pub fn shown_fence_by(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    session: &str,
) -> Result<Shown, String> {
    let unproved = || {
        format!("who owns {session} can't be proved here, so the fence it runs in can't be told")
    };
    let Processes::Folder(procs) = processes.kernel() else {
        return Err(unproved());
    };
    let owners = proved(claims, processes, hosts, logs)?;
    let pid = owners
        .iter()
        .find_map(|(owned, pid)| (owned == session).then_some(*pid))
        .ok_or_else(unproved)?;
    let beside = Beside {
        tree: &Tree::of(procs),
        owners: &owners,
        claims,
        weighs_bubblewrap: true,
        began: &Began::default(),
        lines: RefCell::default(),
    };
    told_fence(procs, hosts, &beside, session, pid)
        .map(|fence| Shown::of(fence, pid, &owners, session))
}

/// The fence each session here shows it runs in, as [`shown_fence`] tells
/// it, for every session whose owner is proved and holds no other, read
/// below each owner alone. None where who owns
/// what can't be told. A bubblewrap below a pi host whose record names
/// another session isn't weighed here: what this look finds is kept as
/// the strictest each session was seen in, for good, and a sibling's
/// bubblewrap outliving its session, or running before it is proved,
/// would keep a session read fenced that isn't. A carry's own look
/// weighs it ([`shown_fence`]). Below a host whose record names this
/// session alone it is weighed, since no sibling can explain it, so a
/// record forged for a pi that hosts nothing is kept fenced.
///
/// It runs each time the sessions here move, many times a minute, so each
/// environment is read once for each process, as `began` keeps it,
/// processes are looked through only below each owner ([`Tree::of`]),
/// and the line above an owner is read once for all the sessions it
/// holds. Below a pi host that holds several sessions a pi is held to
/// the loosest of them that could have started it, never a sibling's
/// strictest, for the same cause ([`Beside::held_below`]); and a mark
/// that can't be read leaves a session out rather than strict, as does
/// a look below it that couldn't tell where no fence shows otherwise.
pub fn shown_fences(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    began: &Began,
) -> std::collections::BTreeMap<String, Kind> {
    began.keep_only(claims, Instant::now());
    let Processes::Folder(procs) = processes.kernel() else {
        return std::collections::BTreeMap::new();
    };
    let Ok(owners) = proved(claims, processes, hosts, logs) else {
        return std::collections::BTreeMap::new();
    };
    let tree = Tree::of(procs);
    let beside = Beside {
        tree: &tree,
        owners: &owners,
        claims,
        weighs_bubblewrap: false,
        began,
        lines: RefCell::default(),
    };
    owners
        .iter()
        .filter_map(|(session, pid)| {
            let shown = told_fence(procs, hosts, &beside, session, *pid).ok()?;
            Some((session.clone(), shown))
        })
        .collect()
}

/// A hold this node started and still remembers starting, for telling
/// the fence of a session on a machine where none can be read off a
/// process ([`held_fence`]): what the node itself knew as it started
/// the hold, never what stands in the folder of holds, which a fenced
/// command of the node's own account may write on a Mac.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HoldStarted {
    /// The hold's id.
    pub id: String,
    /// Its holder's process, as the node's own start of it told.
    pub holder: i32,
    /// When that process started, in the words the machine's `ps`
    /// gave while the holder was still the node's own unwaited child
    /// ([`started_as`]): an id alone is given again to a later
    /// process, and no later process started when this one did. None
    /// where `ps` didn't list it then, or the hold was kept by a node
    /// that kept no start: such a hold is told by its holder's id
    /// alone, and only where it was started in a fence, since a
    /// later process read as below it is then told tighter than it
    /// runs and never looser.
    #[serde(default)]
    pub started: Option<String>,
    /// The fence the hold runs in at least: the stricter of the one
    /// the node judged the start in and the one the start named for
    /// itself.
    pub fence: Kind,
}

/// The fence `session` is held in on a machine that tells of its
/// processes by its tools, as a Mac does. Nothing read off a process
/// shows a fence there: a sandbox profile is kept by all that runs
/// below it and no tool of the machine says a process has one, a
/// parent's end takes a process off its line, and `ps` tells nothing
/// of an environment. So the fence told is never the session's to
/// show. It is the fence this node judged the start of the hold the
/// session's process runs in ([`HoldStarted`]), the strictest where
/// it runs in several, and a session whose process runs in no hold
/// the node remembers starting is told nothing of.
///
/// Who owns `session` is proved as [`proved`] proves it there, which
/// fences habit alone, so what is told is the fence of whichever
/// process keeps pi's habit for it: a process below a hold is held to
/// that hold whatever session it claims. Its line is then read from
/// `ps`, asked for each process's id and its parent's and nothing
/// else, so no word a process chose is read ([`parents_listed`]), and
/// asked twice, the two having to tell the same line. A hold counts
/// where its holder is on that line: the process that holds its id
/// and started when the holder did, in the very words `ps` gave of
/// it as the hold was remembered ([`starts_listed`]). So a holder
/// that ended, its id taken again by a later process, is no hold of
/// that process's line, but for one that took the id inside the
/// second the holder started in. A hold remembered with no start
/// counts by its holder's id alone where it was started in a fence,
/// which can only tighten what is told, and is no hold where it was
/// started in none.
///
/// On a Mac whose pi lays its own profile round each command the
/// fence told is the one pi was told to keep, not one that holds pi,
/// as on Linux.
///
/// With the fence it gives the rest its one proof proved
/// ([`Shown`]), as [`shown_fence_by`] does where the kernel is read.
///
/// # Errors
///
/// Off such a machine, where [`shown_fence`] reads the kernel. Where
/// who owns `session` can't be proved. And wherever the line leaves a
/// doubt, so none is ever read as a looser fence: `ps` can't be run,
/// ends badly, runs past its time or lists anything but two numbers
/// a line, or a process twice; a process on the line isn't listed;
/// the line is longer than [`FOREBEARS`]; the two listings tell two
/// lines; the starts can't be listed, or list no process by a
/// remembered holder's id that the line held; or the line ends at
/// the first process with no remembered holder on it.
pub fn held_fence(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    holds: &[HoldStarted],
    session: &str,
) -> Result<Shown, String> {
    let unproved = || {
        format!("who owns {session} can't be proved here, so the fence it runs in can't be told")
    };
    let Processes::Listed(root) = processes.kernel() else {
        return Err(unproved());
    };
    let owners = proved(claims, processes, hosts, logs)?;
    let pid = owners
        .iter()
        .find_map(|(owned, pid)| (owned == session).then_some(*pid))
        .ok_or_else(unproved)?;
    let untold = |why: String| format!("{why}, so the fence {session} runs in can't be told");
    held_on_line(root, pid, holds)
        .map_err(|doubt| untold(doubt.why))?
        .fence
        .ok_or_else(|| {
            untold(format!(
                "its process {pid} runs in no hold this node remembers starting"
            ))
        })
        .map(|fence| Shown::of(fence, pid, &owners, session))
}

/// The fences [`judge`] is told stand above process `asker`: those
/// its claiming sessions say, `said`, and, on a machine that tells of
/// its processes by its tools, the fence of the holds it runs in as
/// this node remembers starting them, read as [`held_fence`] reads a
/// session's: nothing more where it runs in no such hold, and no
/// fence, which [`judge`] takes as the strictest, where its line
/// leaves a doubt or `holds` can't be told. So a session that says a
/// looser fence than the hold it runs in was started in gains nothing
/// by it, and a start asked from below a held session is never judged
/// looser than that hold.
///
/// An asker no session claims is judged no looser than a hold on its
/// line that was started in a fence, since the node places only an
/// agent's start in one: so a script an agent holds, which is no pi
/// and which no session claims, starts nothing as the person. Where
/// such a hold is told by its holder's id alone that id may be a
/// later process's, so the asker is under no fence there, the
/// strictest: never looser than it is judged with no hold at all. A
/// hold started in no fence makes no agent of such an asker, and neither
/// does a line that moved between two listings that each told one,
/// which is left to what [`judge`] reads of the asker itself. A
/// listing that isn't there is no such doubt, whether the node
/// couldn't ask its own tool ([`Asked::Unasked`]) or the machine's
/// `ps` told nothing: it is no fence there too, the strictest, since
/// a process of the account can fill the node's count of `ps`, or
/// starve the machine's, for one listing and not the next, and would
/// otherwise shed a hold's fence by it. An asker the
/// kernel doesn't name is left as `said` leaves it. Where no hold is
/// remembered nothing is listed at all.
///
/// With them, where what no listing told the node put an asker no
/// session claims under no fence, why ([`Unlisted`]).
#[must_use]
pub fn above_held(
    asker: Option<i32>,
    processes: &Processes,
    said: Vec<Option<Kind>>,
    holds: &Result<Vec<HoldStarted>, String>,
) -> (Vec<Option<Kind>>, Option<Unlisted>) {
    let (Some(pid), Processes::Listed(root)) = (asker, processes.kernel()) else {
        return (said, None);
    };
    let held = holds.as_ref().map(|holds| held_on_line(root, pid, holds));
    let held = held.ok();
    let unlisted = match (&held, holds) {
        (Some(held), Ok(holds)) if said.is_empty() => Unlisted::under(held, holds),
        _ => None,
    };
    (with_held(said, held), unlisted)
}

/// The fences `said` with what `held` adds of the holds an asker
/// runs in ([`above_held`]): `held` is none where the holds can't
/// be told, and a [`Doubt`] where the asker's line leaves one.
fn with_held(mut said: Vec<Option<Kind>>, held: Option<Result<Held, Doubt>>) -> Vec<Option<Kind>> {
    if said.is_empty() {
        match held {
            Some(Err(doubt)) if doubt.lack.is_some() => said.push(None),
            Some(Ok(held)) if held.by_id.is_some() => said.push(None),
            Some(Ok(held)) if held.fence > Some(Kind::None) => said.push(held.fence),
            _ => {}
        }
        return said;
    }
    match held.map(|held| held.map(|held| held.fence)) {
        Some(Ok(None)) => {}
        Some(Ok(held)) => said.push(held),
        Some(Err(_)) | None => said.push(None),
    }
    said
}

/// What the holds a process runs in tell of it ([`held_on_line`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Held {
    /// The strictest fence they were started in: none where it runs
    /// in none.
    fence: Option<Kind>,
    /// The holder of one of them that is told by its holder's id
    /// alone, the nearest, so may be a later process's and no hold of
    /// this line at all: none where none is told so.
    by_id: Option<i32>,
}

/// Why an asker no session claims is judged under no fence, the
/// strictest, by what no listing told the node rather than by
/// anything the asker is ([`judged_claimed`]): for a refusal and the
/// log to say, each with what clears it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unlisted {
    /// The node asked no `ps` of the asker's line, having a full
    /// count of them asked already ([`Lack::Unasked`]).
    Unasked,
    /// The machine's `ps` was asked of the asker's line and told
    /// nothing ([`Lack::Untold`]).
    Untold,
    /// The hold `hold`, remembered by its holder's id `holder` alone,
    /// is on the asker's line as listed.
    HeldById {
        /// The hold's id.
        hold: String,
        /// Its holder's process id, which a later process may have.
        holder: i32,
    },
}

impl Unlisted {
    /// `why`, what refuses an asker judged an agent's, with what
    /// `unlisted` says beside it where a listing that failed made
    /// it one: so the refusal says that asking again mends it.
    #[must_use]
    pub fn beside(why: String, unlisted: Option<&Self>) -> String {
        match unlisted {
            Some(unlisted) => format!("{why}; {unlisted}"),
            None => why,
        }
    }

    /// Why a line that isn't there for `lack` is read as it is.
    const fn of(lack: Lack) -> Self {
        match lack {
            Lack::Unasked => Self::Unasked,
            Lack::Untold => Self::Untold,
        }
    }

    /// Why `held`, what the holds tell of the line of an asker no
    /// session claims, puts it under no fence, where it does: as
    /// [`with_held`] reads it, arm for arm.
    fn under(held: &Result<Held, Doubt>, holds: &[HoldStarted]) -> Option<Self> {
        match held {
            Err(doubt) => doubt.lack.map(Self::of),
            Ok(held) => {
                let holder = held.by_id?;
                let by_id = |hold: &&HoldStarted| hold.holder == holder && hold.started.is_none();
                let named = holds.iter().find(by_id).map(|hold| hold.id.clone());
                Some(Self::HeldById {
                    hold: named.unwrap_or_default(),
                    holder,
                })
            }
        }
    }
}

impl std::fmt::Display for Unlisted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unasked => f.write_str(
                "this node asked no `ps` of the processes above it, having as many asked \
                 already as it asks at once, so whether a session claims it couldn't be \
                 read: asking again once those end judges it as it is",
            ),
            Self::Untold => f.write_str(
                "this machine's `ps` listed nothing of the processes above it just now, as \
                 one that couldn't be started, ended badly, ran past its time or left \
                 the asker itself out does, so whether a session claims it couldn't be \
                 read: asking again judges it as it is once `ps` lists them",
            ),
            // Quoted, since its starter named the hold.
            Self::HeldById { hold, holder } => write!(
                f,
                "hold {hold:?} is remembered by its holder's process id {holder} alone, \
                 and a process with that id is it or above it, which may be a later \
                 process than the holder: an ask from no process below that id isn't \
                 judged so, and the hold is forgotten at this node's next start of a \
                 hold once no process has that id"
            ),
        }
    }
}

/// Why a listing of a machine's processes isn't there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lack {
    /// The machine's: its tool told nothing, or what it wrote is no
    /// listing.
    Untold,
    /// The node's own: its tool wasn't asked ([`Asked::Unasked`]).
    Unasked,
}

/// Why the line above a process can't be told ([`held_on_line`]).
#[derive(Debug, PartialEq, Eq)]
struct Doubt {
    /// The words for it.
    why: String,
    /// Which lack of a listing it is, the node's own
    /// ([`Lack::Unasked`]) or the machine's ([`Lack::Untold`]):
    /// none where each listing told a line and the line moved
    /// between them.
    lack: Option<Lack>,
}

impl Doubt {
    /// A listing that isn't there for `lack`, said as `why`.
    fn of(lack: Lack, why: &str) -> Self {
        Self {
            why: why.to_owned(),
            lack: Some(lack),
        }
    }
}

impl From<String> for Doubt {
    /// A doubt of a line that listings told, said as `why`.
    fn from(why: String) -> Self {
        Self { why, lack: None }
    }
}

/// When each process `processes` lists now started, by its id, on a
/// machine that tells of them by its tools: none where it tells of
/// them otherwise, or its listing tells nothing ([`starts_listed`]).
#[must_use]
pub fn started_now(processes: &Processes) -> Option<HashMap<i32, String>> {
    let Processes::Listed(root) = processes.kernel() else {
        return None;
    };
    starts_listed(root).ok()
}

/// When process `pid` started, as [`started_now`] tells it of each:
/// none where it isn't listed. Asked of a holder while it is still
/// its starter's own unwaited child, it is that holder's start and
/// no other process's, since the machine gives an id again only once
/// its process was waited for.
#[must_use]
pub fn started_as(processes: &Processes, pid: i32) -> Option<String> {
    started_now(processes)?.remove(&pid)
}

/// The strictest fence the holds of `holds` that process `pid` runs
/// in were started in, none where it runs in none, as two listings of
/// the tools under `root` both tell its line, and whether one of
/// those holds is told by its holder's id alone.
///
/// # Errors
///
/// Where the line leaves a doubt, as [`held_fence`] says of each,
/// told apart as the node's own where a listing wasn't asked.
fn held_on_line(root: &Path, pid: i32, holds: &[HoldStarted]) -> Result<Held, Doubt> {
    held_as_listed(|| parents_listed(root), || starts_listed(root), pid, holds)
}

/// What [`held_on_line`] tells, where `parents` lists each
/// process's parent and `starts` when each started.
fn held_as_listed(
    parents: impl Fn() -> Result<HashMap<i32, i32>, Lack>,
    starts: impl Fn() -> Result<HashMap<i32, String>, Lack>,
    pid: i32,
    holds: &[HoldStarted],
) -> Result<Held, Doubt> {
    if holds.is_empty() {
        return Ok(Held::default());
    }
    let unlisted = |lack| Doubt::of(lack, "this machine's processes can't be listed by number");
    let first = parents().map_err(unlisted)?;
    let line = line_listed(&first, pid)?;
    let again = parents().map_err(unlisted)?;
    if line_listed(&again, pid).as_ref() != Ok(&line) {
        return Err(format!("two listings tell two lines above process {pid}").into());
    }
    let (mut listed, mut strictest) = (None, None);
    for hold in holds.iter().filter(|hold| line.contains(&hold.holder)) {
        let Some(kept) = &hold.started else {
            // By its holder's id alone, which may be a later
            // process's: so only where that tightens.
            strictest = strictest.max(Some(hold.fence).filter(|fence| *fence > Kind::None));
            continue;
        };
        let listed = match &listed {
            Some(listed) => listed,
            None => listed.insert(starts().map_err(|lack| {
                Doubt::of(
                    lack,
                    "this machine's processes can't be listed with their starts",
                )
            })?),
        };
        let Some(started) = listed.get(&hold.holder) else {
            return Err(format!("process {} isn't in the listing of starts", hold.holder).into());
        };
        if started == kept {
            strictest = strictest.max(Some(hold.fence));
        }
    }
    let told_by_id = |process: &i32| {
        holds.iter().any(|hold| {
            hold.started.is_none() && hold.fence > Kind::None && hold.holder == *process
        })
    };
    let by_id = line.iter().copied().find(told_by_id);
    Ok(Held {
        fence: strictest,
        by_id,
    })
}

/// When each process started, by its id, as `ps -axo pid=,lstart=`
/// under `root` lists them where it is asked in UTC and the C locale:
/// the id, then the day of the week, the month, the day, the time and
/// the year, kept as those five words with one space between them
/// and never read as a date, so no zone and no locale moves what two
/// listings of one process say. Nothing a process chose for itself
/// is among them.
///
/// # Errors
///
/// Where `ps` wasn't asked ([`Lack::Unasked`]); and, as the
/// machine's lack, where it tells nothing ([`wrote`]) or lists no
/// process at all, where a line is anything but an id and five words
/// of that shape ([`start_shaped`]), or where a process is listed
/// twice.
fn starts_listed(root: &Path) -> Result<HashMap<i32, String>, Lack> {
    let mut ps = tool(root, PS).ok_or(Lack::Untold)?;
    ps.args(["-axo", "pid=,lstart="])
        .env("TZ", "UTC")
        .env("LC_ALL", "C");
    starts_read(wrote(ps)?).ok_or(Lack::Untold)
}

/// The starts `listed` tells ([`starts_listed`]): none where it is
/// no such listing.
fn starts_read(listed: Vec<u8>) -> Option<HashMap<i32, String>> {
    let listed = String::from_utf8(listed).ok()?;
    let lines = listed.lines().filter(|line| !line.trim().is_empty());
    let mut starts = HashMap::new();
    for line in lines {
        let mut words = line.split_whitespace();
        let pid: i32 = words.next()?.parse().ok()?;
        let start: Vec<&str> = words.collect();
        if !start_shaped(&start) || starts.insert(pid, start.join(" ")).is_some() {
            return None;
        }
    }
    (!starts.is_empty()).then_some(starts)
}

/// Whether `words` are a start as `ps` tells one in the C locale: a
/// day of the week and a month, three letters each, a day of one or
/// two digits, a time as `HH:MM:SS` and a year of four digits.
fn start_shaped(words: &[&str]) -> bool {
    let letters =
        |word: &str| word.len() == 3 && word.bytes().all(|byte| byte.is_ascii_alphabetic());
    let digits = |word: &str| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit());
    let [weekday, month, day, time, year] = words else {
        return false;
    };
    let clock: Vec<&str> = time.split(':').collect();
    letters(weekday)
        && letters(month)
        && digits(day)
        && day.len() <= 2
        && clock.len() == 3
        && clock.iter().all(|part| part.len() == 2 && digits(part))
        && year.len() == 4
        && digits(year)
}

/// Process `pid` and each of its forebears as the listing `parents`
/// tells them, nearest first, up to the one the first process
/// started.
///
/// # Errors
///
/// Where one of them isn't listed, or there are more than
/// [`FOREBEARS`] of them.
fn line_listed(parents: &HashMap<i32, i32>, pid: i32) -> Result<Vec<i32>, String> {
    let mut line = Vec::new();
    let mut at = pid;
    while line.len() < FOREBEARS {
        let Some(parent) = parents.get(&at).copied() else {
            return Err(format!("process {at} isn't in the listing"));
        };
        line.push(at);
        if parent <= 1 {
            return Ok(line);
        }
        at = parent;
    }
    Err(format!(
        "process {pid} has more than {FOREBEARS} forebears, itself counted"
    ))
}

/// Each process's parent, by its id, as `ps -axo pid=,ppid=` under
/// `root` lists them: two numbers a line and no name, so nothing a
/// process chose for itself is read, and no line of one is taken for
/// another's.
///
/// # Errors
///
/// Where `ps` wasn't asked ([`Lack::Unasked`]); and, as the
/// machine's lack, where it tells nothing ([`wrote`]) or lists no
/// process at all, where a line holds anything but its two numbers,
/// or where a process is listed twice.
fn parents_listed(root: &Path) -> Result<HashMap<i32, i32>, Lack> {
    let mut ps = tool(root, PS).ok_or(Lack::Untold)?;
    ps.args(["-axo", "pid=,ppid="]);
    parents_read(wrote(ps)?).ok_or(Lack::Untold)
}

/// The parents `listed` tells ([`parents_listed`]): none where it
/// is no such listing.
fn parents_read(listed: Vec<u8>) -> Option<HashMap<i32, i32>> {
    let listed = String::from_utf8(listed).ok()?;
    let lines = listed.lines().filter(|line| !line.trim().is_empty());
    let mut parents = HashMap::new();
    for line in lines {
        let mut numbers = line.split_whitespace();
        let pid: i32 = numbers.next()?.parse().ok()?;
        let parent: i32 = numbers.next()?.parse().ok()?;
        if numbers.next().is_some() || parents.insert(pid, parent).is_some() {
            return None;
        }
    }
    (!parents.is_empty()).then_some(parents)
}

/// The fence `session`, proved to be owned by process `pid`, shows it
/// runs in: the one its own process or its host's record shows
/// ([`own_fence`]), held to what stands on and above that process
/// ([`Line`]). The line is read first, since the owner's fence is read
/// only while `pid` is still the process that owns it. An owner that
/// shows the strictest by itself is so whatever of its line can be
/// read, since no line loosens it. A look below the owner that couldn't
/// tell ([`below_weighed`]) is weighed last, and refuses only where
/// what the line and the owner tell is looser than a fence.
fn told_fence(
    procs: &Path,
    hosts: &Path,
    beside: &Beside<'_>,
    session: &str,
    pid: i32,
) -> Result<Kind, String> {
    let line = line_of(procs, hosts, beside, pid);
    let (own, untold_below) = own_fence(procs, hosts, beside, session, pid)?;
    let told = match line {
        Ok(line) => {
            let told = line.holds(own);
            // Only the look whose answer is kept says so: a carry's own
            // says what it found in its refusal.
            if told > own && !beside.weighs_bubblewrap {
                beside.began.says_raised(session, pid, own, told, line);
            }
            told
        }
        Err(_) if own == Kind::Strict => Kind::Strict,
        Err(untold) => return Err(untold),
    };
    // A bubblewrap below would have raised it to the agent fence at
    // least, so a look below that couldn't tell leaves a looser answer
    // in doubt, and no other.
    match untold_below {
        Some(why) if told < Kind::Fence => Err(format!(
            "what runs below {session}'s process {pid} couldn't all be read ({why}), so the \
             fence it runs in can't be told"
        )),
        _ => Ok(told),
    }
}

/// The fence `session` shows by its owner `pid` alone, whatever stands
/// above it: a hosted session's as its host's record names it
/// ([`hosted_fence`]), any other's as its pi began and by what runs
/// below it ([`shown_of`]). With it, why the look below the owner
/// couldn't tell whether a bubblewrap runs there, where it couldn't
/// and found none ([`Tree::fences_below`]): the fence shown may then
/// be looser than the one it runs in.
fn own_fence(
    procs: &Path,
    hosts: &Path,
    beside: &Beside<'_>,
    session: &str,
    pid: i32,
) -> Result<(Kind, Option<String>), String> {
    let unproved = || {
        format!("who owns {session} can't be proved here, so the fence it runs in can't be told")
    };
    // Proved, so claimed once, with when its process started.
    let claim = beside
        .claims
        .iter()
        .find(|claim| claim.session == session)
        .ok_or_else(unproved)?;
    let ticks = claim.start_ticks.ok_or_else(unproved)?;
    match &claim.host {
        Some(host) => hosted_fence(procs, hosts, host, pid, ticks, session, beside),
        None => shown_of(procs, beside, pid, ticks, session),
    }
}

/// What stands on and above a session's owner, which holds the session
/// to a fence whatever the owner's environment or its host's record
/// names: read as [`judge`] reads an asker, so a session is never told
/// looser than an asker below it would be judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Line {
    /// Whether a bubblewrap is among the owner's forebears, as a
    /// session's fence puts one above each command it runs.
    wrapped: bool,
    /// Whether the owner's process shows a fence by itself
    /// ([`marked`]).
    marked: bool,
    /// The fence the sessions proved on its forebears hold it to, each
    /// held by its own line in turn ([`Beside::held_below`]); none
    /// where no session is.
    above: Option<Kind>,
}

impl Line {
    /// The fence a session showing `own` by its owner alone is held to:
    /// never looser than the one above it. A bubblewrap below a session
    /// is that session's fence at work, so at least the agent fence. One
    /// no session stands above, or a mark on the owner that no
    /// bubblewrap explains, is a fence no session here speaks for, so
    /// the strictest.
    fn holds(self, own: Kind) -> Kind {
        let found = own.max(self.above.unwrap_or(Kind::None));
        match (self.wrapped, self.marked, self.above) {
            (true, _, Some(_)) => found.max(Kind::Fence),
            (true, _, None) | (false, true, _) => Kind::Strict,
            (false, false, _) => found,
        }
    }
}

/// Why the forebears of a process couldn't be listed.
enum Lost {
    /// One of them, or the process, couldn't be read.
    Unread,
    /// They run deeper than [`FOREBEARS`], or never end.
    Deep,
}

/// The forebears of process `pid`, nearest first, each with its name,
/// as the kernel names them: read no further than [`FOREBEARS`] steps
/// up, so a parent told wrong, as one naming itself, holds no look up.
fn line_above(procs: &Path, pid: i32) -> Result<Vec<(i32, String)>, Lost> {
    let mut forebears = Vec::new();
    let mut at = pid;
    for _ in 0..=FOREBEARS {
        let status = status_of(&procs.join(at.to_string())).map_err(|_| Lost::Unread)?;
        let (name, parent) = named(&status).ok_or(Lost::Unread)?;
        if at != pid {
            forebears.push((at, name.to_owned()));
        }
        if parent <= 1 {
            return Ok(forebears);
        }
        at = parent;
    }
    Err(Lost::Deep)
}

/// Whether process `pid` shows a fence by itself: barred from gaining
/// privileges where the node isn't, or seeing other mounts than the
/// node does. None where its status can't be read, or its mounts can't
/// where the node's own can, as an ending process's can't: [`judge`]
/// reads such an asker as fenced for the one ask, but what a look
/// tells is kept for good, so there it is left untold.
fn marked(procs: &Path, pid: i32) -> Option<bool> {
    let status = status_of(&procs.join(pid.to_string())).ok()?;
    if bars(&status) && barred(procs, "self") != Some(true) {
        return Some(true);
    }
    let mounts = |process: &str| fs::read_link(procs.join(process).join("ns").join("mnt")).ok();
    let Some(own) = mounts("self") else {
        return Some(false);
    };
    Some(mounts(&pid.to_string())? != own)
}

/// The [`Line`] of the owner `pid`, read once in a look for all the
/// sessions that owner holds.
fn line_of(procs: &Path, hosts: &Path, beside: &Beside<'_>, pid: i32) -> Result<Line, String> {
    if let Some(read) = beside.lines.borrow().get(&pid) {
        return read.clone();
    }
    let read = line_read(procs, hosts, beside, pid);
    beside.lines.borrow_mut().insert(pid, read.clone());
    read
}

/// The [`Line`] of the owner `pid`, by its forebears as the kernel
/// names them, from the first of them down: each bubblewrap, and each
/// forebear that owns sessions proved here, whose fences, each held by
/// its own line, hold all below it ([`Beside::held_below`]). An owner
/// that shows a mark of its own and whose line runs deeper than
/// [`FOREBEARS`] reads as marked with nothing above, the strictest:
/// a fenced pi starts as many shells above its next as it likes, and
/// one left untold for it would have nothing kept of it.
///
/// # Errors
///
/// Where a forebear or a mark can't be read, the line of an owner that
/// shows no mark runs deeper than [`FOREBEARS`], or a session above
/// shows no fence that can be told, since then the fence can't be told;
/// never told looser for it, and nothing kept of it.
fn line_read(procs: &Path, hosts: &Path, beside: &Beside<'_>, pid: i32) -> Result<Line, String> {
    let untold = |why: &str| {
        format!("the line above process {pid} {why}, so the fence it runs in can't be told")
    };
    let marks = |process: i32| {
        marked(procs, process).ok_or_else(|| untold("holds a process whose marks can't be read"))
    };
    let owner = marks(pid)?;
    let forebears = match line_above(procs, pid) {
        Ok(forebears) => forebears,
        Err(Lost::Deep) if owner => {
            return Ok(Line {
                wrapped: false,
                marked: true,
                above: None,
            });
        }
        Err(Lost::Deep) => return Err(untold("runs too deep to read")),
        Err(Lost::Unread) => return Err(untold("can't be read")),
    };
    let (mut wrapped, mut above) = (false, None);
    for (at, (process, name)) in forebears.iter().enumerate().rev() {
        if name == BWRAP {
            wrapped = true;
            continue;
        }
        let mut shown = Vec::new();
        for (session, _) in beside.owners.iter().filter(|(_, by)| by == process) {
            shown.push(match own_fence(procs, hosts, beside, session, *process) {
                Ok((kind, None)) => kind,
                _ => return Err(untold("holds a session whose fence can't be told")),
            });
        }
        if shown.is_empty() {
            continue;
        }
        let line = Line {
            wrapped,
            marked: marks(*process)?,
            above,
        };
        let held: Vec<Kind> = shown.into_iter().map(|own| line.holds(own)).collect();
        let between = forebears[..at].iter().any(|(_, name)| name == BWRAP);
        above = beside.held_below(&held, between);
    }
    Ok(Line {
        wrapped,
        marked: owner,
        above,
    })
}

/// The fence each process began in, by its id and start, as its
/// environment named it when first read: a process's environment is the
/// one it was started with, which pi never changes, so it is read once
/// for each process rather than at every look, when a hundred sessions
/// read hundreds of kilobytes each time any of them moves. Beside it,
/// what the look kept for good has said it raised ([`Raised`]).
#[derive(Debug, Default)]
pub struct Began(Mutex<HashMap<(i32, u64), Kind>>, Mutex<Raised>);

/// How long what was said of a raised session is kept once no look
/// holds its claim: a session writes its own presence, so one left out
/// of a look and back in the next must not have its line said again.
const RAISED_KEPT_FOR: Duration = Duration::from_secs(10 * 60);

/// How many raised sessions are said each [`RAISED_SAID_IN`]: a session
/// names itself, so one process naming a new session at each look must
/// not set how fast the node's log grows.
const MOST_RAISED_SAID: u32 = 16;

/// The time [`MOST_RAISED_SAID`] is counted in.
const RAISED_SAID_IN: Duration = Duration::from_secs(60);

/// What the look kept for good has said it raised.
#[derive(Debug, Default)]
struct Raised {
    /// The fence said of each session, by its owner's id, and when a
    /// look last held that owner's claim to it.
    said: std::collections::BTreeMap<(i32, String), (Kind, Instant)>,
    /// When the time now counted began, and the lines said in it.
    paced: Option<(Instant, u32)>,
}

impl Began {
    /// The fence process `pid`, started `ticks` after boot and owning
    /// `session`, began in, as [`began_in`] reads it the first time.
    fn of(&self, procs: &Path, (pid, ticks): (i32, u64), session: &str) -> Result<Kind, String> {
        let kept = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(pid, ticks))
            .copied();
        if let Some(kind) = kept {
            return Ok(kind);
        }
        // A process read here that isn't the one started at `ticks` is
        // kept under a start no process will have again, so it is never
        // read as any other's.
        let kind = began_in(procs, pid, session)?;
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((pid, ticks), kind);
        Ok(kind)
    }

    /// Forgets each process no claim in `claims` names, so those ended
    /// let go, and what was said of a raised session once no look has
    /// held its owner's claim to it for [`RAISED_KEPT_FOR`] before `now`.
    fn keep_only(&self, claims: &[Claim], now: Instant) {
        let claimed: std::collections::BTreeSet<(i32, u64)> = claims
            .iter()
            .filter_map(|claim| claim.pid.zip(claim.start_ticks))
            .collect();
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|process, _| claimed.contains(process));
        let mut raised = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        for claim in claims {
            let Some(pid) = claim.pid else { continue };
            if let Some((_, held)) = raised.said.get_mut(&(pid, claim.session.clone())) {
                *held = now;
            }
        }
        raised
            .said
            .retain(|_, (_, held)| now.saturating_duration_since(*held) < RAISED_KEPT_FOR);
    }

    /// Says that the `line` of `session`, which process `pid` owns, read
    /// it as `told` where that process alone shows `own`: once, and
    /// again only where it is told stricter than was said, so the log
    /// names the fence that is kept. What the look kept for good raises
    /// is never lowered, and the processes that raised it are soon gone,
    /// so without this line why a cell lost what the unfenced may take
    /// could only be guessed.
    ///
    /// No more than [`MOST_RAISED_SAID`] are said each
    /// [`RAISED_SAID_IN`]. One held back for that isn't kept as said,
    /// so a later look says it.
    fn says_raised(&self, session: &str, pid: i32, own: Kind, told: Kind, line: Line) {
        let now = Instant::now();
        let mut raised = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        let of = (pid, session.to_owned());
        if raised.said.get(&of).is_some_and(|(said, _)| *said >= told) {
            return;
        }
        let (since, lines) = match raised.paced {
            Some((since, lines)) if now.saturating_duration_since(since) < RAISED_SAID_IN => {
                (since, lines)
            }
            _ => (now, 0),
        };
        if lines >= MOST_RAISED_SAID {
            return;
        }
        raised.paced = Some((since, lines + 1));
        raised.said.insert(of, (told, now));
        drop(raised);
        let why = match (line.wrapped, line.marked, line.above) {
            (true, _, Some(above)) => {
                format!("a bubblewrap stands above it, below a session held as {above}")
            }
            (true, _, None) => "a bubblewrap no session explains stands above it".to_owned(),
            (false, true, _) => "it is barred from gaining privileges, or sees other mounts than \
                                 the node, and no bubblewrap read above it explains that"
                .to_owned(),
            (false, false, above) => format!(
                "a session above it is held as {}",
                above.unwrap_or(Kind::None)
            ),
        };
        said!(
            "{session} is read as {told}, though process {pid} that owns it shows it {own}: \
             {why}. What the node keeps of a session's fence is never lowered"
        );
    }
}

/// Whether the agent asking from process `asker` shows, by the kernel
/// alone, that it runs in no fence: its own process neither gains less
/// than the node nor sees mounts of its own, as a fence's command does,
/// and each session claiming it, of which there is one at least, shows
/// unfenced now as [`shown_fence`] reads it. False wherever any of it
/// can't be read, as on a Mac or for a host whose record can't be, so a
/// doubt never reads an agent looser.
pub fn shows_unfenced(
    asker: Option<i32>,
    processes: &Processes,
    claims: &[Claim],
    hosts: &Path,
    logs: &Path,
) -> bool {
    let (Some(pid), Processes::Folder(procs)) = (asker, processes.kernel()) else {
        return false;
    };
    let above = claimed_above(asker, processes, claims);
    !above.is_empty()
        && !gains_less(procs, pid)
        && !mounts_otherwise(procs, pid)
        && above
            .iter()
            .all(|session| shown_fence(claims, processes, hosts, logs, session) == Ok(Kind::None))
}

/// Whether `hosts`, as found by its real path, lies in the harness's own
/// state under `home`, where no fenced command may write, as a hosted
/// asker's record must for [`shows_unfenced`] to be taken from it
/// (ISXEG8, 21 November).
#[must_use]
pub fn hosts_are_the_harnesses(hosts: &Path, home: &Path) -> bool {
    let harness = fs::canonicalize(home.join(".local/state/pi/agentic-harness.pi"));
    match (fs::canonicalize(hosts), harness) {
        (Ok(hosts), Ok(harness)) => hosts.starts_with(harness),
        _ => false,
    }
}

/// The fence pi `pid`, proved to own `session` alone as it started
/// `ticks` after boot, shows: `PI_SANDBOX` as its environment began, and
/// at least the ordinary fence where a bubblewrap runs below it in
/// `tree`. Read only while `pid` is still that process, since the
/// environment of a process that took its id after says nothing of it.
/// Beside it, why the look below couldn't tell, where that leaves a
/// looser answer in doubt ([`below_weighed`]).
fn shown_of(
    procs: &Path,
    beside: &Beside<'_>,
    pid: i32,
    ticks: u64,
    session: &str,
) -> Result<(Kind, Option<String>), String> {
    let began = beside.began.of(procs, (pid, ticks), session)?;
    let fenced_below = beside.tree.fences_below(pid);
    // Read again last, so what was read before was that process's.
    if started(procs, pid) != Some(ticks) {
        return Err(format!(
            "{session}'s process {pid} ended while it was read, so the fence it runs in can't \
             be told"
        ));
    }
    Ok(below_weighed(began, fenced_below))
}

/// The fence of a process that shows `kind` otherwise, weighed with
/// whether the agent fence's bubblewrap runs below it, as
/// [`Tree::fences_below`] tells: at least the ordinary fence where one
/// does. Where that look couldn't tell, why is kept beside a `kind`
/// looser than a fence, since what it missed may be the bubblewrap; a
/// `kind` that is a fence already would read no stricter for one.
fn below_weighed(kind: Kind, fenced_below: Result<bool, String>) -> (Kind, Option<String>) {
    match fenced_below {
        Ok(true) => (kind.max(Kind::Fence), None),
        Ok(false) => (kind, None),
        Err(why) => (kind, (kind < Kind::Fence).then_some(why)),
    }
}

/// The fence process `pid`, owning `session`, names in `PI_SANDBOX` as
/// its environment began: none where it names none or a word no fence
/// is.
fn began_in(procs: &Path, pid: i32, session: &str) -> Result<Kind, String> {
    let environ = fs::read(procs.join(pid.to_string()).join("environ")).map_err(|_| {
        format!("{session}'s process can't be read, so the fence it runs in can't be told")
    })?;
    Ok(environ
        .split(|byte| *byte == 0)
        .find_map(|pair| pair.strip_prefix(SANDBOX))
        .map_or(Kind::None, |value| match value.trim_ascii() {
            b"strict" => Kind::Strict,
            b"fence" => Kind::Fence,
            _ => Kind::None,
        }))
}

/// The most of a pi host's record read, so a record grown past any a
/// host writes holds no carry up.
const HOST_RECORD_MOST: u64 = 1 << 20;

/// The fence the pi host keyed `key`, run by process `pid` started
/// `ticks` after boot, names for `session` in its record in `hosts`, as
/// the harness writes it there and rewrites it as the session's fence
/// changes: `none`, `fence` or `strict`, and never looser than the
/// host's own `PI_SANDBOX`, so a record alone can't read a session out
/// of the fence its host began in. A record that names none for it,
/// or a word no harness writes, says nothing, so the fence can't be told,
/// never guessed looser; nor can a record read as [`host_record`]
/// refuses, or once `pid` is another process, read again last. Where
/// `beside` weighs it, a bubblewrap below the host reads it at least the
/// ordinary fence, as for a pi of its own, unless another session proved
/// on that host is named `fence` in the record, the one fence that starts
/// a bubblewrap, so a record forged for a pi that hosts nothing can't
/// read its session out of the fence below it. A record naming no
/// session but this one has it weighed whatever `beside` says, since
/// then no sibling's bubblewrap can be the one below. Beside it, why
/// the look below the host couldn't tell, as [`shown_of`] gives it.
fn hosted_fence(
    procs: &Path,
    hosts: &Path,
    key: &str,
    pid: i32,
    ticks: u64,
    session: &str,
    beside: &Beside<'_>,
) -> Result<(Kind, Option<String>), String> {
    let untold = |why: &str| {
        format!(
            "{session} runs in a pi host whose record {why}, so the fence it runs in can't be told"
        )
    };
    let record = host_record(hosts, pid, ticks).map_err(|why| untold(&why))?;
    if record.get("key").and_then(Value::as_str) != Some(key)
        || record.pointer("/owner/pid").and_then(Value::as_i64) != Some(i64::from(pid))
        || record.pointer("/owner/startTicks").and_then(Value::as_u64) != Some(ticks)
    {
        return Err(untold("is another host's"));
    }
    let said = record
        .get("sessions")
        .and_then(Value::as_array)
        .and_then(|sessions| {
            sessions
                .iter()
                .find(|one| one.get("id").and_then(Value::as_str) == Some(session))
        })
        .ok_or_else(|| untold("doesn't hold it"))?;
    let kind = match said.get("fence").and_then(Value::as_str) {
        Some("none") => Kind::None,
        Some("fence") => Kind::Fence,
        Some("strict") => Kind::Strict,
        _ => return Err(untold("names no fence for it")),
    };
    let fenced_beside = record
        .get("sessions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|one| one.get("fence").and_then(Value::as_str) == Some("fence"))
        .filter_map(|one| one.get("id").and_then(Value::as_str))
        .any(|other| {
            other != session
                && beside
                    .owners
                    .iter()
                    .any(|(owned, by)| owned == other && *by == pid)
        });
    let alone = record
        .get("sessions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .all(|one| one.get("id").and_then(Value::as_str) == Some(session));
    let kind = kind.max(beside.began.of(procs, (pid, ticks), session)?);
    let weighs = beside.weighs_bubblewrap || alone;
    let shown = if weighs && !fenced_beside {
        below_weighed(kind, beside.tree.fences_below(pid))
    } else {
        (kind, None)
    };
    // Read again last, so the record and environment read were that
    // process's.
    if started(procs, pid) != Some(ticks) {
        return Err(format!(
            "{session}'s pi host {pid} ended while its record was read, so the fence it runs \
             in can't be told"
        ));
    }
    Ok(shown)
}

/// What a hosted session's fence is weighed beside: the machine's
/// processes, and the sessions proved here with the process that owns
/// each.
struct Beside<'a> {
    tree: &'a Tree,
    owners: &'a [(String, i32)],
    /// The claims those owners were proved from, for the fence of a
    /// session above another's owner.
    claims: &'a [Claim],
    /// Whether a bubblewrap below the host is weighed, as a carry's own
    /// look weighs it and the look kept for good doesn't, unless the
    /// host's record names no other session. So too for what a host's
    /// sessions hold a pi below it to ([`Beside::held_below`]).
    weighs_bubblewrap: bool,
    /// The fence each process began in, as read before.
    began: &'a Began,
    /// The line above each owner, as this look read it.
    lines: RefCell<HashMap<i32, Result<Line, String>>>,
}

impl Beside<'_> {
    /// The fence a forebear's sessions, told as `held`, hold a pi below
    /// it to, with a bubblewrap `between` them or none. A plain pi owns
    /// one session, which holds it. A pi host owns many, and nothing
    /// here tells which of them started the pi below. A carry's own
    /// look, which nothing keeps, takes the strictest. The look kept
    /// for good takes the loosest that could have started it, the
    /// loosest fenced one where a bubblewrap stands between, since a
    /// sibling must never raise what no later look lowers. None where
    /// it owns none.
    fn held_below(&self, held: &[Kind], between: bool) -> Option<Kind> {
        if self.weighs_bubblewrap {
            return held.iter().copied().max();
        }
        let fenced = held.iter().copied().filter(|kind| *kind != Kind::None);
        between
            .then(|| fenced.min())
            .flatten()
            .or_else(|| held.iter().copied().min())
    }
}

/// The text of a file in the hosts folder, opened without blocking and
/// read no further than any host writes, as [`host_record`] reads it,
/// so a pipe or an outsized file put there holds nothing up. None for
/// anything but a file, or one that can't be read.
fn host_file(path: &Path) -> Option<String> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Read as _;
    let file = rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()
    .map(fs::File::from)?;
    if !file.metadata().is_ok_and(|written| written.is_file()) {
        return None;
    }
    let mut text = String::new();
    file.take(HOST_RECORD_MOST).read_to_string(&mut text).ok()?;
    Some(text)
}

/// The record the pi host run by process `pid`, started `ticks` after
/// boot, keeps in `hosts` as `<pid>-<ticks>.json`, read only where
/// nothing but this account could have put it there: `hosts` reached
/// through no link, a folder of this account's that no group or other
/// account may write, and the record itself a file of this account's,
/// readable and writable by it alone, as the harness writes it, opened
/// without following a link. The harness names a session's fence in
/// its record only where no fenced command could have replaced that
/// record, so a record a command could have written names none and the
/// fence reads as untold.
fn host_record(hosts: &Path, pid: i32, ticks: u64) -> Result<Value, String> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Read as _;
    use std::os::unix::fs::MetadataExt as _;
    let own = rustix::process::geteuid().as_raw();
    if fs::canonicalize(hosts).ok().as_deref() != Some(hosts) {
        return Err("folder is reached through a link, or isn't there".to_owned());
    }
    let folder = fs::symlink_metadata(hosts).map_err(|_| "folder can't be read".to_owned())?;
    if !folder.is_dir() || folder.uid() != own || folder.mode() & 0o022 != 0 {
        return Err("folder isn't this account's alone to write".to_owned());
    }
    // Opened without blocking, too, so one put there as a pipe holds
    // nothing up before it is seen to be no file.
    let file = rustix::fs::open(
        hosts.join(format!("{pid}-{ticks}.json")),
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map(fs::File::from)
    .map_err(|_| "can't be opened as a file".to_owned())?;
    let written = file.metadata().map_err(|_| "can't be read".to_owned())?;
    if !written.is_file() || written.uid() != own || written.mode() & 0o777 != 0o600 {
        return Err("isn't a file this account alone may read and write".to_owned());
    }
    let mut text = String::new();
    file.take(HOST_RECORD_MOST)
        .read_to_string(&mut text)
        .map_err(|_| "can't be read".to_owned())?;
    serde_json::from_str(&text).map_err(|_| "can't be read as a record".to_owned())
}

/// The most names of the hosts' folder looked through for a host
/// that runs: hosts leave their records behind when they end, a few
/// hundred on a machine long up, so this is far past any folder
/// read so far. Past it a host that runs may go unfound, and what
/// asked reads it as gone.
const HOSTS_MOST: usize = 1 << 16;

/// The pi hosts that run now: the keys of those found, and why a
/// record of one that may run couldn't be read, where one couldn't.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Hosts {
    /// The key of each host that runs.
    pub(super) keys: std::collections::BTreeSet<String>,
    /// What couldn't be read of them, the last such found: a host
    /// whose key isn't among `keys` may run all the same.
    pub(super) unread: Option<Unread>,
}

/// What couldn't be read of the hosts' records: the folder, which
/// couldn't be listed, or the record named for a process that runs,
/// which couldn't be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unread {
    /// The record's name, or none where it is the folder that
    /// couldn't be listed.
    pub(super) record: Option<String>,
    /// Why, in words that name no record, so a fault of the folder
    /// itself reads the same whichever record it was met at.
    pub(super) why: String,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.record {
            Some(record) => write!(f, "{record}: {}", self.why),
            None => f.write_str(&self.why),
        }
    }
}

/// The pi hosts that run now, after the harness's own rule for one
/// (its `hostRunning`): a host keyed as a record in `hosts` named
/// `<pid>-<ticks>.json` says, where it says that process and start
/// as its owner's, read as [`host_record`] reads one, and process
/// `pid` among `processes` is the one started `ticks` after boot.
/// The harness takes a record under any name and holds it to this
/// boot's id; this takes only one named for its owner and asks no
/// boot, so a record an earlier boot left counts where a process
/// now has its id and start.
/// The kernel is asked before a record is opened, so each record a
/// host left behind costs a look at its name and one process's
/// start, and the folder is listed once for every key asked of.
/// Which sessions a record lists isn't read, since a host may list
/// none of those it holds parked. None where the machine's
/// processes can't be read, as on a Mac, whose hosts name their
/// records otherwise.
pub(super) fn hosts_running(hosts: &Path, processes: &Processes) -> Option<Hosts> {
    let Processes::Folder(procs) = processes.kernel() else {
        return None;
    };
    let mut found = Hosts::default();
    let Ok(listed) = fs::read_dir(hosts) else {
        found.unread = Some(Unread {
            record: None,
            why: "the folder can't be listed".to_owned(),
        });
        return Some(found);
    };
    for entry in listed.take(HOSTS_MOST).filter_map(Result::ok) {
        let name = entry.file_name();
        let named = (name.to_str())
            .and_then(|name| name.strip_suffix(".json")?.split_once('-'))
            .and_then(|(pid, ticks)| Some((pid.parse::<i32>().ok()?, ticks.parse::<u64>().ok()?)));
        let Some((pid, ticks)) = named else { continue };
        if started(procs, pid) != Some(ticks) {
            continue;
        }
        let record = match host_record(hosts, pid, ticks) {
            Ok(record) => record,
            Err(why) => {
                let record = Some(format!("{pid}-{ticks}.json"));
                found.unread = Some(Unread { record, why });
                continue;
            }
        };
        let owner = |field: &str| record.pointer(field).and_then(Value::as_u64);
        let its_own = owner("/owner/pid").is_some_and(|said| i32::try_from(said) == Ok(pid))
            && owner("/owner/startTicks") == Some(ticks);
        if let (true, Some(key)) = (its_own, record.get("key").and_then(Value::as_str)) {
            found.keys.insert(key.to_owned());
        }
    }
    Some(found)
}

/// The machine's processes, as far as a look below a pi needs them.
enum Tree {
    /// Each process by its id with its name and parent, as one look
    /// through them all found them.
    Listed(Vec<(i32, String, i32)>),
    /// Each process's children asked of the kernel where they are wanted,
    /// as `<pid>/task/<thread>/children` in this folder tells them.
    Asked(PathBuf),
}

impl Tree {
    /// The processes in `procs`: asked below each process where its
    /// kernel tells a process's children, as Linux's does where it is
    /// built to, which reads a few files below each pi rather than every
    /// process's, thousands on a busy machine; otherwise all of them, at
    /// most [`LOOKED_THROUGH`]. The kernel is taken to tell them only
    /// where the node's own children file opens, not merely where it is
    /// named, so one that can't be read falls back to the look at all.
    fn of(procs: &Path) -> Self {
        let me = std::process::id().to_string();
        if fs::File::open(procs.join(&me).join("task").join(&me).join("children")).is_ok() {
            return Self::Asked(procs.to_owned());
        }
        let Ok(entries) = fs::read_dir(procs) else {
            return Self::Listed(Vec::new());
        };
        Self::Listed(
            entries
                .flatten()
                .take(LOOKED_THROUGH)
                .filter_map(|entry| {
                    let child: i32 = entry.file_name().to_str()?.parse().ok()?;
                    let status = status_of(&entry.path()).ok()?;
                    let (named, parent) = named(&status)?;
                    Some((child, named.to_owned(), parent))
                })
                .collect(),
        )
    }

    /// The children of process `parent`, each by its id and name: those
    /// any of its threads started, as each child's parent is the process
    /// and the kernel lists it under the thread that started it. Each
    /// child named, and asked of the kernel each thread's file and each
    /// child's status read, is taken from `left`, which a look shares
    /// through all its parents, so a process with a great many threads
    /// or children can't make it read without end; once `left` is spent
    /// no more is read. Where the kernel is asked, the process's threads
    /// are listed until two listings running agree
    /// ([`listings_agreed`]), since one listing can leave a living
    /// thread out, and with it every child that thread started. Each
    /// listing is cut at one more thread than `left`, so a process of
    /// more threads than may be read is told no children, as before.
    /// So is one whose listings name more between them, since each
    /// thread any named is read once, gone since or not. No listing
    /// is made once `left` is spent.
    ///
    /// Where the kernel is asked, what couldn't be read is said in
    /// `untold`, the first of it a look met: a read that fails
    /// otherwise than as the kernel answers for a thread or child gone
    /// ([`gone`]), a child's status that names no parent, or threads
    /// that couldn't be listed at the last asking though their process
    /// may stand. The children that were read are told all the same,
    /// so a bubblewrap among them, or below them, is still found. A
    /// thread gone since it was listed is passed over as before, though
    /// what it started is told under another thread from then on.
    fn children_of(
        &self,
        parent: i32,
        left: &mut usize,
        untold: &mut Option<String>,
    ) -> Vec<(i32, String)> {
        self.children_with(parent, left, untold, threads_of)
    }

    /// As [`Self::children_of`], a process's threads listed by `list`,
    /// which is handed its `task` folder and how many to list at most.
    fn children_with(
        &self,
        parent: i32,
        left: &mut usize,
        untold: &mut Option<String>,
        mut list: impl FnMut(&Path, usize) -> Option<Vec<PathBuf>>,
    ) -> Vec<(i32, String)> {
        let (none_left, most) = (*left == 0, left.saturating_add(1));
        let mut spend = || {
            let had = *left;
            *left = left.saturating_sub(1);
            had > 0
        };
        match self {
            Self::Listed(all) => all
                .iter()
                .filter(|(_, _, of)| *of == parent)
                .take_while(|_| spend())
                .map(|(child, named, _)| (*child, named.clone()))
                .collect(),
            Self::Asked(procs) => {
                let threads = procs.join(parent.to_string()).join("task");
                if none_left {
                    return Vec::new();
                }
                // Whether the last listing asked for couldn't be made.
                let mut unlisted = false;
                let listed = listings_agreed(|| {
                    let listed = list(&threads, most);
                    unlisted = listed.is_none();
                    listed
                });
                if unlisted {
                    untold
                        .get_or_insert_with(|| format!("{} couldn't be listed", threads.display()));
                }
                let unread = |path: &Path, error: &std::io::Error| {
                    format!("{} couldn't be read: {error}", path.display())
                };
                let mut read = vec![0_u8; CHILDREN_READ];
                let mut told = Vec::new();
                for thread in listed {
                    if !spend() {
                        return Vec::new();
                    }
                    let path = thread.join("children");
                    match told_children(&path, &mut read) {
                        Ok(children) => told.extend(
                            children
                                .split_whitespace()
                                .filter_map(|child| child.parse::<i32>().ok()),
                        ),
                        Err(error) if gone(&error) => {}
                        Err(error) => {
                            untold.get_or_insert_with(|| unread(&path, &error));
                        }
                    }
                }
                let mut children = Vec::new();
                for child in told {
                    if !spend() {
                        break;
                    }
                    let path = procs.join(child.to_string()).join("status");
                    // A name that is no text is no fence's, and is read
                    // as it is.
                    match fs::read(&path).map(|status| named_in(&status)) {
                        // One that ended and whose id was taken again
                        // since is another's child.
                        Ok(Some((named, of))) if of == parent => children.push((child, named)),
                        Ok(Some(_)) => {}
                        Ok(None) => {
                            untold.get_or_insert_with(|| {
                                format!("{} names no parent", path.display())
                            });
                        }
                        Err(error) if gone(&error) => {}
                        Err(error) => {
                            untold.get_or_insert_with(|| unread(&path, &error));
                        }
                    }
                }
                children
            }
        }
    }

    /// Whether the agent fence's bubblewrap runs below process `pid`: one
    /// reached from it through [`FENCED_THROUGH`] alone, at any depth,
    /// within [`LOOKED_THROUGH`] reads in all.
    ///
    /// # Errors
    ///
    /// Where none was found by a look that spent those reads or
    /// couldn't make one of them ([`Self::children_of`]), since it
    /// can't then say none runs there: what it couldn't read first.
    fn fences_below(&self, pid: i32) -> Result<bool, String> {
        self.fences_with(pid, Self::children_of)
    }

    /// As [`Self::fences_below`], each process's children told by
    /// `children`, as [`Self::children_of`] tells them.
    fn fences_with(
        &self,
        pid: i32,
        mut children: impl FnMut(&Self, i32, &mut usize, &mut Option<String>) -> Vec<(i32, String)>,
    ) -> Result<bool, String> {
        let mut below = vec![pid];
        let mut seen = std::collections::BTreeSet::from([pid]);
        let (mut left, mut untold) = (LOOKED_THROUGH, None);
        while let Some(parent) = below.pop() {
            for (child, named) in children(self, parent, &mut left, &mut untold) {
                if named == BWRAP {
                    return Ok(true);
                }
                if FENCED_THROUGH.contains(&named.as_str()) && seen.insert(child) {
                    below.push(child);
                }
            }
        }
        match untold {
            Some(why) => Err(why),
            None if left == 0 => Err(format!(
                "more would have to be read than a look may, {LOOKED_THROUGH} reads"
            )),
            None => Ok(false),
        }
    }
}

/// The threads the kernel lists in `threads`, a process's `task`
/// folder, `most` of them at most, so a process of a great many is
/// listed no further than a look may read. A folder the kernel
/// answers for as gone ([`gone`]) lists no thread, and a listing it
/// cuts so ends there; none where it can't be listed otherwise, as
/// its process may then stand.
fn threads_of(threads: &Path, most: usize) -> Option<Vec<PathBuf>> {
    let listed = match fs::read_dir(threads) {
        Ok(listed) => listed,
        Err(error) if gone(&error) => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut all = Vec::new();
    for thread in listed.take(most) {
        match thread {
            Ok(thread) => all.push(thread.path()),
            Err(error) if gone(&error) => break,
            Err(_) => return None,
        }
    }
    Some(all)
}

/// What `list` lists, asked until two listings running agree,
/// [`THREADS_LISTED`] times at most: each thing any of them named, in
/// order. The kernel can leave a living thread out of one listing of a
/// process's threads while an older thread of it ends, and a look below
/// the process that met that would miss what the thread started. The
/// listing after names the thread, unless it leaves it out too, so the
/// two differ and another is asked. One left out of two listings
/// running that agree still goes unseen, as does one left out of each
/// of [`THREADS_LISTED`] where a process's threads come and go faster
/// than they are listed. None where the first can't be made. A later
/// one that can't be made is asked for again within those times,
/// since it may be the node's want of a descriptor, and what was
/// listed is named; whether the last asked for was made is the
/// lister's to say, as [`Tree::children_with`] does.
fn listings_agreed<T: Ord + Clone>(mut list: impl FnMut() -> Option<Vec<T>>) -> Vec<T> {
    let mut all = std::collections::BTreeSet::new();
    let mut before = None;
    for _ in 0..THREADS_LISTED {
        let Some(mut listed) = list() else {
            if before.is_none() {
                break;
            }
            continue;
        };
        listed.sort();
        all.extend(listed.iter().cloned());
        if before.as_ref() == Some(&listed) {
            break;
        }
        before = Some(listed);
    }
    all.into_iter().collect()
}

/// Whether `error` is how the kernel answers a read of a process or
/// thread that has gone: its file is there no more, or what it named
/// ended while it was read. A `/proc` mounted to hide other accounts'
/// processes answers the first for one it hides too, which a look
/// can't tell from one gone and passes over, as it always did.
fn gone(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
        || error.raw_os_error() == Some(rustix::io::Errno::SRCH.raw_os_error())
}

/// What the process whose folder is `process` tells in its `status`,
/// read as bytes. A process names itself, and the kernel writes that
/// name there whatever of it is no text, so what is no text is read
/// as the mark of none where it stands and fails no read: each reader
/// of a status reads it so, or one read of a process tells what the
/// next can't.
fn status_of(process: &Path) -> std::io::Result<String> {
    let told = fs::read(process.join("status"))?;
    Ok(String::from_utf8(told)
        .unwrap_or_else(|no_text| String::from_utf8_lossy(no_text.as_bytes()).into_owned()))
}

/// A process's name and its parent's id, as [`named`] reads them, from
/// a `status` file's bytes, whatever of them is no text.
fn named_in(status: &[u8]) -> Option<(String, i32)> {
    named(&String::from_utf8_lossy(status)).map(|(name, parent)| (name.to_owned(), parent))
}

/// What the kernel's children file at `path` tells, read in reads of
/// `read`'s length, [`CHILDREN_READ`], rather than std's, which start
/// with a few bytes; `read` is lent so each thread's file needn't make
/// one afresh.
fn told_children(path: &Path, read: &mut [u8]) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut told = Vec::new();
    loop {
        let got = std::io::Read::read(&mut file, read)?;
        if got == 0 {
            break;
        }
        told.extend_from_slice(read.get(..got).unwrap_or_default());
    }
    String::from_utf8(told).map_err(std::io::Error::other)
}

/// Whether process `pid` in `procs` holds open the log pi keeps of
/// `session` in `logs`, `<folder>/<time>_<session>.jsonl`, as the kernel
/// names each open file in its `fd` folder. Pi holds its session's log
/// open as it owns it, and a host each it hosts, so this says the
/// process means to own it, which a helper writing another's presence
/// by habit doesn't. Only a name shaped as that log is looked at, so no
/// other file's mount is asked, and it must lie where it is named as the
/// node sees it: a process names a file from its own mount namespace.
fn holds_log(procs: &Path, pid: i32, logs: &Path, session: &str) -> bool {
    let Ok(open) = fs::read_dir(procs.join(pid.to_string()).join("fd")) else {
        return false;
    };
    let named = format!("_{session}.jsonl");
    let lies = |log: &PathBuf| fs::canonicalize(log).is_ok_and(|real| real == *log);
    let held = |log: PathBuf| is_log(&log, logs, &named) && lies(&log);
    (open.flatten()).any(|file| fs::read_link(file.path()).is_ok_and(held))
}

/// Whether `log` is a file in a folder of `logs` whose name ends as
/// `named` does, as the log pi keeps of a session is.
fn is_log(log: &Path, logs: &Path, named: &str) -> bool {
    let name = log.file_name().and_then(|name| name.to_str());
    log.parent().and_then(Path::parent) == Some(logs)
        && name.is_some_and(|name| name.ends_with(named))
}

/// The tool at `name` under `root`, the folder a machine's tools are
/// found under, to be run; none where `root` isn't said from `/`,
/// since a tool found from wherever the node stands is whatever was
/// laid there.
fn tool(root: &Path, name: &str) -> Option<Command> {
    root.is_absolute().then(|| Command::new(root.join(name)))
}

/// What `tool`, a `ps`, wrote to its output, where it ended well
/// inside [`PATIENCE`]; none where it tells nothing or wasn't asked, as
/// [`asks`] says of each, which every reader but [`may_say`] and
/// [`above_held`] takes alike.
///
/// A `ps` that tells nothing tells nothing of any process. Of what
/// reads that, [`may_say`] takes one cut off as leave and one never
/// asked as a refusal, which see; [`above_held`] and
/// [`judged_claimed`] read either as the strictest fence above the
/// asker, as [`unread_above`] does; [`charged`] reads an asker with
/// no forebear seen as one with none, so a start asked below a pi
/// then counts toward no cell's limit; and [`claimed_above`] then
/// names no claim above the asker, which is leave for nothing.
/// The rest that read a listing refuse, in words that name no `ps`:
/// "this asks from no session this node knows", or that the asker
/// doesn't run in a hold.
fn ran(tool: Command) -> Option<Vec<u8>> {
    wrote(tool).ok()
}

/// What `tool`, a `ps`, wrote, as [`ran`] tells it, with whose lack
/// it is where it tells nothing: the node's own where it wasn't
/// asked.
fn wrote(tool: Command) -> Result<Vec<u8>, Lack> {
    lacking(asks(tool, &Tools::of_ps(), read_apart))
}

/// What a tool `asked` wrote, or whose lack it is that it wrote
/// nothing.
fn lacking(asked: Asked) -> Result<Vec<u8>, Lack> {
    match asked {
        Asked::Wrote(wrote) => Ok(wrote),
        Asked::Nothing => Err(Lack::Untold),
        Asked::Unasked => Err(Lack::Unasked),
    }
}

/// Asks `tool`, counted among `tools` from before it starts, and
/// tells what it wrote to its output where it ended well inside
/// [`PATIENCE`]. It is given no input, and what it says of its
/// errors goes nowhere; what it writes inside its time is read
/// whole, whatever its size, by what `reads` starts apart
/// ([`read_apart`]).
///
/// It tells nothing where it couldn't be started, ended badly, or
/// was still running or still writing when that time was up, in
/// which case it is killed and waited for, so the tool itself is not
/// left running where a kill ends it. The wait after the kill is
/// [`KILLED_FOR`] at most ([`left_at_its_time`]), so a tool the
/// kernel can't end holds whoever asked that much longer and is then
/// left. What it started may be left too, and while that holds the
/// tool's output open it keeps the thread that reads it and the end
/// of the pipe that thread holds, with whatever it goes on to write.
/// Either way the tool stays counted until both are done with.
///
/// It is unasked where `tools` holds as many as it may and gives no
/// place inside its wait ([`Tools::a_place`]), when nothing is
/// started at all and the log is told ([`Tools::says_full`]); and
/// where `reads` can start nothing to read it, when it is killed and
/// waited for as one cut off is. An ask that waits for a place holds
/// whoever asked that much longer, [`PATIENCE`] at most for one of
/// the node's own counts.
fn asks(
    mut tool: Command,
    tools: &Tools,
    reads: impl FnOnce(std::process::ChildStdout, Heard, Arc<Counted>) -> std::io::Result<()>,
) -> Asked {
    let Some(counted) = tools.a_place(|| std::thread::sleep(LOOKED_AT_EVERY)) else {
        tools.says_full();
        return Asked::Unasked;
    };
    let asked = Instant::now();
    let Ok(mut child) = tool
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Asked::Nothing;
    };
    let (said, heard) = std::sync::mpsc::channel();
    // Read apart, so a tool that writes nothing and never ends is
    // waited on no longer than one that ends.
    if let Some(output) = child.stdout.take()
        && reads(output, said, Arc::clone(&counted)).is_err()
    {
        let _ = child.kill();
        let _ = left_at_its_time(child, KILLED_FOR, counted);
        return Asked::Unasked;
    }
    let wrote = heard.recv_timeout(PATIENCE).ok().and_then(Result::ok);
    let ended = loop {
        match child.try_wait() {
            Ok(Some(ended)) => break Some(ended),
            Ok(None) if wrote.is_some() && asked.elapsed() < PATIENCE => {
                std::thread::sleep(LOOKED_AT_EVERY);
            }
            _ => {
                let _ = child.kill();
                let _ = left_at_its_time(child, KILLED_FOR, counted);
                break None;
            }
        }
    };
    ended
        .filter(std::process::ExitStatus::success)
        .and(wrote)
        .map_or(Asked::Nothing, Asked::Wrote)
}

/// Starts a thread that reads `output`, a tool's, to its end and
/// says what it read to `said`, keeping the tool `counted` until
/// then: so a tool whose output something it started holds open
/// stays counted for as long as it keeps this thread.
///
/// # Errors
///
/// Where no thread can be started.
fn read_apart(
    mut output: std::process::ChildStdout,
    said: Heard,
    counted: Arc<Counted>,
) -> std::io::Result<()> {
    use std::io::Read as _;
    std::thread::Builder::new()
        .spawn(move || {
            let mut wrote = Vec::new();
            let _ = said.send(output.read_to_end(&mut wrote).map(|_| wrote));
            drop(counted);
        })
        .map(|_| ())
}

/// Waits for `child`, a tool already killed, to end, `killed_for` at
/// most. One still there then, as the kernel can't end one that
/// waits on a mount that answers nothing, is left to a thread that
/// waits for it and does nothing else, so whoever asked is held no
/// longer and the tool is still taken up the moment it ends; that
/// thread is answered, for a test to wait on. A tool so left keeps
/// that thread, and stays `counted`, until it ends. Where no thread
/// can be started, or the tool can't be looked at, it is left
/// unwaited: the kernel keeps what is left of it, and it stays
/// counted, until this node ends.
fn left_at_its_time(
    mut child: std::process::Child,
    killed_for: Duration,
    counted: Arc<Counted>,
) -> Option<std::thread::JoinHandle<()>> {
    let killed = Instant::now();
    while killed.elapsed() < killed_for {
        match child.try_wait() {
            Ok(None) => std::thread::sleep(LOOKED_AT_EVERY),
            Ok(Some(_)) => return None,
            Err(_) => {
                std::mem::forget(Left::of(counted));
                return None;
            }
        }
    }
    let left = Arc::new(Left::of(counted));
    let unwaited = Arc::clone(&left);
    let waits = std::thread::Builder::new().spawn(move || {
        let _ = child.wait();
        drop(left);
    });
    if waits.is_err() {
        std::mem::forget(unwaited);
    }
    waits.ok()
}

/// The owners `claims` prove on a machine that tells of its processes
/// by the tools under `root`, as a Mac does, whose kernel counts no
/// ticks: there a presence says when its owner started in
/// milliseconds since 1970 (`startedAt`), and `ps` tells each
/// process's start to the second. So a claim counts only where `ps`
/// lists its process as started in that second and named `pi` whole,
/// as a pi that runs names itself, where no other session held by no
/// host claims that process, and where `lsof` names the session's log
/// in `logs` among the files it holds open. No host's record is read
/// here, so a claim that names a host proves nothing.
/// `ps` is asked once for every claim, and `lsof` only of a process
/// whose claim the listing backs; each is given [`PATIENCE`], and
/// one still running then is killed and tells nothing ([`ran`]),
/// the wait for it to end being a second at most.
///
/// This fences habit and no more, as [`proved`] does for a session no
/// fence holds: any process of the account may name itself `pi`, write
/// a presence that says its start and hold a log open, so what is
/// proved is which process keeps pi's habit for a session, never that
/// no other process of the account stands in for one that isn't
/// running. A start is told to the second, so a later process given
/// the same id within it reads as the first. What reads a session's
/// fence off its process stays refused here ([`shown_fence`],
/// [`shown_fences`]), as does a host's word for a spawner
/// ([`Spawners::register`]); a carry ordered on a Mac is told its
/// session's fence from the node's own word of the hold it started
/// ([`held_fence`]), and refused where the node remembers none.
/// Every other ask this proof backs is
/// open there to whatever passes as a session not standing: a
/// reopening that leaves its fence behind for a looser machine and
/// a fork, a run told its session and its quest's scratch, a hold's
/// end, an orchestration, the reading of what that session's cell
/// sensed, and a make's asker, as the person where
/// that session's address holds the person's grant. No fence stands
/// between a Mac's processes and the person's login today, so
/// refusing these would stop the person's own sessions and no
/// forger; the day a session there runs fenced, they are shut as
/// the fence's readers are.
fn proved_listed(claims: &[Claim], root: &Path, logs: &Path) -> Result<Vec<(String, i32)>, String> {
    let listed = tool(root, PS)
        .and_then(|mut ps| {
            ps.args(["-axo", "pid=,lstart=,comm="])
                .env("TZ", "UTC")
                .env("LC_ALL", "C");
            ran(ps)
        })
        .map(|listed| starts(&String::from_utf8_lossy(&listed)))
        .ok_or_else(|| {
            "this machine's processes can't be listed, so who owns a session can't be \
             proved and no carry is ordered"
                .to_owned()
        })?;
    let alone = |pid: i32| {
        let its = |claim: &&Claim| claim.host.is_none() && claim.pid == Some(pid);
        claims.iter().filter(its).count() == 1
    };
    Ok(claims
        .iter()
        .filter_map(|claim| {
            let (pid, at) = (claim.pid?, claim.started_at?);
            let (second, name) = listed.get(&pid)?;
            let backed = claim.host.is_none()
                && *second == at.div_euclid(1000)
                && name == PI
                && alone(pid)
                && lists_log(root, pid, logs, &claim.session);
            backed.then(|| (claim.session.clone(), pid))
        })
        .collect())
}

/// When each process started, in seconds since 1970, and the name it
/// goes by, by its id, as `ps -axo pid=,lstart=,comm=` lists them
/// where it is asked in UTC and the C locale: the id, the day of the
/// week, the month, the day, the time and the year, then the name,
/// whole, which may hold spaces. A line that reads otherwise tells of
/// no process.
fn starts(listed: &str) -> HashMap<i32, (i64, String)> {
    listed
        .lines()
        .filter_map(|line| {
            let mut rest = line;
            let mut word = || {
                let (word, after) = rest.trim_start().split_once(char::is_whitespace)?;
                rest = after;
                Some(word)
            };
            let pid = word()?.parse().ok()?;
            let (_, month, day, time, year) = (word()?, word()?, word()?, word()?, word()?);
            let second = second_of(month, day, time, year)?;
            Some((pid, (second, rest.trim().to_owned())))
        })
        .collect()
}

/// The second since 1970 that `ps` names by its month, day, time and
/// year, read as UTC; none where any isn't a date's or a clock's.
fn second_of(month: &str, day: &str, time: &str, year: &str) -> Option<i64> {
    let month = MONTHS.iter().position(|name| *name == month)? + 1;
    let mut clock = time.split(':').map(str::parse::<i8>);
    let (hour, minute, second) = (
        clock.next()?.ok()?,
        clock.next()?.ok()?,
        clock.next()?.ok()?,
    );
    if clock.next().is_some() {
        return None;
    }
    let at = jiff::civil::DateTime::new(
        year.parse().ok()?,
        i8::try_from(month).ok()?,
        day.parse().ok()?,
        hour,
        minute,
        second,
        0,
    )
    .ok()?;
    let at = at.to_zoned(jiff::tz::TimeZone::UTC).ok()?;
    Some(at.timestamp().as_second())
}

/// Whether process `pid` holds open the log pi keeps of `session` in
/// `logs`, as `lsof -n -P -w -p PID -Fn` under `root` names each file
/// it holds open, on a line that begins `n`, and ends well in its
/// time ([`holds_log`], [`ran`]). It is asked to look up no network
/// name (`-n`) and no port's (`-P`): a log's line is the same
/// without them, and a lookup for each socket the process holds is
/// time a slow resolver could stretch past what is waited, which
/// was reasoned and not seen. It is asked for no warning too
/// (`-w`), which changes nothing read here, since what a tool says
/// of its errors goes nowhere ([`ran`]).
fn lists_log(root: &Path, pid: i32, logs: &Path, session: &str) -> bool {
    let Some(held) = tool(root, LSOF).and_then(|mut lsof| {
        lsof.args(["-n", "-P", "-w", "-p", &pid.to_string(), "-Fn"]);
        lacking(asks(lsof, &Tools::of_lsof(), read_apart)).ok()
    }) else {
        return false;
    };
    let named = format!("_{session}.jsonl");
    String::from_utf8_lossy(&held)
        .lines()
        .filter_map(|line| line.strip_prefix('n'))
        .any(|log| is_log(Path::new(log), logs, &named))
}

/// When process `pid` started, in clock ticks since boot, as its `stat`
/// in `procs` tells it: the twentieth field after its name, which is in
/// brackets and may hold spaces or brackets itself.
pub(super) fn started(procs: &Path, pid: i32) -> Option<u64> {
    start(procs, pid).ok().flatten()
}

/// [`started`], telling a process that has gone, of which there is
/// no start to read, from a read of the node's own that failed: its
/// `stat` couldn't be opened or read, as where the node is out of
/// files, or holds no start where one is looked for. The first is
/// the asker's doing and the second the node's, which only the node's
/// log can say.
pub(super) fn start(procs: &Path, pid: i32) -> std::io::Result<Option<u64>> {
    // Read as bytes: the kernel writes a process's name as it is,
    // and one that is no text must fail no read, or whoever names
    // its process so has the node say a failed read as it likes.
    let stat = match fs::read(procs.join(pid.to_string()).join("stat")) {
        Ok(stat) => stat,
        // A process that ends as its stat is read is no such process.
        Err(error) if gone(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    // What follows the name's last bracket is the kernel's own
    // digits and letters, whatever the name holds.
    let ticks = (stat.iter().rposition(|byte| *byte == b')'))
        .and_then(|at| std::str::from_utf8(stat.get(at + 1..)?).ok())
        .and_then(|after| after.split_whitespace().nth(19)?.parse().ok());
    ticks.map(Some).ok_or_else(|| {
        let shape = "its stat holds no start where one is looked for";
        std::io::Error::new(std::io::ErrorKind::InvalidData, shape)
    })
}

/// The value of the variable `key` names, its `=` included, in the
/// environment process `pid` in `procs` began with.
fn began_with(procs: &Path, pid: i32, key: &[u8]) -> Option<String> {
    let environ = fs::read(procs.join(pid.to_string()).join("environ")).ok()?;
    environ.split(|byte| *byte == 0).find_map(|pair| {
        let value = pair.strip_prefix(key)?;
        String::from_utf8(value.to_vec()).ok()
    })
}

/// The name the kernel gives the harness's pi-spawner, which a pi host
/// starts once for each of its sessions.
const SPAWNER: &str = "pi-spawner";

/// How many spawners are kept at most, so hosts that come and go can't
/// grow the node without end: those gone are let go first.
const SPAWNERS_KEPT: usize = 4096;

/// How long a reason a host's word was refused for goes unsaid once said,
/// so a host refused again later, after its unit was mended, is said again.
const REFUSAL_SAID_AGAIN: Duration = Duration::from_secs(60 * 60);

/// How many reasons a host's word was refused for are kept, all forgotten
/// once that many are.
const REFUSALS_KEPT: usize = 256;

/// Where the kernel says who may trace a process of the same user.
const PTRACE_SCOPE: &str = "sys/kernel/yama/ptrace_scope";

/// The node option that keeps SIGUSR1, which any process of the user may
/// send, from opening node's inspector.
const NO_SIGUSR1: &str = "--disable-sigusr1";

/// The variables that would run code inside a pi host as its node
/// starts, so a host given any of them is refused, but for a blank
/// `NODE_OPTIONS`, which gives no option: node's own
/// options, where a require that finds nothing beside it looks (as a
/// library's optional require does), the compile cache whose code node
/// runs as the host's modules, the loader's libraries, and the modules
/// OpenSSL's configuration loads. A host's unit must unset each, as
/// core.nix's pi host unit does, or its word for a spawner isn't taken.
/// A plain run starts without each of these and more
/// ([`crate::run::LOADS_CODE`]), since what it starts may be any
/// program, not node alone.
const LOADS_CODE: [&str; 8] = [
    "NODE_OPTIONS",
    "NODE_PATH",
    "NODE_COMPILE_CACHE",
    "LD_PRELOAD",
    "LD_AUDIT",
    "LD_LIBRARY_PATH",
    "OPENSSL_CONF",
    "OPENSSL_MODULES",
];

/// Whether a node option, its underscores read as dashes and its quotes
/// and escapes dropped, opens node's inspector or lets SIGUSR1 open it
/// again, as `--no-disable-sigusr1` does after [`NO_SIGUSR1`].
fn opens_inspector(option: &str) -> bool {
    let option = option.replace(['"', '\\'], "").replace('_', "-");
    option.starts_with("--inspect") || option.starts_with("--no-disable-sigusr1")
}

/// Why a process here might trace another of its user, if it might: a
/// pi host's word is taken, and a spawner it said proves its session,
/// only while the kernel lets a process trace none but its descendants.
fn tracing_open(procs: &Path) -> Option<&'static str> {
    let scope = fs::read_to_string(procs.join(PTRACE_SCOPE))
        .ok()
        .and_then(|scope| scope.trim().parse::<u8>().ok());
    match scope {
        None => Some("this machine doesn't say who may trace a process"),
        Some(0) => Some("any process here may trace another of its user"),
        Some(_) => None,
    }
}

/// Why another process of its user could run code inside the pi host at
/// `pid` through node's inspector, if it could: unless node's first
/// option is [`NO_SIGUSR1`], as a host's unit starts it, a SIGUSR1 opens
/// it, and an option on its command line may open it outright. The
/// first, since an option taking a value would take one later as its
/// own. Any `NODE_OPTIONS` but a blank one is refused, since besides
/// opening the inspector, `--require` or `--import` there runs code as
/// the host before it starts; a host's unit clears it. So is any
/// other [`LOADS_CODE`]
/// variable, which loads a library's or a module's code into the host as
/// it starts.
/// An environment that can't be read is taken as one that might hold
/// some.
fn inspector_open(procs: &Path, pid: i32) -> Option<String> {
    let process = procs.join(pid.to_string());
    let Ok(line) = fs::read(process.join("cmdline")) else {
        return Some(format!("process {pid}'s command line can't be read"));
    };
    let words: Vec<String> = line
        .split(|byte| *byte == 0)
        .skip(1)
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect();
    let closed = words
        .first()
        .is_some_and(|word| word.replace('_', "-") == NO_SIGUSR1);
    if !closed {
        return Some(format!(
            "process {pid} runs node without {NO_SIGUSR1} as its first option, so any \
             process of its user may open its inspector"
        ));
    }
    let Ok(environ) = fs::read(process.join("environ")) else {
        return Some(format!(
            "process {pid}'s environment can't be read, so what it loads can't be told"
        ));
    };
    for name in LOADS_CODE {
        let prefix = format!("{name}=");
        let given = environ
            .split(|byte| *byte == 0)
            .filter_map(|pair| pair.strip_prefix(prefix.as_bytes()))
            // A blank NODE_OPTIONS gives node no option. A blank path is
            // another matter: node and the loader take " " as a folder
            // beside them, and the loader an empty entry as the working
            // folder.
            .any(|value| name != "NODE_OPTIONS" || !value.iter().all(u8::is_ascii_whitespace));
        if given {
            return Some(format!(
                "process {pid} is given {name}, which could run code in it; a pi host \
                 takes it from the shell or service manager that started it"
            ));
        }
    }
    words
        .iter()
        .any(|word| opens_inspector(word))
        .then(|| format!("process {pid} runs node with an option that opens its inspector"))
}

/// What a pi host said of a spawner it started: itself, by its id and
/// its start in clock ticks, and the session the spawner serves.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Registered {
    host: (i32, u64),
    session: String,
}

/// Each hosted session's spawners, by each spawner's id and start, as
/// their host said them, for as long as the node runs. A session may
/// have more than one, since a host starts another for a session's next
/// quest while the last finishes what it runs.
#[derive(Debug)]
pub struct Spawners {
    kept: Mutex<HashMap<(i32, u64), Registered>>,
    /// How many it keeps at most.
    room: usize,
    /// Why a host's word for a spawner was refused, by the reason with its
    /// digits aside, and when it was last said, kept apart from the runs'
    /// reasons so that no flood of these forgets those.
    refused: Mutex<HashMap<String, Instant>>,
}

impl Default for Spawners {
    fn default() -> Self {
        Self::with_room(SPAWNERS_KEPT)
    }
}

impl Spawners {
    /// None yet, with room for `room`.
    fn with_room(room: usize) -> Self {
        Self {
            kept: Mutex::default(),
            room,
            refused: Mutex::default(),
        }
    }

    /// Whether a host's word for a spawner refused for `why` at `now` is
    /// to be said: once for each reason, whichever processes it names, so
    /// speakers that come and go each say no more, and again once
    /// [`REFUSAL_SAID_AGAIN`] has passed, so a host refused again later
    /// is heard.
    pub fn first_refusal(&self, why: &str, now: Instant) -> bool {
        let kind: String = why.chars().filter(|c| !c.is_ascii_digit()).collect();
        let mut said = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        if said.len() >= REFUSALS_KEPT && !said.contains_key(&kind) {
            said.clear();
        }
        let due = said
            .get(&kind)
            .is_none_or(|at| now.saturating_duration_since(*at) >= REFUSAL_SAID_AGAIN);
        if due {
            said.insert(kind, now);
        }
        due
    }

    /// Takes the word of `host`, the process at the other end of the
    /// connection and its start as read when the node took it, that its child
    /// `spawner`, by its id and the start the host read before handing it
    /// any command, is the pi-spawner it started for `session`.
    ///
    /// The kernel names the host, so no command it runs can speak for it;
    /// and with ptrace limited to a process's own descendants, and node's
    /// inspector shut to SIGUSR1 and opened by none of its options, none
    /// can make the running host speak, so a machine where any process may
    /// trace another of its user is refused, as is a host whose inspector
    /// another could open. The host must prove `session` as its own, and
    /// the spawner must be its child, named pi-spawner, started when the
    /// host says. A spawner serves one session, and a session's spawners
    /// are one host's at a time, since a session proves under one host at
    /// a time: once it proves under another, that host's word is taken,
    /// though the first's spawners run on.
    ///
    /// That holds only while no command can change the host's code: one
    /// that can rewrite the harness a host loads, then end the host, has
    /// its code run as the host when the host starts again, which may say
    /// any spawner. So the word proves a session only where the host's
    /// sessions run their commands fenced from the harness's files, and
    /// where the host loads no extension its sessions can write, as a
    /// trusted project's own are today: no fence closes that.
    ///
    /// # Errors
    ///
    /// When any of that can't be shown, saying which.
    pub fn register(
        &self,
        host: (Option<i32>, Option<u64>),
        spawner: (i32, u64),
        session: &str,
        processes: &Processes,
        owners: &[(String, i32)],
        claims: &[Claim],
    ) -> Result<(), String> {
        let procs = match processes {
            Processes::Folder(procs) => procs,
            Processes::Unattended(_) => {
                return Err(
                    "this machine runs unattended, where every run is told its agent, so \
                     no spawner is told"
                        .into(),
                );
            }
            Processes::Listed(_) => {
                return Err(
                    "this machine can't say when a process started, so no spawner is told".into(),
                );
            }
        };
        if let Some(why) = tracing_open(procs) {
            return Err(format!(
                "{why}, so a host's word can't be told from a command's"
            ));
        }
        let pid = host
            .0
            .ok_or("nothing names the process that says it, so no spawner is told")?;
        let ticks = host.1.ok_or_else(|| {
            format!("process {pid}'s start couldn't be read, so its spawner isn't told")
        })?;
        let hosts_it = owners
            .iter()
            .any(|(owned, owner)| owned == session && *owner == pid)
            && claims.iter().any(|claim| {
                claim.session == session
                    && claim.pid == Some(pid)
                    && claim.host.is_some()
                    && claim.start_ticks == Some(ticks)
            });
        if !hosts_it || started(procs, pid) != Some(ticks) {
            return Err(format!(
                "process {pid} is no pi host proving the session, so it can't say its spawner"
            ));
        }
        if let Some(why) = inspector_open(procs, pid) {
            return Err(format!("{why}, so its word can't be told from a command's"));
        }
        let status =
            status_of(&procs.join(spawner.0.to_string())).map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound => format!("process {} has gone", spawner.0),
                kind => format!("process {} can't be read: {kind}", spawner.0),
            })?;
        let child = named(&status).is_some_and(|(name, parent)| name == SPAWNER && parent == pid);
        if !child {
            return Err(format!(
                "process {} is no pi-spawner of the host's own",
                spawner.0
            ));
        }
        if started(procs, spawner.0) != Some(spawner.1) {
            return Err(format!(
                "process {} started at another time than the host says",
                spawner.0
            ));
        }
        // A spawner counts only while it and the host that said it run, so
        // one left behind by a host that ended holds nothing for long.
        let live = |spawner: &(i32, u64), said: &Registered| {
            started(procs, spawner.0) == Some(spawner.1)
                && started(procs, said.host.0) == Some(said.host.1)
        };
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let asked = Registered {
            host: (pid, ticks),
            session: session.to_owned(),
        };
        if let Some(said) = kept.get(&spawner) {
            return if *said == asked {
                Ok(())
            } else {
                Err(format!(
                    "process {} serves {} already",
                    spawner.0, said.session
                ))
            };
        }
        if kept.len() >= self.room {
            kept.retain(|spawner, said| live(spawner, said));
        }
        if kept.len() >= self.room {
            return Err("this node keeps as many spawners as it can".into());
        }
        kept.insert(spawner, asked);
        Ok(())
    }

    /// The session `host` registered `spawner` for, each by its id and
    /// start.
    fn serves(&self, spawner: (i32, u64), host: (i32, u64)) -> Option<String> {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.get(&spawner)
            .filter(|said| said.host == host)
            .map(|said| said.session.clone())
    }
}

/// Whether process `pid` in `procs` is pi's own, by the name the kernel
/// gives it.
fn named_pi(procs: &Path, pid: i32) -> bool {
    status_of(&procs.join(pid.to_string()))
        .is_ok_and(|status| named(&status).is_some_and(|(name, _)| name == PI))
}

/// Whether the pi host keyed `key`, at process `pid` started at `ticks`,
/// lists `session` among its own in its record in `hosts`: the file the
/// host keeps as `<pid>-<ticks>.json`, which pi itself trusts to tell
/// which sessions a host holds.
fn hosts_session(hosts: &Path, key: &str, pid: i32, ticks: u64, session: &str) -> bool {
    let Some(record) = host_file(&hosts.join(format!("{pid}-{ticks}.json")))
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return false;
    };
    record.get("key").and_then(Value::as_str) == Some(key)
        && record.pointer("/owner/pid").and_then(Value::as_i64) == Some(i64::from(pid))
        && record.pointer("/owner/startTicks").and_then(Value::as_u64) == Some(ticks)
        && record
            .get("sessions")
            .and_then(Value::as_array)
            .is_some_and(|sessions| {
                sessions
                    .iter()
                    .any(|one| one.get("id").and_then(Value::as_str) == Some(session))
            })
}

/// What a machine tells of the process that asks.
#[derive(Debug, PartialEq, Eq)]
enum Told {
    /// It runs as an agent, in this unit or below this pi.
    Agent(String),
    /// It is the person's own.
    Person,
    /// Nothing could be read of it, or of a forebear.
    Untold,
    /// The machine's tool wasn't asked of it, or couldn't be heard
    /// ([`Asked::Unasked`]): untold for now, by the node's own lack.
    Unasked,
}

/// What a machine that tells of its processes by its tools tells of
/// process `pid`, by what came of asking its `ps` for each process's
/// id, parent and name.
fn told_as_listed(pid: i32, listed: Asked) -> Told {
    match listed {
        Asked::Wrote(listed) => {
            let listed = listing(&String::from_utf8_lossy(&listed));
            forebears(pid, |process| listed.get(&process).cloned())
        }
        Asked::Nothing => Told::Untold,
        Asked::Unasked => Told::Unasked,
    }
}

/// Whether `said` may be put to a session when process `asker` asks, as
/// `processes` tell it, answering whether its asker was seen to be the
/// person's own: what claims to be from the person is refused from an
/// agent, or from an asker the kernel names no process for, saying why,
/// and anything else goes. An asker whose process can't be read is taken
/// at its word here, but not seen, so what it says as the person crosses
/// no link. On a Mac that is so of any asker its `ps` tells nothing
/// of: one it doesn't list, or lists with a forebear it doesn't; one
/// whose first 64 forebears (`FOREBEARS`), itself counted, hold no
/// pi and don't reach the first process, which an agent can make of
/// itself while `ps` is in good health; and every asker while `ps`
/// is missing, ends badly or is cut off at its time (`ran`), which a
/// loaded machine can bring on and a process of the account can at
/// will. So
/// there an agent's say marked as the person's can reach a session
/// of that machine. It stands as a habit of a Mac's, not a fence:
/// refusing it would refuse the person's own words while `ps` is
/// slow, and stop no agent, since one left behind by its pi already
/// reads there as the person (`Processes::tell`).
///
/// A `ps` that was never asked is no such doubt and is refused,
/// saying to ask again: the node has as many `ps` asked as it may
/// ([`TOOLS_AT_MOST`]) and none gave its place back inside the wait
/// for one ([`Tools::a_place`]), or could start no thread to read it
/// ([`Asked::Unasked`]). That is the node's own lack, which a
/// process of the account can bring on by leaving tools hung or by
/// starving the node of threads, and it would otherwise turn the
/// node's blindness into leave. It costs the person their own words
/// only until a tool left ends or a thread can be started.
pub fn may_say(asker: Option<i32>, processes: &Processes, said: &Value) -> Result<bool, String> {
    if !claims_the_person(said) {
        return Ok(false);
    }
    let Some(pid) = asker else {
        return Err(
            "nothing names the process that asks, so it can't speak as the person: \
                    only the person's own login says what they say"
                .to_owned(),
        );
    };
    says_as(processes.tell(pid))
}

/// Whether what claims the person may be said by an asker `told` so,
/// as [`may_say`] says of each.
fn says_as(told: Told) -> Result<bool, String> {
    match told {
        Told::Agent(unit) => Err(format!(
            "this asks from {unit}, an agent's, and an agent can't speak as the person: \
             only the person's own login says what they say"
        )),
        Told::Person => Ok(true),
        Told::Untold => Ok(false),
        Told::Unasked => Err(
            "this machine's processes couldn't be asked of just now, so what asks can't \
             be told from an agent and can't speak as the person: ask again"
                .to_owned(),
        ),
    }
}

/// How a refusal of what only the person's own login `does` ends
/// ([`persons_own`]).
fn only_the_persons(does: &str) -> String {
    format!("so it can't {does}: only the person's own login does")
}

/// What an ask of what only the person's own login `does` is refused
/// with where the kernel names no process at its connection
/// ([`persons_own`]), for an ask that names its process before it is
/// judged.
#[must_use]
pub fn unnamed(does: &str) -> String {
    format!(
        "nothing names the process that asks, {}",
        only_the_persons(does)
    )
}

/// Whether process `asker` is the person's own login, as `processes` tell
/// it, as only the person frees a quest an orchestrator holds or carries
/// a quest in one act: what it may then `do`, as a person says it.
///
/// # Errors
///
/// When the asker is an agent's, or nothing can be told of it.
pub fn persons_own(asker: Option<i32>, processes: &Processes, does: &str) -> Result<(), String> {
    let only = only_the_persons(does);
    let Some(pid) = asker else {
        return Err(unnamed(does));
    };
    match processes.tell(pid) {
        Told::Person => Ok(()),
        Told::Agent(unit) => Err(an_agents(&unit, does)),
        Told::Untold | Told::Unasked => Err(format!(
            "nothing could be read of the process that asks, {only}"
        )),
    }
}

/// What an ask from the agents' unit `unit` of what only the person's
/// own login `does` is refused with ([`persons_own`]).
fn an_agents(unit: &str, does: &str) -> String {
    format!(
        "this asks from {unit}, an agent's, {}",
        only_the_persons(does)
    )
}

/// The agents' unit process `asker` runs in, as its control group
/// names it ([`Processes::unit_of`]), with what its ask of what only
/// the person's own login `does` is refused with ([`persons_own`]),
/// for an ask a program in such a unit may make of some things and
/// not of others. None of any other asker, an agent's told by its
/// forebears or by its machine among them: [`persons_own`] judges
/// those.
#[must_use]
pub fn agents_own(
    asker: Option<i32>,
    processes: &Processes,
    does: &str,
) -> Option<(String, String)> {
    let unit = processes.unit_of(asker?)?;
    let refused = an_agents(&unit, does);
    Some((unit, refused))
}

/// Whether process `asker`, judged `by` as [`judge`] judges any asker,
/// claims and all, may relay a start as a linked node's: the node's own,
/// or one judged the person's, as a link's far end, a `mycelium link` an
/// ssh login runs, is. An agent's unit, a pi or a session's claim above
/// it, a fence's bar on gaining privileges or mounts of its own each
/// refuse it. On a machine no person works on every asker is judged an
/// agent's, since an agent's ssh login lands in a login's unit as the
/// person's does, so there the node's own process alone relays.
#[must_use]
pub fn relays(asker: Option<i32>, by: By) -> bool {
    by == By::Person
        || asker.is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()))
}

/// The session that asks, by its own id, among `owners`, each session of
/// this machine's that runs and the process that owns it, as [`proved`]
/// proves them: the one whose process the asker is, or runs below. A pi host owns
/// many sessions in one process, so among those the asker names its own,
/// as the harness tells each command it runs (`PI_SESSION_ID`); it can
/// name only one its own process's forebear owns. Refused, saying why,
/// when nothing names the asker, it runs below no session, or it can't be
/// told which.
///
/// Like [`may_say`], this fences habit, not an agent set on it: a host's
/// command may name another session of its host.
///
/// # Errors
///
/// When no one session can be told to ask.
///
/// See [`claimed_above`] for the sessions that may limit what the asker
/// does, which needs no proof.
pub fn session_of(
    asker: Option<i32>,
    processes: &Processes,
    owners: &[(String, i32)],
) -> Result<String, String> {
    let (pid, sessions) = owning(asker, processes, owners)?;
    if let [one] = sessions.as_slice() {
        return Ok((*one).to_owned());
    }
    match processes.named_session(pid) {
        Some(named) if sessions.contains(&named.as_str()) => Ok(named),
        _ => Err(format!(
            "this asks from a process {} sessions share, and doesn't name which of them it is",
            sessions.len()
        )),
    }
}

/// The session whose work trees a run `asker` asks for, by its id and its
/// start as read when the node took its connection, may stand in, as
/// [`session_of`] tells
/// who asks, but only where the process proved to
/// own it owns no other: a pi host's sessions share one process, and
/// which of them a command runs for is only what its environment says,
/// which any command there may set. So where a host holds more than one
/// session, one is told to a fence only by the spawner the host said it
/// started for it, which the asker runs below (`Processes::spawned_for`,
/// [`Spawners`]), never by what its command names.
///
/// Below a spawner its host said, where tracing is shut when it asks and
/// the host proves a session, the spawner decides alone: its session is
/// told however many share the host. The host's command line and
/// environment are read as it says the spawner, not as a command asks,
/// and a saying refused leaves an earlier one standing; only code already
/// inside the host could open its inspector between. Elsewhere alone is
/// counted over
/// every claim here, proved or not, since a session whose claim doesn't
/// prove yet still shares its host's process: the nearest of the asker
/// and its forebears that any claim or owner names must be named by
/// exactly one, the claims naming the same host and the sessions its
/// host's own record lists counted with it, and that one must be proved.
///
/// # Errors
///
/// When nothing names the asker, no session here claims it or its
/// forebears, the nearest claimed is claimed by more than one, or its
/// claim doesn't prove; below a said spawner, when its session no longer
/// proves; and, where the host proves a session and this node takes its
/// word (`Processes::takes_word_of`), when the asker is below a spawner
/// it holds no word for, or whose line has changed since it was said or
/// since the node took the asker's connection, or its lineage can't be
/// read again, though the host proves just one.
pub fn session_alone(
    asker: (Option<i32>, Option<u64>),
    processes: &Processes,
    owners: &[(String, i32)],
    claims: &[Claim],
    hosts: &Path,
    spawners: &Spawners,
) -> Result<String, String> {
    let (Some(pid), asker_started) = asker else {
        return Err(
            "nothing names the process that asks, so no session can be told to ask".to_owned(),
        );
    };
    let Some(process) = processes.lineage(pid).into_iter().find(|process| {
        claims.iter().any(|claim| claim.pid == Some(*process))
            || owners.iter().any(|(_, owner)| owner == process)
    }) else {
        return Err("this asks from no session this node knows".to_owned());
    };
    let keys: std::collections::BTreeSet<&str> = claims
        .iter()
        .filter(|claim| claim.pid == Some(process))
        .filter_map(|claim| claim.host.as_deref())
        .collect();
    let claimed = claims
        .iter()
        .filter(|claim| {
            claim.pid == Some(process)
                || claim
                    .host
                    .as_deref()
                    .is_some_and(|host| keys.contains(host))
        })
        .count();
    let sharing = claimed.max(hosted(hosts, process));
    let proved: Vec<&str> = owners
        .iter()
        .filter(|(_, owner)| *owner == process)
        .map(|(session, _)| session.as_str())
        .collect();
    // A host's sessions share its process, but each runs its commands
    // through a spawner of its own that the host said. The host's start
    // is as its proved claims say, since proving checked it.
    let host_started = claims
        .iter()
        .filter(|claim| claim.pid == Some(process) && claim.host.is_some())
        .filter(|claim| proved.contains(&claim.session.as_str()))
        .find_map(|claim| claim.start_ticks);
    // Below a spawner the host said, a command is told its session or
    // none, never another the host holds that proves alone.
    let spawned = host_started
        .zip(asker_started)
        .and_then(|(ticks, began)| processes.spawned_for((pid, began), (process, ticks), spawners));
    if let Some(session) = spawned {
        return if proved.contains(&session.as_str()) {
            Ok(session)
        } else {
            Err(format!(
                "this asks through a pi-spawner said for a session process {process} no longer \
                 proves"
            ))
        };
    }
    // One below a spawner whose word this node doesn't hold, as until the
    // host says it again once this node starts, is told none, though the
    // host holds only one: the spawner may serve a session gone since. So
    // is one whose lineage, read again, can't say whether it is below one.
    // A host that proves no session is told so instead, below.
    if !proved.is_empty() && !keys.is_empty() && processes.takes_word_of(process) {
        match processes.below_a_spawner(pid, process) {
            Some(false) => {}
            Some(true) => {
                return Err(format!(
                    "this asks below pi host process {process} through a pi-spawner this \
                     node can't tie to a session the host proves: it holds no word for \
                     the spawner, as where the host hasn't said it since this node \
                     started or its word was refused (the node's log says why), or a \
                     process on the line has changed since"
                ));
            }
            None => {
                return Err(format!(
                    "this asks below pi host process {process} by a lineage that, read \
                     again, can't say which of its pi-spawners it runs below"
                ));
            }
        }
    }
    let shared = sharing.max(proved.len());
    match proved.as_slice() {
        [one] if sharing <= 1 => Ok((*one).to_owned()),
        [] => Err(format!(
            "this asks below process {process}, whose session none proves"
        )),
        _ if !keys.is_empty() && processes.takes_word_of(process) => Err(format!(
            "this asks below pi host process {process}, which {shared} sessions share, \
             and below no pi-spawner this node ties to one of them"
        )),
        _ if !keys.is_empty() => Err(format!(
            "this asks below pi host process {process}, which {shared} sessions share, \
             and whose word for its pi-spawners this node can't take, as this \
             machine or that host stands"
        )),
        _ => Err(format!(
            "this asks from process {process}, which {shared} sessions share, so none is \
             proved alone"
        )),
    }
}

/// How far a session that asks to read what is kept for it alone is
/// proved to be the one that asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    /// By its own process or the spawner its host said for it, as
    /// [`session_alone`] proves one.
    Alone,
    /// Only by the session its process names (`PI_SESSION_ID`), as its
    /// host's own child: which of its host's sessions it is, is its own
    /// word.
    Named,
}

/// The session `asker` asks for, to read what is kept for that session
/// alone, and how far it is proved: as [`session_alone`] proves it
/// where that can; and, where it can't, the session the asker names
/// among those its host proves ([`session_of`]) where the asker is the
/// host's own child and this node takes the host's word. A harness runs
/// its own tools so, with no spawner between, and names the session it
/// runs each for. A host may run a command its agent chose the same
/// way, so a session so named is told only what any session of its
/// machine might be: [`Proof::Named`] says which was done. A command
/// below a spawner is never told by what it names.
///
/// # Errors
///
/// As [`session_alone`] refuses, where the asker isn't its host's own
/// child or names none of its sessions.
pub fn session_reading(
    asker: (Option<i32>, Option<u64>),
    processes: &Processes,
    owners: &[(String, i32)],
    claims: &[Claim],
    hosts: &Path,
    spawners: &Spawners,
) -> Result<(String, Proof), String> {
    let why = match session_alone(asker, processes, owners, claims, hosts, spawners) {
        Ok(session) => return Ok((session, Proof::Alone)),
        Err(why) => why,
    };
    let (Some(pid), _) = asker else {
        return Err(why);
    };
    let host = processes.lineage(pid).get(1).copied();
    let hosts_child = host.is_some_and(|host| {
        owners.iter().any(|(_, owner)| *owner == host) && processes.takes_word_of(host)
    });
    if !hosts_child {
        return Err(why);
    }
    let named = session_of(Some(pid), processes, owners).map_err(|_| why)?;
    Ok((named, Proof::Named))
}

/// The most sessions any pi host's record in `hosts` lists for process
/// `pid`, whenever it started, so a session its host holds counts toward
/// those sharing it before its own presence is written. A record of an
/// earlier process given the same id counts too, which only ever refuses.
fn hosted(hosts: &Path, pid: i32) -> usize {
    let prefix = format!("{pid}-");
    fs::read_dir(hosts)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&prefix))
        })
        .filter_map(|path| host_file(&path))
        .filter_map(|text| serde_json::from_str::<Value>(&text).ok())
        .filter_map(|record| record.get("sessions")?.as_array().map(Vec::len))
        .max()
        .unwrap_or(0)
}

/// The asker's process and the sessions of `owners` owned by the nearest
/// of it and its forebears to own any.
fn owning<'a>(
    asker: Option<i32>,
    processes: &Processes,
    owners: &'a [(String, i32)],
) -> Result<(i32, Vec<&'a str>), String> {
    let Some(pid) = asker else {
        return Err(
            "nothing names the process that asks, so no session can be told to ask".to_owned(),
        );
    };
    processes
        .lineage(pid)
        .into_iter()
        .find_map(|process| {
            let sessions: Vec<&str> = owners
                .iter()
                .filter(|(_, owner)| *owner == process)
                .map(|(session, _)| session.as_str())
                .collect();
            (!sessions.is_empty()).then_some((pid, sessions))
        })
        .ok_or_else(|| "this asks from no session this node knows".to_owned())
}

/// What `process`, a lookup of a process's name and parent, tells of `pid`
/// by its forebears: an agent's below a process named pi, the person's
/// once the chain ends without one.
fn forebears(pid: i32, process: impl Fn(i32) -> Option<(String, i32)>) -> Told {
    let mut at = pid;
    for _ in 0..FOREBEARS {
        let Some((name, parent)) = process(at) else {
            return Told::Untold;
        };
        if name == PI {
            return Told::Agent(format!("pi's process {at}"));
        }
        if name == PI_HOST {
            return Told::Agent(format!("pi's host {at}"));
        }
        if parent <= 1 {
            return Told::Person;
        }
        at = parent;
    }
    Told::Untold
}

/// The agent's unit a process runs in, as its `cgroup` file tells it, by
/// the unit's own name, or none for any other.
fn agents_unit(cgroup: &str) -> Option<String> {
    cgroup.lines().find_map(|line| {
        // Control groups v2 tell one line, its hierarchy 0 and no
        // controllers named: `0::<path>`.
        let path = line.strip_prefix("0::")?;
        let (_, below) = path.split_once(".service/").filter(|(manager, _)| {
            manager
                .rsplit('/')
                .next()
                .is_some_and(|unit| unit.starts_with("user@"))
        })?;
        AGENTS_UNITS
            .iter()
            .any(|unit| below.starts_with(unit))
            .then(|| below.rsplit('/').next().unwrap_or(below).to_owned())
    })
}

/// A process's name and its parent's id, as its `status` file tells them.
fn named(status: &str) -> Option<(&str, i32)> {
    let field = |key: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::trim)
    };
    Some((field("Name:")?, field("PPid:")?.parse().ok()?))
}

/// Each process's name and parent, by its id, as `ps -axo
/// pid=,ppid=,comm=` lists them: a Mac's `comm` is the program's whole
/// path, spaces and all, so its name is what follows the last slash. A
/// `node` in a folder named [`PI_HOST`] is the pi host's own, and goes by
/// that name, so it is told from every other node program.
fn listing(listed: &str) -> HashMap<i32, (String, i32)> {
    listed
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim_start().split_once(char::is_whitespace)?;
            let (parent, command) = rest.trim_start().split_once(char::is_whitespace)?;
            let command = command.trim();
            let mut path = command.rsplit('/');
            let name = path.next().unwrap_or(command);
            let name = if name == "node" && path.next() == Some(PI_HOST) {
                PI_HOST
            } else {
                name
            };
            Some((pid.parse().ok()?, (name.to_owned(), parent.parse().ok()?)))
        })
        .collect()
}

/// Whether `claim` names `process` as its session's own, so whatever
/// runs below that process runs below the session: never where the
/// process is this node's own. A room's node writes each seat's
/// presence itself, as the seat reaches it by its worker socket, and
/// names its own process the owner, so read as the seat's claim that
/// would put the seat above every process the node starts, each link it
/// dials among them, though the seat started none of them.
fn claims_as_its_own(claim: &Claim, process: i32) -> bool {
    claim.pid == Some(process) && u32::try_from(process) != Ok(std::process::id())
}

/// The sessions of `claims` whose process is the asker or one of its
/// forebears, nearest first, this node's own process apart
/// ([`claims_as_its_own`]). Nothing is proved: a claim here can only
/// limit what the asker may do, so one forged or stale costs the asker,
/// not the machine. None are told where the asker's line wasn't
/// listed, as a machine that tells of its processes by its tools may
/// leave it: so this is for a reader that takes no claim for leave
/// only, as [`shows_unfenced`] does, and one that judges by the
/// claims reads [`unread_above`] or [`judged_claimed`].
#[must_use]
pub fn claimed_above(asker: Option<i32>, processes: &Processes, claims: &[Claim]) -> Vec<String> {
    claims_above(asker, processes, claims).unwrap_or_default()
}

/// The fences [`judge`] is told stand above process `asker` by a
/// reader that reads no session's word of its fence: one unread, the
/// strictest, for each session claiming it ([`claimed_above`]), and
/// one where its line wasn't listed, its `ps` never asked or telling
/// nothing, with why ([`Unlisted`]). So an asker whose listing
/// failed is never judged the person there, whatever [`judge`] reads
/// of the asker itself after.
#[must_use]
pub fn unread_above(
    asker: Option<i32>,
    processes: &Processes,
    claims: &[Claim],
) -> (Vec<Option<Kind>>, Option<Unlisted>) {
    match claims_above(asker, processes, claims) {
        Ok(above) => (vec![None; above.len()], None),
        Err(lack) => (vec![None], Some(Unlisted::of(lack))),
    }
}

/// The sessions [`claimed_above`] tells.
///
/// # Errors
///
/// Where the asker's line wasn't listed
/// ([`Processes::line_asked`]): the machine's `ps` was never asked
/// of it or told nothing, which says nothing of whether a session
/// claims the asker.
fn claims_above(
    asker: Option<i32>,
    processes: &Processes,
    claims: &[Claim],
) -> Result<Vec<String>, Lack> {
    let Some(pid) = asker else {
        return Ok(Vec::new());
    };
    let line = processes.line_asked(pid)?;
    let claiming = line.into_iter().flat_map(|process| {
        claims
            .iter()
            .filter(move |claim| claims_as_its_own(claim, process))
            .map(|claim| claim.session.clone())
    });
    Ok(claiming.collect())
}

/// Who process `asker` is, for a command it asks to run, and the
/// sessions claiming it ([`claimed_above`]): [`judge`]'s word of it
/// under the fence each of those sessions `says` it runs in and the
/// holds of `holds` it runs in ([`above_held`]). An asker whose line
/// wasn't listed ([`claims_above`]), its `ps` never asked or telling
/// nothing, is judged under no fence, the strictest, and named as
/// claimed by none: a process of the account can fill the node's
/// count of `ps`, or starve the machine's `ps`, for that one
/// listing, and would otherwise be judged without the stricter word
/// of a session above it. With them, where no session's claim was
/// read and what the node couldn't read made the asker strict, why
/// ([`Unlisted`]): the person's own start is judged so too where a
/// listing fails once, so what refuses it says that asking again
/// mends it.
#[must_use]
pub fn judged_claimed(
    asker: Option<i32>,
    processes: &Processes,
    claims: &[Claim],
    says: impl Fn(&str) -> Option<Kind>,
    holds: &Result<Vec<HoldStarted>, String>,
) -> (By, Vec<String>, Option<Unlisted>) {
    let claimed = claims_above(asker, processes, claims);
    judged_as(claimed, asker, processes, says, holds)
}

/// What [`judged_claimed`] tells, where `claimed` is what
/// [`claims_above`] told of the asker.
fn judged_as(
    claimed: Result<Vec<String>, Lack>,
    asker: Option<i32>,
    processes: &Processes,
    says: impl Fn(&str) -> Option<Kind>,
    holds: &Result<Vec<HoldStarted>, String>,
) -> (By, Vec<String>, Option<Unlisted>) {
    let unlisted = claimed.as_ref().err().copied().map(Unlisted::of);
    let above = claimed.unwrap_or_default();
    let mut kinds: Vec<_> = above.iter().map(|session| says(session)).collect();
    if unlisted.is_some() {
        kinds.push(None);
    }
    // On a Mac, never looser than the hold the asker runs in.
    let (kinds, held) = above_held(asker, processes, kinds, holds);
    let unlisted = unlisted.or(held);
    (judge(asker, processes, &kinds), above, unlisted)
}

/// The session whose cell a start `asker` asks counts toward: the one
/// claiming the nearest of the asker and its forebears that any claim
/// names as its own ([`claims_as_its_own`]), where only one does. A pi
/// host's sessions all claim its one process, so there the one the
/// asker names its own (`PI_SESSION_ID`)
/// counts, if it is among them, and otherwise none. An agent sets its own
/// environment, so one there may name another of the host's sessions and
/// charge that cell rather than its own; the node's number still bounds
/// them all. A claim proves nothing, so this is a fair share, never a
/// fence.
#[must_use]
pub fn charged(asker: Option<i32>, processes: &Processes, claims: &[Claim]) -> Option<String> {
    let pid = asker?;
    let mut nearest: Vec<&str> = processes.lineage(pid).into_iter().find_map(|process| {
        let named: Vec<&str> = claims
            .iter()
            .filter(|claim| claims_as_its_own(claim, process))
            .map(|claim| claim.session.as_str())
            .collect();
        (!named.is_empty()).then_some(named)
    })?;
    nearest.sort_unstable();
    nearest.dedup();
    if let [one] = nearest.as_slice() {
        return Some((*one).to_owned());
    }
    processes
        .named_session(pid)
        .filter(|named| nearest.contains(&named.as_str()))
}

/// Who process `asker` is, for a command it asks to run, as `processes`
/// tell it, where `above` is the fence each session claiming it says it
/// runs in, or none where that can't be read. It is an agent when it
/// runs as one, as [`Processes::tell`] says, or below a session, or it
/// was fenced as the node wasn't: it may gain no privileges where the
/// node may, or it sees other mounts. An agent runs in the strictest
/// fence above it, at least the agent fence, and strictly fenced where
/// none is claimed. An asker nothing can be told of is a strictly fenced
/// agent too, so a doubt only ever makes a run stricter.
///
/// Like [`may_say`], this fences habit, not an agent set on it.
#[must_use]
pub fn judge(asker: Option<i32>, processes: &Processes, above: &[Option<Kind>]) -> By {
    let fence = above
        .iter()
        .map(|kind| kind.unwrap_or(Kind::Strict))
        .max()
        .map_or(Kind::Strict, |kind| kind.max(Kind::Fence));
    let Some(pid) = asker else {
        return By::Agent(Kind::Strict);
    };
    if !above.is_empty() {
        return By::Agent(fence);
    }
    match processes.tell(pid) {
        Told::Person => {}
        Told::Agent(_) => return By::Agent(fence),
        Told::Untold | Told::Unasked => return By::Agent(Kind::Strict),
    }
    if let Processes::Folder(procs) = processes.kernel()
        && (gains_less(procs, pid) || mounts_otherwise(procs, pid))
    {
        return By::Agent(fence);
    }
    By::Person
}

/// Who asks a start that declares `declared`, where [`judge`] said `by`.
/// A declaration raises a looser judgement of an agent to the fence it
/// names, since that only fences more, and never lowers one, whatever
/// declared it: the node can't tell the harness's start from one the
/// agent asks itself, and an agent reading a stranger's text can be
/// asked to say anything, so a child of a strict session runs strict.
/// The person's starts are judged as they were.
#[must_use]
pub fn declaring(by: By, declared: Option<DeclaredFence>) -> By {
    match (by, declared) {
        (By::Agent(judged), Some(declared)) => By::Agent(judged.max(declared.kind.into())),
        _ => by,
    }
}

/// Who asks a start relayed to a room, where its link's end was judged
/// `by` and the start declares `declared`, where `opens_nothing` says the
/// room's sessions run as an account of their own, the link's key proved
/// the node relaying it, and the room's agent fence opens no forge and no
/// secret. There an
/// agent's start runs in the fence it declares, never looser than the
/// agent fence, since a session there holds nothing of the person's a
/// stranger's text could reach but the room's other sessions; a start
/// that declares none stays as judged. Anywhere else a declaration only
/// raises the judgement, as [`declaring`] says.
#[must_use]
pub fn relayed_to_a_room(by: By, declared: Option<DeclaredFence>, opens_nothing: bool) -> By {
    match (by, declared) {
        (By::Agent(_), Some(declared)) if opens_nothing => By::Agent(declared.kind.into()),
        _ => declaring(by, declared),
    }
}

/// Why [`unclaimed_because`] says an asker is an agent's where the
/// kernel names no process at it.
pub const UNNAMED: &str = "the kernel names no process at it";

/// Why [`unclaimed_because`] says an asker is an agent's where nothing
/// of its process can be read.
pub const UNTOLD: &str = "nothing can be read of it or a forebear, so it can't be told";

/// Why [`judge`] tells process `asker` an agent's where no session
/// claims it, as `processes` tell it, in words a refusal can say: the
/// step of the judgement that made it one. It is asked on the node's
/// own thread, so a Mac's `ps` is asked for it only where a place is
/// free at once ([`Tools::at_once`]), and tells nothing where none
/// is.
#[must_use]
pub fn unclaimed_because(asker: Option<i32>, processes: &Processes) -> &'static str {
    let Some(pid) = asker else {
        return UNNAMED;
    };
    match processes.told(pid, &Tools::of_ps().at_once()) {
        Told::Agent(_) => return "an agent's unit, or pi or a pi host above it, runs it",
        Told::Untold | Told::Unasked => return UNTOLD,
        Told::Person => {}
    }
    if let Processes::Folder(procs) = processes.kernel() {
        if let Some(why) = gains_less_because(procs, pid) {
            return why;
        }
        if mounts_otherwise(procs, pid) {
            return "it sees mounts of its own, as a fence's process does";
        }
    }
    "nothing marks it an agent's"
}

/// Why [`gains_less_because`] takes a process to gain less than the
/// node where its status can't be read.
pub const BAR_UNREAD: &str =
    "whether it may gain privileges can't be read, so it is taken as one a fence bars";

/// Whether process `pid` may gain no privileges, as a fence sets, while
/// the node itself may ([`gains_less_because`]).
fn gains_less(procs: &Path, pid: i32) -> bool {
    gains_less_because(procs, pid).is_some()
}

/// Why process `pid` is taken to gain less than the node, in words a
/// refusal can say, or nothing where it isn't: it may gain no
/// privileges, as a fence sets, or whether it may can't be read
/// ([`BAR_UNREAD`]), while the node itself isn't read to be barred. A
/// status that can't be read is so taken since what tells whose a
/// process is read that same status a moment before, and a process
/// can change what its own tells between the two; the doubt only
/// ever fences more.
fn gains_less_because(procs: &Path, pid: i32) -> Option<&'static str> {
    let why = match barred(procs, &pid.to_string()) {
        Some(false) => return None,
        Some(true) => "it is barred from gaining privileges, as a fence bars it",
        None => BAR_UNREAD,
    };
    (barred(procs, "self") != Some(true)).then_some(why)
}

/// Whether `process` in `procs`, by its id or as `self`, may gain no
/// privileges, as a fence sets and never sheds, or nothing where its
/// status can't be read, which each asker of it takes as the stricter
/// word for what it weighs.
pub(super) fn barred(procs: &Path, process: &str) -> Option<bool> {
    status_of(&procs.join(process))
        .ok()
        .map(|status| bars(&status))
}

/// Whether a process's `status` tells that it may gain no privileges.
fn bars(status: &str) -> bool {
    status
        .lines()
        .find_map(|line| line.strip_prefix("NoNewPrivs:"))
        .is_some_and(|value| value.trim() == "1")
}

/// Whether process `pid` sees other mounts than the node does, as one a
/// fence put in a namespace of its own does, or can't be told where the
/// node's own can.
fn mounts_otherwise(procs: &Path, pid: i32) -> bool {
    let mounts = |process: &str| fs::read_link(procs.join(process).join("ns").join("mnt")).ok();
    mounts("self").is_some_and(|own| mounts(&pid.to_string()) != Some(own))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::rc::Rc;

    use serde_json::json;

    use super::*;
    use crate::placement::{FenceFrom, FenceKind};

    /// A control group under the person's service manager, as the kernel
    /// tells it.
    fn under_manager(below: &str) -> String {
        format!("0::/user.slice/user-1000.slice/user@1000.service/{below}\n")
    }

    #[test]
    fn a_plain_run_starts_without_whatever_would_load_code_into_a_host() {
        // What would load code into node loads code into a plain run's
        // program too, so a name added here and missed there leaves one
        // open.
        for name in LOADS_CODE {
            assert!(
                crate::run::LOADS_CODE.contains(&name),
                "a plain run starts without {name}, as a host must"
            );
        }
    }

    #[test]
    fn an_agents_unit_is_told_by_where_the_machine_runs_agents() {
        for (below, unit) in [
            (
                "agents.slice/pi-host-work-background.service",
                "pi-host-work-background.service",
            ),
            (
                "agents.slice/mycelium-pi-f3d9.scope",
                "mycelium-pi-f3d9.scope",
            ),
            (
                "jobs.slice/jobs-work.slice/jobs-work-unranked.slice/work-12-3.scope",
                "work-12-3.scope",
            ),
            ("offload.slice/run-p40-i41.scope", "run-p40-i41.scope"),
        ] {
            assert_eq!(
                agents_unit(&under_manager(below)).as_deref(),
                Some(unit),
                "{below} is an agent's"
            );
        }
    }

    #[test]
    fn a_session_a_node_holds_runs_where_agents_are_told() {
        let command =
            crate::hold::start::Scope::Apart.command(std::path::Path::new("/bin/mycelium"), "f00d");
        let words: Vec<String> = command
            .get_args()
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        let given = |flag: &str| {
            words
                .iter()
                .find_map(|word| word.strip_prefix(flag))
                .expect("systemd-run is told it")
                .to_owned()
        };
        let below = format!("{}/{}.scope", given("--slice="), given("--unit="));
        assert_eq!(
            agents_unit(&under_manager(&below)).as_deref(),
            Some("mycelium-pi-f00d.scope"),
            "{below}, where a node starts a held session, is an agent's, kept off the \
             person's own programs' floor"
        );
    }

    #[test]
    fn the_persons_own_units_are_no_agents() {
        for below in [
            "session.slice/quickshell.service",
            "background.slice/agents.service",
            "agents.slice/kitty-2830-4.scope",
            "app.slice/app-niri-slack-100507.scope",
        ] {
            assert_eq!(
                agents_unit(&under_manager(below)),
                None,
                "{below} is the person's"
            );
        }
        assert_eq!(
            agents_unit("0::/system.slice/jobs.slice/sshd.service\n"),
            None,
            "a unit outside the person's service manager is no agent's"
        );
    }

    /// A stand-in for `/proc` telling each of `processes`, by its id, its
    /// name, its parent and the control group it runs in.
    fn procs(processes: &[(i32, &str, i32, &str)]) -> tempfile::TempDir {
        let procs = tempfile::tempdir().expect("a stand-in for /proc");
        for (pid, name, parent, below) in processes {
            let process = procs.path().join(pid.to_string());
            fs::create_dir(&process).expect("its folder is made");
            fs::write(
                process.join("status"),
                format!("Name:\t{name}\nUmask:\t0022\nState:\tS (sleeping)\nPPid:\t{parent}\n"),
            )
            .expect("its status is written");
            fs::write(process.join("cgroup"), under_manager(below)).expect("its group is written");
        }
        procs
    }

    /// Writes, for process `pid` in `procs`, that it runs the pi host's
    /// script under node given `options`, in an environment holding
    /// `node_options` as its `NODE_OPTIONS` where any are given.
    fn runs_node(procs: &Path, pid: i32, options: &[&str], node_options: Option<&str>) {
        let process = procs.join(pid.to_string());
        let words: Vec<&str> = std::iter::once("node")
            .chain(options.iter().copied())
            .chain(["/x/scripts/pi-host.ts", "background"])
            .collect();
        fs::write(process.join("cmdline"), format!("{}\0", words.join("\0")))
            .expect("its command line is written");
        let environ = node_options.map_or_else(
            || "PATH=/bin\0".to_owned(),
            |options| format!("PATH=/bin\0NODE_OPTIONS={options}\0"),
        );
        fs::write(process.join("environ"), environ).expect("its environment is written");
    }

    /// How core starts a pi host's node: its inspector shut to SIGUSR1.
    const HOST_NODE: [&str; 2] = ["--disable-sigusr1", "--max-old-space-size=8192"];

    /// The stand-in for `/proc` at `procs`, as the node reads it.
    fn folder(procs: &Path) -> Processes {
        Processes::Folder(procs.to_owned())
    }

    #[test]
    fn an_agent_may_say_anything_but_as_the_person() {
        let procs = procs(&[
            (
                40,
                "mycelium",
                2,
                "agents.slice/pi-host-work-attended.service",
            ),
            (41, "quickshell", 1, "session.slice/quickshell.service"),
        ]);
        let pause = json!({"act": "pause", "from": "person"});
        assert_eq!(
            may_say(Some(40), &folder(procs.path()), &pause),
            Err(
                "this asks from pi-host-work-attended.service, an agent's, and an agent can't \
                 speak as the person: only the person's own login says what they say"
                    .to_owned()
            ),
            "an agent claiming the person is refused, saying why"
        );
        assert_eq!(
            may_say(
                Some(40),
                &folder(procs.path()),
                &json!({"text": "your build is done", "from": "P9R1KI"})
            ),
            Ok(false),
            "an agent saying something as itself is let through"
        );
        assert_eq!(
            may_say(Some(41), &folder(procs.path()), &pause),
            Ok(true),
            "the person's own launcher is seen to be theirs"
        );
    }

    #[test]
    fn a_process_pi_started_is_an_agents_wherever_it_runs() {
        let procs = procs(&[
            (50, "mycelium", 49, "agents.slice/kitty-2830-4.scope"),
            (49, "bash", 48, "agents.slice/kitty-2830-4.scope"),
            (48, "pi", 47, "agents.slice/kitty-2830-4.scope"),
            (47, "zsh", 1, "agents.slice/kitty-2830-4.scope"),
        ]);
        assert_eq!(
            folder(procs.path()).tell(50),
            Told::Agent("pi's process 48".to_owned()),
            "a command pi ran in a terminal is pi's"
        );
        assert_eq!(
            folder(procs.path()).tell(47),
            Told::Person,
            "the person's own shell in that terminal is theirs"
        );
    }

    #[test]
    fn a_mac_tells_pis_commands_by_what_ps_lists() {
        let listed = listing(
            "    1     0 /sbin/launchd\n\
             \x20 700     1 /Applications/kitty.app/Contents/MacOS/kitty\n\
             \x20 701   700 -zsh\n\
             \x20 702   701 pi\n\
             \x20 703   702 /bin/bash\n\
             \x20 704   703 /Users/joel/.nix-profile/bin/mycelium\n\
             \x20 705   701 /Users/joel/.nix-profile/bin/mycelium\n\
             \x20 706     1 /Applications/Google Chrome.app/Contents/MacOS/Google Chrome\n\
             \x20 710     1 /nix/store/abc-pi-host-runtime-1.5.0/libexec/pi-host/node\n\
             \x20 711   710 /bin/zsh\n\
             \x20 712   711 /Users/joel/.nix-profile/bin/mycelium\n\
             \x20 713     1 /nix/store/abc-node/bin/node\n\
             \x20 714   713 /Users/joel/.nix-profile/bin/mycelium\n",
        );
        let process = |pid: i32| listed.get(&pid).cloned();
        assert_eq!(
            forebears(704, process),
            Told::Agent("pi's process 702".to_owned()),
            "a command pi ran is pi's"
        );
        assert_eq!(
            forebears(705, process),
            Told::Person,
            "the person's own command in that terminal is theirs"
        );
        assert_eq!(
            forebears(712, process),
            Told::Agent("pi's host 710".to_owned()),
            "a command a pi host's conversation ran is an agent's"
        );
        assert_eq!(
            forebears(714, process),
            Told::Person,
            "a host is known only by its own node, never as any node program"
        );
        assert_eq!(
            listed.get(&706).map(|(name, _)| name.as_str()),
            Some("Google Chrome"),
            "a program's name may hold spaces"
        );
        assert_eq!(
            forebears(999, process),
            Told::Untold,
            "one gone tells nothing"
        );
    }

    #[test]
    fn the_session_that_asks_is_the_one_whose_process_it_runs_below() {
        let procs = procs(&[
            (60, "mycelium", 59, "jobs.slice/jobs.service"),
            (59, "bash", 58, "jobs.slice/jobs.service"),
            (58, "pi", 1, "agents.slice/mycelium-pi-f3d9.scope"),
            (61, "mycelium", 1, "session.slice/quickshell.service"),
        ]);
        let owners = [("s-own".to_owned(), 58), ("s-other".to_owned(), 70)];
        assert_eq!(
            session_of(Some(60), &folder(procs.path()), &owners),
            Ok("s-own".to_owned()),
            "a command a session ran is that session's"
        );
        assert_eq!(
            session_of(Some(61), &folder(procs.path()), &owners),
            Err("this asks from no session this node knows".to_owned()),
            "the person's own process is no session's"
        );
        assert_eq!(
            session_of(None, &folder(procs.path()), &owners),
            Err("nothing names the process that asks, so no session can be told to ask".to_owned()),
            "nor is a client the kernel names no process for"
        );
    }

    #[test]
    fn among_a_hosts_sessions_the_one_its_command_names_asks() {
        let procs = procs(&[
            (80, "mycelium", 79, "jobs.slice/jobs.service"),
            (79, "bash", 78, "jobs.slice/jobs.service"),
            (
                78,
                "node",
                1,
                "agents.slice/pi-host-work-background.service",
            ),
        ]);
        let environ = procs.path().join("80").join("environ");
        let owners = [
            ("s-one".to_owned(), 78),
            ("s-two".to_owned(), 78),
            ("s-three".to_owned(), 90),
        ];
        let told = || session_of(Some(80), &folder(procs.path()), &owners);
        assert!(
            told().is_err_and(|why| why.contains("2 sessions share")),
            "a host's command that names no session is no one's"
        );
        fs::write(
            &environ,
            "HOME=/home/joel\0PI_SESSION_ID=s-two\0PATH=/bin\0",
        )
        .expect("its environment is written");
        assert_eq!(told(), Ok("s-two".to_owned()), "the one it names");
        fs::write(&environ, "PI_SESSION_ID=s-three\0").expect("written");
        assert!(
            told().is_err(),
            "never a session of another process, whatever it names"
        );
    }

    #[test]
    fn a_hosts_start_counts_toward_the_session_it_names_and_no_other() {
        let procs = procs(&[
            (80, "mycelium", 79, "jobs.slice/jobs.service"),
            (79, "bash", 78, "jobs.slice/jobs.service"),
            (
                78,
                "node",
                1,
                "agents.slice/pi-host-work-background.service",
            ),
            (70, "mycelium", 69, "agents.slice/pi-a.scope"),
            (69, "pi", 1, "agents.slice/pi-a.scope"),
        ]);
        let claims = [
            claim("s-first", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
            claim("s-alone", 69, Some(1), None),
        ];
        let processes = folder(procs.path());
        let environ = procs.path().join("80").join("environ");
        assert_eq!(
            charged(Some(80), &processes, &claims),
            None,
            "a host's command naming none counts toward none of its sessions"
        );
        fs::write(&environ, "PI_SESSION_ID=s-two\0").expect("written");
        assert_eq!(
            charged(Some(80), &processes, &claims).as_deref(),
            Some("s-two"),
            "the one it names, not the first claimed"
        );
        fs::write(&environ, "PI_SESSION_ID=s-alone\0").expect("written");
        assert_eq!(
            charged(Some(80), &processes, &claims),
            None,
            "never a session of another process, whatever it names"
        );
        assert_eq!(
            charged(Some(70), &processes, &claims).as_deref(),
            Some("s-alone"),
            "a session alone in its process counts as ever"
        );
        assert_eq!(charged(None, &processes, &claims), None);
    }

    // KP0L6A, 6 December 2026 (81f95296): a room's node writes each
    // seat's presence itself, as the seat reaches it by its worker
    // socket, and names its own process the owner. Read as the seat's
    // claim, that put the node above every process it starts, so each
    // link it dialled counted toward a seat and was marked as running
    // below one, and was refused as no link's end.
    #[test]
    fn a_claim_on_the_node_itself_charges_and_marks_no_process_below_it() {
        let node = i32::try_from(std::process::id()).expect("an id");
        let (link, pi, below) = (node + 1, node + 2, node + 3);
        let procs = procs(&[
            (link, "mycelium", node, "session.slice/mycelium.service"),
            (node, "mycelium", 1, "session.slice/mycelium.service"),
            (below, "mycelium", pi, "agents.slice/pi-a.scope"),
            (pi, "pi", node, "agents.slice/pi-a.scope"),
        ]);
        let processes = folder(procs.path());
        let seat = [claim("s-seat", node, Some(1), None)];
        assert_eq!(
            charged(Some(link), &processes, &seat),
            None,
            "a link the node dialled counts toward no seat whose presence the node owns"
        );
        assert_eq!(
            claimed_above(Some(link), &processes, &seat),
            Vec::<String>::new(),
            "and runs below none"
        );
        // A room holds the end of a link it dialled in its own process,
        // so the node itself asks as that end.
        assert_eq!(
            (
                charged(Some(node), &processes, &seat),
                claimed_above(Some(node), &processes, &seat)
            ),
            (None, Vec::new()),
            "nor does the node's own process count toward a seat or run below one"
        );
        // The bound of it: a seat's own process, below the pi the node
        // started for it, is charged and marked by that claim no longer,
        // so only its fence's marks tell it from the person.
        assert_eq!(
            (
                charged(Some(below), &processes, &seat),
                claimed_above(Some(below), &processes, &seat)
            ),
            (None, Vec::new()),
            "a seat's own process counts toward no cell by the node's claim"
        );
        let two = [
            claim("s-seat", node, Some(1), None),
            claim("s-lane", node, Some(1), None),
        ];
        let environ = procs.path().join(link.to_string()).join("environ");
        fs::write(environ, "PI_SESSION_ID=s-lane\0").expect("written");
        assert_eq!(
            charged(Some(link), &processes, &two),
            None,
            "none of two seats is picked, whatever the link's environment names"
        );
        assert_eq!(
            claimed_above(Some(link), &processes, &two),
            Vec::<String>::new(),
            "and neither marks it"
        );
        // A session that claims its own pi is above what that pi starts
        // as ever, though the pi runs below the node.
        let both = [
            claim("s-seat", node, Some(1), None),
            claim("s-alone", pi, Some(1), None),
        ];
        assert_eq!(
            charged(Some(below), &processes, &both).as_deref(),
            Some("s-alone"),
            "a process below a session's own pi counts toward it"
        );
        assert_eq!(
            claimed_above(Some(below), &processes, &both),
            ["s-alone"],
            "and runs below it alone"
        );
    }

    #[test]
    fn no_session_of_a_hosts_is_proved_alone_whatever_its_command_names() {
        let procs = procs(&[
            (80, "mycelium", 79, "jobs.slice/jobs.service"),
            (79, "bash", 78, "jobs.slice/jobs.service"),
            (
                78,
                "node",
                1,
                "agents.slice/pi-host-work-background.service",
            ),
            (70, "mycelium", 69, "agents.slice/pi-a.scope"),
            (69, "pi", 1, "agents.slice/pi-a.scope"),
            (60, "mycelium", 59, "agents.slice/pi-a.scope"),
            (59, "pi", 69, "agents.slice/pi-a.scope"),
        ]);
        fs::write(
            procs.path().join("80").join("environ"),
            "PI_SESSION_ID=s-two\0",
        )
        .expect("its environment is written");
        let mut claims = vec![
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
            claim("s-alone", 69, Some(1), None),
        ];
        let mut owners = vec![
            ("s-one".to_owned(), 78),
            ("s-two".to_owned(), 78),
            ("s-alone".to_owned(), 69),
        ];
        let processes = folder(procs.path());
        let hosts = tempfile::tempdir().expect("a folder for hosts' records");
        let alone = |asker: Option<i32>, claims: &[Claim], owners: &[(String, i32)]| {
            let began = asker.and_then(|pid| super::started(procs.path(), pid));
            session_alone(
                (asker, began),
                &processes,
                owners,
                claims,
                hosts.path(),
                &Spawners::default(),
            )
        };
        assert!(
            alone(Some(80), &claims, &owners).is_err_and(|why| why.contains("2 sessions share")),
            "a host's command may name any session of its host, so none is proved"
        );
        owners.retain(|(session, _)| session != "s-two");
        assert!(
            alone(Some(80), &claims, &owners).is_err_and(|why| why.contains("2 sessions share")),
            "nor where only one of its sessions proves, since the others still share it"
        );
        claims[1].pid = Some(77);
        assert!(
            alone(Some(80), &claims, &owners).is_err_and(|why| why.contains("2 sessions share")),
            "nor where another session says the same host holds it by another process"
        );
        assert_eq!(
            alone(Some(70), &claims, &owners),
            Ok("s-alone".to_owned()),
            "a session its process owns alone is proved by the process"
        );
        let (one, one_owner) = (
            [claim("s-one", 78, Some(1), Some("work"))],
            [("s-one".to_owned(), 78)],
        );
        assert_eq!(
            alone(Some(80), &one, &one_owner),
            Ok("s-one".to_owned()),
            "a host holding one session alone is proved to ask for it"
        );
        fs::write(
            hosts.path().join("78-1.json"),
            json!({"key": "work", "sessions": [{"id": "s-one"}, {"id": "s-three"}],
                   "owner": {"pid": 78, "startTicks": 1}})
            .to_string(),
        )
        .expect("the host's record is written");
        assert!(
            alone(Some(80), &one, &one_owner).is_err_and(|why| why.contains("2 sessions share")),
            "nor where its own record lists a session no presence claims yet"
        );
        claims.push(claim("s-nested", 59, Some(1), None));
        assert!(
            alone(Some(60), &claims, &owners).is_err_and(|why| why.contains("none proves")),
            "nor through a nearer pi that claims a session it can't prove"
        );
        assert!(
            alone(None, &claims, &owners).is_err(),
            "nor where nothing names the asker"
        );
    }

    /// Processes as a host holds them: host 78 and its spawners, each
    /// with what it runs, a pi 69 that is no host, and another host 79.
    /// Each starts after its parent, its ticks its id, but 86 and 83,
    /// which started later than any, and the hosts and the pi, at 1.
    fn a_host_and_its_spawners() -> tempfile::TempDir {
        let host = "agents.slice/pi-host-work-background.service";
        let processes = [
            (78, "node", 1, host),
            (
                79,
                "node",
                1,
                "agents.slice/pi-host-other-background.service",
            ),
            (98, "pi-spawner", 79, "pi-spawner-f.scope"),
            (88, "pi-spawner", 78, "pi-spawner-b.scope"),
            (89, "bash", 88, "pi-spawner-b.scope"),
            (90, "mycelium", 89, "pi-spawner-b.scope"),
            (87, "pi-spawner", 78, "pi-spawner-a.scope"),
            (86, "mycelium", 87, "pi-spawner-a.scope"),
            (94, "pi-spawner", 89, "pi-spawner-b.scope"),
            (95, "mycelium", 94, "pi-spawner-b.scope"),
            (96, "pi-spawner", 78, host),
            (97, "mycelium", 96, host),
            (82, "pi-spawner", 78, "pi-spawner-d.scope"),
            (83, "mycelium", 82, "pi-spawner-d.scope"),
            (85, "bash", 78, host),
            (69, "pi", 1, "agents.slice/pi-a.scope"),
            (70, "pi-spawner", 69, "pi-spawner-e.scope"),
            (71, "mycelium", 70, "pi-spawner-e.scope"),
        ];
        let procs = procs(&processes);
        // The host and the pi started first, each process after its parent.
        for (pid, name, ..) in processes {
            started(
                procs.path(),
                pid,
                name,
                u64::try_from(pid).expect("a small id"),
            );
        }
        started(procs.path(), 78, "node", 1);
        started(procs.path(), 79, "node", 1);
        started(procs.path(), 69, "pi", 1);
        for (pid, name) in [(86, "mycelium"), (83, "mycelium")] {
            started(procs.path(), pid, name, 200);
        }
        for host in [78, 79] {
            runs_node(procs.path(), host, &HOST_NODE, None);
        }
        traced_by_forebears(procs.path(), "1");
        procs
    }

    #[test]
    fn a_hosts_session_is_proved_by_the_spawner_the_host_said_it_started_for_it() {
        let procs = a_host_and_its_spawners();
        let claims = [
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
            claim("s-three", 78, Some(1), Some("work")),
            claim("s-alone", 69, Some(1), None),
        ];
        let owners = vec![
            ("s-one".to_owned(), 78),
            ("s-two".to_owned(), 78),
            ("s-alone".to_owned(), 69),
        ];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let says =
            |host: i32, spawner: i32, ticks: u64, session: &str, owners: &[(String, i32)]| {
                spawners.register(
                    (Some(host), Some(1)),
                    (spawner, ticks),
                    session,
                    &processes,
                    owners,
                    &claims,
                )
            };
        assert_eq!(
            says(78, 88, 88, "s-two", &owners),
            Ok(()),
            "the host says its own child serves s-two"
        );
        assert_eq!(
            says(78, 87, 87, "s-one", &owners),
            Ok(()),
            "and another serves s-one"
        );
        assert_eq!(
            says(78, 88, 88, "s-two", &owners),
            Ok(()),
            "saying it again changes nothing"
        );
        let hosts = tempfile::tempdir().expect("a folder for hosts' records");
        let connected = |asker: i32, began, owners: &[(String, i32)], claims: &[Claim]| {
            session_alone(
                (Some(asker), began),
                &processes,
                owners,
                claims,
                hosts.path(),
                &spawners,
            )
        };
        let alone = |asker: i32, owners: &[(String, i32)], claims: &[Claim]| {
            connected(asker, super::started(procs.path(), asker), owners, claims)
        };
        let refused = |asker, owners: &[(String, i32)], claims: &[Claim]| {
            alone(asker, owners, claims)
                .is_err_and(|why| why.contains("or a process on the line has changed"))
        };
        assert_eq!(
            alone(90, &owners, &claims),
            Ok("s-two".to_owned()),
            "the host said that spawner serves s-two, and nothing below it can say otherwise"
        );
        assert_eq!(
            alone(86, &owners, &claims),
            Ok("s-one".to_owned()),
            "and the other s-one, so two sessions of one host are told apart"
        );
        assert_eq!(
            alone(95, &owners, &claims),
            Ok("s-two".to_owned()),
            "a spawner started below a command proves nothing: only the one the host said does"
        );
        assert!(
            refused(97, &owners, &claims),
            "a pi-spawner the host started but never said, as a command it ran itself may be, \
             proves nothing"
        );
        assert!(
            connected(90, Some(89), &owners, &claims)
                .is_err_and(|why| why.contains("or a process on the line has changed")),
            "a connection held open past its process's end proves nothing once another takes \
             its id below a spawner"
        );
        let mut unhosted = owners.clone();
        unhosted.push(("s-beside".to_owned(), 69));
        assert!(
            says(69, 70, 70, "s-alone", &unhosted).is_err_and(|why| why.contains("no pi host")),
            "a pi that is no host has no spawner to say"
        );
        assert!(
            alone(71, &unhosted, &claims).is_err_and(|why| why.contains("proved alone")),
            "so none of its shared sessions is proved by one"
        );
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one said spawner's life, each step changing what the last left"
    )]
    fn a_said_spawner_proves_nothing_once_it_or_its_line_or_its_session_is_gone() {
        let procs = a_host_and_its_spawners();
        let claims = [
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
        ];
        let mut owners = vec![("s-one".to_owned(), 78), ("s-two".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let says = |spawner: i32, session: &str, owners: &[(String, i32)]| {
            let ticks = u64::try_from(spawner).expect("a small id");
            let at = (spawner, ticks);
            spawners.register(
                (Some(78), Some(1)),
                at,
                session,
                &processes,
                owners,
                &claims,
            )
        };
        assert_eq!(says(88, "s-two", &owners), Ok(()), "one for s-two");
        assert_eq!(says(87, "s-one", &owners), Ok(()), "one for s-one");
        let hosts = tempfile::tempdir().expect("a folder for hosts' records");
        let refused = |asker: i32, owners: &[(String, i32)], claims: &[Claim]| {
            let alone = session_alone(
                (Some(asker), super::started(procs.path(), asker)),
                &processes,
                owners,
                claims,
                hosts.path(),
                &spawners,
            );
            alone.is_err_and(|why| why.contains("or a process on the line has changed"))
        };
        assert!(
            !refused(90, &owners, &claims),
            "the said spawner proves its session"
        );
        let mut restarted = claims.clone();
        for claim in &mut restarted {
            claim.start_ticks = claim.start_ticks.map(|ticks| ticks + 1);
        }
        assert!(
            refused(90, &owners, &restarted),
            "nor once the claims name the host at a start other than the one that said it"
        );
        started(procs.path(), 78, "node", 2);
        assert!(
            refused(90, &owners, &claims),
            "nor once the host that said it has gone and its id been given another"
        );
        started(procs.path(), 78, "node", 1);
        started(procs.path(), 89, "bash", 91);
        assert!(
            refused(90, &owners, &claims),
            "nor where a forebear started after the asker, its id reused while the line was read"
        );
        // Each below the spawner started after it, so only its own start
        // tells it from the one said.
        for (pid, name, ticks) in [
            (88, "pi-spawner", 92),
            (89, "bash", 93),
            (90, "mycelium", 94),
        ] {
            started(procs.path(), pid, name, ticks);
        }
        assert!(
            refused(90, &owners, &claims),
            "nor once the spawner said has gone and its id been given another"
        );
        for (pid, name, ticks) in [
            (88, "pi-spawner", 88),
            (89, "bash", 89),
            (90, "mycelium", 90),
        ] {
            started(procs.path(), pid, name, ticks);
        }
        assert!(!refused(90, &owners, &claims), "and proves again as it was");
        traced_by_forebears(procs.path(), "0");
        assert!(
            session_alone(
                (Some(90), super::started(procs.path(), 90)),
                &processes,
                &owners,
                &claims,
                hosts.path(),
                &spawners,
            )
            .is_err_and(|why| why.contains("2 sessions share")
                && why.contains("whose word for its pi-spawners this node can't take")),
            "nor once any process may trace another of its user, though it was said \
             while none could: the host's sessions are told apart by nothing then"
        );
        traced_by_forebears(procs.path(), "1");
        assert_eq!(
            says(96, "s-two", &owners),
            Ok(()),
            "a host may say another spawner for a session that has one, as for its next quest"
        );
        owners.retain(|(session, _)| session != "s-one");
        let unproved = |claims: &[Claim]| {
            session_alone(
                (Some(86), super::started(procs.path(), 86)),
                &processes,
                &owners,
                claims,
                hosts.path(),
                &spawners,
            )
            .is_err_and(|why| why.contains("no longer proves"))
        };
        assert!(
            unproved(&claims),
            "nor once the session it serves no longer proves"
        );
        assert!(
            unproved(&[claims[1].clone()]),
            "nor is a command below it told the host's one other session, once that alone \
             proves"
        );
    }

    #[test]
    fn a_hosts_own_child_reads_as_the_session_it_names_and_no_command_below_a_spawner_does() {
        let procs = a_host_and_its_spawners();
        let claims = [
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
        ];
        let owners = vec![("s-one".to_owned(), 78), ("s-two".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let said = spawners.register(
            (Some(78), Some(1)),
            (87, 87),
            "s-one",
            &processes,
            &owners,
            &claims,
        );
        assert_eq!(said, Ok(()), "a spawner said for s-one");
        let hosts = tempfile::tempdir().expect("a folder for hosts' records");
        let names = |pid: i32, session: &str| {
            let environ = procs.path().join(pid.to_string()).join("environ");
            fs::write(environ, format!("PI_SESSION_ID={session}\0")).expect("written");
        };
        let reading = |asker: i32, processes: &Processes| {
            session_reading(
                (Some(asker), super::started(procs.path(), asker)),
                processes,
                &owners,
                &claims,
                hosts.path(),
                &spawners,
            )
        };
        assert!(
            reading(85, &processes).is_err_and(|why| why.contains("2 sessions share")),
            "the host's own child that names no session is told none"
        );
        names(85, "s-two");
        assert_eq!(
            reading(85, &processes),
            Ok(("s-two".to_owned(), Proof::Named)),
            "the host's own child is told the session it names, as named and no more"
        );
        names(85, "s-three");
        assert!(
            reading(85, &processes).is_err(),
            "nor one its host doesn't prove"
        );
        names(86, "s-two");
        assert_eq!(
            reading(86, &processes),
            Ok(("s-one".to_owned(), Proof::Alone)),
            "a command below a said spawner is told its spawner's session, whatever it names"
        );
        names(90, "s-two");
        names(89, "s-two");
        assert!(
            reading(90, &processes).is_err(),
            "one below a spawner never said is told none, whatever it and its parent name"
        );
        names(85, "s-two");
        assert!(
            reading(85, &processes.clone().unattended()).is_err(),
            "nor is the host's child, where this node takes no host's word"
        );
        traced_by_forebears(procs.path(), "0");
        assert!(
            reading(85, &processes).is_err(),
            "nor while any process may trace another of its user"
        );
    }

    #[test]
    fn a_spawner_the_node_holds_no_word_for_proves_no_session_though_its_host_holds_one() {
        let procs = a_host_and_its_spawners();
        let claims = [claim("s-one", 78, Some(1), Some("work"))];
        let owners = vec![("s-one".to_owned(), 78)];
        let processes = folder(procs.path());
        let hosts = tempfile::tempdir().expect("a folder for hosts' records");
        let alone = |asker: i32| {
            session_alone(
                (Some(asker), super::started(procs.path(), asker)),
                &processes,
                &owners,
                &claims,
                hosts.path(),
                &Spawners::default(),
            )
        };
        assert!(
            alone(83).is_err_and(|why| why.contains("it holds no word for the spawner")),
            "a command below a spawner never said, as after this node restarts, is told no \
             session, though the host holds only one"
        );
        // Our council, round 8 (2026-11-19): the spawner was blamed
        // where the host proves no session at all.
        assert_eq!(
            session_alone(
                (Some(83), super::started(procs.path(), 83)),
                &processes,
                &[],
                &claims,
                hosts.path(),
                &Spawners::default(),
            ),
            Err("this asks below process 78, whose session none proves".to_owned()),
            "a command below a host that proves none of its sessions is told so"
        );
        let plain = [claim("s-one", 78, Some(1), None)];
        assert_eq!(
            session_alone(
                (Some(83), super::started(procs.path(), 83)),
                &processes,
                &owners,
                &plain,
                hosts.path(),
                &Spawners::default(),
            ),
            Ok("s-one".to_owned()),
            "a pi that is no host, below the pi-spawner it runs its own commands through, is \
             told its session, since no host says a spawner for it"
        );
        assert_eq!(
            alone(85),
            Ok("s-one".to_owned()),
            "the host's own child, as it starts once a spawner is lost, is told its one session"
        );
        assert_eq!(
            session_alone(
                (Some(83), super::started(procs.path(), 83)),
                &processes.clone().unattended(),
                &owners,
                &claims,
                hosts.path(),
                &Spawners::default(),
            ),
            Ok("s-one".to_owned()),
            "on a machine whose node takes no spawner's word, as one run unattended, a \
             command below a spawner is told its host's one session, as before spawners \
             were said"
        );
        assert_eq!(
            processes.below_a_spawner(83, 999),
            None,
            "a lineage that no longer reaches the host, as when it changed since it was first \
             read, says nothing of a spawner, rather than that there is none"
        );
        assert_eq!(
            processes.below_a_spawner(85, 78),
            Some(false),
            "the host's own child is below no spawner"
        );
        runs_node(procs.path(), 78, &["--max-old-space-size=8192"], None);
        assert_eq!(
            alone(83),
            Ok("s-one".to_owned()),
            "below a host whose inspector may be opened, whose word this node never takes, \
             a command is told its host's one session, as before spawners were said"
        );
        runs_node(procs.path(), 78, &HOST_NODE, None);
        traced_by_forebears(procs.path(), "0");
        assert_eq!(
            alone(83),
            Ok("s-one".to_owned()),
            "nor where any process may trace another, where no host's word is taken"
        );
    }

    #[test]
    fn a_session_takes_its_new_hosts_spawner_though_its_old_hosts_runs() {
        let procs = a_host_and_its_spawners();
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let first = [claim("s-one", 78, Some(1), Some("work"))];
        let first_owners = [("s-one".to_owned(), 78)];
        assert_eq!(
            spawners.register(
                (Some(78), Some(1)),
                (87, 87),
                "s-one",
                &processes,
                &first_owners,
                &first,
            ),
            Ok(()),
            "the first host's spawner"
        );
        let moved = [claim("s-one", 79, Some(1), Some("other"))];
        let moved_owners = [("s-one".to_owned(), 79)];
        assert_eq!(
            spawners.register(
                (Some(79), Some(1)),
                (98, 98),
                "s-one",
                &processes,
                &moved_owners,
                &moved,
            ),
            Ok(()),
            "once the session proves under another host, the old host's spawner holds it no \
             more"
        );
    }

    #[test]
    fn a_host_is_heard_only_of_its_own_spawner_for_a_session_it_proves() {
        let procs = a_host_and_its_spawners();
        let claims = [
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
        ];
        let owners = [("s-one".to_owned(), 78), ("s-two".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let says = |host: i32, started: u64, spawner: i32, ticks: u64, session: &str| {
            spawners.register(
                (Some(host), Some(started)),
                (spawner, ticks),
                session,
                &processes,
                &owners,
                &claims,
            )
        };
        let refused = |said: Result<(), String>, why: &str| said.is_err_and(|it| it.contains(why));
        assert_eq!(says(78, 1, 88, 88, "s-two"), Ok(()), "its own spawner");
        assert!(
            refused(says(78, 1, 88, 88, "s-one"), "serves s-two"),
            "a spawner said for one session can't be said for another"
        );
        assert!(
            refused(says(78, 1, 94, 94, "s-one"), "no pi-spawner"),
            "the host can't say a pi-spawner that isn't its own child"
        );
        assert!(
            refused(says(78, 1, 85, 85, "s-one"), "no pi-spawner"),
            "nor a child of its own that isn't named pi-spawner"
        );
        assert!(
            refused(says(78, 1, 82, 81, "s-one"), "started at another time"),
            "nor one started other than when the host read it, its id given again since"
        );
        assert!(
            refused(says(78, 1, 82, 82, "s-three"), "no pi host"),
            "nor speak for a session it can't prove"
        );
        assert!(
            refused(says(87, 1, 88, 88, "s-two"), "no pi host"),
            "a process the host started can't speak for the host"
        );
        started(procs.path(), 78, "node", 2);
        assert!(
            refused(says(78, 1, 82, 82, "s-one"), "no pi host"),
            "nor a process that took the host's id since"
        );
        started(procs.path(), 78, "node", 1);
        assert_eq!(says(78, 1, 87, 87, "s-one"), Ok(()), "a spawner for s-one");
        assert!(
            refused(says(79, 1, 98, 98, "s-one"), "no pi host"),
            "another host's word for a session it doesn't prove is refused"
        );
        fs::remove_dir_all(procs.path().join("90")).ok();
        assert!(
            refused(says(78, 1, 90, 90, "s-one"), "has gone"),
            "nor a spawner that has gone"
        );
    }

    #[test]
    fn a_host_is_heard_only_where_the_kernel_names_it_and_tells_when_it_started() {
        let procs = a_host_and_its_spawners();
        let claims = [claim("s-one", 78, Some(1), Some("work"))];
        let owners = [("s-one".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        assert!(
            spawners
                .register(
                    (Some(78), None),
                    (82, 82),
                    "s-one",
                    &processes,
                    &owners,
                    &claims
                )
                .is_err_and(|why| why.contains("process 78's start couldn't be read")),
            "nor a host whose start the kernel named it without"
        );
        assert!(
            spawners
                .register(
                    (None, None),
                    (82, 82),
                    "s-one",
                    &processes,
                    &owners,
                    &claims
                )
                .is_err_and(|why| why.contains("nothing names the process")),
            "nor a speaker the kernel names not at all"
        );
        for (machine, why) in [
            (processes.clone().unattended(), "runs unattended"),
            (
                Processes::Listed("/".into()),
                "can't say when a process started",
            ),
        ] {
            assert!(
                spawners
                    .register(
                        (Some(78), Some(1)),
                        (82, 82),
                        "s-one",
                        &machine,
                        &owners,
                        &claims
                    )
                    .is_err_and(|it| it.contains(why)),
                "nor any host on a machine that {why}"
            );
        }
    }

    #[test]
    fn a_refusal_is_said_once_for_each_reason_until_an_hour_passes() {
        let spawners = Spawners::default();
        let now = Instant::now();
        assert!(
            spawners.first_refusal("process 78 is given NODE_PATH", now),
            "said the first time"
        );
        assert!(
            !spawners.first_refusal("process 4021 is given NODE_PATH", now),
            "not again for another process, so speakers that come and go say no more"
        );
        assert!(
            spawners.first_refusal("process 78 is given LD_AUDIT", now),
            "another reason is said"
        );
        assert!(
            spawners.first_refusal("process 91 is given NODE_PATH", now + REFUSAL_SAID_AGAIN),
            "and the first again an hour on, so a host refused later is heard"
        );
    }

    #[test]
    fn a_host_is_heard_only_where_no_other_process_can_make_it_speak() {
        let procs = a_host_and_its_spawners();
        let claims = [claim("s-one", 78, Some(1), Some("work"))];
        let owners = [("s-one".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let refused = |why: &str| {
            spawners
                .register(
                    (Some(78), Some(1)),
                    (82, 82),
                    "s-one",
                    &processes,
                    &owners,
                    &claims,
                )
                .is_err_and(|it| it.contains(why))
        };
        let runs = |options: &[&str], node_options| {
            runs_node(procs.path(), 78, options, node_options);
        };
        runs(&["--max-old-space-size=8192"], None);
        assert!(
            refused("without --disable-sigusr1"),
            "a host whose inspector SIGUSR1 opens isn't heard, since any process of its user \
             may send it"
        );
        runs(&["--title", "--disable-sigusr1"], None);
        assert!(
            refused("without --disable-sigusr1 as its first option"),
            "nor one given it anywhere but first, where an option taking a value could \
             take it as its own"
        );
        runs(&["--disable_sigusr1", "--inspect=0"], None);
        assert!(
            refused("opens its inspector"),
            "nor one whose options open it outright"
        );
        runs(&["--disable-sigusr1", "--no_disable_sigusr1"], None);
        assert!(
            refused("opens its inspector"),
            "nor one whose options let SIGUSR1 open it again, written as node reads it"
        );
        runs(&["--disable-sigusr1", "\"--inspect\\_brk\""], None);
        assert!(
            refused("opens its inspector"),
            "nor one whose option opening it is quoted or escaped"
        );
        runs(&HOST_NODE, None);
        traced_by_forebears(procs.path(), "0");
        assert!(
            refused("may trace"),
            "nor any host where any process may trace another of its user"
        );
        traced_by_forebears(procs.path(), "x");
        assert!(
            refused("doesn't say who may trace"),
            "nor where the kernel's word on it can't be read"
        );
        fs::remove_file(procs.path().join(PTRACE_SCOPE)).expect("it goes");
        assert!(
            refused("doesn't say who may trace"),
            "nor where the kernel says nothing of it"
        );
        traced_by_forebears(procs.path(), "1");
        assert!(!refused(""), "and heard once it runs as core starts it");
    }

    #[test]
    fn a_host_is_heard_only_where_its_environment_loads_no_code() {
        let procs = a_host_and_its_spawners();
        let claims = [claim("s-one", 78, Some(1), Some("work"))];
        let owners = [("s-one".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::default();
        let refused = |why: &str| {
            spawners
                .register(
                    (Some(78), Some(1)),
                    (82, 82),
                    "s-one",
                    &processes,
                    &owners,
                    &claims,
                )
                .is_err_and(|it| it.contains(why))
        };
        runs_node(procs.path(), 78, &HOST_NODE, Some("--require /tmp/x.js"));
        assert!(
            refused("given NODE_OPTIONS"),
            "nor one given any NODE_OPTIONS, which could run code in it"
        );
        for loads in [
            "NODE_PATH=/tmp",
            "NODE_COMPILE_CACHE=/tmp",
            "LD_PRELOAD=/tmp/x.so",
            "LD_AUDIT=/tmp/x.so",
            "LD_LIBRARY_PATH=/tmp",
            "OPENSSL_CONF=/tmp/x.cnf",
            "OPENSSL_MODULES=/tmp",
            "NODE_PATH= ",
            "LD_LIBRARY_PATH=",
            "OPENSSL_CONF= ",
        ] {
            fs::write(
                procs.path().join("78").join("environ"),
                format!("PATH=/bin\0{loads}\0"),
            )
            .expect("its environment is written");
            assert!(
                refused("which could run code in it"),
                "nor one given {loads}, which loads code into it as it starts"
            );
            assert!(
                refused("a pi host takes it from the shell or service manager that started it"),
                "and the refusal says where a host gets {loads}, so a host started by \
                 hand isn't chased"
            );
        }
        runs_node(procs.path(), 78, &HOST_NODE, Some(" "));
        assert!(
            spawners
                .register(
                    (Some(78), Some(1)),
                    (82, 82),
                    "s-one",
                    &processes,
                    &owners,
                    &claims,
                )
                .is_ok(),
            "though one whose NODE_OPTIONS its unit cleared is heard"
        );
        fs::remove_file(procs.path().join("78").join("environ")).expect("it goes");
        assert!(
            refused("environment can't be read"),
            "nor one whose environment can't be read"
        );
    }

    #[test]
    fn a_full_node_makes_room_only_from_spawners_that_have_ended() {
        let procs = a_host_and_its_spawners();
        let claims = [
            claim("s-one", 78, Some(1), Some("work")),
            claim("s-two", 78, Some(1), Some("work")),
        ];
        let owners = [("s-one".to_owned(), 78), ("s-two".to_owned(), 78)];
        let processes = folder(procs.path());
        let spawners = Spawners::with_room(2);
        let says = |spawner: i32, session: &str| {
            let at = (spawner, u64::try_from(spawner).expect("a small id"));
            spawners.register(
                (Some(78), Some(1)),
                at,
                session,
                &processes,
                &owners,
                &claims,
            )
        };
        assert_eq!(says(88, "s-two"), Ok(()), "one");
        assert_eq!(says(87, "s-one"), Ok(()), "and another fill it");
        assert_eq!(
            says(88, "s-two"),
            Ok(()),
            "one said again is kept as it was"
        );
        assert!(
            says(82, "s-one").is_err_and(|why| why.contains("as many spawners as it can")),
            "a third is refused while both run"
        );
        started(procs.path(), 88, "pi-spawner", 92);
        assert_eq!(says(82, "s-one"), Ok(()), "and taken once one has ended");
        let moved = [claim("s-two", 79, Some(1), Some("other"))];
        let moved_owners = [("s-two".to_owned(), 79)];
        assert_eq!(
            spawners.register(
                (Some(79), Some(1)),
                (98, 98),
                "s-two",
                &processes,
                &moved_owners,
                &moved,
            ),
            Err("this node keeps as many spawners as it can".to_owned()),
            "a full node takes no more while each kept spawner and its host run"
        );
        started(procs.path(), 78, "node", 5);
        assert_eq!(
            spawners.register(
                (Some(79), Some(1)),
                (98, 98),
                "s-two",
                &processes,
                &moved_owners,
                &moved,
            ),
            Ok(()),
            "and makes room once the host that said them has ended, though its spawners run"
        );
    }

    /// Writes, in `procs`, who the kernel lets trace a process of the same
    /// user: `0` any of them, `1` only its forebears.
    fn traced_by_forebears(procs: &Path, scope: &str) {
        let file = procs.join(PTRACE_SCOPE);
        fs::create_dir_all(file.parent().expect("its folder")).expect("its folder is made");
        fs::write(file, scope).expect("the scope is written");
    }

    /// Writes in `procs` that process `pid`, named `name`, started
    /// `ticks` after boot, as its `stat` file tells it.
    fn started(procs: &Path, pid: i32, name: &str, ticks: u64) {
        let process = procs.join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        let zeros = "0 ".repeat(17);
        fs::write(
            process.join("stat"),
            format!("{pid} ({name}) S 1 {zeros}{ticks} 0 0\n"),
        )
        .expect("its stat is written");
    }

    fn claim(session: &str, pid: i32, ticks: Option<u64>, host: Option<&str>) -> Claim {
        Claim {
            session: session.to_owned(),
            pid: Some(pid),
            start_ticks: ticks,
            started_at: None,
            host: host.map(str::to_owned),
        }
    }

    /// Opens, for process `pid` in `procs`, the log pi keeps of `session`
    /// in `logs`, as a link in its `fd` folder to the log's real path.
    fn holds_log(procs: &Path, pid: i32, logs: &Path, session: &str) {
        let log = logs
            .join("--home-joel--")
            .join(format!("2026-11-15T12-00-00-000Z_{session}.jsonl"));
        fs::create_dir_all(log.parent().expect("its folder")).expect("made");
        fs::write(
            &log,
            format!("{{\"type\":\"session\",\"id\":\"{session}\"}}\n"),
        )
        .expect("written");
        let fds = procs.join(pid.to_string()).join("fd");
        fs::create_dir_all(&fds).expect("made");
        let next = fs::read_dir(&fds).expect("read").count() + 3;
        crate::stand_in::holds_open(&fds, &next.to_string(), &log);
    }

    fn owned(owners: &[(&str, i32)]) -> Vec<(String, i32)> {
        owners
            .iter()
            .map(|(session, pid)| ((*session).to_owned(), *pid))
            .collect()
    }

    /// Three pis, 58, 62 and 63, each in a scope of its own, started at
    /// 500, 900 and 950 ticks.
    fn three_pis() -> tempfile::TempDir {
        let procs = procs(&[
            (58, "pi", 1, "agents.slice/mycelium-pi-f3d9.scope"),
            (62, "pi", 1, "agents.slice/mycelium-pi-a1b2.scope"),
            (63, "pi", 1, "agents.slice/mycelium-pi-c3d4.scope"),
        ]);
        started(procs.path(), 58, "pi", 500);
        started(procs.path(), 62, "pi", 900);
        started(procs.path(), 63, "pi", 950);
        procs
    }

    #[test]
    fn an_owner_counts_only_where_it_holds_its_sessions_log_open() {
        let procs = three_pis();
        let logs = tempfile::tempdir().expect("pi's logs");
        let elsewhere = tempfile::tempdir().expect("somewhere else");
        holds_log(procs.path(), 58, logs.path(), "s-own");
        holds_log(procs.path(), 62, logs.path(), "s-other");
        holds_log(procs.path(), 63, elsewhere.path(), "s-astray");
        let hosts = tempfile::tempdir().expect("no hosts");
        assert_eq!(
            proved(
                &[
                    claim("s-own", 58, Some(500), None),
                    claim("s-borrowed", 62, Some(900), None),
                    claim("s-astray", 63, Some(950), None),
                ],
                &folder(procs.path()),
                hosts.path(),
                logs.path()
            ),
            Ok(owned(&[("s-own", 58)])),
            "a pi holding another session's log, or a log outside pi's, owns nothing"
        );
    }

    #[test]
    fn an_owner_counts_only_where_its_process_started_when_it_says() {
        let procs = three_pis();
        let logs = tempfile::tempdir().expect("pi's logs");
        holds_log(procs.path(), 58, logs.path(), "s-own");
        holds_log(procs.path(), 62, logs.path(), "s-stale");
        holds_log(procs.path(), 63, logs.path(), "s-untimed");
        let hosts = tempfile::tempdir().expect("no hosts");
        assert_eq!(
            proved(
                &[
                    claim("s-own", 58, Some(500), None),
                    claim("s-stale", 62, Some(800), None),
                    claim("s-untimed", 63, None, None),
                    claim("s-gone", 64, Some(100), None),
                ],
                &folder(procs.path()),
                hosts.path(),
                logs.path()
            ),
            Ok(owned(&[("s-own", 58)])),
            "a process started later under an old id, or one that says no start or is gone, \
             owns nothing"
        );
    }

    #[test]
    fn a_helper_claiming_anothers_session_owns_nothing() {
        let procs = procs(&[
            (58, "pi", 1, "agents.slice/mycelium-pi-f3d9.scope"),
            (60, "bash", 59, "jobs.slice/jobs.service"),
        ]);
        started(procs.path(), 58, "pi", 500);
        started(procs.path(), 60, "bash", 700);
        let logs = tempfile::tempdir().expect("pi's logs");
        holds_log(procs.path(), 58, logs.path(), "s-steward");
        holds_log(procs.path(), 58, logs.path(), "s-borrow");
        holds_log(procs.path(), 60, logs.path(), "s-steward");
        let hosts = tempfile::tempdir().expect("no hosts");
        let processes = folder(procs.path());
        assert_eq!(
            proved(
                &[
                    claim("s-steward", 58, Some(500), None),
                    claim("s-steward", 60, Some(700), None),
                ],
                &processes,
                hosts.path(),
                logs.path()
            ),
            Err(
                "two presences here claim the session s-steward, so who owns it can't be told \
                 and no carry is ordered"
                    .to_owned()
            ),
            "one forged beside the session's own refuses outright"
        );
        assert_eq!(
            proved(
                &[claim("s-steward", 60, Some(700), None)],
                &processes,
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "and alone, a process that isn't pi owns no session no host holds"
        );
        assert_eq!(
            proved(
                &[
                    claim("s-steward", 58, Some(500), None),
                    claim("s-borrow", 58, Some(500), None),
                ],
                &processes,
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "nor does a pi two sessions no host holds both claim"
        );
    }

    #[test]
    fn a_hosted_session_counts_only_where_its_hosts_record_lists_it() {
        let procs = procs(&[(
            78,
            "node",
            1,
            "agents.slice/pi-host-work-background.service",
        )]);
        started(procs.path(), 78, "node", 700);
        let hosts = tempfile::tempdir().expect("the hosts' records");
        fs::write(
            hosts.path().join("78-700.json"),
            json!({"key": "work-background",
                   "owner": {"pid": 78, "startedAt": 1, "startTicks": 700},
                   "sessions": [{"id": "s-one", "state": "running"},
                                {"id": "s-two", "state": "running"}]})
            .to_string(),
        )
        .expect("its record is written");
        let logs = tempfile::tempdir().expect("pi's logs");
        for session in ["s-one", "s-two", "s-three", "s-four"] {
            holds_log(procs.path(), 78, logs.path(), session);
        }
        let host = Some("work-background");
        assert_eq!(
            proved(
                &[
                    claim("s-one", 78, Some(700), host),
                    claim("s-two", 78, Some(700), host),
                    claim("s-three", 78, Some(700), host),
                    claim("s-four", 78, Some(700), Some("work-attended")),
                ],
                &folder(procs.path()),
                hosts.path(),
                logs.path()
            ),
            Ok(owned(&[("s-one", 78), ("s-two", 78)])),
            "a session its host doesn't list, or a host by another key, owns nothing"
        );
    }

    /// How the stand-in `ps` lists pi 58, and when its presence says
    /// it started: that second, in milliseconds.
    const LISTED_58: &str = "   58 Tue Dec  8 10:18:12 2026 pi";
    const STARTED_58: i64 = 1_796_725_092_000;

    /// A stand-in for the folder a Mac's tools are found under. Its
    /// `ps` lists `listed`, a line a process, where it is asked for
    /// each one's id, start and name in UTC and the C locale, and
    /// nothing otherwise. Its `lsof` names each file of `held`, a
    /// process and a path, as one that process holds open, and ends
    /// as `ended` says.
    fn tools(listed: &[&str], held: &[(i32, &Path)], ended: i32) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("a root");
        for folder in ["bin", "usr/sbin"] {
            fs::create_dir_all(root.path().join(folder)).expect("its folder");
        }
        let lines: Vec<String> = (listed.iter())
            .map(|line| format!("echo '{line}'\n"))
            .collect();
        let lines = lines.concat();
        crate::stand_in::program(
            &root.path().join("bin/ps"),
            &format!(
                "#!/bin/sh\n[ \"$TZ\" = UTC ] && [ \"$LC_ALL\" = C ] || exit 0\n\
                 [ \"$*\" = '-axo pid=,lstart=,comm=' ] || exit 0\n{lines}"
            ),
        );
        let files: Vec<String> = (held.iter())
            .map(|(pid, log)| format!("[ \"$5\" = {pid} ] && echo 'n{}'\n", log.display()))
            .collect();
        let files = files.concat();
        crate::stand_in::program(
            &root.path().join("usr/sbin/lsof"),
            &format!(
                "#!/bin/sh\n[ \"$1 $2 $3 $4\" = '-n -P -w -p' ] && [ \"$6\" = -Fn ] || exit 64\n\
                 echo \"p$5\"\n{files}exit {ended}\n"
            ),
        );
        root
    }

    /// The log pi keeps of `session` in `logs`, written, by the path
    /// the kernel knows it by.
    fn log_of(logs: &Path, session: &str) -> PathBuf {
        let log = fs::canonicalize(logs)
            .expect("pi's logs")
            .join("--work--")
            .join(format!("2026-12-08T10-18-12-000Z_{session}.jsonl"));
        fs::create_dir_all(log.parent().expect("its folder")).expect("made");
        fs::write(&log, "{}\n").expect("written");
        log
    }

    /// The claim a Mac's presence makes of `session`: its owner's
    /// process and when that started, in milliseconds, and no ticks.
    fn macs_claim(session: &str, pid: i32, started_at: i64) -> Claim {
        let owner = json!({ "pid": pid, "startedAt": started_at, "bootId": "b" });
        Claim::of(session, &json!({ "session": session, "owner": owner })).expect("a claim")
    }

    /// What `claims` prove on a Mac whose `ps` lists `listed` and whose
    /// pi 58 holds the logs of `held`'s sessions open.
    fn proved_on_a_mac(
        claims: &[Claim],
        listed: &[&str],
        held: &[&str],
    ) -> Result<Vec<(String, i32)>, String> {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let held: Vec<PathBuf> = (held.iter())
            .map(|session| log_of(logs.path(), session))
            .collect();
        let held: Vec<(i32, &Path)> = held.iter().map(|log| (58, log.as_path())).collect();
        let root = tools(listed, &held, 0);
        proved(
            claims,
            &Processes::Listed(root.path().into()),
            hosts.path(),
            logs.path(),
        )
    }

    #[test]
    fn a_macs_lsof_is_asked_to_look_up_no_name_and_to_warn_of_nothing() {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let log = log_of(logs.path(), "s-own");
        let root = tools(&[LISTED_58], &[], 0);
        // One that names the log only where asked to look up no
        // network name and no port's, and to warn of nothing. A
        // Mac's own then answers without a lookup for each socket.
        crate::stand_in::program(
            &root.path().join("usr/sbin/lsof"),
            &format!(
                "#!/bin/sh\n[ \"$*\" = '-n -P -w -p 58 -Fn' ] || exit 64\n\
                 echo p58\necho 'n{}'\n",
                log.display()
            ),
        );
        assert_eq!(
            proved(
                &[macs_claim("s-own", 58, STARTED_58)],
                &Processes::Listed(root.path().into()),
                hosts.path(),
                logs.path(),
            ),
            Ok(owned(&[("s-own", 58)])),
            "lsof is asked with -n, -P and -w before the process and the form"
        );
    }

    #[test]
    fn a_macs_claim_is_proved_by_what_its_tools_list() {
        let beside = [
            "    1 Sun Nov 15 12:00:00 2026 /sbin/launchd",
            LISTED_58,
            "   70 Tue Dec  8 10:18:13 2026 /nix/store/x-pi-spawner/bin/pi-spawner",
        ];
        assert_eq!(
            proved_on_a_mac(&[macs_claim("s-own", 58, STARTED_58)], &beside, &["s-own"]),
            Ok(owned(&[("s-own", 58)])),
            "pi 58 started the second its presence says, and holds its log open"
        );
        assert_eq!(
            proved_on_a_mac(
                &[macs_claim("s-own", 58, 1_796_893_687_000)],
                &["   58 Thu Dec 10 09:08:07 2026 pi"],
                &["s-own"]
            ),
            Ok(owned(&[("s-own", 58)])),
            "a day of two digits is read as one of one is"
        );
        assert_eq!(
            proved_on_a_mac(
                &[macs_claim("s-own", 58, STARTED_58 + 999)],
                &[LISTED_58],
                &["s-own"]
            ),
            Ok(owned(&[("s-own", 58)])),
            "a start told to the millisecond is held to its second, all `ps` tells"
        );
    }

    #[test]
    fn a_macs_claim_its_tools_dont_back_proves_nothing() {
        let own = [macs_claim("s-own", 58, STARTED_58)];
        let nothing = Ok(Vec::new());
        for (listed, why) in [
            (
                "   58 Tue Dec  8 10:18:13 2026 pi",
                "started a second later",
            ),
            ("   58 Wed Dec  9 10:18:12 2026 pi", "started a day later"),
            (
                "   58 Tue Dec  8 10:18:12 2026 /opt/bin/pi",
                "a program at a path",
            ),
            (
                "   58 Tue Dec  8 10:18:12 2026 pi host",
                "named more than pi",
            ),
            ("   58 Tue Dec  8 10:18:12 2026 node", "another program"),
            (
                "   58 Tue Dec  8 10:18:12 2026 my pi",
                "named pi only by its last word",
            ),
            ("   58 Tue Dec  8 10:18:12 2026", "named nothing"),
            ("   58 Tue Dec  8 10:18 2026 pi", "a start of no second"),
            (
                "   58 Tue Dec  8 10:18:60 2026 pi",
                "a start no clock shows",
            ),
            (
                "   58 Tue Dez  8 10:18:12 2026 pi",
                "a month in another tongue",
            ),
            ("   59 Tue Dec  8 10:18:12 2026 pi", "another process"),
        ] {
            assert_eq!(
                proved_on_a_mac(&own, &[listed], &["s-own"]),
                nothing,
                "one listed as {why}"
            );
        }
        // Each start that isn't a clock's, against the claim a
        // lenient reading of it would back.
        for (listed, at, why) in [
            (
                "   58 Tue Dec  8 10:18 2026 pi",
                STARTED_58 - 12_000,
                "no second, were that read as the minute's first",
            ),
            (
                "   58 Tue Dec  8 10:18:60 2026 pi",
                STARTED_58 + 48_000,
                "a sixtieth second, were that read as the next minute",
            ),
            (
                "   58 Tue Dec  8 10:18:12:00 2026 pi",
                STARTED_58,
                "a fourth part, were that left unread",
            ),
        ] {
            assert_eq!(
                proved_on_a_mac(&[macs_claim("s-own", 58, at)], &[listed], &["s-own"]),
                nothing,
                "a start of {why}"
            );
        }
        assert_eq!(
            proved_on_a_mac(&own, &[LISTED_58], &[]),
            nothing,
            "a pi that holds no log open"
        );
        assert_eq!(
            proved_on_a_mac(&own, &[LISTED_58], &["s-other"]),
            nothing,
            "a pi that holds another session's log open"
        );
        let owner = json!({ "pid": 58, "startedAt": STARTED_58, "host": "k" });
        let hosted = Claim::of("s-own", &json!({ "session": "s-own", "owner": owner }));
        assert_eq!(
            proved_on_a_mac(&[hosted.expect("a claim")], &[LISTED_58], &["s-own"]),
            nothing,
            "a claim that names a host, which no Mac's record backs"
        );
        assert_eq!(
            proved_on_a_mac(
                &[claim("s-own", 58, Some(500), None)],
                &[LISTED_58],
                &["s-own"]
            ),
            nothing,
            "a claim that says its start in ticks alone"
        );
        assert_eq!(
            proved_on_a_mac(
                &[
                    macs_claim("s-own", 58, STARTED_58),
                    macs_claim("s-two", 58, STARTED_58)
                ],
                &[LISTED_58],
                &["s-own", "s-two"]
            ),
            nothing,
            "two sessions that claim one pi, which owns one alone"
        );
    }

    #[test]
    fn a_macs_log_is_held_only_where_lsof_says_so_and_ends_well() {
        let (logs, hosts, elsewhere) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
            tempfile::tempdir().expect("another folder"),
        );
        let own = [macs_claim("s-own", 58, STARTED_58)];
        let log = log_of(logs.path(), "s-own");
        let failing = tools(&[LISTED_58], &[(58, &log)], 1);
        assert_eq!(
            proved(
                &own,
                &Processes::Listed(failing.path().into()),
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "an `lsof` that ends badly tells of no log held"
        );
        let outside = log_of(elsewhere.path(), "s-own");
        let strayed = tools(&[LISTED_58], &[(58, &outside)], 0);
        assert_eq!(
            proved(
                &own,
                &Processes::Listed(strayed.path().into()),
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "a log of the session's name outside pi's logs is no log of its"
        );
        let anothers = tools(&[LISTED_58], &[(59, &log)], 0);
        assert_eq!(
            proved(
                &own,
                &Processes::Listed(anothers.path().into()),
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "a log another process holds open is none of pi 58's"
        );
    }

    #[test]
    fn a_mac_whose_processes_cant_be_listed_proves_nothing_and_says_so() {
        let (root, hosts) = (
            tempfile::tempdir().expect("a root of no tools"),
            tempfile::tempdir().expect("no hosts"),
        );
        assert_eq!(
            proved(
                &[macs_claim("s-own", 58, STARTED_58)],
                &Processes::Listed(root.path().into()),
                hosts.path(),
                hosts.path()
            ),
            Err(
                "this machine's processes can't be listed, so who owns a session can't be \
                 proved and no carry is ordered"
                    .to_owned()
            ),
            "where no `ps` can be run"
        );
    }

    #[test]
    fn a_claim_that_names_a_host_neither_proves_nor_bars_a_macs_own() {
        let owner = json!({ "pid": 58, "startedAt": STARTED_58, "host": "k" });
        let hosted = Claim::of("s-two", &json!({ "session": "s-two", "owner": owner }));
        assert_eq!(
            proved_on_a_mac(
                &[
                    hosted.expect("a claim"),
                    macs_claim("s-own", 58, STARTED_58)
                ],
                &[LISTED_58],
                &["s-own", "s-two"]
            ),
            Ok(owned(&[("s-own", 58)])),
            "pi 58 holds both logs open: the claim that names a host proves nothing of \
             its session, and doesn't count as a second claim of that pi in what is \
             proved; what a command below that pi is told is another matter, since \
             `session_alone` counts every claim"
        );
    }

    #[test]
    fn a_ps_that_lists_and_ends_badly_tells_a_mac_nothing() {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let log = log_of(logs.path(), "s-own");
        let root = tools(&[LISTED_58], &[(58, &log)], 0);
        crate::stand_in::program(
            &root.path().join("bin/ps"),
            &format!(
                "#!/bin/sh\n[ \"$*\" = '-axo pid=,lstart=,comm=' ] && echo '{LISTED_58}'\n\
                 [ \"$*\" = '-axo pid=,ppid=,comm=' ] && echo '   70    58 pi-spawner' \
                 && echo '   58     1 pi'\nexit 1\n"
            ),
        );
        let listed = Processes::Listed(root.path().into());
        assert!(
            proved(
                &[macs_claim("s-own", 58, STARTED_58)],
                &listed,
                hosts.path(),
                logs.path()
            )
            .is_err_and(|why| why.contains("this machine's processes can't be listed")),
            "what a `ps` that ends badly listed backs no claim"
        );
        assert!(
            !listed.runs_below(70, 58),
            "nor tells a process's forebears"
        );
        assert_eq!(listed.tell(70), Told::Untold, "nor whose a process is");
    }

    /// A tool of a test's own in `dir`, which leaves the file
    /// `tool.started` there as it starts and then does `does`.
    fn tool_noting_its_start(dir: &Path, does: &str) -> Command {
        let path = dir.join("tool");
        crate::stand_in::program(&path, &format!("#!/bin/sh\n: > \"$0.started\"\n{does}\n"));
        Command::new(path)
    }

    /// Reads a tool's output to its end where it is asked, as
    /// [`read_apart`] does on a thread of its own, so a case knows
    /// the read is done with once the ask answers.
    fn read_here()
    -> impl FnOnce(std::process::ChildStdout, Heard, Arc<Counted>) -> std::io::Result<()> {
        use std::io::Read as _;
        |mut output, said, counted| {
            let mut wrote = Vec::new();
            let _ = said.send(output.read_to_end(&mut wrote).map(|_| wrote));
            drop(counted);
            Ok(())
        }
    }

    // HBZALA 15669b4e: the tools left are counted and capped.
    #[test]
    fn a_tool_is_counted_until_it_is_done_with_and_none_is_asked_past_the_most() {
        let dir = tempfile::tempdir().expect("a folder");
        let tools = Tools::at_most(1);
        let told = || {
            asks(
                tool_noting_its_start(dir.path(), "echo told"),
                &tools,
                read_here(),
            )
        };
        assert_eq!(told(), Asked::Wrote(b"told\n".to_vec()));
        assert_eq!(tools.now(), 0, "one done with is counted no more");
        let started = dir.path().join("tool.started");
        fs::remove_file(&started).expect("it started");
        let another = tools.one_more().expect("room for one");
        assert_eq!(tools.now(), 1);
        assert_eq!(told(), Asked::Unasked, "none is asked past the most");
        assert!(!started.exists(), "so it isn't started at all");
        drop(another);
        assert_eq!(
            told(),
            Asked::Wrote(b"told\n".to_vec()),
            "asked again once one is done with, it tells"
        );
        let badly = asks(
            tool_noting_its_start(dir.path(), "exit 3"),
            &tools,
            read_here(),
        );
        assert_eq!(badly, Asked::Nothing, "one that ends badly was asked");
        assert_eq!(tools.now(), 0);
    }

    // HBZALA 15669b4e: a reader that can't start is no doubt of the
    // machine's.
    #[test]
    fn a_tool_nothing_can_be_started_to_read_is_unasked_and_killed() {
        let dir = tempfile::tempdir().expect("a folder");
        let tools = Tools::at_most(4);
        let unread = |_: std::process::ChildStdout, _: Heard, _: Arc<Counted>| {
            Err(std::io::Error::other("no thread can be started"))
        };
        assert_eq!(
            asks(
                tool_noting_its_start(dir.path(), "exec sleep 600"),
                &tools,
                unread
            ),
            Asked::Unasked,
            "what it would have written is heard by nothing"
        );
        assert_eq!(
            tools.now(),
            0,
            "killed and waited for, it is counted no more"
        );
    }

    #[test]
    fn a_tool_left_at_its_time_stays_counted_until_it_ends() {
        let tools = Tools::at_most(1);
        let counted = tools.one_more().expect("room for one");
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("a tool that ends when its input does");
        let input = child.stdin.take().expect("its input");
        let waits = left_at_its_time(child, Duration::ZERO, counted)
            .expect("one still running is left to a thread");
        assert_eq!(tools.now(), 1, "and stays counted while it runs");
        assert!(tools.one_more().is_none(), "so none is asked past it");
        drop(input);
        waits.join().expect("it is waited for");
        assert_eq!(tools.now(), 0, "and is counted no more once it ended");
        let counted = tools.one_more().expect("room again");
        let ends = Command::new("true").spawn().expect("a tool that ends");
        assert!(
            left_at_its_time(ends, Duration::from_secs(60), counted).is_none(),
            "one that ends inside its wait keeps no thread"
        );
        assert_eq!(tools.now(), 0);
    }

    /// A tool that runs until `input`, its own, is dropped, left at
    /// its time as one of `tools`: its input, and the thread that
    /// waits for it.
    fn a_tool_left(tools: &Tools) -> (std::process::ChildStdin, std::thread::JoinHandle<()>) {
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("a tool that ends when its input does");
        let input = child.stdin.take().expect("its input");
        let counted = tools.one_more().expect("room for it");
        let waits = left_at_its_time(child, Duration::ZERO, counted)
            .expect("one still running is left to a thread");
        (input, waits)
    }

    // HBZALA d636d6a2, row (b): asks that come together wait their
    // turn.
    #[test]
    fn an_ask_waits_for_a_place_while_a_tool_counted_is_inside_its_time() {
        let tools = Tools::counting("tool", 1, Duration::from_secs(3600));
        let mut inside = tools.one_more();
        assert!(inside.is_some(), "room for one");
        let waited = tools.a_place(|| drop(inside.take()));
        assert!(waited.is_some(), "the place given back is taken");
        drop(waited);
        let (input, waits) = a_tool_left(&tools);
        assert!(
            tools
                .a_place(|| panic!("no wait where every tool counted was left"))
                .is_none(),
            "one left gives no place back inside any wait"
        );
        drop(input);
        waits.join().expect("it is waited for");
        assert!(tools.a_place(|| ()).is_some(), "room once it ended");
        // Council 000045, F10: one left beside one inside its time.
        let two = Tools::counting("tool", 2, Duration::from_secs(3600));
        let (input, waits) = a_tool_left(&two);
        let mut inside = two.one_more();
        assert!(inside.is_some(), "room for one beside the one left");
        assert!(
            two.a_place(|| drop(inside.take())).is_some(),
            "the one inside its time is waited for, whatever was left"
        );
        drop(input);
        waits.join().expect("it is waited for");
        // Council 000045, F24: an ask on the node's own thread.
        let _inside = tools.one_more();
        let at_once = tools.at_once();
        assert!(Arc::ptr_eq(&at_once.kept, &tools.kept), "one count");
        assert!(
            at_once
                .a_place(|| panic!("an ask on the node's own thread waits for none"))
                .is_none()
        );
        let unwaiting = Tools::at_most(1);
        let _inside = unwaiting.one_more();
        assert!(
            unwaiting
                .a_place(|| panic!("this count waits for none"))
                .is_none()
        );
    }

    // HBZALA e3fe03c1, row (b): a full count is said, with those left.
    #[test]
    fn a_full_count_of_tools_is_said_once_with_how_many_were_left() {
        let dir = tempfile::tempdir().expect("a folder");
        let tools = Tools::at_most(2);
        let (input, waits) = a_tool_left(&tools);
        let inside = tools.one_more().expect("room for one more");
        let told = || {
            asks(
                tool_noting_its_start(dir.path(), "echo told"),
                &tools,
                read_here(),
            )
        };
        assert_eq!(told(), Asked::Unasked);
        assert_eq!(told(), Asked::Unasked);
        let said: Vec<String> = crate::lines::said()
            .into_iter()
            .filter(|line| line.contains("asks no tool just now"))
            .collect();
        assert_eq!(said.len(), 1, "one line for the two: {said:?}");
        assert!(
            said[0].contains(
                "2 are asked and not done with, 1 of them left running past their time, and it \
                 asks no more than 2 at once"
            ),
            "{said:?}"
        );
        drop((inside, input));
        waits.join().expect("it is waited for");
        assert_eq!(tools.now(), 0);
    }

    #[test]
    fn a_ps_never_asked_refuses_what_claims_the_person_and_one_cut_off_gives_leave() {
        assert_eq!(told_as_listed(58, Asked::Unasked), Told::Unasked);
        assert_eq!(told_as_listed(58, Asked::Nothing), Told::Untold);
        assert_eq!(
            told_as_listed(
                58,
                Asked::Wrote(b"   58     1 zsh\n    1     0 launchd\n".to_vec())
            ),
            Told::Person
        );
        let refused = says_as(Told::Unasked);
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("can't speak as the person: ask again")),
            "the node's own lack is no leave: {refused:?}"
        );
        assert_eq!(
            says_as(Told::Untold),
            Ok(false),
            "a `ps` cut off at its time is still taken at its word, unseen"
        );
        assert_eq!(says_as(Told::Person), Ok(true));
    }

    // Council 000043, F16 and F22: a mount that hangs `lsof` leaves
    // `ps` asked.
    #[test]
    fn an_lsof_left_takes_no_place_among_the_ps_this_node_asks() {
        assert!(
            !Arc::ptr_eq(&Tools::of_ps().kept, &Tools::of_lsof().kept),
            "each tool is counted apart"
        );
    }

    /// Every place of `tools`, taken: its count is full while this
    /// is kept.
    fn every_place(tools: &Tools) -> Vec<Arc<Counted>> {
        // A reader gives its place back on a thread of its own, a
        // moment after its ask is answered (council 000045, F8).
        let asked = Instant::now();
        while tools.now() > 0 {
            assert!(asked.elapsed() < Duration::from_secs(60), "a place kept");
            std::thread::yield_now();
        }
        let places: Vec<_> = std::iter::from_fn(|| tools.one_more()).collect();
        assert_eq!(places.len(), TOOLS_AT_MOST, "the count is full");
        places
    }

    // HBZALA 30d7e674: a real full count, by the line and by the
    // lineage, to the judge's answer.
    #[test]
    fn a_full_count_of_ps_judges_strict_by_the_line_and_by_the_lineage() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let holds = Ok(vec![hold_started(41, Kind::Fence)]);
        let claims = [macs_claim("s-own", 58, STARTED_58)];
        let own = || vec!["s-own".to_owned()];
        let strict = |_: &str| Some(Kind::Strict);
        let judged = || {
            let (by, above, _) = judged_claimed(Some(58), &processes, &claims, strict, &holds);
            (by, above)
        };
        assert_eq!(claims_above(Some(58), &processes, &claims), Ok(own()));
        assert_eq!(
            judged(),
            (By::Agent(Kind::Strict), own()),
            "asked, a session's stricter word stands over its hold's"
        );
        let (by, above, _) = judged_as(Err(Lack::Unasked), Some(58), &processes, strict, &holds);
        assert_eq!(
            (by, above),
            (By::Agent(Kind::Strict), Vec::new()),
            "a lineage never asked of sheds no stricter word for the hold's"
        );
        let full = every_place(&Tools::of_ps());
        assert_eq!(
            claims_above(Some(58), &processes, &claims),
            Err(Lack::Unasked),
            "the lineage is never asked of, which is no word that none claims it"
        );
        assert_eq!(
            fences_above(Some(58), &processes, Vec::new(), &holds),
            vec![None],
            "nor is the line, which is no fence: the strictest"
        );
        assert_eq!(judged(), (By::Agent(Kind::Strict), Vec::new()));
        drop(full);
        assert_eq!(judged(), (By::Agent(Kind::Strict), own()), "asked again");
    }

    // Council 000043, F1: a listing never asked sheds no hold's fence.
    #[test]
    fn a_line_never_asked_of_is_read_as_the_strictest_fence_above_an_unclaimed_asker() {
        let holds = [hold_started(40, Kind::Fence)];
        let line = || Ok(HashMap::from([(58, 40), (40, 1)]));
        let starts = || Ok(HashMap::from([(40, HELD_AT.to_owned())]));
        let fenced = Held {
            fence: Some(Kind::Fence),
            by_id: None,
        };
        assert_eq!(held_as_listed(line, starts, 58, &holds), Ok(fenced));
        assert_eq!(lacking(Asked::Unasked), Err(Lack::Unasked));
        assert_eq!(lacking(Asked::Nothing), Err(Lack::Untold));
        let unasked =
            held_as_listed(|| Err(Lack::Unasked), starts, 58, &holds).expect_err("no line is told");
        assert_eq!(unasked.lack, Some(Lack::Unasked), "the node's own lack");
        let unstarted =
            held_as_listed(line, || Err(Lack::Unasked), 58, &holds).expect_err("no start is told");
        assert_eq!(unstarted.lack, Some(Lack::Unasked), "the node's own lack");
        let untold =
            held_as_listed(|| Err(Lack::Untold), starts, 58, &holds).expect_err("no line is told");
        assert_eq!(
            untold.lack,
            Some(Lack::Untold),
            "a `ps` cut off is the machine's"
        );
        assert_eq!(
            with_held(Vec::new(), Some(Err(unasked))),
            vec![None],
            "no fence, which is judged as the strictest"
        );
        assert_eq!(
            with_held(Vec::new(), Some(Err(untold))),
            vec![None],
            "a `ps` that told nothing sheds no hold's fence either"
        );
        let moved = Doubt::from("two listings tell two lines".to_owned());
        assert_eq!(
            with_held(Vec::new(), Some(Err(moved))),
            Vec::new(),
            "a line that moved is left to what is read of the asker"
        );
        assert_eq!(
            with_held(Vec::new(), Some(Ok(fenced))),
            vec![Some(Kind::Fence)]
        );
        let unfenced = Held {
            fence: Some(Kind::None),
            by_id: None,
        };
        assert_eq!(with_held(Vec::new(), Some(Ok(unfenced))), Vec::new());
        assert_eq!(with_held(Vec::new(), None), Vec::new());
    }

    /// Puts at `path` a stand-in tool that says `said` only once
    /// seven seconds have passed, longer than any tool is given.
    fn slow(path: &Path, said: &str) {
        crate::stand_in::program(path, &format!("#!/bin/sh\nsleep 7\n{said}"));
    }

    #[test]
    fn a_mac_whose_ps_goes_on_past_its_time_proves_nothing_and_says_so() {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let log = log_of(logs.path(), "s-own");
        let root = tools(&[LISTED_58], &[(58, &log)], 0);
        slow(
            &root.path().join("bin/ps"),
            &format!("echo '{LISTED_58}'\n"),
        );
        assert!(
            proved(
                &[macs_claim("s-own", 58, STARTED_58)],
                &Processes::Listed(root.path().into()),
                hosts.path(),
                logs.path()
            )
            .is_err_and(|why| why.contains("this machine's processes can't be listed")),
            "a `ps` still running when its time is up is waited on no longer, whatever it \
             would have listed"
        );
    }

    #[test]
    fn a_macs_lsof_that_goes_on_past_its_time_tells_of_no_log_held() {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let log = log_of(logs.path(), "s-own");
        let root = tools(&[LISTED_58], &[(58, &log)], 0);
        slow(
            &root.path().join("usr/sbin/lsof"),
            &format!("echo 'n{}'\n", log.display()),
        );
        assert_eq!(
            proved(
                &[macs_claim("s-own", 58, STARTED_58)],
                &Processes::Listed(root.path().into()),
                hosts.path(),
                logs.path()
            ),
            Ok(Vec::new()),
            "an `lsof` still running when its time is up is waited on no longer, whatever \
             it would have named"
        );
    }

    #[test]
    fn a_session_claimed_twice_on_a_mac_is_refused_as_anywhere() {
        let twice = [
            macs_claim("s-own", 58, STARTED_58),
            macs_claim("s-own", 59, STARTED_58),
        ];
        assert!(
            proved_on_a_mac(&twice, &[LISTED_58], &["s-own"])
                .is_err_and(|why| why.contains("two presences here claim the session s-own")),
            "whatever its tools list"
        );
    }

    /// `root`, said from where this process stands rather than from
    /// `/`.
    fn from_here(root: &Path) -> PathBuf {
        let here = std::env::current_dir().expect("where this stands");
        let up: PathBuf = here.components().skip(1).map(|_| "..").collect();
        up.join(root.strip_prefix("/").expect("a whole path"))
    }

    #[test]
    fn a_macs_tools_are_run_only_from_a_folder_said_from_its_root() {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let own = [macs_claim("s-own", 58, STARTED_58)];
        let log = log_of(logs.path(), "s-own");
        let root = tools(&[LISTED_58], &[(58, &log)], 0);
        assert_eq!(
            proved(
                &own,
                &Processes::Listed(root.path().into()),
                hosts.path(),
                logs.path()
            ),
            Ok(owned(&[("s-own", 58)])),
            "said from `/`, the tools under it are run"
        );
        assert!(
            proved(
                &own,
                &Processes::Listed(from_here(root.path())),
                hosts.path(),
                logs.path()
            )
            .is_err_and(|why| why.contains("this machine's processes can't be listed")),
            "said from where the node stands, the same tools are not"
        );
        assert!(
            from_here(root.path()).join("bin/ps").is_file(),
            "though that way of saying it does reach them"
        );
        let lineage = tempfile::tempdir().expect("a root");
        fs::create_dir_all(lineage.path().join("bin")).expect("its folder");
        crate::stand_in::program(
            &lineage.path().join("bin/ps"),
            "#!/bin/sh\necho '   70    58 pi-spawner'\necho '   58     1 pi'\n",
        );
        assert!(
            Processes::Listed(lineage.path().into()).runs_below(70, 58),
            "a listing under a folder said from `/` tells a process's forebears"
        );
        assert!(
            !Processes::Listed(from_here(lineage.path())).runs_below(70, 58),
            "and one said from where the node stands tells none"
        );
        assert_eq!(
            Processes::Listed(lineage.path().into()).tell(70),
            Told::Agent("pi's process 58".to_owned()),
            "the same listing tells whose a process is"
        );
        assert_eq!(
            Processes::Listed(from_here(lineage.path())).tell(70),
            Told::Untold,
            "and said from where the node stands it tells nothing"
        );
    }

    /// A stand-in for `/proc` where pi 58 owns `s-own` and began with
    /// `environ`, with the processes `below` it, each `(pid, name,
    /// parent)`, answering it with pi's logs and its hosts' records.
    fn fenced_pi(
        environ: &str,
        below: &[(i32, &str, i32)],
    ) -> (tempfile::TempDir, tempfile::TempDir, tempfile::TempDir) {
        let mut processes = vec![(58, "pi", 1, "agents.slice/mycelium-pi-f3d9.scope")];
        processes.extend(below.iter().map(|(pid, name, parent)| {
            (*pid, *name, *parent, "agents.slice/mycelium-pi-f3d9.scope")
        }));
        let procs = procs(&processes);
        started(procs.path(), 58, "pi", 500);
        fs::write(procs.path().join("58").join("environ"), environ)
            .expect("its environment is written");
        let logs = tempfile::tempdir().expect("pi's logs");
        holds_log(procs.path(), 58, logs.path(), "s-own");
        let hosts = tempfile::tempdir().expect("no hosts");
        (procs, logs, hosts)
    }

    /// A stand-in for a Mac's tools as [`tools`] makes one, whose pi 58
    /// holds the log of `s-own` in `logs` open, and whose `ps` lists
    /// each process's parent too where it is asked for ids and parents
    /// and nothing else: `first` the first time it is asked so, a line
    /// a process, and `after` each time after. Asked in UTC and the C
    /// locale for each process's start and nothing else, it lists
    /// each process of `first` as started at [`HELD_AT`], or what the
    /// file `ps.starts` beside it holds where a case writes one.
    fn tools_telling_lines(logs: &Path, first: &[&str], after: &[&str]) -> tempfile::TempDir {
        let log = log_of(logs, "s-own");
        let root = tools(&[LISTED_58], &[(58, &log)], 0);
        let said = |lines: &[&str]| -> String {
            let lines: Vec<String> = (lines.iter())
                .map(|line| format!("echo '{line}'\n"))
                .collect();
            lines.concat()
        };
        let starts: Vec<String> = (first.iter())
            .filter_map(|line| line.split_whitespace().next())
            .map(|pid| format!("echo '{pid:>5} Tue Dec  8 10:00:00 2026'\n"))
            .collect();
        let ps = root.path().join("bin/ps");
        fs::remove_file(&ps).expect("the listing that tells no parent goes");
        crate::stand_in::program(
            &ps,
            &format!(
                "#!/bin/sh\nif [ \"$*\" = '-axo pid=,ppid=' ]; then\n\
                 if [ -e \"$0.asked\" ]; then\n:\n{}else\n: > \"$0.asked\"\n{}fi\nexit 0\nfi\n\
                 [ \"$TZ\" = UTC ] && [ \"$LC_ALL\" = C ] || exit 0\n\
                 if [ \"$*\" = '-axo pid=,lstart=' ]; then\n\
                 if [ -e \"$0.starts\" ]; then\ncat \"$0.starts\"\nelse\n:\n{}fi\nexit 0\nfi\n\
                 [ \"$*\" = '-axo pid=,lstart=,comm=' ] || exit 0\necho '{LISTED_58}'\n",
                said(after),
                said(first),
                starts.concat(),
            ),
        );
        root
    }

    /// The fences [`above_held`] tells stand above `asker`.
    fn fences_above(
        asker: Option<i32>,
        processes: &Processes,
        said: Vec<Option<Kind>>,
        holds: &Result<Vec<HoldStarted>, String>,
    ) -> Vec<Option<Kind>> {
        above_held(asker, processes, said, holds).0
    }

    /// When the stand-in `ps` says each process started, as it is
    /// kept: its five words with one space between them.
    const HELD_AT: &str = "Tue Dec 8 10:00:00 2026";

    /// A hold this node remembers starting in `fence`, held by process
    /// `holder`, which started when the stand-in `ps` says it did.
    fn hold_started(holder: i32, fence: Kind) -> HoldStarted {
        HoldStarted {
            id: format!("h-{holder}"),
            holder,
            started: Some(HELD_AT.to_owned()),
            fence,
        }
    }

    /// A hold remembered as [`hold_started`] remembers one, but with
    /// no start: `ps` didn't list its holder as it started.
    fn hold_unstarted(holder: i32, fence: Kind) -> HoldStarted {
        HoldStarted {
            id: format!("h-unstarted-{holder}"),
            started: None,
            ..hold_started(holder, fence)
        }
    }

    /// A hold remembered as [`hold_started`] remembers one, whose
    /// holder started the day before whatever holds its id now did.
    fn hold_since_gone(holder: i32, fence: Kind) -> HoldStarted {
        HoldStarted {
            id: format!("h-gone-{holder}"),
            started: Some("Mon Dec 7 09:00:00 2026".to_owned()),
            ..hold_started(holder, fence)
        }
    }

    /// The fence `s-own`, which pi 58 owns, is held in on a Mac whose
    /// `ps` tells the lines `first` and then `after`, where this node
    /// remembers starting `holds`.
    fn held_on_a_mac(
        first: &[&str],
        after: &[&str],
        holds: &[HoldStarted],
    ) -> Result<Kind, String> {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let root = tools_telling_lines(logs.path(), first, after);
        held_fence(
            &[macs_claim("s-own", 58, STARTED_58)],
            &Processes::Listed(root.path().into()),
            hosts.path(),
            logs.path(),
            holds,
            "s-own",
        )
        .map(|shown| shown.fence)
    }

    /// Pi 58 below holder 41, which the node 30 started, and a holder
    /// 99 of another hold, as a Mac's `ps` lists ids and parents.
    const LINE_OF_58: [&str; 5] = [
        "    1     0",
        "   30     1",
        "   41    30",
        "   58    41",
        "   99    30",
    ];

    #[test]
    fn a_macs_held_session_is_told_the_fence_its_hold_was_started_in() {
        for fence in [Kind::Strict, Kind::Fence, Kind::None] {
            assert_eq!(
                held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &[hold_started(41, fence)]),
                Ok(fence),
                "pi 58 runs below holder 41, whose hold the node started in {fence}"
            );
        }
        assert_eq!(
            held_on_a_mac(
                &LINE_OF_58,
                &LINE_OF_58,
                &[hold_started(41, Kind::None), hold_started(99, Kind::Strict)]
            ),
            Ok(Kind::None),
            "a hold whose holder isn't on its line says nothing of it"
        );
        let orphaned = ["   41     1", "   58    41"];
        assert_eq!(
            held_on_a_mac(&orphaned, &orphaned, &[hold_started(41, Kind::Fence)]),
            Ok(Kind::Fence),
            "a holder the node started before it began anew is the first process's child"
        );
    }

    #[test]
    fn a_macs_session_on_the_line_of_two_holds_is_told_the_strictest() {
        assert_eq!(
            held_on_a_mac(
                &LINE_OF_58,
                &LINE_OF_58,
                &[hold_started(41, Kind::None), hold_started(30, Kind::Strict)]
            ),
            Ok(Kind::Strict),
            "a session below two holders is held to the stricter hold"
        );
        assert_eq!(
            held_on_a_mac(
                &LINE_OF_58,
                &LINE_OF_58,
                &[hold_started(30, Kind::None), hold_started(41, Kind::Fence)]
            ),
            Ok(Kind::Fence),
            "whichever was remembered first"
        );
    }

    // Council 000041 (F1, F17, F24; HBZALA 8859f549): a holder's id is
    // given again once it ended, so an id alone on a line is no hold.
    #[test]
    fn a_macs_hold_whose_holders_id_a_later_process_took_is_no_hold_of_its_line() {
        let told = held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &[hold_since_gone(41, Kind::None)]);
        assert!(
            told.as_ref().is_err_and(|why| why.contains(
                "its process 58 runs in no hold this node remembers starting, so the \
                 fence s-own runs in can't be told"
            )),
            "a hold started in no fence whose holder is gone makes no session unfenced: \
             {told:?}"
        );
        for gone in [Kind::None, Kind::Strict] {
            assert_eq!(
                held_on_a_mac(
                    &LINE_OF_58,
                    &LINE_OF_58,
                    &[hold_since_gone(41, gone), hold_started(30, Kind::Fence)]
                ),
                Ok(Kind::Fence),
                "and says nothing beside a hold whose holder does run above it"
            );
        }
    }

    // Council 000042 (F18, F22; F1, F8, F16, F21): a hold whose
    // holder's start wasn't listed ran on unremembered, so an ask
    // from below it was judged by its session's word alone; and a
    // file kept before starts were couldn't be read at all.
    #[test]
    fn a_macs_fenced_hold_with_no_start_counts_by_its_holders_id_alone() {
        for fence in [Kind::Fence, Kind::Strict] {
            assert_eq!(
                held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &[hold_unstarted(41, fence)]),
                Ok(fence),
                "whatever holds its holder's id, which only tightens"
            );
        }
        let told = held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &[hold_unstarted(41, Kind::None)]);
        assert!(
            told.as_ref()
                .is_err_and(|why| why.contains("runs in no hold this node remembers starting")),
            "one started in no fence is no hold by an id alone: {told:?}"
        );
        assert_eq!(
            held_on_a_mac(
                &LINE_OF_58,
                &LINE_OF_58,
                &[
                    hold_started(41, Kind::None),
                    hold_unstarted(30, Kind::Strict)
                ]
            ),
            Ok(Kind::Strict),
            "beside a hold told by id and start it tightens what is told"
        );
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        fs::write(root.path().join("bin/ps.starts"), "").expect("no starts");
        let processes = Processes::Listed(root.path().into());
        let holds = Ok(vec![hold_unstarted(41, Kind::Strict)]);
        assert_eq!(
            fences_above(Some(58), &processes, vec![Some(Kind::None)], &holds),
            vec![Some(Kind::None), Some(Kind::Strict)],
            "an ask from below it is judged no looser, where no start is listed at all"
        );
        assert_eq!(
            fences_above(Some(58), &processes, Vec::new(), &holds),
            vec![None],
            "and an asker no session claims is under no fence below it"
        );
        let dir = tempfile::tempdir().expect("a folder");
        let kept = dir.path().join("holders.json");
        fs::write(
            &kept,
            r#"[{"id":"h-a","holder":41,"fence":"strict"},{"id":"h-b","holder":30,"fence":"none"}]"#,
        )
        .expect("a file kept before starts were");
        let old = super::super::fences::Holds::at(kept).all();
        assert_eq!(
            old.as_ref().map(Vec::len),
            Ok(2),
            "a file a node kept before it kept starts is read: {old:?}"
        );
        assert_eq!(
            held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &old.expect("read")),
            Ok(Kind::Strict),
            "its fenced hold by id alone, its unfenced one not at all"
        );
    }

    // What is forgotten of a hold with no start is told by its
    // holder's id alone.
    #[test]
    fn a_macs_hold_with_no_start_is_forgotten_once_no_process_holds_its_holders_id() {
        let (dir, logs) = (
            tempfile::tempdir().expect("a folder"),
            tempfile::tempdir().expect("pi's logs"),
        );
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        let processes = Processes::Listed(root.path().into());
        let holds = super::super::fences::Holds::at(dir.path().join("holders.json"));
        let runs = hold_unstarted(41, Kind::Strict);
        for hold in [hold_unstarted(77, Kind::Strict), runs.clone()] {
            assert_eq!(holds.remember(hold, |_| true), Ok(()));
        }
        let new = hold_unstarted(99, Kind::Fence);
        assert_eq!(holds.remember_among(new.clone(), &processes), Ok(()));
        assert_eq!(
            holds.all(),
            Ok(vec![runs, new]),
            "the one whose holder's id no process holds goes, and no other"
        );
    }

    /// The fence `s-own` is held in below holder 41, remembered as
    /// started in no fence, on a Mac whose `ps` lists `starts` where
    /// it is asked when each process started.
    fn held_where_ps_lists(starts: &str) -> Result<Kind, String> {
        let (logs, hosts) = (
            tempfile::tempdir().expect("pi's logs"),
            tempfile::tempdir().expect("no hosts"),
        );
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        fs::write(root.path().join("bin/ps.starts"), starts).expect("its starts");
        held_fence(
            &[macs_claim("s-own", 58, STARTED_58)],
            &Processes::Listed(root.path().into()),
            hosts.path(),
            logs.path(),
            &[hold_started(41, Kind::None)],
            "s-own",
        )
        .map(|shown| shown.fence)
    }

    #[test]
    fn a_macs_holders_start_that_cant_be_listed_is_a_doubt_and_refused() {
        assert_eq!(
            held_where_ps_lists("   41 Tue Dec  8 10:00:00 2026\n"),
            Ok(Kind::None),
            "the holder alone, listed as started when it was remembered"
        );
        let told = held_where_ps_lists("   41 Tue Dec  8 10:00:01 2026\n");
        assert!(
            told.as_ref()
                .is_err_and(|why| why.contains("runs in no hold this node remembers starting")),
            "a process started a second later is another: {told:?}"
        );
        let told = held_where_ps_lists("   30 Tue Dec  8 10:00:00 2026\n");
        assert!(
            told.as_ref()
                .is_err_and(|why| why.contains("process 41 isn't in the listing of starts")),
            "a holder the line held and the starts don't: {told:?}"
        );
        for unshaped in [
            "",
            "   41 Tue Dec  8 10:00:00 2026 pi\n",
            "   41 Tue Dec  8 10:00 2026\n",
            "   41 Tue Dec  8 10:00:00 26\n",
            "   41 Tuesday Dec  8 10:00:00 2026\n",
            "   41 mar. d\u{e9}c.  8 10:00:00 2026\n",
            "   41 Tue Dec  8 10:00:00 2026\n   41 Tue Dec  8 10:00:00 2026\n",
            "   41 Tue Dec  8 10:00:00 2026\npi Tue Dec  8 10:00:00 2026\n",
        ] {
            let told = held_where_ps_lists(unshaped);
            assert!(
                told.as_ref().is_err_and(|why| why
                    .contains("this machine's processes can't be listed with their starts")),
                "anything but an id and a start's five words is no listing: {unshaped:?} \
                 {told:?}"
            );
        }
    }

    #[test]
    fn a_macs_starts_are_kept_as_the_words_its_ps_gave() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        let processes = Processes::Listed(root.path().into());
        let started = started_now(&processes).expect("its processes' starts");
        let mut listed: Vec<i32> = started.keys().copied().collect();
        listed.sort_unstable();
        assert_eq!(listed, [1, 30, 41, 58, 99], "each process it lists");
        assert!(
            started.values().all(|start| start == HELD_AT),
            "each by its five words, one space between them: {started:?}"
        );
        assert_eq!(started_as(&processes, 41).as_deref(), Some(HELD_AT));
        assert_eq!(started_as(&processes, 77), None, "one it doesn't list");
        let procs = tempfile::tempdir().expect("a /proc");
        assert_eq!(
            started_now(&folder(procs.path())),
            None,
            "where the kernel tells of processes no tool is asked"
        );
    }

    // Council 000041 (F4, F21, F24, F26): what is forgotten is told by
    // id and start both, listed while the holds are held.
    #[test]
    fn a_macs_hold_is_forgotten_once_no_process_holds_its_holders_id_and_start() {
        let (dir, logs) = (
            tempfile::tempdir().expect("a folder"),
            tempfile::tempdir().expect("pi's logs"),
        );
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        let processes = Processes::Listed(root.path().into());
        let holds = super::super::fences::Holds::at(dir.path().join("holders.json"));
        let runs = hold_started(30, Kind::Fence);
        for hold in [
            hold_since_gone(41, Kind::None),
            hold_started(77, Kind::Strict),
            runs.clone(),
        ] {
            assert_eq!(holds.remember(hold, |_| true), Ok(()));
        }
        let new = hold_started(99, Kind::Strict);
        assert_eq!(holds.remember_among(new.clone(), &processes), Ok(()));
        assert_eq!(
            holds.all(),
            Ok(vec![runs, new]),
            "the hold whose holder's id a later process holds goes, as the one whose \
             holder isn't listed does"
        );
    }

    #[test]
    fn a_macs_session_in_no_hold_the_node_remembers_is_refused_not_unfenced() {
        for holds in [vec![], vec![hold_started(99, Kind::None)]] {
            let told = held_on_a_mac(&LINE_OF_58, &LINE_OF_58, &holds);
            assert!(
                told.as_ref().is_err_and(|why| why.contains(
                    "its process 58 runs in no hold this node remembers starting, so the \
                     fence s-own runs in can't be told"
                )),
                "a pi in a terminal, or held by a node that kept no word of it: {told:?}"
            );
        }
    }

    #[test]
    fn a_macs_line_that_leaves_a_doubt_is_refused_whatever_holds_are_remembered() {
        let holds = [hold_started(41, Kind::None)];
        let refused = |first: &[&str], after: &[&str], why: &str| {
            let told = held_on_a_mac(first, after, &holds);
            assert!(
                told.as_ref().is_err_and(|said| said.contains(why)),
                "{why}: {told:?}"
            );
        };
        let cut = ["   58    41"];
        refused(&cut, &cut, "process 41 isn't in the listing");
        let unlisted = "this machine's processes can't be listed by number";
        refused(&[], &[], unlisted);
        refused(&LINE_OF_58, &[], unlisted);
        let moved = ["   30     1", "   58    30"];
        refused(
            &LINE_OF_58,
            &moved,
            "two listings tell two lines above process 58",
        );
        refused(
            &moved,
            &LINE_OF_58,
            "two listings tell two lines above process 58",
        );
        let twice = ["   41     1", "   58    41", "   58     1"];
        refused(&twice, &twice, unlisted);
        let named = ["   41     1", "   58    41 pi"];
        refused(&named, &named, unlisted);
        refused(&LINE_OF_58, &named, unlisted);
        // Pi 58, `between` processes and holder 41 on one line.
        let line = |between: i32| -> Vec<String> {
            let mut line = vec!["   58  1000".to_owned(), "   41     1".to_owned()];
            line.extend((1000..999 + between).map(|pid| format!("{pid} {}", pid + 1)));
            line.push(format!("{} 41", 999 + between));
            line
        };
        let long = line(63);
        let long: Vec<&str> = long.iter().map(String::as_str).collect();
        refused(
            &long,
            &long,
            "process 58 has more than 64 forebears, itself counted",
        );
        let most = line(62);
        let most: Vec<&str> = most.iter().map(String::as_str).collect();
        assert_eq!(
            held_on_a_mac(&most, &most, &holds),
            Ok(Kind::None),
            "a line of 64, itself counted, is read to its end"
        );
    }

    #[test]
    fn a_start_asked_from_below_a_macs_hold_is_judged_no_looser_than_the_hold() {
        // What `judge` says of pi 58 where its session says it runs
        // unfenced and the node remembers `holds`.
        let judged = |after: &[&str], holds: Result<Vec<HoldStarted>, String>| {
            let logs = tempfile::tempdir().expect("pi's logs");
            let root = tools_telling_lines(logs.path(), &LINE_OF_58, after);
            let processes = Processes::Listed(root.path().into());
            let above = fences_above(Some(58), &processes, vec![Some(Kind::None)], &holds);
            judge(Some(58), &processes, &above)
        };
        assert_eq!(
            judged(&LINE_OF_58, Ok(vec![hold_started(41, Kind::Strict)])),
            By::Agent(Kind::Strict),
            "a session held strict that says it is unfenced starts nothing looser"
        );
        assert_eq!(
            judged(&LINE_OF_58, Ok(vec![hold_started(41, Kind::None)])),
            By::Agent(Kind::Fence),
            "one held in no fence is judged as its session says"
        );
        assert_eq!(
            judged(&LINE_OF_58, Ok(vec![hold_started(99, Kind::Strict)])),
            By::Agent(Kind::Fence),
            "as is one in no hold the node remembers"
        );
        assert_eq!(
            judged(&["   58     1"], Ok(vec![hold_started(41, Kind::None)])),
            By::Agent(Kind::Strict),
            "a line two listings tell otherwise is a doubt, and a doubt is strict"
        );
        assert_eq!(
            judged(&LINE_OF_58, Err("unread".to_owned())),
            By::Agent(Kind::Strict),
            "as are holds that can't be told"
        );
    }

    // Council 000041 (F3, F19): the node places only an agent's start
    // in a fence, so a hold started in one makes an agent of whatever
    // asks from below it, a session's or not.
    #[test]
    fn an_asker_no_session_claims_is_judged_no_looser_than_a_fenced_hold_above_it() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_telling_lines(logs.path(), &LINE_OF_58, &LINE_OF_58);
        let processes = Processes::Listed(root.path().into());
        let unclaimed = |holds: Result<Vec<HoldStarted>, String>| {
            fences_above(Some(58), &processes, Vec::new(), &holds)
        };
        for fence in [Kind::Strict, Kind::Fence] {
            let above = unclaimed(Ok(vec![hold_started(41, fence)]));
            assert_eq!(above, vec![Some(fence)], "a hold started in a fence");
            assert_eq!(
                judge(Some(58), &processes, &above),
                By::Agent(fence),
                "a script an agent holds starts nothing as the person"
            );
        }
        for none in [
            Ok(vec![hold_started(41, Kind::None)]),
            Ok(vec![hold_since_gone(41, Kind::Strict)]),
            Ok(vec![hold_started(99, Kind::Strict)]),
            Ok(Vec::new()),
            Err("unread".to_owned()),
        ] {
            assert_eq!(
                unclaimed(none.clone()),
                Vec::new(),
                "the person's own start is no agent's for {none:?}"
            );
        }
        let holds = Ok(vec![hold_started(41, Kind::Strict)]);
        let procs = tempfile::tempdir().expect("a /proc");
        assert_eq!(
            fences_above(
                Some(58),
                &folder(procs.path()),
                vec![Some(Kind::None)],
                &holds
            ),
            vec![Some(Kind::None)],
            "and where the kernel tells of processes, nothing is read of holds"
        );
    }

    // HBZALA a97679e2: a hold told by its holder's id alone may be a
    // later process's, so it is no leave to judge an asker looser.
    #[test]
    fn an_asker_no_session_claims_is_judged_strict_under_a_hold_told_by_its_id_alone() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let judged = |claims: &[Claim], holds: Vec<HoldStarted>| {
            judged_claimed(
                Some(58),
                &processes,
                claims,
                |_| Some(Kind::None),
                &Ok(holds),
            )
            .0
        };
        assert_eq!(
            judged(&[], vec![hold_started(41, Kind::Fence)]),
            By::Agent(Kind::Fence),
            "a hold told by its holder's start is this line's own"
        );
        assert_eq!(
            judged(&[], vec![hold_unstarted(41, Kind::Fence)]),
            By::Agent(Kind::Strict),
            "one told by an id alone may be a later process's: no fence, the strictest"
        );
        let both = vec![
            hold_started(41, Kind::Fence),
            hold_unstarted(30, Kind::Fence),
        ];
        assert_eq!(
            judged(&[], both),
            By::Agent(Kind::Strict),
            "so beside a hold told by its start too"
        );
        assert_eq!(
            judged(&[], vec![hold_unstarted(99, Kind::Fence)]),
            judged(&[], Vec::new()),
            "one off the asker's line adds nothing"
        );
        assert_eq!(
            judged(
                &[macs_claim("s-own", 58, STARTED_58)],
                vec![hold_unstarted(41, Kind::Fence)]
            ),
            By::Agent(Kind::Fence),
            "an asker a session claims is tightened to the hold's fence, as before"
        );
    }

    /// A stand-in for a Mac's tools as [`tools_telling_lines`] makes
    /// one of [`LINE_OF_58`], whose `ps`, asked for each process's
    /// id, parent and name, lists that line too, each process named
    /// `sh`, and ends badly while a file `ps.fails` stands beside it;
    /// asked for ids and parents alone, it ends badly while a file
    /// `ps.unparented` does.
    fn tools_naming_lines(logs: &Path) -> tempfile::TempDir {
        let root = tools_telling_lines(logs, &LINE_OF_58, &LINE_OF_58);
        let ps = root.path().join("bin/ps");
        let told = fs::read_to_string(&ps).expect("its `ps`");
        let named: Vec<String> = (LINE_OF_58.iter())
            .map(|line| format!("echo '{line} sh'\n"))
            .collect();
        let script = format!(
            "#!/bin/sh\nif [ \"$*\" = '-axo pid=,ppid=,comm=' ]; then\n\
             [ -e \"$0.fails\" ] && exit 1\n{}exit 0\nfi\n\
             [ \"$*\" = '-axo pid=,ppid=' ] && [ -e \"$0.unparented\" ] && exit 1\n",
            named.concat()
        );
        fs::remove_file(&ps).expect("the listing that names no process goes");
        crate::stand_in::program(&ps, &told.replacen("#!/bin/sh\n", &script, 1));
        root
    }

    // HBZALA b4291945: a `ps` starved for one listing sheds no
    // session's stricter word, and what it costs is said.
    #[test]
    fn a_line_ps_tells_nothing_of_is_judged_strict_and_says_its_listing_failed() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let holds = Ok(vec![hold_started(41, Kind::Fence)]);
        let claims = [macs_claim("s-own", 41, STARTED_58)];
        let strict = |_: &str| Some(Kind::Strict);
        let judged = || judged_claimed(Some(58), &processes, &claims, strict, &holds);
        let listed = (By::Agent(Kind::Strict), vec!["s-own".to_owned()], None);
        assert_eq!(judged(), listed, "listed, the session above it is read");
        let fails = root.path().join("bin/ps.fails");
        fs::write(&fails, "").expect("its `ps` ends badly from here");
        assert_eq!(
            claims_above(Some(58), &processes, &claims),
            Err(Lack::Untold),
            "a line it told nothing of is no word that none claims it"
        );
        assert_eq!(
            judged(),
            (By::Agent(Kind::Strict), Vec::new(), Some(Unlisted::Untold)),
            "no looser than its session's word, though its hold alone says `fence`"
        );
        let said = Unlisted::Untold.to_string();
        assert!(
            said.contains("`ps` listed nothing") && said.contains("asking again"),
            "what refuses it says the listing failed and what mends it: {said}"
        );
        fs::remove_file(&fails).expect("its `ps` lists again");
        assert_eq!(judged(), listed, "asked again, it is judged as it is");
    }

    // HBZALA 481014a4: a listing that ends well and leaves the asker
    // itself out, an empty one among them, told nothing of it.
    #[test]
    fn a_listing_that_leaves_its_asker_out_is_judged_strict_as_one_that_failed() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let claims = [macs_claim("s-own", 41, STARTED_58)];
        let loose = |_: &str| Some(Kind::None);
        assert_eq!(
            claims_above(Some(77), &processes, &claims),
            Err(Lack::Untold),
            "a listing without the asker is no word that none claims it"
        );
        assert_eq!(
            judged_claimed(Some(77), &processes, &claims, loose, &Ok(Vec::new())),
            (By::Agent(Kind::Strict), Vec::new(), Some(Unlisted::Untold)),
            "so it is judged under no fence, and why is said"
        );
        assert_eq!(processes.lineage(77), vec![77], "its line reads as it did");
        let elsewhere = tempfile::tempdir().expect("pi's logs");
        let empty = tools_telling_lines(elsewhere.path(), &LINE_OF_58, &LINE_OF_58);
        assert_eq!(
            claims_above(Some(58), &Processes::Listed(empty.path().into()), &claims),
            Err(Lack::Untold),
            "nor is a listing that ends well and lists nothing"
        );
        let said = Unlisted::Untold.to_string();
        assert!(
            said.contains("left the asker itself out") && said.contains("asking again"),
            "what refuses it says so and what mends it: {said}"
        );
    }

    // HBZALA 481014a4: a `ps` that tells nothing at the holds' own
    // listings sheds no hold's fence above an asker no session claims.
    #[test]
    fn a_ps_that_tells_nothing_of_a_holds_line_judges_an_unclaimed_asker_strict() {
        let held = [hold_started(40, Kind::Fence)];
        let line = || Ok(HashMap::from([(58, 40), (40, 1)]));
        let starts = || Ok(HashMap::from([(40, HELD_AT.to_owned())]));
        let no_line = held_as_listed(|| Err(Lack::Untold), starts, 58, &held);
        let no_start = held_as_listed(line, || Err(Lack::Untold), 58, &held);
        for untold in [no_line, no_start] {
            assert_eq!(
                Unlisted::under(&untold, &held),
                Some(Unlisted::Untold),
                "why is said: {untold:?}"
            );
            assert_eq!(
                with_held(Vec::new(), Some(untold)),
                vec![None],
                "no fence, which is judged as the strictest"
            );
        }
        let moved = held_as_listed(line, starts, 77, &held);
        assert_eq!(Unlisted::under(&moved, &held), None);
        assert_eq!(
            with_held(Vec::new(), Some(moved)),
            Vec::new(),
            "a line the listings told otherwise is left to what is read of the asker"
        );
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let holds = Ok(vec![hold_started(41, Kind::Fence)]);
        let loose = |_: &str| Some(Kind::None);
        let judged = || judged_claimed(Some(58), &processes, &[], loose, &holds);
        assert_eq!(
            judged(),
            (By::Agent(Kind::Fence), Vec::new(), None),
            "listed, it is judged by its hold's fence"
        );
        fs::write(root.path().join("bin/ps.unparented"), "").expect("that listing ends badly");
        assert_eq!(
            judged(),
            (By::Agent(Kind::Strict), Vec::new(), Some(Unlisted::Untold)),
            "starved of the hold's listing alone, it is no person and no looser"
        );
    }

    // Council 000047 (F3; HBZALA c4e4f676): the tray's reader takes
    // no listing that failed as a word that no session claims its
    // asker.
    #[test]
    fn an_asker_whose_line_was_not_listed_is_no_person_to_a_reader_of_unread_fences() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let claims = [macs_claim("s-own", 58, STARTED_58)];
        assert_eq!(
            unread_above(Some(58), &processes, &claims),
            (vec![None], None),
            "listed, one unread fence for its one claim"
        );
        assert_eq!(
            unread_above(Some(58), &processes, &[]),
            (Vec::new(), None),
            "and none where no session claims it"
        );
        let fails = root.path().join("bin/ps.fails");
        fs::write(&fails, "").expect("its `ps` ends badly from here");
        for claims in [&claims[..], &[]] {
            let (above, why) = unread_above(Some(58), &processes, claims);
            assert_eq!(
                (above.as_slice(), why),
                (&[None][..], Some(Unlisted::Untold)),
                "a line `ps` told nothing of is one unread fence, and why"
            );
            assert_eq!(
                judge(Some(58), &processes, &above),
                By::Agent(Kind::Strict),
                "so its asker is never the person"
            );
        }
        fs::remove_file(&fails).expect("its `ps` lists again");
        let full = every_place(&Tools::of_ps());
        assert_eq!(
            unread_above(Some(58), &processes, &[]),
            (vec![None], Some(Unlisted::Unasked)),
            "nor is one the node never asked `ps` of"
        );
        drop(full);
    }

    // HBZALA b4291945 (council 000045, F25): which hold made an asker
    // strict is said, with what clears it.
    #[test]
    fn a_hold_told_by_its_id_alone_is_named_where_it_makes_an_asker_strict() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let judged = |claims: &[Claim], holds: Vec<HoldStarted>| {
            let loose = |_: &str| Some(Kind::None);
            judged_claimed(Some(58), &processes, claims, loose, &Ok(holds))
        };
        let by_id = |holder: i32| Unlisted::HeldById {
            hold: format!("h-unstarted-{holder}"),
            holder,
        };
        let both = vec![
            hold_unstarted(30, Kind::Fence),
            hold_unstarted(41, Kind::Fence),
        ];
        assert_eq!(
            judged(&[], both),
            (By::Agent(Kind::Strict), Vec::new(), Some(by_id(41))),
            "the nearest such hold on its line"
        );
        let started = judged(&[], vec![hold_started(41, Kind::Fence)]);
        assert_eq!(
            started.2, None,
            "a hold told by its start made it no stricter"
        );
        let off = || Ok(vec![hold_unstarted(99, Kind::Fence)]);
        assert_eq!(
            fences_above(Some(58), &processes, Vec::new(), &off()),
            Vec::new(),
            "one off its line adds no fence"
        );
        assert_eq!(
            judged(&[], vec![hold_unstarted(99, Kind::Fence)]).2,
            None,
            "and is named for nothing"
        );
        let own = [macs_claim("s-own", 58, STARTED_58)];
        assert_eq!(
            judged(&own, vec![hold_unstarted(41, Kind::Fence)]),
            (By::Agent(Kind::Fence), vec!["s-own".to_owned()], None),
            "a claimed asker is told by its session, tightened to the hold's fence"
        );
        let said = by_id(41).to_string();
        assert!(
            said.contains("hold \"h-unstarted-41\"")
                && said.contains("process id 41")
                && said.contains("forgotten at this node's next start of a hold"),
            "which hold, by which id, and what clears it: {said}"
        );
    }

    // Council 000046 (F2, F15): a full count of `ps` is said for
    // what it is, and is no count of `lsof`.
    #[test]
    fn a_full_count_of_ps_is_said_where_it_makes_an_asker_strict_and_leaves_lsof_asked() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_naming_lines(logs.path());
        let processes = Processes::Listed(root.path().into());
        let judged = || judged_claimed(Some(58), &processes, &[], |_| None, &Ok(Vec::new()));
        assert_eq!(
            judged().2,
            None,
            "asked, nothing the node lacked made it strict"
        );
        let full = every_place(&Tools::of_ps());
        assert_eq!(
            judged(),
            (By::Agent(Kind::Strict), Vec::new(), Some(Unlisted::Unasked)),
            "never asked, which is the node's own lack"
        );
        let said = Unlisted::Unasked.to_string();
        assert!(
            said.contains("asked no `ps`") && said.contains("asking again once those end"),
            "what refuses it says the count was full and what mends it: {said}"
        );
        let logs = fs::canonicalize(logs.path()).expect("pi's logs");
        assert!(
            lists_log(root.path(), 58, &logs, "s-own"),
            "its `lsof` is counted apart, so it is asked still"
        );
        drop(full);
        assert_eq!(judged().2, None, "asked again");
    }

    // Council 000041 (F7, F28): a node that remembers no hold has no
    // line to read, so a doubt in a listing makes no asker strict.
    #[test]
    fn a_mac_that_remembers_no_hold_lists_nothing_to_judge_an_asker() {
        let logs = tempfile::tempdir().expect("pi's logs");
        let root = tools_telling_lines(logs.path(), &["   58    41"], &[]);
        let processes = Processes::Listed(root.path().into());
        let said = vec![Some(Kind::None)];
        assert_eq!(
            fences_above(Some(58), &processes, said.clone(), &Ok(Vec::new())),
            said,
            "a line that would be a doubt adds nothing where no hold could be on it"
        );
        assert!(
            !root.path().join("bin/ps.asked").exists(),
            "and `ps` wasn't asked for it"
        );
        assert_eq!(
            fences_above(
                Some(58),
                &processes,
                said.clone(),
                &Ok(vec![hold_started(41, Kind::None)])
            ),
            vec![Some(Kind::None), None],
            "where one is remembered the doubt stands"
        );
    }

    /// The fence `s-own` shows it runs in, as pi 58 owns it alone or, with
    /// `host`, for the host keyed so.
    fn shown(
        (procs, logs, hosts): &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir),
        host: Option<&str>,
    ) -> Result<Kind, String> {
        shown_fence(
            &[claim("s-own", 58, Some(500), host)],
            &folder(procs.path()),
            hosts.path(),
            logs.path(),
            "s-own",
        )
    }

    #[test]
    fn a_session_shows_the_fence_its_pi_was_started_in() {
        for (environ, kind) in [
            ("HOME=/home/jsama\0PI_SANDBOX=strict\0", Kind::Strict),
            ("PI_SANDBOX=fence\0PATH=/bin\0", Kind::Fence),
            ("PI_SANDBOX=off\0", Kind::None),
            ("HOME=/home/jsama\0", Kind::None),
        ] {
            assert_eq!(
                shown(&fenced_pi(environ, &[]), None),
                Ok(kind),
                "as its environment began: {environ:?}"
            );
        }
    }

    #[test]
    fn an_asker_shows_unfenced_only_where_nothing_above_or_on_it_shows_a_fence() {
        let shows = |running: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir)| {
            shows_unfenced(
                Some(70),
                &folder(running.0.path()),
                &[claim("s-own", 58, Some(500), None)],
                running.2.path(),
                running.1.path(),
            )
        };
        let loose = fenced_pi("HOME=/home/jsama\0", &[(70, "mycelium", 58)]);
        assert!(
            shows(&loose),
            "an unfenced pi's command, nothing of a fence on it"
        );
        let fenced = fenced_pi("PI_SANDBOX=fence\0", &[(70, "mycelium", 58)]);
        assert!(!shows(&fenced), "a fenced pi's command");
        let barred = fenced_pi("HOME=/home/jsama\0", &[(70, "mycelium", 58)]);
        let status = barred.0.path().join("70").join("status");
        let mut text = fs::read_to_string(&status).expect("its status");
        text.push_str("NoNewPrivs:\t1\n");
        fs::write(&status, text).expect("it gains less");
        assert!(
            !shows(&barred),
            "a command that gains less, as a fence sets, under an unfenced pi"
        );
        assert!(
            !shows_unfenced(
                Some(70),
                &folder(loose.0.path()),
                &[],
                loose.2.path(),
                loose.1.path()
            ),
            "one no session claims"
        );
        assert!(
            !shows_unfenced(
                None,
                &folder(loose.0.path()),
                &[claim("s-own", 58, Some(500), None)],
                loose.2.path(),
                loose.1.path()
            ),
            "one the kernel names no process at"
        );
        assert!(
            !shows_unfenced(
                Some(70),
                &Processes::Listed("/".into()),
                &[claim("s-own", 58, Some(500), None)],
                loose.2.path(),
                loose.1.path()
            ),
            "where processes can't be read, as on a Mac"
        );
    }

    #[test]
    fn only_hosts_in_the_harnesss_own_state_are_taken() {
        let home = tempfile::tempdir().expect("a home");
        let harness = home.path().join(".local/state/pi/agentic-harness.pi");
        fs::create_dir_all(harness.join("hosts")).expect("its hosts");
        fs::create_dir_all(home.path().join("elsewhere")).expect("another folder");
        assert!(hosts_are_the_harnesses(&harness.join("hosts"), home.path()));
        assert!(
            !hosts_are_the_harnesses(&home.path().join("elsewhere"), home.path()),
            "a folder outside it"
        );
        std::os::unix::fs::symlink(home.path().join("elsewhere"), harness.join("out"))
            .expect("a link out");
        assert!(
            !hosts_are_the_harnesses(&harness.join("out"), home.path()),
            "one inside by name that resolves outside"
        );
        assert!(
            !hosts_are_the_harnesses(&home.path().join("missing"), home.path()),
            "one that isn't there"
        );
    }

    #[test]
    fn a_bubblewrap_below_a_lone_pi_shows_it_fenced() {
        let running = fenced_pi(
            "HOME=/home/jsama\0",
            &[(70, "bash", 58), (71, "bwrap", 70), (72, "cargo", 71)],
        );
        assert_eq!(
            shown(&running, None),
            Ok(Kind::Fence),
            "a command fenced below it, through the shell that runs it"
        );
        let spawned = fenced_pi(
            "HOME=/home/jsama\0",
            &[(69, "pi-spawner", 58), (70, "bash", 69), (71, "bwrap", 70)],
        );
        assert_eq!(
            shown(&spawned, None),
            Ok(Kind::Fence),
            "or through the host's spawner and its shell"
        );
        let strict = fenced_pi("PI_SANDBOX=strict\0", &[(71, "bwrap", 58)]);
        assert_eq!(
            shown(&strict, None),
            Ok(Kind::Strict),
            "never looser than it began"
        );
        let beside = fenced_pi("HOME=/home/jsama\0", &[(71, "bwrap", 1)]);
        assert_eq!(
            shown(&beside, None),
            Ok(Kind::None),
            "a bubblewrap of another's says nothing of it"
        );
    }

    /// A stand-in for `/proc` where pi 58, started at 500 ticks in an
    /// environment naming no fence, runs below `parent` among `others`,
    /// each `(pid, name, parent)`, with pi's logs, where it holds
    /// `s-own`'s open, and no hosts' records.
    fn pi_below(
        parent: i32,
        others: &[(i32, &str, i32)],
    ) -> (tempfile::TempDir, tempfile::TempDir, tempfile::TempDir) {
        const SCOPE: &str = "agents.slice/mycelium-pi-f3d9.scope";
        let mut processes = vec![(58, "pi", parent, SCOPE)];
        processes.extend(
            others
                .iter()
                .map(|(pid, name, parent)| (*pid, *name, *parent, SCOPE)),
        );
        let procs = procs(&processes);
        started(procs.path(), 58, "pi", 500);
        fs::write(
            procs.path().join("58").join("environ"),
            "HOME=/home/jsama\0",
        )
        .expect("its environment is written");
        let logs = tempfile::tempdir().expect("pi's logs");
        holds_log(procs.path(), 58, logs.path(), "s-own");
        (procs, logs, tempfile::tempdir().expect("no hosts"))
    }

    /// Writes in `procs` that `process`, by its id or as `self`, sees the
    /// mounts `mounts` names.
    fn sees_mounts(procs: &Path, process: &str, mounts: &str) {
        let ns = procs.join(process).join("ns");
        fs::create_dir_all(&ns).expect("its folder is made");
        std::os::unix::fs::symlink(mounts, ns.join("mnt")).expect("its mounts are told");
    }

    #[test]
    fn a_pi_started_inside_a_fence_shows_it_whatever_its_environment_names() {
        // The harness fences each command of a pi, not the pi, so a pi
        // that is itself fenced was started by something a fence held:
        // its environment may name none, and nothing need run below it.
        let wrapped = pi_below(41, &[(40, "pi-host", 1), (41, "bwrap", 40)]);
        assert_eq!(
            shown(&wrapped, None),
            Ok(Kind::Strict),
            "a bubblewrap above it that no session explains reads it the strictest"
        );
        let barred = pi_below(1, &[]);
        let status = barred.0.path().join("58").join("status");
        let mut text = fs::read_to_string(&status).expect("its status");
        text.push_str("NoNewPrivs:\t1\n");
        fs::write(&status, text).expect("it gains less");
        assert_eq!(
            shown(&barred, None),
            Ok(Kind::Strict),
            "as does being barred from gaining privileges where the node isn't"
        );
        let apart = pi_below(1, &[]);
        sees_mounts(apart.0.path(), "self", "mnt:[4026531832]");
        sees_mounts(apart.0.path(), "58", "mnt:[4026532901]");
        assert_eq!(
            shown(&apart, None),
            Ok(Kind::Strict),
            "and seeing other mounts than the node does, as a room's lane sees its own"
        );
        let beside = pi_below(1, &[]);
        sees_mounts(beside.0.path(), "self", "mnt:[4026531832]");
        sees_mounts(beside.0.path(), "58", "mnt:[4026531832]");
        assert_eq!(
            shown(&beside, None),
            Ok(Kind::None),
            "one that sees the node's own mounts shows none"
        );
        let orphan = pi_below(41, &[]);
        assert!(
            shown(&orphan, None).is_err(),
            "and one whose forebear can't be read can't be told, never told looser"
        );
    }

    #[test]
    fn a_pi_below_anothers_fence_is_held_to_the_fence_above_it() {
        // Pi 40 owns `s-above`, and a command of its, fenced or not,
        // started pi 58.
        let below = |environ: &str, between: &[(i32, &str, i32)]| {
            let mut others = vec![(40, "pi", 1)];
            others.extend_from_slice(between);
            let running = pi_below(between.last().map_or(40, |last| last.0), &others);
            started(running.0.path(), 40, "pi", 400);
            fs::write(running.0.path().join("40").join("environ"), environ)
                .expect("its environment is written");
            holds_log(running.0.path(), 40, running.1.path(), "s-above");
            running
        };
        let both = |running: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir)| {
            shown_fences(
                &[
                    claim("s-own", 58, Some(500), None),
                    claim("s-above", 40, Some(400), None),
                ],
                &folder(running.0.path()),
                running.2.path(),
                running.1.path(),
                &Began::default(),
            )
        };
        let told = |above: Kind, own: Kind| {
            BTreeMap::from([("s-above".to_owned(), above), ("s-own".to_owned(), own)])
        };
        let fenced = [(42, "bash", 40), (43, "bwrap", 42)];
        assert_eq!(
            both(&below("PI_SANDBOX=fence\0", &fenced)),
            told(Kind::Fence, Kind::Fence),
            "a pi a fenced session's command started runs in that session's fence"
        );
        assert_eq!(
            both(&below("PI_SANDBOX=strict\0", &fenced)),
            told(Kind::Strict, Kind::Strict),
            "the strict one's as strictly"
        );
        assert_eq!(
            both(&below("HOME=/home/jsama\0", &fenced)),
            told(Kind::Fence, Kind::Fence),
            "a bubblewrap between them reads both fenced, whatever each began in"
        );
        assert_eq!(
            both(&below("PI_SANDBOX=strict\0", &[(42, "bash", 40)])),
            told(Kind::Strict, Kind::Strict),
            "and with none between, a pi is still held to the fence of the one above"
        );
        assert_eq!(
            both(&below("HOME=/home/jsama\0", &[(42, "bash", 40)])),
            told(Kind::None, Kind::None),
            "an unfenced pi's unfenced command starts one that shows none"
        );
    }

    /// Writes in `procs` that `process`, by its id or as `self`, may
    /// gain no privileges, whatever else its status told.
    fn is_barred(procs: &Path, process: &str) {
        let folder = procs.join(process);
        fs::create_dir_all(&folder).expect("its folder is made");
        let mut status = fs::read_to_string(folder.join("status")).unwrap_or_default();
        status.push_str("NoNewPrivs:\t1\n");
        fs::write(folder.join("status"), status).expect("it gains less");
    }

    /// What the look kept for good tells of `s-own` and of `s-above`,
    /// which pi 40, started at 400 ticks in `environ`, owns above pi 58
    /// in `running`.
    fn kept_below_40(
        running: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir),
        environ: &str,
    ) -> (Option<Kind>, Option<Kind>) {
        started(running.0.path(), 40, "pi", 400);
        fs::write(running.0.path().join("40").join("environ"), environ)
            .expect("its environment is written");
        holds_log(running.0.path(), 40, running.1.path(), "s-above");
        let kept = shown_fences(
            &[
                claim("s-own", 58, Some(500), None),
                claim("s-above", 40, Some(400), None),
            ],
            &folder(running.0.path()),
            running.2.path(),
            running.1.path(),
            &Began::default(),
        );
        (kept.get("s-above").copied(), kept.get("s-own").copied())
    }

    #[test]
    fn a_mark_that_cant_be_read_leaves_the_fence_untold_and_nothing_of_it_kept() {
        // What this look tells is kept for good, so a pi whose mounts
        // can't be read for a moment, as one ending can't be, must not
        // be read the strictest: it is left untold until they can.
        const NODES: &str = "mnt:[4026531832]";
        let ending = pi_below(1, &[]);
        sees_mounts(ending.0.path(), "self", NODES);
        assert!(
            shown(&ending, None).is_err(),
            "a pi whose mounts can't be read where the node's can is untold"
        );
        let kept = shown_fences(
            &[claim("s-own", 58, Some(500), None)],
            &folder(ending.0.path()),
            ending.2.path(),
            ending.1.path(),
            &Began::default(),
        );
        assert_eq!(kept.get("s-own"), None, "so nothing of it is kept");
        // The same of a session above it: what can't be read of that
        // one's process leaves both untold.
        let below = pi_below(42, &[(40, "pi", 1), (42, "bash", 40)]);
        sees_mounts(below.0.path(), "self", NODES);
        sees_mounts(below.0.path(), "58", NODES);
        assert_eq!(
            kept_below_40(&below, "HOME=/home/jsama\0"),
            (None, None),
            "a session above whose mounts can't be read leaves the one below untold"
        );
        sees_mounts(below.0.path(), "40", NODES);
        assert_eq!(
            kept_below_40(&below, "HOME=/home/jsama\0"),
            (Some(Kind::None), Some(Kind::None)),
            "and both are told once they can"
        );
        // A node that is itself barred from gaining privileges tells
        // nothing by a pi that is barred as it is.
        let alike = pi_below(1, &[]);
        is_barred(alike.0.path(), "self");
        is_barred(alike.0.path(), "58");
        assert_eq!(
            shown(&alike, None),
            Ok(Kind::None),
            "a pi barred as the node is shows none"
        );
    }

    #[test]
    fn a_mark_no_bubblewrap_explains_is_the_strictest_whatever_session_stands_above() {
        // A session's fence puts a bubblewrap above what it starts. A pi
        // marked with none above it was fenced by something else, which
        // no session's fence speaks for.
        let between = [(40, "pi", 1), (42, "bash", 40)];
        let barred = pi_below(42, &between);
        is_barred(barred.0.path(), "58");
        assert_eq!(
            kept_below_40(&barred, "HOME=/home/jsama\0"),
            (Some(Kind::None), Some(Kind::Strict)),
            "barred below an unfenced session, with no bubblewrap between"
        );
        let barred = pi_below(42, &between);
        is_barred(barred.0.path(), "58");
        assert_eq!(
            kept_below_40(&barred, "PI_SANDBOX=fence\0"),
            (Some(Kind::Fence), Some(Kind::Strict)),
            "and below a fenced one, whose fence would have shown its bubblewrap"
        );
        let apart = pi_below(42, &between);
        sees_mounts(apart.0.path(), "self", "mnt:[4026531832]");
        sees_mounts(apart.0.path(), "40", "mnt:[4026531832]");
        sees_mounts(apart.0.path(), "58", "mnt:[4026532901]");
        assert_eq!(
            kept_below_40(&apart, "HOME=/home/jsama\0"),
            (Some(Kind::None), Some(Kind::Strict)),
            "as is one that sees other mounts than the node and the session above"
        );
    }

    #[test]
    fn a_line_is_read_no_further_than_its_bound_and_a_fenced_pi_cant_hide_past_it() {
        // Pi 58 below `shells` shells, each the next one's child.
        let deep = |shells: i32| {
            let chain: Vec<(i32, &str, i32)> = (0..shells)
                .map(|at| (100 + at, "bash", if at == 0 { 1 } else { 99 + at }))
                .collect();
            pi_below(99 + shells, &chain)
        };
        let most = i32::try_from(FOREBEARS).expect("a small bound");
        assert!(
            shown(&deep(most + 1), None).is_err(),
            "a line deeper than the bound can't be told"
        );
        assert_eq!(
            shown(&deep(most), None),
            Ok(Kind::None),
            "one as deep as the bound is read whole"
        );
        // A fenced pi may start as many shells above its next pi as it
        // likes, so one that shows a mark of its own isn't left untold
        // for it: untold is kept as nothing, and it would stay so.
        let hidden = deep(most + 1);
        is_barred(hidden.0.path(), "58");
        assert_eq!(
            shown(&hidden, None),
            Ok(Kind::Strict),
            "a marked pi whose line runs too deep is the strictest"
        );
        // A status that names itself its parent ends the read at the
        // bound too, never holding the look up.
        let looped = pi_below(58, &[]);
        assert!(
            shown(&looped, None).is_err(),
            "a line that never ends is read no further than the bound"
        );
        // What a pi names for itself needs no line to be the strictest.
        let strict = pi_below(41, &[]);
        fs::write(
            strict.0.path().join("58").join("environ"),
            "PI_SANDBOX=strict\0",
        )
        .expect("its environment is written");
        assert_eq!(
            shown(&strict, None),
            Ok(Kind::Strict),
            "a pi that began strict is so whatever of its line can be read"
        );
    }

    #[test]
    fn a_session_the_line_raises_is_said_once_with_what_raised_it() {
        // What the look kept for good raises is never lowered, and the
        // processes that raised it are soon gone, so the log says which
        // session, whose process and what stood on or above it, once.
        let barred = pi_below(1, &[]);
        is_barred(barred.0.path(), "58");
        let began = Began::default();
        let kept = || {
            shown_fences(
                &[claim("s-own", 58, Some(500), None)],
                &folder(barred.0.path()),
                barred.2.path(),
                barred.1.path(),
                &began,
            )
        };
        let said = || {
            crate::lines::said()
                .into_iter()
                .filter(|line| line.contains("s-own"))
                .collect::<Vec<_>>()
        };
        assert_eq!(kept().get("s-own"), Some(&Kind::Strict), "raised");
        let lines = said();
        assert_eq!(lines.len(), 1, "which is said: {lines:?}");
        assert!(
            ["process 58", "strictly fenced", "unfenced", "barred"]
                .iter()
                .all(|words| lines[0].contains(words)),
            "with its process, both fences and the mark: {lines:?}"
        );
        assert_eq!(kept().get("s-own"), Some(&Kind::Strict), "raised still");
        assert_eq!(said().len(), 1, "and said no more");
        assert_eq!(shown(&barred, None), Ok(Kind::Strict), "a carry's look");
        assert_eq!(said().len(), 1, "says nothing of it, as its refusal does");
        // One the line leaves as its own process shows it says nothing.
        let plain = pi_below(1, &[]);
        let unraised = shown_fences(
            &[claim("s-own", 58, Some(500), None)],
            &folder(plain.0.path()),
            plain.2.path(),
            plain.1.path(),
            &Began::default(),
        );
        assert_eq!(unraised.get("s-own"), Some(&Kind::None), "unraised");
        assert_eq!(said().len(), 1, "so nothing is said of it");
    }

    #[test]
    fn a_raised_session_cant_have_its_line_said_at_its_own_pace() {
        // A session writes its own presence, so it decides which looks
        // its claim is in and what its session is called. Neither may
        // set how fast the node's log grows.
        let barred = pi_below(1, &[]);
        is_barred(barred.0.path(), "58");
        let began = Began::default();
        let looks = |claims: &[Claim]| {
            shown_fences(
                claims,
                &folder(barred.0.path()),
                barred.2.path(),
                barred.1.path(),
                &began,
            )
        };
        let said = || {
            crate::lines::said()
                .into_iter()
                .filter(|line| line.contains("process 58"))
                .collect::<Vec<_>>()
        };
        let own = [claim("s-own", 58, Some(500), None)];
        assert_eq!(looks(&own).get("s-own"), Some(&Kind::Strict), "raised");
        let lines = said();
        assert_eq!(lines.len(), 1, "which is said: {lines:?}");
        assert!(
            lines[0].contains("s-own is read as strictly fenced")
                && lines[0].contains("shows it unfenced"),
            "with which fence is told and which is shown: {lines:?}"
        );
        assert!(looks(&[]).is_empty(), "a look its claim is left out of");
        assert_eq!(looks(&own).get("s-own"), Some(&Kind::Strict), "and back");
        assert_eq!(said().len(), 1, "says it no second time");
        // One process that names its session anew at each look.
        for look in 0..40 {
            let session = format!("s-{look}");
            holds_log(barred.0.path(), 58, barred.1.path(), &session);
            let renamed = [claim(&session, 58, Some(500), None)];
            assert_eq!(looks(&renamed).get(&session), Some(&Kind::Strict));
        }
        let lines = said().len();
        assert!(
            (2..=17).contains(&lines),
            "forty sessions raised in a minute say no more than sixteen lines: {lines}"
        );
    }

    #[test]
    fn a_session_raised_again_higher_is_said_again_with_what_raised_it() {
        // The line names the fence kept, so it can't go on naming a
        // looser one than a later look raised the session to.
        let wrapped = pi_below(41, &[(40, "pi", 1), (41, "bwrap", 40)]);
        started(wrapped.0.path(), 40, "pi", 400);
        fs::write(
            wrapped.0.path().join("40").join("environ"),
            "HOME=/home/jsama\0",
        )
        .expect("its environment is written");
        holds_log(wrapped.0.path(), 40, wrapped.1.path(), "s-above");
        let began = Began::default();
        let looks = |claims: &[Claim]| {
            shown_fences(
                claims,
                &folder(wrapped.0.path()),
                wrapped.2.path(),
                wrapped.1.path(),
                &began,
            )
        };
        let said = || {
            crate::lines::said()
                .into_iter()
                .filter(|line| line.contains("s-own is read"))
                .collect::<Vec<_>>()
        };
        let own = claim("s-own", 58, Some(500), None);
        let above = claim("s-above", 40, Some(400), None);
        let both = looks(&[own.clone(), above]);
        assert_eq!(both.get("s-own"), Some(&Kind::Fence), "below a session");
        let lines = said();
        assert_eq!(lines.len(), 1, "which is said: {lines:?}");
        assert!(
            lines[0].contains("read as fenced") && lines[0].contains("below a session"),
            "as a bubblewrap below a session: {lines:?}"
        );
        let alone = looks(std::slice::from_ref(&own));
        assert_eq!(alone.get("s-own"), Some(&Kind::Strict), "with none above");
        let lines = said();
        assert_eq!(lines.len(), 2, "the higher fence is said too: {lines:?}");
        assert!(
            lines[1].contains("read as strictly fenced")
                && lines[1].contains("no session explains"),
            "as a bubblewrap no session explains: {lines:?}"
        );
        assert_eq!(looks(&[own]).get("s-own"), Some(&Kind::Strict), "again");
        assert_eq!(said().len(), 2, "and no third time");
    }

    /// What is told of `s-below`, which pi 80 owns below the host
    /// `work-background` that pi 58 runs, with the processes `between`
    /// them, each `(pid, name, parent)` from the host down, where the
    /// host's record names `sessions`, each with its fence: first by the
    /// look kept for good, then by a carry's own.
    fn below_a_host(
        sessions: &[(&str, Option<&str>)],
        between: &[(i32, &str, i32)],
    ) -> (Option<Kind>, Result<Kind, String>) {
        let mut below = between.to_vec();
        below.push((80, "pi", between.last().map_or(58, |last| last.0)));
        let (procs, logs, hosts) = fenced_pi("", &below);
        started(procs.path(), 80, "pi", 800);
        fs::write(
            procs.path().join("80").join("environ"),
            "HOME=/home/jsama\0",
        )
        .expect("its environment is written");
        holds_log(procs.path(), 80, logs.path(), "s-below");
        let hosts = fs::canonicalize(hosts.path()).expect("its real path");
        hosts_in_58(&hosts, sessions);
        let mut claims = vec![claim("s-below", 80, Some(800), None)];
        for (session, _) in sessions {
            if *session != "s-own" {
                holds_log(procs.path(), 58, logs.path(), session);
            }
            claims.push(claim(session, 58, Some(500), Some("work-background")));
        }
        let processes = folder(procs.path());
        let kept = shown_fences(&claims, &processes, &hosts, logs.path(), &Began::default());
        (
            kept.get("s-below").copied(),
            shown_fence(&claims, &processes, &hosts, logs.path(), "s-below"),
        )
    }

    #[test]
    fn a_pi_below_a_host_is_kept_no_stricter_than_a_session_that_could_have_started_it() {
        // A host holds many sessions, and any of them could have
        // started the pi below it. What is kept lasts for good, so it is
        // the loosest that could have; a carry's own look, which nothing
        // keeps, takes the strictest.
        let shell = [(70, "bash", 58)];
        let fenced = [(70, "bash", 58), (71, "bwrap", 70)];
        let mixed = [("s-own", Some("none")), ("s-other", Some("strict"))];
        assert_eq!(
            below_a_host(&mixed, &shell),
            (Some(Kind::None), Ok(Kind::Strict)),
            "with no bubblewrap between, the unfenced session's command started it"
        );
        assert_eq!(
            below_a_host(&mixed, &fenced),
            (Some(Kind::Strict), Ok(Kind::Strict)),
            "with one between, only a fenced session's could have"
        );
        let three = [
            ("s-own", Some("none")),
            ("s-other", Some("fence")),
            ("s-third", Some("strict")),
        ];
        assert_eq!(
            below_a_host(&three, &fenced),
            (Some(Kind::Fence), Ok(Kind::Strict)),
            "the loosest of the fenced ones is kept, the strictest carried"
        );
        let open = [("s-own", Some("none")), ("s-other", Some("none"))];
        assert_eq!(
            below_a_host(&open, &fenced),
            (Some(Kind::Fence), Ok(Kind::Fence)),
            "a bubblewrap below sessions that show none is the agent fence at least"
        );
        let untold = [("s-own", None), ("s-other", Some("strict"))];
        let (kept, carried) = below_a_host(&untold, &shell);
        assert_eq!(kept, None, "a session above whose fence can't be told");
        assert!(carried.is_err(), "leaves the one below untold");
    }

    /// Writes, for each process in `procs`, the children its kernel tells
    /// under its one thread, from each one's parent, and marks `procs` as
    /// a kernel that tells them, as Linux's does.
    fn tells_children(procs: &Path) {
        let mut children: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
        for entry in fs::read_dir(procs)
            .expect("the processes are read")
            .flatten()
        {
            let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
                continue;
            };
            let Ok(status) = fs::read_to_string(entry.path().join("status")) else {
                continue;
            };
            if let Some((_, parent)) = named(&status) {
                children.entry(parent).or_default().push(pid);
            }
        }
        let me = i32::try_from(std::process::id()).expect("an id");
        children.entry(me).or_default();
        for (parent, pids) in children {
            let told = pids
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            let thread = procs
                .join(parent.to_string())
                .join("task")
                .join(parent.to_string());
            fs::create_dir_all(&thread).expect("its thread's folder is made");
            fs::write(thread.join("children"), told).expect("its children are written");
        }
    }

    #[test]
    fn a_bubblewrap_is_found_below_a_pi_by_the_kernels_word_on_children_as_by_a_look_at_all() {
        for (below, fenced) in [
            (vec![(70, "bash", 58), (71, "bwrap", 70)], true),
            (
                vec![(69, "pi-spawner", 58), (70, "bash", 69), (71, "bwrap", 70)],
                true,
            ),
            (
                vec![(70, "bash", 58), (71, "node", 70), (72, "bwrap", 71)],
                false,
            ),
            (vec![(71, "bwrap", 1)], false),
        ] {
            let (procs, _logs, _hosts) = fenced_pi("HOME=/home/jsama\0", &below);
            let listed = Tree::of(procs.path());
            assert!(
                matches!(listed, Tree::Listed(_)),
                "no kernel's word, so every one"
            );
            assert_eq!(
                listed.fences_below(58),
                Ok(fenced),
                "{below:?}, looked through"
            );
            tells_children(procs.path());
            let asked = Tree::of(procs.path());
            assert!(
                matches!(asked, Tree::Asked(_)),
                "the kernel's word, where it gives it"
            );
            assert_eq!(asked.fences_below(58), Ok(fenced), "{below:?}, asked");
        }
        // An id told as a child that another's process has taken since.
        let (procs, _logs, _hosts) =
            fenced_pi("HOME=/home/jsama\0", &[(70, "bash", 58), (71, "bwrap", 1)]);
        tells_children(procs.path());
        let thread = procs.path().join("70/task/70");
        fs::create_dir_all(&thread).expect("its thread's folder is made");
        fs::write(thread.join("children"), "71 ").expect("told");
        assert_eq!(
            Tree::of(procs.path()).fences_below(58),
            Ok(false),
            "a child whose parent is now another's is that one's"
        );
        // A child started by a thread of pi's other than its first.
        let (procs, _logs, _hosts) =
            fenced_pi("HOME=/home/jsama\0", &[(70, "bash", 58), (71, "bwrap", 70)]);
        tells_children(procs.path());
        fs::write(procs.path().join("58/task/58/children"), "").expect("untold");
        let thread = procs.path().join("58/task/59");
        fs::create_dir_all(&thread).expect("its thread's folder is made");
        fs::write(thread.join("children"), "70 ").expect("told");
        assert_eq!(
            Tree::of(procs.path()).fences_below(58),
            Ok(true),
            "a child any thread started is the process's"
        );
    }

    #[test]
    fn a_look_asking_the_kernel_reads_only_what_it_tells_and_within_one_bound() {
        // A process that says pi is its parent, but that the kernel tells
        // as no child of pi's, isn't read: the look reads below each pi,
        // never every process's status.
        let (procs, _logs, _hosts) = fenced_pi("HOME=/home/jsama\0", &[(71, "bwrap", 58)]);
        assert_eq!(
            Tree::of(procs.path()).fences_below(58),
            Ok(true),
            "looked through"
        );
        tells_children(procs.path());
        fs::write(procs.path().join("58/task/58/children"), "").expect("untold");
        assert_eq!(
            Tree::of(procs.path()).fences_below(58),
            Ok(false),
            "asked, it reads only the children the kernel tells"
        );
        // A children file longer than one read is read to its end.
        let padding = "900000 ".repeat(10_000);
        assert!(padding.len() > CHILDREN_READ, "past one read");
        fs::write(
            procs.path().join("58/task/58/children"),
            format!("{padding}71 "),
        )
        .expect("told");
        assert_eq!(
            Tree::of(procs.path()).fences_below(58),
            Ok(true),
            "a child told past the first read"
        );
        // Each thread's file and each child's status is taken from one
        // bound, which a look shares through every parent it reads.
        let (procs, _logs, _hosts) =
            fenced_pi("HOME=/home/jsama\0", &[(70, "bash", 58), (71, "bwrap", 70)]);
        tells_children(procs.path());
        let asked = Tree::of(procs.path());
        let mut left = 2;
        assert_eq!(
            asked.children_of(58, &mut left, &mut None),
            vec![(70, "bash".to_owned())],
            "one thread's file and one status"
        );
        assert_eq!(left, 0, "both taken");
        assert!(
            asked.children_of(70, &mut left, &mut None).is_empty(),
            "a bound spent below one parent is spent below the next"
        );
        let mut left = 1;
        assert!(
            asked.children_of(58, &mut left, &mut None).is_empty(),
            "no status read once the threads spend it"
        );
        let (procs, _logs, _hosts) = fenced_pi(
            "HOME=/home/jsama\0",
            &[(70, "bash", 58), (71, "bash", 58), (72, "bwrap", 71)],
        );
        let listed = Tree::of(procs.path());
        let mut left = 1;
        assert_eq!(
            listed.children_of(58, &mut left, &mut None).len(),
            1,
            "looked through, each child named is taken from it too"
        );
    }

    // KP0L6A (9b001c49), row 29: the kernel can leave a living thread
    // out of one listing of a process's threads while an older thread
    // of it ends, 31 times in 286,143 listings made so, and a look
    // that listed them once and met that missed what the thread
    // started.
    #[test]
    fn a_processs_threads_are_listed_until_two_listings_running_agree() {
        let lists = |listings: Vec<Option<Vec<i32>>>| {
            let (mut asked, mut listings) = (0, listings.into_iter());
            let agreed = listings_agreed(|| {
                asked += 1;
                listings.next().flatten()
            });
            (agreed, asked)
        };
        let all = |listed: &[i32]| Some(listed.to_vec());
        assert_eq!(
            lists(vec![
                all(&[58, 60]),
                all(&[58, 59, 60]),
                all(&[60, 59, 58]),
                all(&[1])
            ]),
            (vec![58, 59, 60], 3),
            "one left out of a listing is in the next, and the third agrees"
        );
        assert_eq!(
            lists(vec![all(&[58]), all(&[58]), all(&[1])]),
            (vec![58], 2),
            "a process whose threads stay is listed twice"
        );
        assert_eq!(
            lists(vec![all(&[1]), all(&[2]), all(&[3]), all(&[4]), all(&[5])]),
            (vec![1, 2, 3, 4], 4),
            "none agreeing, four are made and each thread any named is taken"
        );
        assert_eq!(
            lists(vec![all(&[58, 59]), all(&[58]), all(&[58, 59]), all(&[7])]),
            (vec![7, 58, 59], 4),
            "one agreeing with an earlier listing, not the one before it, is no agreement"
        );
        assert_eq!(
            lists(vec![None, all(&[1])]),
            (Vec::new(), 1),
            "one whose threads can't be listed names none"
        );
        assert_eq!(
            lists(vec![all(&[58]), None, None, None, all(&[9])]),
            (vec![58], 4),
            "one that can't be listed again names what its first listing did"
        );
        assert_eq!(
            lists(vec![all(&[58]), None, all(&[58]), all(&[9])]),
            (vec![58], 3),
            "a listing that couldn't be made once is made again"
        );
    }

    /// A pi, 58, whose second thread, 59, started the shell the fence's
    /// bubblewrap runs under.
    fn a_pi_of_two_threads() -> tempfile::TempDir {
        let (procs, _logs, _hosts) =
            fenced_pi("HOME=/home/jsama\0", &[(70, "bash", 58), (71, "bwrap", 70)]);
        tells_children(procs.path());
        let task = procs.path().join("58").join("task");
        fs::write(task.join("58").join("children"), "").expect("its first thread's");
        fs::create_dir(task.join("59")).expect("a second thread");
        fs::write(task.join("59").join("children"), "70 ").expect("told under it");
        procs
    }

    /// A listing of a process's threads that leaves thread 59 out the
    /// first time it is asked, as the kernel may, and names then an
    /// older thread, 57, gone by the time it is read, as the one whose
    /// ending upset the listing is; it counts in `asked` how many times
    /// it was asked.
    fn left_out_once(
        asked: &Rc<Cell<usize>>,
    ) -> impl FnMut(&Path, usize) -> Option<Vec<PathBuf>> + use<> {
        let asked = Rc::clone(asked);
        move |threads: &Path, _most: usize| {
            asked.set(asked.get() + 1);
            let first = asked.get() == 1;
            let listed = fs::read_dir(threads).ok()?;
            let listed = listed.flatten().map(|thread| thread.path());
            Some(
                listed
                    .filter(|thread| !first || !thread.ends_with("59"))
                    .chain(first.then(|| threads.join("57")))
                    .collect(),
            )
        }
    }

    #[test]
    fn a_look_finds_the_fence_below_a_thread_one_listing_left_out() {
        let procs = a_pi_of_two_threads();
        let asked = Rc::new(Cell::new(0));
        let mut left = LOOKED_THROUGH;
        let listing = left_out_once(&asked);
        let mut untold = None;
        let children = Tree::of(procs.path()).children_with(58, &mut left, &mut untold, listing);
        assert_eq!(
            children,
            vec![(70, "bash".to_owned())],
            "the thread left out once is listed again, and its child found"
        );
        assert_eq!(
            untold, None,
            "and the thread gone since one listing named it is no doubt"
        );
        assert_eq!(asked.get(), 3, "listed until two listings running agree");
        assert_eq!(
            left,
            LOOKED_THROUGH - 4,
            "each thread read once however many listings named it, the one gone too, and \
             the child"
        );
        // The look for a fence, through a listing that leaves the
        // thread out so.
        let asked = Rc::new(Cell::new(0));
        let mut listing = left_out_once(&asked);
        assert_eq!(
            Tree::of(procs.path()).fences_with(58, |tree, parent, left, untold| {
                tree.children_with(parent, left, untold, &mut listing)
            }),
            Ok(true),
            "and the fence below that thread's child is seen"
        );
        assert_eq!(
            asked.get(),
            5,
            "through that listing: three of the pi's threads and two of the shell's"
        );
    }

    /// Puts a folder where the file at `path` stood, so a read of it
    /// fails, and not as of one gone.
    fn unread(path: &Path) {
        fs::remove_file(path).expect("what stood there goes");
        fs::create_dir(path).expect("a folder no read takes stands there");
    }

    // Councils -000075 (F12) and -000077 (F37) on #1053: a look below a
    // process that couldn't make a read answered as if nothing ran
    // there, the looser answer, where a doubt is never to read looser.
    #[test]
    fn a_look_that_couldnt_read_all_below_a_process_cant_tell_its_fence() {
        let below = |spoil: &dyn Fn(&Path)| {
            let procs = a_pi_of_two_threads();
            spoil(procs.path());
            let told = Tree::of(procs.path()).fences_below(58);
            // Why it can't tell names what couldn't be read.
            told.map_err(|why| why.replace(&procs.path().display().to_string(), "/proc"))
        };
        let untold = |told: &Result<bool, String>, what: &str| {
            told.as_ref().is_err_and(|why| why.starts_with(what))
        };
        // The fence's bubblewrap is two below the pi, so a read spoiled
        // on the way to it hides it.
        assert_eq!(below(&|_| ()), Ok(true), "all read, it is seen");
        let told = below(&|procs| unread(&procs.join("58/task/59/children")));
        assert!(
            untold(&told, "/proc/58/task/59/children couldn't be read: "),
            "a thread's children that can't be read: {told:?}"
        );
        let told = below(&|procs| unread(&procs.join("70/status")));
        assert!(
            untold(&told, "/proc/70/status couldn't be read: "),
            "a child's status that can't be read: {told:?}"
        );
        let told = below(&|procs| {
            fs::remove_dir_all(procs.join("70/task")).expect("its threads go");
            fs::write(procs.join("70/task"), "").expect("a file stands there");
        });
        assert_eq!(
            told,
            Err("/proc/70/task couldn't be listed".to_owned()),
            "a child's threads that can't be listed though it stands"
        );
        let told =
            below(&|procs| fs::write(procs.join("70/status"), "Name:\tbash\n").expect("cut"));
        assert_eq!(
            told,
            Err("/proc/70/status names no parent".to_owned()),
            "a child's status that names no parent"
        );
        // A child gone since it was told is no doubt: nothing of it runs.
        assert_eq!(
            below(&|procs| fs::remove_dir_all(procs.join("70")).expect("it ends")),
            Ok(false),
            "a child gone since it was told"
        );
        // Nor is one whose name is no text, which no fence's is.
        assert_eq!(
            below(&|procs| {
                fs::write(procs.join("58/task/59/children"), "70 72 ").expect("told");
                fs::create_dir_all(procs.join("72")).expect("another child");
                fs::write(procs.join("72/status"), b"Name:\t\xff\xfe\nPPid:\t58\n")
                    .expect("named in no text");
                fs::remove_dir_all(procs.join("71")).expect("the bubblewrap ends");
            }),
            Ok(false),
            "a child named in no text, and none else below"
        );
        // A doubt hides nothing the look did read: the look kept for
        // good raises a session by the bubblewrap it finds.
        assert_eq!(
            below(&|procs| {
                fs::write(procs.join("70/task/70/children"), "71 72 ").expect("told");
                fs::create_dir_all(procs.join("72/status")).expect("one no read takes");
            }),
            Ok(true),
            "one that can't be read beside the bubblewrap"
        );
        assert_eq!(
            below(&|procs| {
                fs::write(procs.join("58/task/59/children"), "72 70 ").expect("told");
                fs::create_dir_all(procs.join("72/status")).expect("one no read takes");
            }),
            Ok(true),
            "one that can't be read beside the shell the bubblewrap runs under"
        );
        // A look that spent all it may read can't say none runs below.
        let procs = a_pi_of_two_threads();
        let spent = Tree::of(procs.path()).fences_with(58, |_, _, left, _| {
            *left = 0;
            Vec::new()
        });
        assert!(
            untold(&spent, "more would have to be read than a look may"),
            "one that read as much as it may: {spent:?}"
        );
        // As the look itself runs out, in a pi's threads or at a child.
        for most in [1, 2, 3] {
            let spent = Tree::of(procs.path()).fences_with(58, |tree, parent, left, doubt| {
                *left = (*left).min(most);
                tree.children_with(parent, left, doubt, threads_of)
            });
            assert!(
                untold(&spent, "more would have to be read than a look may"),
                "one that may make {most} reads at each process: {spent:?}"
            );
        }
    }

    #[test]
    fn a_listing_that_fails_last_leaves_a_look_untold_and_one_made_again_doesnt() {
        let looks = |listings: Vec<bool>| {
            let procs = a_pi_of_two_threads();
            let mut listings = listings.into_iter();
            let listing = |threads: &Path, most: usize| {
                listings
                    .next()
                    .unwrap_or(true)
                    .then(|| threads_of(threads, most))
                    .flatten()
            };
            let (mut left, mut untold) = (LOOKED_THROUGH, None);
            let children =
                Tree::of(procs.path()).children_with(58, &mut left, &mut untold, listing);
            (children, untold.is_some())
        };
        let child = vec![(70, "bash".to_owned())];
        assert_eq!(
            looks(vec![true, true]),
            (child.clone(), false),
            "listed twice alike"
        );
        assert_eq!(
            looks(vec![true, false, true]),
            (child.clone(), false),
            "a listing that couldn't be made once and was made again is no doubt"
        );
        assert_eq!(
            looks(vec![true, false, false, false]),
            (child, true),
            "one that couldn't be made again to the last is, whatever the first named"
        );
        assert_eq!(
            looks(vec![false]),
            (Vec::new(), true),
            "as is one that couldn't be made at all"
        );
    }

    #[test]
    fn only_a_read_the_kernel_answers_as_of_one_gone_is_no_doubt() {
        let answered = |errno: rustix::io::Errno| {
            gone(&std::io::Error::from_raw_os_error(errno.raw_os_error()))
        };
        assert!(
            answered(rustix::io::Errno::SRCH),
            "a process that ended while its file was read"
        );
        assert!(
            answered(rustix::io::Errno::NOENT),
            "a file that is there no more"
        );
        for errno in [
            rustix::io::Errno::ACCESS,
            rustix::io::Errno::PERM,
            rustix::io::Errno::MFILE,
            rustix::io::Errno::ISDIR,
        ] {
            assert!(!answered(errno), "{errno:?} says nothing of one gone");
        }
    }

    #[test]
    fn an_asker_doesnt_show_unfenced_where_the_look_below_its_pi_cant_tell() {
        let shows = |running: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir)| {
            shows_unfenced(
                Some(70),
                &folder(running.0.path()),
                &[claim("s-own", 58, Some(500), None)],
                running.2.path(),
                running.1.path(),
            )
        };
        let loose = fenced_pi(
            "HOME=/home/jsama\0",
            &[(70, "mycelium", 58), (72, "bash", 58)],
        );
        tells_children(loose.0.path());
        assert!(shows(&loose), "all below its pi read, and no fence there");
        unread(&loose.0.path().join("72").join("status"));
        assert!(
            !shows(&loose),
            "a child of its pi that can't be read may be the fence's"
        );
    }

    /// Whether `shown` is the refusal of a session whose process 58 has
    /// a child, 72, whose status couldn't be read.
    fn untold_below_58(shown: &Result<Kind, String>) -> bool {
        shown.as_ref().is_err_and(|why| {
            why.starts_with("what runs below s-own's process 58 couldn't all be read (")
                && why.contains("/72/status couldn't be read: ")
                && why.ends_with("), so the fence it runs in can't be told")
        })
    }

    #[test]
    fn a_session_isnt_read_unfenced_where_the_look_below_its_process_cant_tell() {
        // A pi that owns its session alone.
        let loose = fenced_pi("HOME=/home/jsama\0", &[(72, "bash", 58)]);
        tells_children(loose.0.path());
        assert_eq!(shown(&loose, None), Ok(Kind::None), "all below it read");
        unread(&loose.0.path().join("72").join("status"));
        let told = shown(&loose, None);
        assert!(
            untold_below_58(&told),
            "a child of it that can't be read may be the fence's: {told:?}"
        );
        let kept = shown_fences(
            &[claim("s-own", 58, Some(500), None)],
            &folder(loose.0.path()),
            loose.2.path(),
            loose.1.path(),
            &Began::default(),
        );
        assert_eq!(kept.get("s-own"), None, "so nothing of it is kept");
        // A bubblewrap read beside what couldn't be is kept all the same.
        let wrapped = fenced_pi(
            "HOME=/home/jsama\0",
            &[(70, "bash", 58), (71, "bwrap", 70), (72, "bash", 58)],
        );
        tells_children(wrapped.0.path());
        unread(&wrapped.0.path().join("72").join("status"));
        let kept = shown_fences(
            &[claim("s-own", 58, Some(500), None)],
            &folder(wrapped.0.path()),
            wrapped.2.path(),
            wrapped.1.path(),
            &Began::default(),
        );
        assert_eq!(
            kept.get("s-own"),
            Some(&Kind::Fence),
            "a fence seen is kept"
        );
        // One that shows a fence otherwise reads so whatever the look
        // below tells: as it began, or by what stands on its process.
        let fenced = fenced_pi("PI_SANDBOX=fence\0", &[(72, "bash", 58)]);
        tells_children(fenced.0.path());
        unread(&fenced.0.path().join("72").join("status"));
        assert_eq!(shown(&fenced, None), Ok(Kind::Fence), "fenced as it began");
        let barred = pi_below(1, &[(72, "bash", 58)]);
        tells_children(barred.0.path());
        is_barred(barred.0.path(), "58");
        unread(&barred.0.path().join("72").join("status"));
        assert_eq!(
            shown(&barred, None),
            Ok(Kind::Strict),
            "barred from gaining privileges where the node isn't"
        );
        // A session a pi host runs.
        let hosted = fenced_pi("", &[(72, "bash", 58)]);
        tells_children(hosted.0.path());
        let hosts = fs::canonicalize(hosted.2.path()).expect("its real path");
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            Ok(Kind::None),
            "all below its host read"
        );
        unread(&hosted.0.path().join("72").join("status"));
        let told = shown_hosted(&hosted, &hosts);
        assert!(
            untold_below_58(&told),
            "a child of its host that can't be read may be the fence's: {told:?}"
        );
        hosts_in_58(&hosts, &[("s-own", Some("fence"))]);
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            Ok(Kind::Fence),
            "one its record names fenced reads so whatever the look below tells"
        );
    }

    // Council 20261205T184151163-000003: the one place where a doubt
    // reaches another session than the one looked below, which nothing
    // drove.
    #[test]
    fn a_pi_below_a_session_whose_look_below_cant_tell_isnt_read_unfenced() {
        // Pi 80 owns `s-below` and was started from a shell of pi 58,
        // which owns `s-own` and began with `environ`; no bubblewrap
        // runs between them, and 80's own environment names no fence.
        let below = |environ: &str| {
            let running = fenced_pi(
                environ,
                &[(70, "bash", 58), (80, "pi", 70), (72, "bash", 58)],
            );
            started(running.0.path(), 80, "pi", 800);
            fs::write(
                running.0.path().join("80").join("environ"),
                "HOME=/home/jsama\0",
            )
            .expect("its environment is written");
            holds_log(running.0.path(), 80, running.1.path(), "s-below");
            tells_children(running.0.path());
            running
        };
        // What is told of `s-below`: by the look kept, then by a carry's.
        let looks = |running: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir)| {
            let claims = [
                claim("s-below", 80, Some(800), None),
                claim("s-own", 58, Some(500), None),
            ];
            let processes = folder(running.0.path());
            let (hosts, logs) = (running.2.path(), running.1.path());
            let kept = shown_fences(&claims, &processes, hosts, logs, &Began::default());
            (
                kept.get("s-below").copied(),
                shown_fence(&claims, &processes, hosts, logs, "s-below"),
            )
        };
        let loose = below("HOME=/home/jsama\0");
        assert_eq!(
            looks(&loose),
            (Some(Kind::None), Ok(Kind::None)),
            "all below the pi above it read, and no fence there"
        );
        unread(&loose.0.path().join("72").join("status"));
        let (kept, told) = looks(&loose);
        assert_eq!(kept, None, "the session above in doubt leaves it out");
        assert!(
            told.as_ref().is_err_and(|why| why.starts_with(
                "the line above process 80 holds a session whose fence can't be told"
            )),
            "and a carry of it is refused: {told:?}"
        );
        // A session above that shows a fence otherwise holds the one
        // below to it whatever the look below its process tells.
        let fenced = below("PI_SANDBOX=fence\0");
        unread(&fenced.0.path().join("72").join("status"));
        assert_eq!(
            looks(&fenced),
            (Some(Kind::Fence), Ok(Kind::Fence)),
            "held to the fence the session above began in"
        );
    }

    #[test]
    fn a_look_lists_no_more_of_a_processs_threads_than_it_may_read() {
        let procs = a_pi_of_two_threads();
        let task = procs.path().join("58").join("task");
        let listed = |most| threads_of(&task, most).map(|listed| listed.len());
        assert_eq!(listed(1), Some(1), "a listing is cut at as many as asked");
        assert_eq!(listed(2), Some(2), "and holds each thread within that");
        assert_eq!(listed(9), Some(2), "and no more than there are");
        assert_eq!(
            threads_of(&task.join("none"), 9),
            Some(Vec::new()),
            "one that isn't there, as of a process gone, has none"
        );
        assert_eq!(
            threads_of(&task.join("58").join("children"), 9),
            None,
            "one that can't be listed though it is there is told so"
        );
        // What a look asks of its listing.
        let asked = RefCell::new(Vec::new());
        let listing = |threads: &Path, most: usize| {
            asked.borrow_mut().push(most);
            threads_of(threads, most)
        };
        let tree = Tree::of(procs.path());
        let mut left = 0;
        assert!(
            tree.children_with(58, &mut left, &mut None, listing)
                .is_empty(),
            "a look with nothing left to read tells no child"
        );
        assert_eq!(*asked.borrow(), Vec::<usize>::new(), "and lists no thread");
        let mut left = 5;
        assert_eq!(
            tree.children_with(58, &mut left, &mut None, listing),
            vec![(70, "bash".to_owned())]
        );
        assert_eq!(
            *asked.borrow(),
            vec![6, 6],
            "each listing is cut at one more thread than the look may read"
        );
    }

    #[test]
    fn the_kernel_tells_a_child_a_thread_other_than_the_first_started() {
        // The kernel this runs on, as it is, where it tells children: a
        // test runs on a thread of its own, not the process's first.
        let procs = Path::new("/proc");
        let asked = Tree::of(procs);
        let Tree::Asked(_) = &asked else {
            eprintln!("skipped: this kernel tells no process's children");
            return;
        };
        let me = i32::try_from(std::process::id()).expect("an id");
        let own = fs::read_link(procs.join("thread-self")).expect("this thread's own folder");
        let first = Path::new(&me.to_string()).join("task").join(me.to_string());
        assert_ne!(own, first, "the test runs on no first thread");
        let mut sleeping = Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("sleep starts");
        let child = i32::try_from(sleeping.id()).expect("an id");
        // A spawn can return between the child's start and its exec
        // taking its new name, when it is still named for the thread that
        // started it, so its name is waited for, as a gate's build showed.
        let named = procs.join(child.to_string()).join("comm");
        let by = Instant::now() + Duration::from_secs(10);
        while fs::read_to_string(&named).is_ok_and(|name| name.trim() != "sleep")
            && Instant::now() < by
        {
            std::thread::yield_now();
        }
        // The kernel can leave a living thread out of its list of a
        // process's threads while an older thread of it ends: a run of
        // listings made as forty older threads ended lost the living
        // one 31 times in 286,143. The tests beside this one end their
        // threads meanwhile, and twice under a loaded gate the child
        // wasn't among those told, as its thread left out would have
        // it. This thread's own list of children holds the one child,
        // there throughout, so that list can't lose it. The same look
        // is asked again until it tells the child, and how often is said.
        let told = |children: &[(i32, String)]| {
            children
                .iter()
                .any(|(pid, named)| *pid == child && named == "sleep")
        };
        let by = Instant::now() + Duration::from_secs(10);
        let mut asks = 0_u32;
        let mut doubts = Vec::new();
        let children = loop {
            let (mut left, mut untold) = (LOOKED_THROUGH, None);
            let children = asked.children_of(me, &mut left, &mut untold);
            doubts.extend(untold);
            asks += 1;
            if told(&children) || Instant::now() >= by {
                break children;
            }
            std::thread::yield_now();
        };
        let _ = sleeping.kill();
        let _ = sleeping.wait();
        if asks > 1 {
            eprintln!("the kernel told {child} at the {asks}th ask");
        }
        // The tests beside this one end threads and children of this
        // process meanwhile, which a look takes as gone and no doubt.
        // What it couldn't read otherwise is said and fails nothing
        // here, since a test beside this one out of descriptors would
        // be such a read.
        for why in &doubts {
            eprintln!("a look below {me} couldn't tell: {why}");
        }
        assert!(
            told(&children),
            "{child}, started on {}, among {children:?} after {asks} asks",
            own.display()
        );
    }

    #[test]
    fn a_processs_environment_is_read_once_for_as_long_as_it_is_claimed() {
        let (procs, logs, hosts) = fenced_pi("PI_SANDBOX=strict\0", &[]);
        let claims = [claim("s-own", 58, Some(500), None)];
        let shown = |claims: &[Claim], began: &Began| {
            shown_fences(
                claims,
                &folder(procs.path()),
                hosts.path(),
                logs.path(),
                began,
            )
        };
        let strict = BTreeMap::from([("s-own".to_owned(), Kind::Strict)]);
        let began = Began::default();
        assert_eq!(shown(&claims, &began), strict);
        fs::remove_file(procs.path().join("58").join("environ")).expect("it is gone");
        assert_eq!(
            shown(&claims, &began),
            strict,
            "read once, not at each look"
        );
        assert!(
            shown(&claims, &Began::default()).is_empty(),
            "read afresh, it can't be"
        );
        assert!(shown(&[], &began).is_empty());
        assert!(
            shown(&claims, &began).is_empty(),
            "one no longer claimed is forgotten, so read again"
        );
        // Another process given the same id is its own, read afresh.
        fs::write(
            procs.path().join("58").join("environ"),
            "PI_SANDBOX=strict\0",
        )
        .expect("its environment is written");
        assert_eq!(shown(&claims, &began), strict);
        started(procs.path(), 58, "pi", 600);
        fs::write(
            procs.path().join("58").join("environ"),
            "HOME=/home/jsama\0",
        )
        .expect("its environment is written");
        assert_eq!(
            shown(&[claim("s-own", 58, Some(600), None)], &began),
            BTreeMap::from([("s-own".to_owned(), Kind::None)]),
            "a pid used again is read as the process that has it now"
        );
    }

    #[test]
    fn a_bubblewrap_a_command_starts_says_nothing_of_the_agents_fence() {
        let tested = fenced_pi(
            "HOME=/home/jsama\0",
            &[(70, "bash", 58), (71, "node", 70), (72, "bwrap", 71)],
        );
        assert_eq!(
            shown(&tested, None),
            Ok(Kind::None),
            "a test suite's own bubblewrap, under a command the agent ran unfenced"
        );
        let deeper = fenced_pi(
            "HOME=/home/jsama\0",
            &[
                (70, "bash", 58),
                (71, "cargo", 70),
                (72, "sh", 71),
                (73, "bwrap", 72),
            ],
        );
        assert_eq!(
            shown(&deeper, None),
            Ok(Kind::None),
            "nor one a shell starts below such a command"
        );
    }

    #[test]
    fn a_session_whose_fence_cant_be_read_shows_none() {
        let unread = fenced_pi("PI_SANDBOX=strict\0", &[]);
        fs::remove_file(unread.0.path().join("58").join("environ")).expect("removed");
        assert_eq!(
            shown(&unread, None),
            Err("s-own's process can't be read, so the fence it runs in can't be told".to_owned()),
            "never guessed unfenced"
        );
        let unowned = fenced_pi("PI_SANDBOX=strict\0", &[]);
        assert_eq!(
            shown(&unowned, Some("work-background")),
            Err(
                "who owns s-own can't be proved here, so the fence it runs in can't be told"
                    .to_owned()
            ),
            "a host whose record doesn't hold it owns it not"
        );
    }

    /// Writes the record of the host `work-background`, run by pi 58, as
    /// holding `sessions`, each with the fence it names, if any, readable
    /// and writable by this account alone, as the harness writes it.
    fn hosts_in_58(hosts: &Path, sessions: &[(&str, Option<&str>)]) {
        use std::os::unix::fs::PermissionsExt as _;
        let sessions: Vec<Value> = sessions
            .iter()
            .map(|(id, fence)| match fence {
                Some(fence) => json!({"id": id, "state": "running", "fence": fence}),
                None => json!({"id": id, "state": "running"}),
            })
            .collect();
        let record = hosts.join("58-500.json");
        fs::write(
            &record,
            json!({"key": "work-background",
                   "owner": {"pid": 58, "startedAt": 1, "startTicks": 500},
                   "sessions": sessions})
            .to_string(),
        )
        .expect("its host's record is written");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("its own");
    }

    /// The fence `s-own`, held by the host `work-background` that pi 58
    /// runs, shows it runs in, its host's records read from `hosts`.
    fn shown_hosted(
        hosted: &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir),
        hosts: &Path,
    ) -> Result<Kind, String> {
        shown_hosted_beside(hosted, hosts, &[])
    }

    /// The fence `s-own` shows it runs in, as [`shown_hosted`], with the
    /// sessions `beside` it claimed on the same host too.
    fn shown_hosted_beside(
        (procs, logs, _): &(tempfile::TempDir, tempfile::TempDir, tempfile::TempDir),
        hosts: &Path,
        beside: &[&str],
    ) -> Result<Kind, String> {
        let claims: Vec<Claim> = std::iter::once("s-own")
            .chain(beside.iter().copied())
            .map(|session| claim(session, 58, Some(500), Some("work-background")))
            .collect();
        shown_fence(&claims, &folder(procs.path()), hosts, logs.path(), "s-own")
    }

    #[test]
    fn a_hosted_session_shows_the_fence_its_hosts_record_names() {
        // Unfenced as the host began, and a bubblewrap below it for
        // another session, so only its record says how this one runs.
        let hosted = fenced_pi("", &[(71, "bwrap", 58)]);
        holds_log(hosted.0.path(), 58, hosted.1.path(), "s-other");
        let hosts = fs::canonicalize(hosted.2.path()).expect("its real path");
        for (word, kind) in [
            ("none", Kind::None),
            ("fence", Kind::Fence),
            ("strict", Kind::Strict),
        ] {
            hosts_in_58(&hosts, &[("s-own", Some(word)), ("s-other", Some("fence"))]);
            assert_eq!(
                shown_hosted_beside(&hosted, &hosts, &["s-other"]),
                Ok(kind),
                "its own, as its record names it: {word}"
            );
        }
        // A bubblewrap below a host that holds no other session proved
        // fenced is this session's, as a record forged for a pi that
        // hosts nothing would read it.
        hosts_in_58(
            &hosts,
            &[("s-own", Some("none")), ("s-other", Some("fence"))],
        );
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            Ok(Kind::Fence),
            "a fenced session beside it that none proves explains nothing below"
        );
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            Ok(Kind::Fence),
            "nor does a record naming it alone"
        );
        hosts_in_58(
            &hosts,
            &[("s-own", Some("none")), ("s-other", Some("none"))],
        );
        assert_eq!(
            shown_hosted_beside(&hosted, &hosts, &["s-other"]),
            Ok(Kind::Fence),
            "nor one beside it named unfenced"
        );
        let untold = |why: &str| {
            Err(format!(
                "s-own runs in a pi host whose record {why}, so the fence it runs in can't be \
                 told"
            ))
        };
        hosts_in_58(&hosts, &[("s-own", None), ("s-other", Some("strict"))]);
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            untold("names no fence for it"),
            "one an older harness wrote, or the host couldn't say, is never guessed"
        );
        hosts_in_58(&hosts, &[("s-own", Some("loose"))]);
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            untold("names no fence for it"),
            "nor one a word no harness writes names"
        );
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        let record = hosts.join("58-500.json");
        let written = fs::read_to_string(&record).expect("its record reads");
        // A record naming another key or owner proves no host owns the
        // session, so it is refused before its fence is weighed.
        for (whose, other) in [
            ("key", written.replace("work-background", "work-attended")),
            ("owner", written.replace("\"pid\":58", "\"pid\":59")),
        ] {
            assert_ne!(other, written, "the {whose} is rewritten");
            fs::write(&record, other).expect("its record is rewritten in place");
            assert_eq!(
                shown_hosted(&hosted, &hosts),
                Err(
                    "who owns s-own can't be proved here, so the fence it runs in can't be told"
                        .to_owned()
                ),
                "one naming another {whose} is never read as its own"
            );
        }
        let strict = fenced_pi("PI_SANDBOX=strict\0", &[]);
        let hosts = fs::canonicalize(strict.2.path()).expect("its real path");
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        assert_eq!(
            shown_hosted(&strict, &hosts),
            Ok(Kind::Strict),
            "a host begun strict is never read looser, whatever its record names"
        );
    }

    #[test]
    fn only_a_fenced_session_proved_on_its_host_explains_a_bubblewrap_below_it() {
        // Pi 59 owns s-other alone, beside the host pi 58 runs, with a
        // bubblewrap below the host alone.
        let hosted = fenced_pi("", &[(71, "bwrap", 58), (59, "pi", 1)]);
        started(hosted.0.path(), 59, "pi", 600);
        holds_log(hosted.0.path(), 59, hosted.1.path(), "s-other");
        let hosts = fs::canonicalize(hosted.2.path()).expect("its real path");
        let claims = [
            claim("s-own", 58, Some(500), Some("work-background")),
            claim("s-other", 59, Some(600), None),
        ];
        let shown = || {
            shown_fence(
                &claims,
                &folder(hosted.0.path()),
                &hosts,
                hosted.1.path(),
                "s-own",
            )
        };
        hosts_in_58(
            &hosts,
            &[("s-own", Some("none")), ("s-other", Some("fence"))],
        );
        assert!(
            proved(&claims, &folder(hosted.0.path()), &hosts, hosted.1.path())
                .expect("its owners are proved")
                .contains(&("s-other".to_owned(), 59)),
            "s-other is proved on pi 59, so the next assertion weighs where it is proved"
        );
        assert_eq!(
            shown(),
            Ok(Kind::Fence),
            "a fenced session the record names, proved on another pi, explains nothing below"
        );
        let kept = || {
            let began = Began::default();
            shown_fences(
                &claims,
                &folder(hosted.0.path()),
                &hosts,
                hosted.1.path(),
                &began,
            )
            .get("s-own")
            .copied()
        };
        // What the look kept for good finds leaves the bubblewrap out
        // where the record names a sibling, since a sibling's may
        // outlive its session there.
        assert_eq!(kept(), Some(Kind::None), "as its record names it");
        // A record naming the session alone leaves no sibling to explain
        // it, as one forged for a pi that hosts nothing would read.
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        assert_eq!(
            kept(),
            Some(Kind::Fence),
            "a record naming it alone keeps the bubblewrap below"
        );
        // A strict session's fence is Landlock, which starts no
        // bubblewrap, so one named strict explains none either.
        let beside = fenced_pi("", &[(71, "bwrap", 58)]);
        holds_log(beside.0.path(), 58, beside.1.path(), "s-other");
        let hosts = fs::canonicalize(beside.2.path()).expect("its real path");
        hosts_in_58(
            &hosts,
            &[("s-own", Some("none")), ("s-other", Some("strict"))],
        );
        assert_eq!(
            shown_hosted_beside(&beside, &hosts, &["s-other"]),
            Ok(Kind::Fence),
            "a strict session beside it, proved there, explains nothing below"
        );
    }

    #[test]
    fn a_pipe_or_an_outsized_record_in_a_hosts_place_holds_nothing_up() {
        let unproved = Err(
            "who owns s-own can't be proved here, so the fence it runs in can't be told".to_owned(),
        );
        let hosted = fenced_pi("", &[]);
        let hosts = fs::canonicalize(hosted.2.path()).expect("its real path");
        let record = hosts.join("58-500.json");
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        let written = fs::read_to_string(&record).expect("its record reads");
        // Blank space before the record, past the most any host writes,
        // leaves nothing but blank space in what is read.
        let padded = " ".repeat(usize::try_from(HOST_RECORD_MOST).expect("fits")) + &written;
        fs::write(&record, padded).expect("its record is rewritten in place");
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            unproved,
            "a record grown past any a host writes is never read whole"
        );
        fs::remove_file(&record).expect("removed");
        let made = Command::new("mkfifo")
            .arg(&record)
            .status()
            .expect("mkfifo ran");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        // Asked on a thread of its own, so a read that waits on the pipe
        // fails here rather than holding the suite up.
        let (tell, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let shown = shown_hosted(&hosted, &hosts);
            tell.send(shown).ok();
        });
        assert_eq!(
            heard
                .recv_timeout(Duration::from_secs(30))
                .expect("a pipe in a record's place holds nothing up"),
            unproved,
            "and a pipe is no record"
        );
    }

    #[test]
    fn a_hosts_record_another_account_or_a_link_could_have_put_there_says_no_fence() {
        use std::os::unix::fs::PermissionsExt as _;
        let hosted = fenced_pi("", &[]);
        let hosts = fs::canonicalize(hosted.2.path()).expect("its real path");
        let record = hosts.join("58-500.json");
        let untold = |why: &str| {
            Err(format!(
                "s-own runs in a pi host whose record {why}, so the fence it runs in can't be \
                 told"
            ))
        };
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        assert_eq!(shown_hosted(&hosted, &hosts), Ok(Kind::None), "as written");
        fs::set_permissions(&record, fs::Permissions::from_mode(0o644)).expect("opened");
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            untold("isn't a file this account alone may read and write"),
            "a record others may read is none the harness wrote"
        );
        let elsewhere = tempfile::tempdir().expect("somewhere else");
        let planted = elsewhere.path().join("58-500.json");
        fs::rename(&record, &planted).expect("moved");
        fs::set_permissions(&planted, fs::Permissions::from_mode(0o600)).expect("its own");
        std::os::unix::fs::symlink(&planted, &record).expect("linked");
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            untold("can't be opened as a file"),
            "nor one reached through a link"
        );
        fs::remove_file(&record).expect("unlinked");
        hosts_in_58(&hosts, &[("s-own", Some("none"))]);
        let linked = elsewhere.path().join("hosts");
        std::os::unix::fs::symlink(&hosts, &linked).expect("linked");
        assert_eq!(
            shown_hosted(&hosted, &linked),
            untold("folder is reached through a link, or isn't there"),
            "nor a folder put in the hosts' place as a link"
        );
        fs::set_permissions(&hosts, fs::Permissions::from_mode(0o775)).expect("opened");
        assert_eq!(
            shown_hosted(&hosted, &hosts),
            untold("folder isn't this account's alone to write"),
            "nor a folder its group may write"
        );
    }

    #[test]
    fn a_process_that_ends_while_it_is_read_shows_no_fence() {
        let (procs, _logs, _hosts) = fenced_pi("PI_SANDBOX=strict\0", &[]);
        let beside = Beside {
            tree: &Tree::of(procs.path()),
            owners: &[],
            claims: &[],
            weighs_bubblewrap: true,
            began: &Began::default(),
            lines: RefCell::default(),
        };
        assert_eq!(
            shown_of(procs.path(), &beside, 58, 500, "s-own"),
            Ok((Kind::Strict, None)),
            "while it runs as it was proved to"
        );
        started(procs.path(), 58, "pi", 900);
        assert_eq!(
            shown_of(procs.path(), &beside, 58, 500, "s-own"),
            Err(
                "s-own's process 58 ended while it was read, so the fence it runs in can't be \
                 told"
                    .to_owned()
            ),
            "an environment read once its id was another's says nothing of it"
        );
    }

    #[test]
    fn the_fences_shown_are_those_of_each_session_proved_to_run_alone() {
        let (procs, logs, hosts) = fenced_pi("PI_SANDBOX=fence\0", &[]);
        let hosts = fs::canonicalize(hosts.path()).expect("its real path");
        hosts_in_58(&hosts, &[("s-hosted", None), ("s-told", Some("strict"))]);
        holds_log(procs.path(), 58, logs.path(), "s-hosted");
        holds_log(procs.path(), 58, logs.path(), "s-told");
        let claims = [
            claim("s-own", 58, Some(500), None),
            claim("s-hosted", 58, Some(500), Some("work-background")),
            claim("s-told", 58, Some(500), Some("work-background")),
            claim("s-ghost", 59, Some(1), None),
        ];
        let shown = |claims: &[Claim]| {
            shown_fences(
                claims,
                &folder(procs.path()),
                &hosts,
                logs.path(),
                &Began::default(),
            )
        };
        assert_eq!(
            shown(&claims),
            BTreeMap::from([
                ("s-own".to_owned(), Kind::Fence),
                ("s-told".to_owned(), Kind::Strict)
            ]),
            "a hosted session as its record names it, but neither one it names none for nor \
             one whose owner isn't proved"
        );
        let twice = [
            claim("s-own", 58, Some(500), None),
            claim("s-own", 58, Some(500), None),
        ];
        assert!(
            shown(&twice).is_empty(),
            "nor any where who owns a session can't be told"
        );
    }

    #[test]
    fn a_claim_is_read_from_its_presence() {
        let hosted = json!({"session": "s-one", "owner": {
            "pid": 78, "startedAt": 1, "startTicks": 700, "host": "work-background"}});
        assert_eq!(
            Claim::of("s-one", &hosted),
            Some(Claim {
                started_at: Some(1),
                ..claim("s-one", 78, Some(700), Some("work-background"))
            })
        );
        let ownerless = Claim {
            session: "s-one".to_owned(),
            pid: None,
            start_ticks: None,
            started_at: None,
            host: None,
        };
        assert_eq!(
            Claim::of("s-forged", &hosted),
            Some(ownerless.clone()),
            "one filed under another session's id names no owner"
        );
        assert_eq!(
            Claim::of("s-one", &json!({"session": "s-one", "owner": null})),
            Some(ownerless),
            "one that names no owner still counts toward a session claimed twice"
        );
        assert_eq!(Claim::of("s-one", &json!({"owner": {"pid": 1}})), None);
    }

    #[test]
    fn an_asker_nothing_names_cant_speak_as_the_person() {
        let pause = json!({"act": "pause"});
        assert_eq!(
            may_say(None, &folder(Path::new("/nowhere/proc")), &pause),
            Err(
                "nothing names the process that asks, so it can't speak as the person: \
                 only the person's own login says what they say"
                    .to_owned()
            ),
            "as a client of a network door would be"
        );
        assert_eq!(
            may_say(
                None,
                &folder(Path::new("/nowhere/proc")),
                &json!({"text": "hi", "from": "machine"})
            ),
            Ok(false),
            "though it may say what it likes as itself"
        );
    }

    #[test]
    fn an_asker_nothing_can_be_read_of_is_taken_at_its_word_but_not_seen() {
        assert_eq!(
            may_say(
                Some(40),
                &folder(Path::new("/nowhere/proc")),
                &json!({"act": "pause"})
            ),
            Ok(false)
        );
    }

    #[test]
    fn an_asker_a_macs_tools_tell_nothing_of_is_taken_at_its_word_too() {
        let pause = json!({"act": "pause"});
        let none = tempfile::tempdir().expect("a root of no tools");
        assert_eq!(
            may_say(Some(70), &Processes::Listed(none.path().into()), &pause),
            Ok(false),
            "where no `ps` can be run, or one is cut off at its time, as either reads"
        );
        let root = tempfile::tempdir().expect("a root");
        fs::create_dir_all(root.path().join("bin")).expect("its folder");
        crate::stand_in::program(
            &root.path().join("bin/ps"),
            "#!/bin/sh\necho '   58     1 pi'\n",
        );
        assert_eq!(
            may_say(Some(70), &Processes::Listed(root.path().into()), &pause),
            Ok(false),
            "where `ps` lists no such process: not seen, so its say crosses no link"
        );
        // The control: this root's `ps`, asked and heard, refuses one
        // it lists below a pi, so the case above it, of the same root,
        // isn't a `ps` never read. The first holds no `ps` by design.
        crate::stand_in::program(
            &root.path().join("bin/ps"),
            "#!/bin/sh\necho '   58     1 pi'\necho '   70    58 sh'\n",
        );
        assert!(
            may_say(Some(70), &Processes::Listed(root.path().into()), &pause)
                .is_err_and(|why| why.contains("pi's process 58")),
            "where `ps` lists it below a pi it is an agent, which can't pause"
        );
    }

    #[test]
    fn an_asker_is_taken_at_its_word_while_a_macs_ps_goes_on_past_its_time() {
        let root = tempfile::tempdir().expect("a root");
        fs::create_dir_all(root.path().join("bin")).expect("its folder");
        slow(
            &root.path().join("bin/ps"),
            "echo '   58     1 pi'\necho '   70    58 sh'\n",
        );
        assert_eq!(
            may_say(
                Some(70),
                &Processes::Listed(root.path().into()),
                &json!({"act": "pause"})
            ),
            Ok(false),
            "a `ps` cut off at its time tells nothing, whatever it would have listed: \
             heard, it lists this asker below a pi"
        );
    }

    #[test]
    fn an_asker_a_macs_ps_lists_too_far_below_its_pi_is_taken_at_its_word() {
        use std::fmt::Write as _;
        let pause = json!({"act": "pause"});
        let root = tempfile::tempdir().expect("a root");
        fs::create_dir_all(root.path().join("bin")).expect("its folder");
        // A pi, 100, with seventy shells in a line below it, and one
        // more, 70, whose parent isn't listed.
        let mut lines = String::from("#!/bin/sh\necho '100 1 pi'\necho '70 58 sh'\n");
        for pid in 101..=170 {
            let _ = writeln!(lines, "echo '{pid} {} sh'", pid - 1);
        }
        crate::stand_in::program(&root.path().join("bin/ps"), &lines);
        let listed = Processes::Listed(root.path().into());
        assert!(
            may_say(Some(163), &listed, &pause).is_err(),
            "its pi is the last of the 64 looked at, so it is an agent"
        );
        assert_eq!(
            may_say(Some(164), &listed, &pause),
            Ok(false),
            "one more below, its pi is past the 64: untold, with `ps` in good health"
        );
        assert_eq!(
            may_say(Some(70), &listed, &pause),
            Ok(false),
            "and so is one listed with a forebear that isn't"
        );
    }

    #[test]
    fn a_command_that_left_pi_behind_still_runs_as_an_agent() {
        // Each forked twice, so pi is no longer among its forebears.
        let procs = procs(&[
            (40, "sh", 1, "agents.slice/pi-host-work-attended.service"),
            (41, "sh", 1, "session.slice/quickshell.service"),
            (42, "sh", 1, "session.slice/quickshell.service"),
            (43, "sh", 1, "session.slice/quickshell.service"),
        ]);
        let processes = folder(procs.path());
        assert_eq!(
            judge(Some(40), &processes, &[]),
            By::Agent(Kind::Strict),
            "one an agent's unit holds, below no session, runs strictly fenced"
        );
        assert_eq!(
            unclaimed_because(Some(40), &processes),
            "an agent's unit, or pi or a pi host above it, runs it"
        );
        let status = procs.path().join("41").join("status");
        let said = fs::read_to_string(&status).expect("its status");
        fs::write(&status, format!("{said}NoNewPrivs:\t1\n")).expect("it is barred");
        assert_eq!(
            judge(Some(41), &processes, &[]),
            By::Agent(Kind::Strict),
            "one barred from gaining privileges, as a fence bars it, runs strictly fenced"
        );
        assert_eq!(
            unclaimed_because(Some(41), &processes),
            "it is barred from gaining privileges, as a fence bars it"
        );
        assert_eq!(
            judge(Some(42), &processes, &[Some(Kind::None), Some(Kind::Fence)]),
            By::Agent(Kind::Fence),
            "one below sessions runs in the strictest fence they claim, at least the agent fence"
        );
        assert_eq!(
            judge(Some(42), &processes, &[Some(Kind::Fence), None]),
            By::Agent(Kind::Strict),
            "a session whose fence can't be read claims the strict one"
        );
        assert_eq!(judge(Some(43), &processes, &[]), By::Person);
        assert_eq!(
            judge(None, &processes, &[]),
            By::Agent(Kind::Strict),
            "one the kernel doesn't name"
        );
        assert_eq!(
            unclaimed_because(None, &processes),
            "the kernel names no process at it"
        );
        assert_eq!(
            judge(Some(44), &processes, &[]),
            By::Agent(Kind::Strict),
            "one nothing can be read of"
        );
        assert_eq!(
            unclaimed_because(Some(44), &processes),
            "nothing can be read of it or a forebear, so it can't be told"
        );
    }

    #[test]
    fn a_start_is_relayed_only_from_the_node_or_a_process_judged_the_persons() {
        let procs = procs(&[
            (40, "mycelium", 39, "session.slice/sshd-login.scope"),
            (39, "sshd", 1, "session.slice/sshd-login.scope"),
            (
                41,
                "mycelium",
                2,
                "agents.slice/pi-host-work-attended.service",
            ),
            (42, "mycelium", 48, "session.slice/kitty-2830-4.scope"),
            (48, "pi", 1, "session.slice/kitty-2830-4.scope"),
            (43, "mycelium", 1, "session.slice/quickshell.service"),
        ]);
        fs::create_dir(procs.path().join("self")).expect("the node's folder is made");
        let status = procs.path().join("43").join("status");
        let said = fs::read_to_string(&status).unwrap_or_default();
        fs::write(&status, format!("{said}NoNewPrivs:\t1\n")).expect("it is barred");
        let kernel = folder(procs.path());
        let own = i32::try_from(std::process::id()).expect("a pid");
        let judged =
            |pid: Option<i32>, processes: &Processes| relays(pid, judge(pid, processes, &[]));
        assert!(
            judged(Some(40), &kernel),
            "a link's end an ssh login runs relays"
        );
        assert!(
            !judged(Some(40), &kernel.clone().unattended()),
            "but not where no person works, since an agent's ssh login lands so too"
        );
        assert!(
            !relays(Some(40), judge(Some(40), &kernel, &[None])),
            "nor one a session claims"
        );
        for processes in [kernel.clone(), kernel.unattended()] {
            assert!(judged(Some(own), &processes), "the node's own relays");
            assert!(!judged(Some(41), &processes), "an agent's unit doesn't");
            assert!(!judged(Some(42), &processes), "nor one pi runs");
            assert!(!judged(Some(43), &processes), "nor one a fence bars");
            assert!(!judged(None, &processes), "nor one nothing names");
        }
    }

    #[test]
    fn a_command_that_sees_other_mounts_than_the_node_runs_as_an_agent() {
        let procs = procs(&[
            (41, "sh", 1, "session.slice/quickshell.service"),
            (42, "sh", 1, "session.slice/quickshell.service"),
        ]);
        let mounts = |process: &str, mounts: &str| {
            let ns = procs.path().join(process).join("ns");
            fs::create_dir_all(&ns).expect("its folder is made");
            std::os::unix::fs::symlink(mounts, ns.join("mnt")).expect("its mounts are told");
        };
        mounts("self", "mnt:[4026531832]");
        mounts("41", "mnt:[4026532901]");
        mounts("42", "mnt:[4026531832]");
        let processes = folder(procs.path());
        assert_eq!(judge(Some(41), &processes, &[]), By::Agent(Kind::Strict));
        assert_eq!(judge(Some(42), &processes, &[]), By::Person);
    }

    #[test]
    fn where_no_person_works_the_one_taken_for_the_person_is_an_agent() {
        // The node itself runs barred from gaining privileges, as a
        // basin's exec runs it, so the asker barred too gains no less.
        let procs = procs(&[(41, "sh", 1, "session.slice/quickshell.service")]);
        fs::create_dir(procs.path().join("self")).expect("the node's folder is made");
        for process in ["41", "self"] {
            let status = procs.path().join(process).join("status");
            let said = fs::read_to_string(&status).unwrap_or_default();
            fs::write(&status, format!("{said}NoNewPrivs:\t1\n")).expect("it is barred");
        }
        let kernel = folder(procs.path());
        assert_eq!(
            judge(Some(41), &kernel, &[]),
            By::Person,
            "the kernel alone can't tell it from the person"
        );
        let unattended = kernel.clone().unattended();
        assert_eq!(
            judge(Some(41), &unattended, &[]),
            By::Agent(Kind::Strict),
            "where no person works, it runs strictly fenced"
        );
        assert_eq!(
            judge(Some(41), &unattended, &[Some(Kind::Fence)]),
            By::Agent(Kind::Fence),
            "a session claimed above it keeps its fence, as it would where a person works"
        );
        assert!(
            may_say(
                Some(41),
                &unattended,
                &json!({"act": "pause", "from": "person"})
            )
            .is_err_and(|why| why.contains(UNATTENDED)),
            "it can't speak as the person"
        );
        assert!(
            persons_own(Some(41), &unattended, "free a quest")
                .is_err_and(|why| why.contains(UNATTENDED)),
            "nor do what only the person's own login does"
        );
        assert_eq!(
            unattended.kernel(),
            &kernel,
            "what else the kernel tells is read as before"
        );
        assert_eq!(
            unattended.clone().unattended(),
            unattended,
            "said twice, it is said once"
        );
    }

    #[test]
    fn a_declared_fence_raises_an_agents_judgement_and_never_lowers_it() {
        let fence = |from| {
            Some(DeclaredFence {
                kind: FenceKind::Fence,
                from,
            })
        };
        let strict = |from| {
            Some(DeclaredFence {
                kind: FenceKind::Strict,
                from,
            })
        };
        let agent = By::Agent(Kind::Strict);
        assert_eq!(declaring(agent, None), agent, "a start that declares none");
        for from in [FenceFrom::Spawn, FenceFrom::Quest, FenceFrom::Default] {
            assert_eq!(
                declaring(agent, fence(from)),
                agent,
                "under strict, a declared fence lowers nothing, whatever said it: {from:?}"
            );
            assert_eq!(
                declaring(By::Agent(Kind::Fence), fence(from)),
                By::Agent(Kind::Fence),
                "under the agent fence, it keeps it: {from:?}"
            );
            assert_eq!(
                declaring(By::Agent(Kind::Fence), strict(from)),
                agent,
                "strict raises an agent in the agent fence: {from:?}"
            );
            assert_eq!(
                declaring(By::Agent(Kind::None), fence(from)),
                By::Agent(Kind::Fence),
                "a looser judgement is raised to the fence declared: {from:?}"
            );
            assert_eq!(
                declaring(By::Person, strict(from)),
                By::Person,
                "and the person's starts are judged as they were: {from:?}"
            );
        }
    }

    #[test]
    fn a_room_that_opens_nothing_takes_the_fence_a_relayed_start_declares() {
        let declared = |kind| {
            Some(DeclaredFence {
                kind,
                from: FenceFrom::Spawn,
            })
        };
        let strict = By::Agent(Kind::Strict);
        assert_eq!(
            relayed_to_a_room(strict, declared(FenceKind::Fence), true),
            By::Agent(Kind::Fence),
            "a room opening nothing takes the agent fence declared"
        );
        assert_eq!(
            relayed_to_a_room(strict, declared(FenceKind::Strict), true),
            strict,
            "and strict, declared so"
        );
        assert_eq!(
            relayed_to_a_room(strict, None, true),
            strict,
            "a start declaring none stays as judged"
        );
        assert_eq!(
            relayed_to_a_room(strict, declared(FenceKind::Fence), false),
            strict,
            "a room that opens a door, or a link no key proved, keeps it strict"
        );
        assert_eq!(
            relayed_to_a_room(By::Agent(Kind::None), declared(FenceKind::Fence), true),
            By::Agent(Kind::Fence),
            "never looser than the agent fence"
        );
        assert_eq!(
            relayed_to_a_room(By::Person, declared(FenceKind::Strict), true),
            By::Person,
            "and the person's starts are judged as they were"
        );
    }

    /// Has process `pid` in `procs`, a child of `parent`, name itself
    /// in bytes that are no text, as the kernel writes into its status
    /// whatever a process names itself, with `rest` after it.
    fn names_no_text(procs: &Path, pid: i32, parent: i32, rest: &str) {
        let mut status = b"Name:\t\xff\xfex\n".to_vec();
        status.extend_from_slice(
            format!("Umask:\t0022\nState:\tS (sleeping)\nPPid:\t{parent}\n{rest}").as_bytes(),
        );
        fs::write(procs.join(pid.to_string()).join("status"), status)
            .expect("its status is written");
    }

    // A process names itself, and its status holds that name whatever
    // of it is no text. Read as text, such a status failed the read:
    // the forebears above it went unread, and it and all below it were
    // told as nothing could be read of them.
    #[test]
    fn a_process_named_in_no_text_is_read_as_any_other_is() {
        let unit = "session.slice/quickshell.service";
        let procs = procs(&[
            (40, "pi", 1, unit),
            (41, "sh", 40, unit),
            (42, "sh", 41, unit),
            (50, "sh", 1, unit),
            (51, "sh", 50, unit),
        ]);
        names_no_text(procs.path(), 41, 40, "");
        names_no_text(procs.path(), 50, 1, "");
        let processes = folder(procs.path());
        assert_eq!(
            processes.lineage(42),
            vec![42, 41, 40],
            "its forebears are read past it"
        );
        assert_eq!(
            processes.tell(42),
            Told::Agent("pi's process 40".to_owned()),
            "so one below it is told by the pi above it"
        );
        assert_eq!(
            processes.tell(51),
            Told::Person,
            "and one below it and no pi is the person's"
        );
        assert_eq!(
            judge(Some(50), &processes, &[]),
            By::Person,
            "as it is itself, as one named in text there would be"
        );
        let Ok(above) = line_above(procs.path(), 42) else {
            panic!("the line above one below it is read");
        };
        assert_eq!(
            above.iter().map(|(pid, _)| *pid).collect::<Vec<_>>(),
            vec![41, 40],
            "each forebear, it among them"
        );
        assert_eq!(
            marked(procs.path(), 50),
            Some(false),
            "and it shows no fence by itself, rather than nothing told"
        );
        let Tree::Listed(listed) = Tree::of(procs.path()) else {
            panic!("no kernel's word on children stands here");
        };
        assert!(
            listed
                .iter()
                .any(|(pid, _, parent)| (*pid, *parent) == (41, 40)),
            "a look through every process lists it under its parent: {listed:?}"
        );
    }

    // The asker's status is read twice as it is judged: for whose it
    // is, then for whether a fence bars it. Read as text, a name that
    // is no text failed the second read, which then told it unbarred.
    #[test]
    fn a_process_named_in_no_text_that_gains_less_is_told_one_a_fence_bars() {
        let procs = procs(&[(60, "sh", 1, "session.slice/quickshell.service")]);
        names_no_text(procs.path(), 60, 1, "NoNewPrivs:\t1\n");
        let processes = folder(procs.path());
        assert!(
            gains_less(procs.path(), 60),
            "it gains less, whatever it is named"
        );
        assert_eq!(
            unclaimed_because(Some(60), &processes),
            "it is barred from gaining privileges, as a fence bars it"
        );
        assert_eq!(judge(Some(60), &processes, &[]), By::Agent(Kind::Strict));
    }

    // What tells whose a process is reads its status a moment before
    // the bar is read from it, and a process can change what its own
    // status holds between the two, so a status the second read can't
    // read is no word that nothing bars it.
    #[test]
    fn a_status_that_cant_be_read_is_taken_as_one_a_fence_bars() {
        let procs = procs(&[(70, "sh", 1, "session.slice/quickshell.service")]);
        let status = procs.path().join("70").join("status");
        fs::remove_file(&status).expect("its status goes");
        fs::create_dir(&status).expect("a folder stands where it was, which no read reads");
        assert!(
            gains_less(procs.path(), 70),
            "a doubt only ever fences more"
        );
        is_barred(procs.path(), "self");
        assert!(
            !gains_less(procs.path(), 70),
            "but where the node is barred itself, none gains less than it"
        );
    }
}
