//! The runs a machine holds for placing on others, as the file its
//! placer keeps says them and as another machine's node reads them.
//!
//! A machine that places runs on other machines may hold some it has
//! sent to no door yet. No machine's queue shows those, so whatever
//! weighs whether the machines that cost money carry their work
//! ([`crate::balance`]) would read a realm with runs waiting as one
//! with machines to spare. The placer says them in a small file in
//! mycelium's folder of the data home, beside the queue's record a
//! door keeps there ([`Sources::found_queue`]), and the machine's
//! node says what it reads there with its machine's facts.
//!
//! The file is the worker account's word and no measure of the
//! node's, as a queue's record another account keeps is: only its
//! shape, its time, its three counts and how many machines its own
//! count is short by are read, and nothing is placed, started or
//! opened by it, so what reads it weighs it as a session's. A file its placer stopped keeping would speak for as
//! long as it lay there, so one laid more than [`SAID_WITHIN`]
//! seconds behind the node's clock, or more than [`AHEAD_MOST`]
//! ahead of it, says nothing.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::Sources;

/// The file's name, in the folder a door keeps its queue's record in.
pub(super) const FILE: &str = "unplaced.json";

/// The shape of the file this reads.
const SHAPE: u64 = 1;

/// The most bytes of the file that are read: a placer writes a few
/// hundred, with whatever it keeps beside the counts read here.
const MOST: u64 = 64 * 1024;

/// How many seconds behind the node's clock the file's time may be
/// and still be said: an hour. A placer lays it at each pass, a few
/// minutes apart, and what reads the word takes one older than ten
/// minutes as stale; past the hour its placer has stopped, and its
/// last word would otherwise hold machines up for as long as the
/// file lay there.
pub const SAID_WITHIN: i64 = 3600;

/// How many seconds ahead of the node's clock the file's time may be
/// and still be said: two minutes, the drift of two clocks, since
/// one dated further ahead would read as fresh for as long.
pub const AHEAD_MOST: i64 = 120;

/// The runs a machine holds for placing on others: those it has sent
/// to no door yet that a machine more would take, as its placer
/// counts them. The machine's own word of itself, and its worker
/// account's before that.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unplaced {
    /// When its placer said it, as an RFC 3339 time.
    pub said_at: String,
    /// How many runs it holds so.
    pub runs: u32,
    /// The cores of those runs, each as its placer counts it at a
    /// door, summed.
    pub cores: u32,
    /// How long the one that has waited longest has waited, in
    /// seconds.
    pub longest_seconds: u64,
    /// How many machines more its own count says its runs need than
    /// it lists to place on, nought where it lists enough; none
    /// where it keeps no such count. A reader holds what it says of
    /// machines more to this, so the figure a person reads and the
    /// count that starts machines say one number: it can lower that
    /// figure and never raise it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machines_short: Option<u32>,
}

impl Unplaced {
    /// What the file beside the queue's record `sources` look for
    /// says as of `now`, or none: where they look for no such
    /// record, where no file is there, and, the log told why, where
    /// it can't be read as one of this shape or its time is past
    /// what is said.
    pub(super) fn read(sources: &Sources, now: jiff::Timestamp) -> Option<Box<Self>> {
        let file = sources.found_queue.as_deref()?.parent()?.join(FILE);
        let said = match crate::plain_file::read_within(&file, MOST) {
            Ok(Some(held)) => said(&held, now.as_second()),
            Ok(None) => Err("holds more than 64 KiB"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            Err(_) => Err("can't be read as a plain file"),
        };
        said.map_err(|why| unsaid(&file, why)).ok().map(Box::new)
    }
}

/// Tells the log that `file` says nothing and `why`, once for each
/// reason in an hour ([`super::says_unread`]): never what it holds,
/// which is a session's to write.
fn unsaid(file: &Path, why: &str) {
    let line = format!(
        "{} {why}, so this machine says no runs held unplaced",
        file.display()
    );
    if super::says_unread(&line) {
        said!("{line}");
    }
}

/// What `held`, the file's bytes, say as of `now` in epoch seconds,
/// or why they say nothing. Its shape is read first, so a file whose
/// parts have changed is said as of another shape; a key beside
/// those read is passed over, and one of them named twice is no
/// word. How many machines its count is short by is read apart, so
/// a file that says it in no way read here still says its runs.
fn said(held: &[u8], now: i64) -> Result<Unplaced, &'static str> {
    #[derive(Deserialize)]
    struct Shape {
        v: u64,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Laid {
        at: i64,
        runs: u32,
        cores: u32,
        longest_seconds: u64,
    }
    #[derive(Deserialize)]
    struct Counted {
        need: u32,
        listed: u32,
    }

    let shape: Shape = serde_json::from_slice(held).map_err(|_| "says no shape")?;
    if shape.v != SHAPE {
        return Err("is of another shape than this node reads");
    }
    let laid: Laid = serde_json::from_slice(held)
        .map_err(|_| "doesn't say its time and its three counts, each whole")?;
    let behind = now.saturating_sub(laid.at);
    if behind > SAID_WITHIN {
        return Err("was laid over an hour ago");
    }
    if behind < -AHEAD_MOST {
        return Err("is dated ahead of this machine's clock");
    }
    let said_at = jiff::Timestamp::from_second(laid.at).map_err(|_| "says a time that is none")?;
    Ok(Unplaced {
        said_at: said_at.to_string(),
        runs: laid.runs,
        cores: laid.cores,
        longest_seconds: laid.longest_seconds,
        machines_short: (serde_json::from_slice::<Counted>(held).ok())
            .map(|counted| counted.need.saturating_sub(counted.listed)),
    })
}

/// What another node said its machine holds unplaced, or none where
/// the word is in no shape known here, one whose time is no instant
/// among them: so a newer node's word costs its record only this,
/// never the whole machine. A key this build doesn't know is passed
/// over. How old its time is isn't judged here: a reader weighs it
/// against the moment it reads. It is held boxed, as a record's
/// other rare words are, so a record of a machine that says none
/// pays a pointer for it.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Unplaced>>, D::Error> {
    let said = crate::heard::misread::word("unplaced", said)?;
    match crate::heard::misread::mapped::<Box<Unplaced>>("unplaced", said) {
        Some(heard) if heard.said_at.parse::<jiff::Timestamp>().is_err() => {
            crate::heard::misread::note("unplaced");
            Ok(None)
        }
        heard => Ok(heard),
    }
}
