//! Whether a session ended itself, as the record its harness keeps
//! of such ends says, which refuses its regrow.
//!
//! The record is the sessions' own: any command of the account they
//! run as may write it, and the node hears none of it. So a line
//! there proves nothing either way. An `end` by `itself` is a reason
//! to refuse, and a later `carried-on` line, which a session writes
//! where it didn't close after all, takes that reason back.
//!
//! KNOWN. A cell that isn't strictly fenced may so regrow a session
//! that quit on purpose, within the day its line lies aside, by
//! laying one `carried-on` line after that session's end. Reading
//! `end` lines alone would close that and leave every session that
//! took an end back and lives on in its hold regrown by nothing, the
//! loss a regrow is for. What closes it and keeps the regrow is the
//! session saying to its node, over its own connection, that it
//! carries on, which no line here stands in for.

use std::fs;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::node::Shared;
use crate::store::Store;

/// The record a harness keeps of its sessions' own ends, within the
/// state folder of the account its sessions run as.
const FALLOW: &str = "pi/agentic-harness.pi/fallow";

/// The most days of that record read, the newest, and the most
/// bytes read of one day, its end.
const DAYS_MOST: usize = 16;
const DAY_MOST: u64 = 8 << 20;

/// When the session `id` ended itself, where the record in `folder`
/// says it did and hasn't taken that back since `since`, when its
/// hold began: the newest of its lines, by the instant each says,
/// among the kinds `end` and `carried-on` is an end by `itself`, no
/// older than `since`. An end older than the hold is one the session
/// was begun again after, by a hand, and refuses nothing.
///
/// The record is a file a day, named for the day of its lines'
/// instants, a line a JSON object. Only the days from the hold's own
/// on are read, the newest [`DAYS_MOST`] of them, each through no
/// link and no further back than its last [`DAY_MOST`] bytes; a line
/// that reads as no object, names another session or says no instant
/// is passed over. A folder that isn't there says nobody ended.
///
/// What it gives: a session that quit as it was asked to is begun
/// again by no regrow, for as long as no later line of the record
/// takes that end back, as this file opens by saying.
pub(super) fn ended_itself(
    folder: &Path,
    id: &str,
    since: Option<jiff::Timestamp>,
) -> Option<jiff::Timestamp> {
    // The day before too: a line is filed by its own instant, and the
    // hold's is another clock's.
    let from = since.map(|since| {
        let before = since - jiff::SignedDuration::from_hours(24);
        before.to_string().chars().take(10).collect::<String>()
    });
    let mut days: Vec<String> = fs::read_dir(folder)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            name.strip_suffix(".jsonl")
                .is_some_and(|day| day.len() == 10)
        })
        .filter(|name| from.as_deref().is_none_or(|from| &name[..10] >= from))
        .collect();
    days.sort_unstable();
    let newest = days.len().saturating_sub(DAYS_MOST);
    let mut last: Option<(jiff::Timestamp, bool)> = None;
    for day in &days[newest..] {
        for line in day_read(&folder.join(day)).lines() {
            let Ok(Value::Object(said)) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let word = |key: &str| said.get(key).and_then(Value::as_str);
            let (Some(kind @ ("end" | "carried-on")), Some(at)) = (word("kind"), word("at")) else {
                continue;
            };
            let Ok(at) = at.parse::<jiff::Timestamp>() else {
                continue;
            };
            if word("session") != Some(id) || last.is_some_and(|(newest, _)| at < newest) {
                continue;
            }
            last = Some((at, kind == "end" && word("by") == Some("itself")));
        }
    }
    let (at, ended) = last?;
    (ended && since.is_none_or(|since| at >= since)).then_some(at)
}

/// The whole lines among the last [`DAY_MOST`] bytes of the day's
/// file at `path`, read through no link and only from a plain file;
/// nothing where it reads as none.
fn day_read(path: &Path) -> String {
    let flags = rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK;
    let opened = fs::OpenOptions::new()
        .read(true)
        .custom_flags(i32::try_from(flags.bits()).unwrap_or_default())
        .open(path);
    let Ok(mut file) = opened else {
        return String::new();
    };
    let Some(long) = (file.metadata().ok())
        .filter(fs::Metadata::is_file)
        .map(|about| about.len())
    else {
        return String::new();
    };
    let cut = long > DAY_MOST;
    if cut && file.seek(SeekFrom::Start(long - DAY_MOST)).is_err() {
        return String::new();
    }
    let mut said = Vec::new();
    if file.take(DAY_MOST).read_to_end(&mut said).is_err() {
        return String::new();
    }
    let said = String::from_utf8_lossy(&said);
    // The first line of a file read from within it is a part of one.
    let whole = match (cut, said.split_once('\n')) {
        (true, Some((_, rest))) => rest,
        (true, None) => "",
        (false, _) => &said,
    };
    whole.to_owned()
}

impl<S: Store> Shared<S> {
    /// The record its harness keeps of its sessions' own ends
    /// ([`FALLOW`]): within the state folder of the account this
    /// machine launches sessions as, where that is another than the
    /// node's, and else of the node's own.
    pub(super) fn fallow(&self) -> Option<PathBuf> {
        let state = match &self.launches_home {
            Some(home) => home.join(".local/state"),
            None => (std::env::var_os("XDG_STATE_HOME").map(PathBuf::from))
                .filter(|state| state.is_absolute())
                .or_else(|| Some(std::env::home_dir()?.join(".local/state")))?,
        };
        Some(state.join(FALLOW))
    }
}
