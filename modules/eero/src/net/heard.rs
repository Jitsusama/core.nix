//! net's record as the Home Network's rows hear it: what it says, how it
//! stands (fresh, old, gone or unreadable), and what the journal is told
//! when it comes to stand otherwise, so a net that stopped never reads as
//! one finding nothing wrong.

use std::io::ErrorKind;
use std::path::Path;
use std::time::Instant;

use serde_json::Value;

use super::Said;

/// What the rows draw of net's record: the worst it finds, which the map
/// says, and what it tells of the devices it reads over their own
/// interfaces, and whether it has gone quiet, its record unwritten too
/// long to trust. Nothing while net doesn't run or there's no map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Net {
    pub worst: Option<String>,
    pub devices: Said,
    pub quiet: bool,
}

/// What's drawn while net is heard saying nothing.
pub static NOTHING_HEARD: Net = Net {
    worst: None,
    devices: Said::NOTHING,
    quiet: false,
};

/// The schema net names its record by, so a record of another, as a
/// later net's beside a daemon not yet restarted, is refused rather than
/// read as finding nothing wrong.
const SCHEMA: &str = "net.network/1";

/// How many characters of a schema not net's the journal quotes, so a
/// record can't write a line of any length under eero's name.
const QUOTED: usize = 40;

/// How a look's read of net's record went: `Whole`, read as net's;
/// `Absent`, not there, as where net doesn't run or its record went
/// between the look's glance and its read; or `Unread`, there but not to
/// be read as net's, and why.
#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    Whole,
    Absent,
    Unread(String),
}

/// How net's record stands: `old`, past `super::STALE_AFTER` unwritten;
/// `lost`, gone after it was there, as when its folder is cleared under
/// a live net, which writes it again within the minute (a stopped net
/// leaves its record, which goes old), or between a look's glance and
/// its read; or `unread`, there but not to be read as net's. Each way
/// net is quiet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Standing {
    pub old: bool,
    pub lost: bool,
    pub unread: bool,
}

impl Standing {
    pub fn quiet(self) -> bool {
        self.old || self.lost || self.unread
    }
}

/// What the journal says when net's record stands otherwise than at the
/// last look: that it went quiet, that it's gone, or that it's back
/// after any way of going quiet; nothing while it stands as it did, nor
/// at a first look that finds it fresh or none. One that can't be read
/// says why itself (`heard`).
#[derive(Debug, PartialEq, Eq)]
pub enum Flip {
    Old,
    Gone,
    Back,
}

pub fn flip(was: Standing, now: Standing) -> Option<Flip> {
    if now.old && !was.old {
        Some(Flip::Old)
    } else if now.lost && !was.lost {
        Some(Flip::Gone)
    } else if !now.quiet() && was.quiet() {
        Some(Flip::Back)
    } else {
        None
    }
}

/// How long a record has stood unwritten at `awake`, in seconds: `aged`
/// as it was when `seen`, and older by the time the machine has been
/// awake since. net asks nothing while the machine sleeps, nor stamps a
/// record, so after a night's suspend its record is hours old by the
/// wall clock yet written again within the minute; aged awake, a live
/// net never reads as stopped.
pub fn stood(aged: u64, seen: Instant, awake: Instant) -> u64 {
    aged + awake.saturating_duration_since(seen).as_secs()
}

/// What net's record at `record` says, read once for both the worst and
/// the devices, and how the read went; nothing while there's no record
/// to read, since net may not run here, quiet where it was there before,
/// or `there` at this look's own glance, so one gone between the two
/// reads as gone. A `quiet` record says its devices as not answering and
/// no worst, since what net found worst before it stopped isn't what's
/// worst now, and says net quiet, so the map doesn't read as all clear.
pub fn heard(record: &Path, quiet: bool, there: bool) -> (Net, Read) {
    let unknown = Net {
        quiet: true,
        ..Net::default()
    };
    // net writes its record whole, by a rename, so one that's there and
    // can't be read is barred or isn't net's, and what net finds is
    // unknown: it's said, and reads as quiet, never as the all-clear.
    let text = match std::fs::read_to_string(record) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (
                Net {
                    quiet: quiet || there,
                    ..Net::default()
                },
                Read::Absent,
            );
        }
        Err(error) => return (unknown, Read::Unread(error.to_string())),
    };
    let record = match serde_json::from_str::<Value>(&text) {
        Ok(record) => record,
        Err(error) => return (unknown, Read::Unread(format!("it isn't JSON: {error}"))),
    };
    if let Some(why) = not_nets(&record) {
        return (unknown, Read::Unread(why));
    }
    let devices = Said::read(&record);
    let net = if quiet {
        Net {
            worst: None,
            devices: devices.unanswering(),
            quiet: true,
        }
    } else {
        Net {
            worst: worst(&record),
            devices,
            quiet: false,
        }
    };
    (net, Read::Whole)
}

/// Why `record` isn't to be read as net's, or nothing where it is: it
/// names another schema, quoted and cut to `QUOTED` characters, so a
/// later net is told from a stray file and a schema holding a newline
/// writes no line of its own; or its concerns aren't net's list of kinds
/// and words, which would otherwise read as nothing worth a look.
fn not_nets(record: &Value) -> Option<String> {
    let schema = &record["schema"];
    if schema != SCHEMA {
        return Some(match schema.as_str() {
            Some(named) if named.chars().count() > QUOTED => format!(
                "it names its schema {:?}, cut short, where net's is {SCHEMA}",
                named.chars().take(QUOTED).collect::<String>()
            ),
            Some(named) => format!("it names its schema {named:?}, where net's is {SCHEMA}"),
            None => format!("it names no schema, where net's is {SCHEMA}"),
        });
    }
    let listed = record["concerns"].as_array().is_some_and(|concerns| {
        concerns
            .iter()
            .all(|concern| concern["kind"].is_string() && concern["says"].is_string())
    });
    (!listed).then(|| "its concerns aren't a list of kinds and what each says".to_owned())
}

/// The worst of what net finds worth a look in its record, in net's
/// words: the first of its concerns, which net lists worst first, but
/// the internet's ceilings, which are the line's speed rather than a
/// fault (net's own view says them apart). None while there's none.
fn worst(record: &Value) -> Option<String> {
    record["concerns"]
        .as_array()?
        .iter()
        .find(|concern| concern["kind"] != "ceiling")?["says"]
        .as_str()
        .map(str::to_owned)
}

#[cfg(test)]
#[path = "heard_tests.rs"]
mod tests;
