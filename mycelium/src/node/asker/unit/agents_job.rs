//! Whose job a process runs in, on a Mac, where Linux reads an
//! agent's unit off a control group ([`super::agents_unit`]).
//!
//! A Mac gives a process whose starter ended to launchd, so what a
//! session left behind has no pi among its forebears and reads by
//! them as the person's. It still runs in the job launchd started
//! its session's host or holder in ([`job`]). So the node finds the
//! processes launchd itself started in the asker's job, the first
//! of which began it, and judges by them: a job a pi host began is
//! an agent's, and so is one a node began, since a node's job holds
//! the sessions it holds, but for what stands on a line of its own
//! forebears below this node, which is read by those forebears as
//! before. A job in which no process launchd started still runs is
//! one its first process has left, and all that is left in it is
//! told as outliving it: not the person's, since nothing tells a shell
//! there from what a session left.
//!
//! Each of those processes is told by the name the machine's listing
//! gives it, as a forebear is, and not by the path its kernel names
//! its program by: a Mac's kernel names a file by whichever of its
//! names it was last found by, and a store that links equal files
//! gives a pi host's or a node's a second name that is a hash, under
//! which its job would read as the person's.
//!
//! Nothing is kept for it. A list of agents' jobs in the node's
//! memory would be lost with the node, which the sessions it holds
//! outlive, and one in a file would be an agent's own word where a
//! command can write it.
//!
//! As the rest of who asks, this fences habit and mistakes. What an
//! agent has launchd start runs in a job of its own, with a first
//! process that is neither a pi host nor a node, and reads as the
//! person's; and what a pi the person ran in a terminal leaves
//! behind stays in that terminal's job, as on Linux it stays in the
//! terminal's unit.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use super::job;
use crate::node::asker::{FOREBEARS, PI_HOST};

/// The name a node's program goes by, whatever command of it runs:
/// launchd starts each node of a machine as it. A job launchd
/// started as it for another command is read as a node's too, which
/// only ever tells its asker stricter.
const NODE: &str = "mycelium";

/// Whose the job a process runs in is, as its first process tells.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::node::asker) enum Whose {
    /// The person's, for all the job tells: a process launchd
    /// itself started in it still runs, and none of those is a pi
    /// host or a node but this node above the asker.
    Persons,
    /// An agent's, in these words.
    Agents(String),
    /// No process launchd itself started in it still runs.
    Outlived,
    /// The kernel tells no job of the asker now, or nothing of
    /// launchd.
    Untold,
}

/// Whose job process `pid` runs in, as the kernel of the machine
/// whose tools are under `root` tells it of each process `listed`
/// names, a process's name and parent by its number. One the kernel
/// tells of as launchd's own start in that job runs, whatever else
/// is read of it.
pub(in crate::node::asker) fn whose(
    root: &Path,
    pid: i32,
    listed: &HashMap<i32, (String, i32)>,
) -> Whose {
    let Some(firsts) = job::begun_by_launchd(root, pid, listed.keys().copied()) else {
        return Whose::Untold;
    };
    if firsts.is_empty() {
        return Whose::Outlived;
    }
    let own = i32::try_from(std::process::id()).ok();
    for first in firsts {
        let Some((goes, _)) = listed.get(&first) else {
            continue;
        };
        if goes == PI_HOST {
            return Whose::Agents(format!("the job of a pi host, process {first}"));
        }
        if goes == NODE && Some(first) != own {
            return Whose::Agents(format!("the job of another node, process {first}"));
        }
        if goes == NODE && !reaches(listed, pid, first) {
            let job = "this node's own job, with the node among none of its forebears";
            return Whose::Agents(job.to_owned());
        }
    }
    Whose::Persons
}

/// Whether process `pid` is `forebear` or runs below it, as `listed`
/// tells each process's parent.
fn reaches(listed: &HashMap<i32, (String, i32)>, pid: i32, forebear: i32) -> bool {
    let mut at = pid;
    for _ in 0..FOREBEARS {
        if at == forebear {
            return true;
        }
        match listed.get(&at) {
            Some((_, parent)) if *parent > 1 => at = *parent,
            _ => return false,
        }
    }
    false
}

/// How many askers that outlived their job's first process the log
/// is told of each [`OUTLIVED_SAID_IN`]: what an agent's session
/// left behind may ask over and over, and must not set how fast the
/// node's log grows.
const OUTLIVED_SAID: usize = 16;

/// The time [`OUTLIVED_SAID`] is counted in.
const OUTLIVED_SAID_IN: Duration = Duration::from_secs(60 * 60);

/// The askers the log was told of as outliving their job's first
/// process, each by the number the kernel gave it alone, and when
/// the first of them was said.
#[derive(Debug)]
struct Said {
    /// When the time now counted began.
    since: Option<Instant>,
    /// Each asker said in it.
    of: Vec<u64>,
}

impl Said {
    /// None said yet.
    const fn none() -> Self {
        Self {
            since: None,
            of: Vec::new(),
        }
    }

    /// Whether the asker the kernel numbered `unique` is to be said
    /// at `now`: it wasn't in this [`OUTLIVED_SAID_IN`], and fewer
    /// than [`OUTLIVED_SAID`] others were.
    fn says(&mut self, unique: u64, now: Instant) -> bool {
        let lapsed = |since| now.saturating_duration_since(since) >= OUTLIVED_SAID_IN;
        if self.since.is_none_or(lapsed) {
            self.of.clear();
            self.since = Some(now);
        }
        let says = self.of.len() < OUTLIVED_SAID && !self.of.contains(&unique);
        if says {
            self.of.push(unique);
        }
        says
    }
}

/// Whether the log is to be told now of the asker the kernel
/// numbered `unique`, by the node's one list of those said.
#[cfg(not(test))]
fn says(unique: u64) -> bool {
    static SAID: std::sync::Mutex<Said> = std::sync::Mutex::new(Said::none());
    SAID.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .says(unique, Instant::now())
}

/// As the node's, by a list each test's thread keeps for itself, so
/// no case spends the lines another counts on.
#[cfg(test)]
fn says(unique: u64) -> bool {
    thread_local! {
        static SAID: std::cell::RefCell<Said> = const { std::cell::RefCell::new(Said::none()) };
    }
    SAID.with_borrow_mut(|said| said.says(unique, Instant::now()))
}

/// The most letters of a program's name the log says.
const NAMED_TO: usize = 120;

/// How the log names the program `listed` so: with no control
/// character, and cut at [`NAMED_TO`] letters with the cut marked.
fn named(listed: &str) -> String {
    let plain = listed.escape_debug().to_string();
    let named: String = plain.chars().take(NAMED_TO).collect();
    let cut = if named.len() < plain.len() {
        "\u{2026}"
    } else {
        ""
    };
    format!("{named}{cut}")
}

/// Tells the log that process `pid` asked from a job its first
/// process has left, with the `program` it runs as the listing of
/// the machine whose tools are under `root` names it: once for each
/// asker, [`OUTLIVED_SAID`] of them each [`OUTLIVED_SAID_IN`]. The
/// person's own shell reads so once its terminal program has quit,
/// and the line is how such an ask is counted, since what refuses it
/// is said only where it was asked.
pub(in crate::node::asker) fn says_outlived(root: &Path, pid: i32, program: Option<&str>) {
    if !job::unique(root, pid).is_some_and(says) {
        return;
    }
    let program = program.map_or_else(|| "a program its listing doesn't name".to_owned(), named);
    said!(
        "an ask isn't read as the person's: process {pid}, running {program}, outlived the \
         program that started its job, as a shell does whose terminal program quit; a new \
         terminal window is read as the person's own"
    );
}
