//! A kind of line the links of one node say together.
//!
//! A link tells the log what it holds for the other end's machine:
//! whose word of its lines' paths it took, how many presences it
//! holds unkept, what its keeps set aside. Each is one link's line,
//! said at a pace of that link's own, and a node runs a link for
//! every machine it reaches. A kind one link says once in ten
//! minutes is said hundreds of times an hour by a node that links
//! scores of machines, each line kept on the drive by its journal.
//!
//! So the links that run beside one node say a kind together. A
//! line is said as its link wrote it where no other link of that
//! node said one of its kind within [`WITHIN`]. One that comes
//! sooner is counted and not said, and the next line said of the
//! kind ends with how many were kept from the log so, what they
//! counted in all, and the machine of the first. A link's own
//! lines keep the pace they had: one is counted only behind
//! another link's. What a link says as it ends is handed to none
//! of this, so it is said whatever the minute holds, and a link
//! that runs beside no node shares its log with no other and says
//! each of its lines. So does a link the other machine dialled:
//! it runs in a process of its own, as SSH starts it, and what
//! was last said is held by the process, so it is counted behind
//! no link and none behind it.
//!
//! One kind is of the other end's sessions, a line a session: a
//! word let go as of a session this node holds. A link says a few
//! whole in ten minutes and counts the rest
//! ([`super::presence::heard::past_few`]), and every link of a
//! node hears them as a machine's node goes, so these are said
//! together over those ten minutes, not one: each line, whole or
//! a count, and, unlike the kinds above, the count a link leaves
//! as it ends, since a node whose links end by the score would
//! say a line for each.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::messages::sent::paths::PATH_MOST;
use super::presence::heard::past_few::SAID_EVERY;
use super::{End, Paths};
use crate::store::Store;

/// How long after one link's line of a kind another link's line of
/// that kind is counted and not said.
const WITHIN: Duration = Duration::from_secs(60);

/// The kinds of line said together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Kind {
    /// Whose word of its lines' paths a link took
    /// ([`End::say_paths`]).
    Paths,
    /// How many presences a link holds unkept (`End::say_unkept`).
    Unkept,
    /// What a link's keeps set aside (`End::keep_held_back`).
    SetAside,
    /// A word of a session let go as one this node holds, or a
    /// count of them (`End::shown_or_dropped`).
    Held,
}

impl Kind {
    /// How long after one link's line of this kind another link's
    /// is counted and not said: the time a link counts its own few
    /// over, for a kind it says a few of.
    const fn within(self) -> Duration {
        match self {
            Self::Paths | Self::Unkept | Self::SetAside => WITHIN,
            Self::Held => SAID_EVERY,
        }
    }
}

/// What the links of one node last said of one kind.
#[derive(Debug)]
struct Last {
    /// When a line was said, and of which machine's link.
    said: (Instant, String),
    /// The lines kept from the log since: how many, what they
    /// counted in all, and the machine of the first.
    unsaid: Option<(usize, usize, String)>,
}

/// What was last said of each kind beside each node, by its socket.
static SAID: LazyLock<Mutex<HashMap<(PathBuf, Kind), Last>>> = LazyLock::new(Mutex::default);

/// `line` as the log is to say it at `at`, a line of `kind` that
/// counts `count`, written by the link with `other` that runs
/// beside the node at `node`: nothing where another link of that
/// node said one of the kind within its time ([`Kind::within`]),
/// and then it is counted; else the line, ending with what was
/// counted so since the last, where anything was.
fn together(
    (node, kind): (&Path, Kind),
    (other, count): (&str, usize),
    line: String,
    at: Instant,
) -> Option<String> {
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (node.to_owned(), kind);
    if let Some(last) = said.get_mut(&key)
        && last.said.1 != other
        && at.saturating_duration_since(last.said.0) < kind.within()
    {
        let (lines, all, _) = (last.unsaid).get_or_insert_with(|| (0, 0, other.to_owned()));
        *lines += 1;
        *all += count;
        return None;
    }
    let this = Last {
        said: (at, other.to_owned()),
        unsaid: None,
    };
    let Some((lines, all, first)) = said.insert(key, this).and_then(|last| last.unsaid) else {
        return Some(line);
    };
    Some(format!(
        "{line}; kept from the log since a line of this kind was last said: {lines} more by \
         this node's links, counting {all} in all, the first {first}'s"
    ))
}

/// Says `line` in the log, a line of `kind` that counts `count`,
/// written by the link with `other`, as the links beside the node
/// at `node` say that kind together ([`together`]): counted and not
/// said where another of them said one within the kind's time. A
/// link that runs beside no node says it as it is.
pub(super) fn say_beside(
    node: Option<&Path>,
    kind: Kind,
    (other, count): (&str, usize),
    line: String,
) {
    let line = match node {
        Some(node) => together((node, kind), (other, count), line, Instant::now()),
        None => Some(line),
    };
    if let Some(line) = line {
        said!("{line}");
    }
}

impl<S: Store> End<S> {
    /// Says `line` in the log, a line of `kind` that counts `count`,
    /// as the links of this end's node say that kind together
    /// ([`say_beside`]).
    pub(super) fn say_together(&self, kind: Kind, count: usize, line: String) {
        say_beside(self.node.as_deref(), kind, (&self.other, count), line);
    }

    /// Says in the log whose word of its lines' paths this end took
    /// since it last said so, and of how many it passed one over
    /// ([`Self::note_path`]): once a minute, at the keep, with the
    /// other links of its node ([`Self::say_together`]), and as the
    /// link is `ending`, left or dropped
    /// ([`Self::say_what_is_left`]), or one that ended within its
    /// minute would take a worker's word and say nothing of it.
    pub(super) fn say_paths(&mut self, ending: bool) {
        let Paths {
            lines,
            machines,
            unfit,
        } = std::mem::take(&mut self.paths);
        if lines > 0 {
            let machines: Vec<String> = machines.into_iter().collect();
            let line = format!(
                "{} takes {}'s word that {lines} of its lines went on to {} by links it runs \
                 itself, so none of them is told of as reaching nobody",
                self.here,
                self.other,
                machines.join(", ")
            );
            if ending {
                said!("{line}");
            } else {
                self.say_together(Kind::Paths, lines, line);
            }
        }
        if unfit > 0 {
            said!(
                "{} passes over the path {} named for {unfit} of its lines, each of more than \
                 {PATH_MOST} machines or holding what is no machine's name, so they are \
                 judged as lines that named none",
                self.here,
                self.other
            );
        }
    }
}
