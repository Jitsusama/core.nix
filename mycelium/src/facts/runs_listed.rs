//! The machines a machine's placer lists to place runs on, and the
//! one of them it lets go, as the file the placer keeps says them
//! and as another machine's node reads them.
//!
//! A machine that places runs on other machines keeps a list of
//! those it places on. A node that stops paid machines weighs each
//! by the machine's own record, and no such record says whether a
//! placer counts on the machine: one that stood idle between two
//! runs read as one to stop, while the placer's count still stood
//! on it. The placer says its list in a small file,
//! `runs-listed.json` in the folder of the queue's record its
//! machine's node is told of ([`Sources::told_queue`]), and that
//! node says what it reads there with its machine's facts. A node
//! told of no queue's record reads none.
//!
//! The file is the worker account's word and no measure of the
//! node's, as the runs held unplaced are ([`super::Unplaced`]):
//! only its time, the names it lists and the one it lets go are
//! read, and nothing is stopped, started or kept by its being
//! said. A placer lays it each minute, so one laid more than
//! [`SAID_WITHIN`] seconds behind the node's clock, or more than
//! [`AHEAD_MOST`] ahead of it, says nothing: a placer that stopped
//! holds no machine up and lets none go by what it left.
//!
//! The file's time is judged here and is no part of the word
//! ([`RunsListed`]). A record that moves is told to every node
//! that holds it, and a time said each minute would move a
//! placer's machine's record each minute for nothing: the same
//! list laid afresh is the same word, so the record moves by its
//! list only when the list does or when it is said no longer.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Machine, Readiness, Sources};
use crate::node::demand::names_a_machine;

/// The file's name, in the folder of the queue's record a node is
/// told of.
pub(super) const FILE: &str = "runs-listed.json";

/// The most bytes of the file that are read: a list of the most
/// machines it may name holds under a third of it.
const MOST: u64 = 64 * 1024;

/// How many seconds behind the node's clock the file's time may be
/// and still be said: five minutes, as many passes of a placer that
/// lays it each minute.
pub const SAID_WITHIN: i64 = 300;

/// How many seconds ahead of the node's clock the file's time may be
/// and still be said: two minutes, the drift of two clocks, since
/// one dated further ahead would read as fresh for as long.
pub const AHEAD_MOST: i64 = 120;

/// The most machines a list names and is still said: a list of more
/// is no word, so a record never carries more names than these.
pub const MOST_LISTED: usize = 256;

/// The machines a machine's placer lists to place runs on, and the
/// one of them it lets go. The machine's own word of itself, and
/// its worker account's before that. It holds no time: it is said
/// for as long as the placer's file is one its node reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsListed {
    /// The machines it lists, each by its name, in the order said.
    pub machines: Vec<String>,
    /// The one of them it lets go, where it lets one go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lets_go: Option<String>,
}

impl RunsListed {
    /// What the file beside the queue's record `sources` are told of
    /// says as of `now`, or none: where they are told of no such
    /// record, where no file is there, and, the log told why, where
    /// it can't be read as a list or its time is past what is said.
    pub(super) fn read(sources: &Sources, now: jiff::Timestamp) -> Option<Box<Self>> {
        let file = sources.told_queue.as_deref()?.parent()?.join(FILE);
        let said = match crate::plain_file::read_within(&file, MOST) {
            Ok(Some(held)) => said(&held, now.as_second()),
            Ok(None) => Err("holds more than 64 KiB"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            Err(_) => Err("can't be read as a plain file"),
        };
        said.map_err(|why| unsaid(&file, why)).ok().map(Box::new)
    }

    /// The lists said by those of `machines` a link reaches: one
    /// out of reach or stopped says what it said last, and a list
    /// so old may name machines its placer counts on no longer.
    pub fn reached(machines: &[Machine]) -> impl Iterator<Item = &Self> {
        let reached = |one: &&Machine| one.state == Readiness::Ready;
        let said = machines.iter().filter(reached);
        said.filter_map(|one| one.runs_listed.as_deref())
    }

    /// Why this is no list, or none where it is one: it names more
    /// than [`MOST_LISTED`], names what could be no machine, or lets
    /// go a machine it doesn't list.
    fn amiss(&self) -> Option<&'static str> {
        if self.machines.len() > MOST_LISTED {
            return Some("lists more machines than a list holds");
        }
        if !self.machines.iter().all(|name| names_a_machine(name)) {
            return Some("names what could be no machine");
        }
        let unlisted = |name: &String| !self.machines.contains(name);
        (self.lets_go.as_ref().is_some_and(unlisted)).then_some("lets go a machine it doesn't list")
    }
}

/// Tells the log that `file` says nothing and `why`, once for each
/// reason in an hour ([`super::says_unread`]): never what it holds,
/// which is a session's to write.
fn unsaid(file: &Path, why: &str) {
    let line = format!(
        "{} {why}, so this machine says no machines listed",
        file.display()
    );
    if super::says_unread(&line) {
        said!("{line}");
    }
}

/// What a placer lays in the file: the second it said it, and the
/// list as a machine's record says it.
#[derive(Deserialize)]
struct Laid {
    /// When the placer said it, in epoch seconds.
    at: i64,
    /// The machines it lists.
    machines: Vec<String>,
    /// The one of them it lets go.
    #[serde(default)]
    lets_go: Option<String>,
}

/// What `held`, the file's bytes, say as of `now` in epoch seconds,
/// or why they say nothing. A key beside the three read is passed
/// over, and one of them named twice is no word; nor are the three
/// said as a list, each by its place, which no placer lays.
fn said(held: &[u8], now: i64) -> Result<RunsListed, &'static str> {
    if held.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err("is no record");
    }
    let laid: Laid = serde_json::from_slice(held)
        .map_err(|_| "doesn't say its time and the machines it lists, each by name")?;
    let (machines, lets_go) = (laid.machines, laid.lets_go);
    let listed = RunsListed { machines, lets_go };
    let behind = now.saturating_sub(laid.at);
    if behind > SAID_WITHIN {
        return Err("was laid over five minutes ago");
    }
    if behind < -AHEAD_MOST {
        return Err("is dated ahead of this machine's clock");
    }
    listed.amiss().map_or(Ok(listed), Err)
}

/// What another node said its machine's placer lists, or none where
/// the word is in no shape known here, one that is no list
/// ([`RunsListed::amiss`]) among them: so a newer node's word costs
/// its record only this, never the whole machine. A key this build
/// doesn't know is passed over, a time among them: the node that
/// read the file judged how old it was.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<RunsListed>>, D::Error> {
    let said = crate::heard::misread::word("runs_listed", said)?;
    match crate::heard::misread::mapped::<Box<RunsListed>>("runs_listed", said) {
        Some(heard) if heard.amiss().is_some() => {
            crate::heard::misread::note("runs_listed");
            Ok(None)
        }
        heard => Ok(heard),
    }
}
