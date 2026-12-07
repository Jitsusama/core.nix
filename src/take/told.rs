//! What a node tells of each take it is asked, and what it keeps from
//! telling.
//!
//! A take has a new build run on a machine, so each node that is asked
//! one says so in its log, a line as it is asked and a line as it ends:
//! the build, the machine to take it, and who asked, as the kernel says
//! of the process at its socket. The node that was asked by a session
//! names that session's process, account and control group, which is
//! its unit; the node that takes names its link's end, and the machine
//! that end says it asks for. Read together, the two say which process
//! on which machine had a build run on another.
//!
//! What nix and the harness's unit say of a build they refuse crosses
//! the link to whoever asked. A cache's address may hold a secret, as
//! the account before its host or the values after its `?`, so each is
//! left out before the words go anywhere.

use std::fmt;
use std::path::Path;

use super::Take;
use crate::wire::{Reply, Response};

/// How much of any one thing a line says, so a line stays one a log
/// keeps.
const MOST: usize = 1024;

/// What stands where a secret was.
const LEFT_OUT: &str = "-";

/// Who asked a node's socket for a take, as the kernel says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asker {
    /// Its process, or none where the kernel names none.
    pub pid: Option<i32>,
    /// The account it runs as.
    pub uid: Option<u32>,
    /// Its control group, which names its unit; none where the machine
    /// tells none, as a Mac.
    pub group: Option<String>,
    /// The machine it says it asks for, which a link's end does.
    pub from: Option<String>,
}

impl Asker {
    /// The asker the kernel names as the process `pid` of the account
    /// `uid`, with its control group as `procs` tells it, where the
    /// machine has such a folder, asking for `from` where it says so.
    #[must_use]
    pub fn of(
        (pid, uid): (Option<i32>, Option<u32>),
        procs: Option<&Path>,
        from: Option<String>,
    ) -> Self {
        let group = pid
            .zip(procs)
            .and_then(|(pid, procs)| {
                std::fs::read_to_string(procs.join(pid.to_string()).join("cgroup")).ok()
            })
            .and_then(|groups| grouped(&groups));
        Self {
            pid,
            uid,
            group,
            from,
        }
    }
}

/// The control group `groups` names: the one line a machine with one
/// tree of groups writes, or the first of several.
fn grouped(groups: &str) -> Option<String> {
    let group = groups
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .or_else(|| groups.lines().next())?;
    Some(group.to_owned())
}

impl fmt::Display for Asker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.pid {
            Some(pid) => write!(f, "pid {pid}")?,
            None => f.write_str("a process the kernel doesn't name")?,
        }
        match self.uid {
            Some(uid) => write!(f, ", uid {uid}")?,
            None => f.write_str(", of an account it doesn't name")?,
        }
        match &self.group {
            Some(group) => write!(f, ", in {}", plain(group))?,
            None => f.write_str(", in no control group that can be read")?,
        }
        match &self.from {
            Some(from) => write!(f, ", for {}", plain(from)),
            None => Ok(()),
        }
    }
}

/// The line a node logs as `asker` asks it to have `machine` take
/// `take`, and that the take asks for the build to go onward where it
/// does, since such a take restarts more than the machine it names.
#[must_use]
pub fn asked(asker: &Asker, machine: &str, take: &Take) -> String {
    format!(
        "take asked of {}: {} at {}{}, by {asker}",
        plain(machine),
        take.kind,
        plain(&take.path.display().to_string()),
        if take.onward { ", to go onward" } else { "" },
    )
}

/// The line a node logs as the take `asker` asked of `machine` ends,
/// as `reply` answers it.
#[must_use]
pub fn ended(asker: &Asker, machine: &str, take: &Take, reply: &Reply) -> String {
    format!(
        "take of {} ended: {} at {}, by {asker}: {}",
        plain(machine),
        take.kind,
        plain(&take.path.display().to_string()),
        outcome(reply),
    )
}

/// How a take ended, as `reply` answers it, in words for one line of a
/// log. The machine asked chose each word of its answer, how it ended
/// as much as why, so each is said plain ([`plain`]).
#[must_use]
pub fn outcome(reply: &Reply) -> String {
    match reply {
        Ok(Response::Taken(taken)) => {
            let said = |key: &str| taken.get(key).and_then(serde_json::Value::as_str);
            match (said("ended"), said("why")) {
                (Some(ended), Some(why)) => format!("{}: {}", plain(ended), plain(why)),
                (Some(ended), None) => plain(ended),
                (None, _) => "answered without saying how".to_owned(),
            }
        }
        Ok(_) => "answered as no take is".to_owned(),
        Err(why) => format!("refused: {}", plain(why)),
    }
}

/// What the end of a link says in its own log of the `take` the other
/// machine asked this one, as `between` names the two, `refused` in
/// words of this build's own where it was.
///
/// That log is read a line at a time by the machine that dialled the
/// link, for words that say its key was turned away. So nothing an
/// asker chose is said in it: the path only where it is spelled as a
/// store path is ([`super::spelled`]), which holds none of those words.
#[must_use]
pub fn handed((other, here): (&str, &str), take: &Take, refused: Option<&str>) -> String {
    let path = match super::spelled(&take.path) {
        Ok(()) => take.path.display().to_string(),
        Err(_) => "a path spelled as no store path is".to_owned(),
    };
    let refused = refused.map_or_else(String::new, |why| format!(", refused: {why}"));
    format!(
        "{other} asked {here} to take {} at {path}{refused}",
        take.kind
    )
}

/// What a node's log says as it restarts on the build `take` names,
/// and of the room's mark where a room beside it passed the build on
/// and `stays` says the mark holds all the same
/// ([`super::passed::stays`]). The mark is read last just before the
/// link is pointed, the read this names as each refusal names its
/// own, and whoever laid it after that reads here that it came too late,
/// where the line alone would read as a mark passed over. It says
/// what that read found, and not when the mark came: one that can't
/// be looked at now holds too, and may be no mark laid at all.
#[must_use]
pub fn restarts(take: &Take, stays: Option<String>) -> String {
    let late = stays.map_or_else(String::new, |stays| {
        format!(
            ", though {stays}; the read before the link was pointed found none, so that \
             holds the next build passed on and not this one"
        )
    });
    format!(
        "mycelium: took {}, and restarts on it{late}",
        take.path.display()
    )
}

/// `said` as one line of a log: nothing in it ends a line or moves
/// within one, and no more than [`MOST`] of it is kept.
#[must_use]
pub fn plain(said: &str) -> String {
    said.chars()
        .take(MOST)
        .map(|letter| if letter.is_control() { ' ' } else { letter })
        .collect()
}

/// `words` with what each address in them may hold in secret left out:
/// the account before its host, and each value after its `?`.
#[must_use]
pub fn without_secrets(words: &str) -> String {
    let lines: Vec<String> = words
        .lines()
        .map(|line| {
            let words: Vec<String> = line.split(' ').map(bare).collect();
            words.join(" ")
        })
        .collect();
    lines.join("\n")
}

/// `word` as it was, or where it is an address, with no account before
/// its host and no value after its `?`.
fn bare(word: &str) -> String {
    // What closes a quoted address, as nix writes one, is kept.
    let address = word.trim_end_matches(['\'', '"', ':', ',', ';', ')', '.']);
    let closes = &word[address.len()..];
    let Some((scheme, rest)) = address.split_once("://") else {
        return word.to_owned();
    };
    let (host, after) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let host = host
        .rsplit_once('@')
        .map_or_else(|| host.to_owned(), |(_, host)| format!("{LEFT_OUT}@{host}"));
    let after = match after.split_once('?') {
        Some((path, values)) => {
            let values: Vec<String> = values
                .split('&')
                .map(|value| {
                    value.split_once('=').map_or_else(
                        || LEFT_OUT.to_owned(),
                        |(key, _)| format!("{key}={LEFT_OUT}"),
                    )
                })
                .collect();
            format!("{path}?{}", values.join("&"))
        }
        None => after.to_owned(),
    };
    format!("{scheme}://{host}{after}{closes}")
}
