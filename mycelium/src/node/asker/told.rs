//! What a machine tells of the process that asks: whose it is, as
//! its forebears say, as a listing of the machine's tools tells
//! them where the kernel keeps no folder of its processes, and
//! whether one told so may speak as the person.

use std::collections::HashMap;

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
}

/// What a machine that tells of its processes by its tools tells of
/// process `pid`, by what came of asking its `ps` for each process's
/// id, parent and name.
pub(super) fn told_as_listed(pid: i32, listed: Asked) -> Told {
    match listed {
        Asked::Wrote(listed) => {
            let listed = listing(&String::from_utf8_lossy(&listed));
            forebears(pid, |process| listed.get(&process).cloned())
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
