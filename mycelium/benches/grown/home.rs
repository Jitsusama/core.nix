//! The home a realm is laid in, and the node run over it as a machine
//! runs one: the command itself, as its own process, with every folder
//! it reads beneath that home, so nothing of the machine's own node,
//! mesh or quests is read or written.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use mycelium::client::Client;
use mycelium::record::State;
use mycelium::wire::{Request, Response};

use crate::bounds::Measure;

/// The realm every node here runs in: one no machine's own node is in,
/// so a folder of another realm's that a run reached by mistake is
/// refused, and nothing crosses between realms.
pub const REALM: &str = "grown";

/// The machine the person's own node says it is.
pub const MACHINE: &str = "kestrel";

/// The part a measure of the machine a run is on is said under: no
/// part of the mycelium, and what a row past its bound is read by.
pub const MACHINE_PART: &str = "machine";

/// How long a node is waited on to answer once started.
const ANSWERS_WITHIN: Duration = Duration::from_secs(600);

/// How often a wait here looks again.
const LOOKS_EVERY: Duration = Duration::from_millis(20);

/// How often the node's process is read while a realm is held.
pub const SAMPLED_EVERY: Duration = Duration::from_secs(5);

/// The clock ticks Linux counts a process's time in, a second.
pub const TICKS_A_SECOND: f64 = 100.0;

/// What a node started here must not inherit: each would point it at
/// the machine's own folders or start it as a node of another kind, as
/// the tests of the command hold (`tests/process/mod.rs`).
pub const NOT_INHERITED: [&str; 16] = [
    "AGENTS_RUNTIME_DIR",
    "INVOCATION_ID",
    "PI_CODING_AGENT_DIR",
    "MYCELIUM_REALM",
    "MYCELIUM_WORKER_SOCKET",
    "MYCELIUM_FROM_A_WAY",
    "MYCELIUM_TAKE_KEY",
    "MYCELIUM_TAKE_KEY_ALSO",
    "MYCELIUM_START_COUNTED",
    "MYCELIUM_OWN_BUILD",
    "MYCELIUM_QUEUE_RECORD",
    "MYCELIUM_STOPS",
    "MYCELIUM_HOLDS_KEPT",
    "MYCELIUM_BOOT_BEGINS_NONE",
    "MYCELIUM_HARNESS_STATE",
    "MYCELIUM_HARNESS_LINK",
];

/// A home of a realm's own, gone with its last holder unless kept.
#[derive(Clone)]
pub struct Home(Arc<tempfile::TempDir>);

impl Home {
    /// A new home beneath `within`, or the system's temporary folder,
    /// with a runtime folder that is this account's alone, as a node
    /// asks of the one its socket goes in.
    pub fn laid(within: Option<&Path>) -> io::Result<Self> {
        let mut made = tempfile::Builder::new();
        made.prefix("g");
        let folder = match within {
            Some(within) => made.tempdir_in(within)?,
            None => made.tempdir()?,
        };
        let runtime = folder.path().join("r");
        fs::create_dir(&runtime)?;
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700))?;
        Ok(Self(Arc::new(folder)))
    }

    /// Where the home is.
    pub fn root(&self) -> &Path {
        self.0.path()
    }

    /// The node's socket, where the realm's goes.
    pub fn socket(&self) -> PathBuf {
        self.root().join("r/mycelium").join(format!("{REALM}.sock"))
    }

    /// The harness mesh's folders.
    pub fn mesh(&self) -> PathBuf {
        self.root().join("s/pi/agentic-harness.pi/mesh-workflow")
    }

    /// The quests' records.
    pub fn quests(&self) -> PathBuf {
        self.root()
            .join("d/pi/agentic-harness.pi/quest-workflow/quests")
    }

    /// The quests' scratch folders.
    pub fn scratch(&self) -> PathBuf {
        self.root().join("k/pi/agentic-harness.pi/quest-workspace")
    }

    /// The socket a worker's sessions speak to its node on.
    pub fn worker_socket(&self) -> PathBuf {
        self.root()
            .join("r/mycelium")
            .join(format!("{REALM}-worker.sock"))
    }

    /// The file a follower of the swarm's health keeps its latest
    /// count in, whole (`src/vita/followed.rs`).
    pub fn count_kept(&self) -> PathBuf {
        self.root().join("s/mycelium/vita/now.json")
    }

    /// Writes the file naming what this home's node serves from files,
    /// the count last kept as the kind `vita`, as a person's node is
    /// told to (`modules/mycelium/serves.nix`), and says the words
    /// that have a node read it.
    pub fn serves(&self) -> io::Result<Vec<String>> {
        let folder = self.root().join("c/mycelium");
        fs::create_dir_all(&folder)?;
        let file = folder.join(format!("serves-{REALM}.json"));
        let said = serde_json::json!({"vita": {"file": self.count_kept(), "whole": true}});
        fs::write(&file, said.to_string())?;
        Ok(vec!["--serves".to_owned(), file.display().to_string()])
    }

    /// The variables a command run in this home is given, each with
    /// the folder it names.
    pub fn variables(&self) -> [(&'static str, PathBuf); 6] {
        let root = self.root();
        [
            ("HOME", root.to_path_buf()),
            ("XDG_RUNTIME_DIR", root.join("r")),
            ("XDG_CONFIG_HOME", root.join("c")),
            ("XDG_STATE_HOME", root.join("s")),
            ("XDG_DATA_HOME", root.join("d")),
            ("XDG_CACHE_HOME", root.join("k")),
        ]
    }

    /// What the node says as it runs.
    pub fn log(&self) -> PathBuf {
        self.root().join("node.log")
    }

    /// The folder that goes first on the search path of every command
    /// run in this home: a program laid there stands in for the
    /// machine's own of that name, as a worker's `ssh` does.
    pub fn searched_first(&self) -> PathBuf {
        self.root().join("bin")
    }

    /// `mycelium` as run in this home and realm, with `words` after
    /// the realm, its input empty.
    pub fn command(&self, mycelium: &Path, words: &[&str]) -> Command {
        let mut command = Command::new(mycelium);
        for name in NOT_INHERITED {
            command.env_remove(name);
        }
        let searched = std::env::var_os("PATH").unwrap_or_default();
        let searched =
            std::iter::once(self.searched_first()).chain(std::env::split_paths(&searched));
        // A folder whose name holds a colon can't go on a search path;
        // the path is then left as it was, and a stand-in is not found.
        if let Ok(searched) = std::env::join_paths(searched) {
            command.env("PATH", searched);
        }
        command
            .args(["--realm", REALM])
            .args(words)
            .envs(self.variables())
            .stdin(Stdio::null());
        command
    }

    /// Keeps the home past this run, and says where it is.
    pub fn kept(&self) -> PathBuf {
        // A holder never dropped keeps the folder from being removed.
        std::mem::forget(Arc::clone(&self.0));
        self.root().to_path_buf()
    }
}

/// A node running over a home, stopped as this drops.
pub struct Node {
    child: Child,
    answered_in: Duration,
    log: PathBuf,
}

impl Node {
    /// Starts the node in `home` as `machine`, with `words` after its
    /// name, and waits until it answers an ask of its sessions, which
    /// it does only once it has read the messages its store holds,
    /// with each of `cells` cells living. A node that reads fewer has
    /// not read the home as laid, as one refuses a folder another
    /// account may write in, and nothing measured of it would be of
    /// that many cells.
    pub fn started(
        home: &Home,
        mycelium: &Path,
        machine: &str,
        words: &[String],
        cells: usize,
    ) -> io::Result<Self> {
        let log = fs::File::create(home.log())?;
        let begun = Instant::now();
        let child = home
            .command(mycelium, &["node", "--machine", machine])
            .args(words)
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()?;
        let mut node = Self {
            child,
            answered_in: Duration::ZERO,
            log: home.log(),
        };
        let socket = home.socket();
        loop {
            if let Some(status) = node.child.try_wait()? {
                return Err(io::Error::other(format!(
                    "the node ended as it started ({status}): {}",
                    node.last_said()
                )));
            }
            let living = living(&socket);
            if living.is_some_and(|living| living >= cells) {
                break;
            }
            if begun.elapsed() > ANSWERS_WITHIN {
                return Err(io::Error::other(format!(
                    "the node read {living:?} of {cells} cells as living in {} s: {}",
                    ANSWERS_WITHIN.as_secs(),
                    node.last_said()
                )));
            }
            thread::sleep(LOOKS_EVERY);
        }
        node.answered_in = begun.elapsed();
        Ok(node)
    }

    /// The node's process.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// How long the node took from its start to answering with every
    /// cell living. A
    /// worker machine's sessions try its node's socket again 1, 3, 7,
    /// 15 and 31 seconds after it went, and the machine that made it
    /// holds a session its first word left out for 60 seconds before
    /// it carries its end out (`protocol/the-store.md`).
    pub fn took_to_answer(&self) -> Measure {
        Measure::said(
            "node",
            "start to every cell answered as living",
            self.answered_in.as_secs_f64(),
            "s",
        )
        .within(
            60.0,
            "a session a started node's first word leaves out is held 60 s before its end \
             is carried out",
        )
    }

    /// Stops the node as a machine does, and says how long it took.
    pub fn stopped(mut self) -> io::Result<Measure> {
        let begun = Instant::now();
        let pid = rustix::process::Pid::from_child(&self.child);
        rustix::process::kill_process(pid, rustix::process::Signal::TERM)
            .map_err(io::Error::from)?;
        let status = self.child.wait()?;
        let measure = Measure::said("node", "stop", begun.elapsed().as_secs_f64(), "s");
        Ok(if status.success() {
            measure
        } else {
            measure.noted(format!("ended {status}: {}", self.last_said()))
        })
    }

    /// The last of what the node said, for a failure's words.
    fn last_said(&self) -> String {
        // A node that wrote no log has no last words, and the failure
        // these are added to says the rest.
        let said = fs::read_to_string(&self.log).unwrap_or_default();
        let lines: Vec<&str> = said.lines().rev().take(5).collect();
        lines.into_iter().rev().collect::<Vec<_>>().join(" | ")
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        // It may have been stopped and waited on already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// How many sessions the node at `socket` says are living, or none
/// where it doesn't answer.
pub fn living(socket: &Path) -> Option<usize> {
    if !socket.exists() {
        return None;
    }
    let mut client = Client::connect(socket).ok()?;
    match client.ask(&Request::Sessions).ok()? {
        Ok(Response::Sessions(sessions)) => Some(
            sessions
                .iter()
                .filter(|session| matches!(session.state, State::Busy | State::Idle))
                .count(),
        ),
        _ => None,
    }
}

/// What the node's process held and took while a realm was held, and
/// beside it what the machine's processors and this bench's own
/// process took.
#[derive(Default)]
pub struct Sampled {
    /// The most memory it held at a reading, in bytes.
    held: u64,
    /// The most memory it held at any time, in bytes.
    high_water: u64,
    /// The most files it had open at a reading.
    open_files: usize,
    /// Its share of one processor between each two readings.
    shares: Vec<f64>,
    /// The bytes it had read and written at the first reading and at
    /// the last, by every file, pipe and socket it holds.
    moved: Option<(u64, u64)>,
    /// The share of the machine's processors in use between each two
    /// readings, by every process on it.
    machine: Vec<f64>,
    /// When this bench's own process was first read and last, and the
    /// processor time it had taken at each, in clock ticks.
    own: Option<((Instant, f64), (Instant, f64))>,
    /// Whether no node was read, as on a part of a realm whose
    /// person's node runs on another part's machine.
    alone: bool,
}

impl Sampled {
    /// These readings as measures. A node runs its asks on one thread,
    /// so at a whole processor it answers nothing sooner.
    pub fn measures(&self) -> Vec<Measure> {
        let mean = if self.shares.is_empty() {
            0.0
        } else {
            self.shares.iter().sum::<f64>() / to_f64(self.shares.len())
        };
        let most = self.shares.iter().copied().fold(0.0, f64::max);
        let machine = if self.machine.is_empty() {
            0.0
        } else {
            self.machine.iter().sum::<f64>() / to_f64(self.machine.len())
        };
        let fullest = self.machine.iter().copied().fold(0.0, f64::max);
        // Read once or never, it took no time that can be said: no row
        // then, since none of one would read as a rig at rest.
        let own = self.own.and_then(|((began, first), (ended, last))| {
            let seconds = ended.duration_since(began).as_secs_f64();
            (seconds > 0.0).then(|| (last - first) / TICKS_A_SECOND / seconds)
        });
        let moved = self
            .moved
            .map_or(0, |(first, last)| last.saturating_sub(first));
        let mut measures = if self.alone {
            Vec::new()
        } else {
            self.of_the_node(moved, mean, most)
        };
        measures.extend([
            Measure::said(
                MACHINE_PART,
                "processors in use, mean",
                machine * 100.0,
                "% of all",
            ),
            Measure::said(
                MACHINE_PART,
                "processors in use, fullest 5 s",
                fullest * 100.0,
                "% of all",
            )
            .within(
                90.0,
                "every node of a run is on this one machine, so with none of its processors \
                 to spare each waits on the others and the row's times are the machine's \
                 (this bench's bar)",
            ),
        ]);
        if let Some(own) = own {
            measures.push(
                Measure::said(
                    "rig",
                    "this bench's own process, processor, mean",
                    own * 100.0,
                    "% of one",
                )
                .noted(
                    "this one process alone, which holds every cell's connection and \
                     watch and times what it hears; the `mycelium` commands it runs \
                     are in no row but the machine's",
                ),
            );
        }
        measures
    }

    /// What the node held and took: `moved` bytes read and written,
    /// and its `mean` and `most` share of one processor.
    fn of_the_node(&self, moved: u64, mean: f64, most: f64) -> Vec<Measure> {
        vec![
            Measure::said("node", "read and written, whole hold", mb(moved), "MB"),
            Measure::said("node", "memory held, most", mb(self.held), "MB"),
            Measure::said("node", "memory, high water", mb(self.high_water), "MB"),
            Measure::said("node", "files open, most", to_f64(self.open_files), ""),
            Measure::said("node", "processor, mean", mean * 100.0, "% of one"),
            Measure::said("node", "processor, busiest 5 s", most * 100.0, "% of one")
                .within(
                    90.0,
                    "a node answers its asks on one thread, so near a whole processor every \
                     answer waits",
                )
                .noted(self.busiest()),
        ]
    }

    /// When the five busiest readings began, counted from the first,
    /// and each one's share: work that comes round by a clock shows
    /// as readings a like time apart.
    fn busiest(&self) -> String {
        let mut spans: Vec<(usize, f64)> = self.shares.iter().copied().enumerate().collect();
        spans.sort_by(|one, other| other.1.total_cmp(&one.1));
        let mut first: Vec<(usize, f64)> = spans.into_iter().take(5).collect();
        first.sort_by_key(|(index, _)| *index);
        let said: Vec<String> = first
            .iter()
            .map(|(index, share)| {
                format!(
                    "{:.0} s {:.0}%",
                    to_f64(*index) * SAMPLED_EVERY.as_secs_f64(),
                    share * 100.0
                )
            })
            .collect();
        format!("its five busiest began at {}", said.join(", "))
    }
}

/// Reads the node's process `pid`, where there is one, the machine's
/// processors and this bench's own process every few seconds until
/// `done`.
pub fn sampled_until(pid: Option<u32>, done: &AtomicBool) -> Sampled {
    let mut sampled = Sampled {
        alone: pid.is_none(),
        ..Sampled::default()
    };
    let mut last: Option<(Instant, f64)> = None;
    let mut machine = machine_ticks();
    let mut due = Instant::now();
    while !done.load(Ordering::Relaxed) {
        if Instant::now() < due {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        due += SAMPLED_EVERY;
        let now = Instant::now();
        if let Some(ticks) = pid.and_then(ticks) {
            if let Some((then, before)) = last {
                let seconds = now.duration_since(then).as_secs_f64();
                if seconds > 0.0 {
                    sampled
                        .shares
                        .push((ticks - before) / TICKS_A_SECOND / seconds);
                }
            }
            last = Some((now, ticks));
        }
        let read = machine_ticks();
        if let (Some((busy, all)), Some((busy_before, all_before))) = (read, machine)
            && all > all_before
        {
            sampled
                .machine
                .push((busy - busy_before) / (all - all_before));
        }
        machine = read;
        if let Some(taken) = ticks(process::id()) {
            let first = sampled.own.map_or((now, taken), |(first, _)| first);
            sampled.own = Some((first, (now, taken)));
        }
        let Some(pid) = pid else {
            continue;
        };
        sampled.held = sampled.held.max(status(pid, "VmRSS:").unwrap_or(0));
        sampled.high_water = sampled.high_water.max(status(pid, "VmHWM:").unwrap_or(0));
        let open = fs::read_dir(format!("/proc/{pid}/fd")).map_or(0, Iterator::count);
        sampled.open_files = sampled.open_files.max(open);
        if let Some(now) = moved(pid) {
            sampled.moved = Some((sampled.moved.map_or(now, |(first, _)| first), now));
        }
    }
    sampled
}

/// The processor time every process on the machine has taken and the
/// time its processors have had in all, in clock ticks, as Linux says.
fn machine_ticks() -> Option<(f64, f64)> {
    // A machine that doesn't say is passed over: no share is counted,
    // and the measure reads nothing rather than a quiet machine.
    let stat = fs::read_to_string("/proc/stat").ok()?;
    // The first line sums every processor: user, nice, system, idle,
    // waiting on a disk, then what interrupts and other guests took.
    let ticks: Vec<f64> = stat
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .take(8)
        .filter_map(|ticks| ticks.parse().ok())
        .collect();
    let all: f64 = ticks.iter().sum();
    let idle = ticks.get(3)? + ticks.get(4)?;
    Some((all - idle, all))
}

/// The bytes `pid` has read and written by every file, pipe and
/// socket, as Linux counts them.
fn moved(pid: u32) -> Option<u64> {
    // A process that has gone has no file here: its sample is passed
    // over, and what it moved stays as last read.
    let io = fs::read_to_string(format!("/proc/{pid}/io")).ok()?;
    let line = |named: &str| -> Option<u64> {
        io.lines()
            .find(|line| line.starts_with(named))?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    Some(line("rchar:")? + line("wchar:")?)
}

/// The processor time `pid` has taken, in clock ticks, its own and
/// its system calls', as Linux says.
pub fn ticks(pid: u32) -> Option<f64> {
    // A process that has gone has no file here: its sample is passed
    // over, and no time is counted for it.
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The program's name may hold spaces, and ends at the last bracket.
    let after = stat.rsplit_once(')')?.1;
    let mut fields = after.split_whitespace().skip(11);
    let user: f64 = fields.next()?.parse().ok()?;
    let system: f64 = fields.next()?.parse().ok()?;
    Some(user + system)
}

/// The line `named` of `pid`'s status, in bytes, as Linux says it in
/// kilobytes.
pub fn status(pid: u32, named: &str) -> Option<u64> {
    // A process that has gone has no file here: the most it was read
    // to hold before stands.
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = status.lines().find(|line| line.starts_with(named))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

/// `bytes` in megabytes of a million bytes, as a figure to print:
/// whole kilobytes, which a float holds exactly up to four terabytes.
pub fn mb(bytes: u64) -> f64 {
    figure(bytes / 1000) / 1000.0
}

/// `count` as a figure to print.
pub fn to_f64(count: usize) -> f64 {
    figure(u64::try_from(count).unwrap_or(u64::MAX))
}

/// `count` as a figure to print, held to what a float says exactly:
/// no count here comes near the four thousand million it stops at.
pub fn figure(count: u64) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}
