//! What a machine tells of the process that asks: whose it is, as
//! its forebears say, as a listing of the machine's tools tells
//! them where the kernel keeps no folder of its processes, and
//! whether one told so may speak as the person.
//!
//! A listing's forebears say too little of a process whose starter
//! ended, which a Mac gives to launchd: so where a Mac's kernel
//! tells the job a process runs in, one its forebears tell as the
//! person's is read by its job as well ([`agents_job`]).

use std::collections::HashMap;
use std::path::Path;

use super::unit::{agents_job, job};
use super::{Asked, FOREBEARS, PI, PI_HOST};

/// What a machine tells of the process that asks.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// It runs as an agent, in this unit or below this pi.
    Agent(String),
    /// It is the person's own.
    Person,
    /// Nothing could be read of it, or of a forebear.
    Untold,
    /// The machine's tool wasn't asked of it, or couldn't be heard
    /// ([`Asked::Unasked`]): untold for now, by the node's own lack.
    Unasked,
    /// It outlived the process launchd started its job with, as a
    /// Mac's kernel tells it: not the person's, since nothing tells the
    /// person's shell there from what an agent's session left.
    Outlived,
}

/// What a refusal says of an asker told as [`Told::Outlived`], before
/// what it can't do.
pub(super) const OUTLIVED: &str = "this asks from a shell that outlived the program that \
                                   started it, so it isn't read as the person's";

/// How a refusal of an asker told as [`Told::Outlived`] ends: on what
/// is read as the person's.
pub(super) const READ_AS_THE_PERSONS: &str = "a new terminal window is read as the person's own";

/// What a machine that tells of its processes by its tools, found
/// under `root`, tells of process `pid`, by what came of asking its
/// `ps` for each process's id, parent and name; and, of one those
/// tell as the person's where the machine's kernel tells jobs, by
/// the job it runs in.
pub(super) fn told_as_listed(root: &Path, pid: i32, listed: Asked) -> Told {
    match listed {
        Asked::Wrote(listed) => {
            let listed = listing(&String::from_utf8_lossy(&listed));
            let told = forebears(pid, |process| listed.get(&process).cloned());
            if told != Told::Person || !job::tells_jobs(root) {
                return told;
            }
            match agents_job::whose(root, pid, &listed) {
                agents_job::Whose::Persons => Told::Person,
                agents_job::Whose::Agents(job) => Told::Agent(job),
                agents_job::Whose::Untold => Told::Untold,
                agents_job::Whose::Outlived => {
                    let program = listed.get(&pid).map(|(name, _)| name.as_str());
                    agents_job::says_outlived(root, pid, program);
                    Told::Outlived
                }
            }
        }
        Asked::Nothing => Told::Untold,
        Asked::Unasked => Told::Unasked,
    }
}

/// Whether what claims the person may be said by an asker `told` so,
/// as [`super::may_say`] says of each.
pub(super) fn says_as(told: Told) -> Result<bool, String> {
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
        Told::Outlived => Err(format!(
            "{OUTLIVED} and can't speak as the person: {READ_AS_THE_PERSONS}"
        )),
    }
}

/// What `process`, a lookup of a process's name and parent, tells of `pid`
/// by its forebears: an agent's below a process named pi, the person's
/// once the chain ends without one.
pub(super) fn forebears(pid: i32, process: impl Fn(i32) -> Option<(String, i32)>) -> Told {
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

/// Each process's name and parent, by its id, as `ps -axo
/// pid=,ppid=,comm=` lists them: a Mac's `comm` is the program's whole
/// path, spaces and all, so its name is what follows the last slash. A
/// `node` in a folder named [`PI_HOST`] is the pi host's own, and goes by
/// that name, so it is told from every other node program.
pub(super) fn listing(listed: &str) -> HashMap<i32, (String, i32)> {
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
