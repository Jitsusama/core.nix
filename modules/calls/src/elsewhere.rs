//! Whether a call is on on another of the person's machines, as each
//! machine's mycelium node says: a call carried from one machine to the
//! laptop beside it is the same person's call, and whatever mustn't cut
//! one here mustn't cut it there either. A switch went ahead mid-call on
//! 18 November, the call moved to a Mac, because a-call-is-on heard only
//! this machine's sound server.
//!
//! Every node runs a-call-is-on, asked about its own machine alone
//! (`--here`), as a probe, and says what it answered as `reached.call` in
//! its machine's record, beside the probes it declares; every node of a
//! realm hears its peers' records (modules/mycelium). [`judge`] reads
//! those records:
//!
//! - a fresh record whose `reached.call` is a literal `true` is a call;
//! - a fresh one that declares the call probe but holds no yes or no, as
//!   when the probe couldn't tell, is untold;
//! - a fresh one that declares no call probe, as a machine on a core
//!   from before the probe or one declaring nothing, is unseen;
//! - a record older than [`FRESH`], a machine asleep, off or away, is no
//!   call, so a closed laptop holds nothing back;
//! - a record dated a minute or more ahead of this machine's clock, or
//!   with no time it can read, is undated, since how old it is can't be
//!   told.
//!
//! A machine's name keeps only a host name's letters, digits, dots, dashes
//! and underscores, and one that then doesn't open with a letter or digit
//! is no name, so no record steers or hides itself in the terminal or the
//! day it's named in, sets the priority of a journal line it opens, reads
//! as two machines, or none, in a list of them, or takes another's name by
//! a dash, dot or underscore opening it. This machine's own record is
//! known by its name as written alone, as the node writes it: its host
//! name up to the first dot. So no peer whose name merely holds to the
//! same, or to its whole host name, is passed over for it; such a peer is
//! under no name, since it can't be named apart from this machine. So are
//! two records in one node's answer written as this machine, of any age,
//! since a node lists its own machine once, measured as it answers, and
//! drops any other of its name, so which is its own can't be told.
//!
//! A record under no name still counts when it says a call is on, since
//! no switch may cut a call for want of a name to say it under. One that
//! is untold, unseen or undated is counted, by record, there being no
//! name to count machines by, so one machine in two realms counts twice.
//! Neither takes a named machine's place. At most [`MACHINES_AT_MOST`] machines are kept,
//! so no answer names as many as it likes; a call past them still counts,
//! and a machine past them on no call is passed over unremarked.
//!
//! Untold, unseen and undated machines, and a node here that won't answer, are
//! named rather than waited on: whatever asks counts can't tell as busy
//! with no end, so one broken peer, or a wedged node, would hold every
//! switch for ever, the one that would mend it included. Only this
//! machine's own sound server not answering is can't tell.
//!
//! This machine's own record is passed over, since its sound server
//! already says; the probe asking only here is what keeps two machines
//! from each holding the other's call up for ever.

use serde_json::Value;
use std::collections::BTreeMap;

/// How old a record may be, in seconds, and still be read: three of the
/// node's minutes, so one late measure doesn't drop a call, while a
/// machine gone quiet stops counting within a few minutes. jobs-sorter's
/// brake reads records the same way (modules/slices/jobs-sorter).
pub const FRESH: i64 = 180;

/// What the records of the other machines say, each machine named once
/// under the strongest thing any of its records says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// Machines whose fresh record says a call is on.
    pub calls: Vec<String>,
    /// Whether a fresh record under no name says a call is on: a call, but
    /// of no machine that can be named.
    pub nameless_call: bool,
    /// Machines whose fresh record says no call is on: heard well, so
    /// whatever went unheard of them has mended.
    pub no_call: Vec<String>,
    /// Machines whose fresh record declares the call probe but holds no
    /// yes or no.
    pub untold: Vec<String>,
    /// Machines whose fresh record declares no call probe.
    pub unseen: Vec<String>,
    /// Machines whose record is dated ahead of this machine's clock, or
    /// carries no time it can read.
    pub undated: Vec<String>,
    /// Why each node here that didn't answer couldn't, naming its socket.
    pub unanswered: Vec<String>,
    /// How many nodes here answered.
    pub answered: usize,
    /// How many machines past the first [`MACHINES_AT_MOST`] were passed
    /// over unnamed, each by its strongest record: none of them a call or
    /// on none.
    pub unnamed: usize,
    /// How many records under no name are untold, unseen or undated, each
    /// counted, since a machine can't be told from another without one.
    pub nameless: usize,
    /// Whether a node's list held more than one record written as this
    /// machine, so none was passed over as its own and each counted under
    /// no name: the cause of what's said of them there, which no name of
    /// a peer's says.
    pub here_twice: bool,
}

/// What this machine's nodes under `runtimes` hear of its peers now, on
/// Linux (src/nodes.rs), each node asked whatever another said.
#[cfg(target_os = "linux")]
#[must_use]
pub fn hear(runtimes: &std::path::Path) -> Heard {
    let asked = crate::nodes::answers(runtimes);
    // mycelium names a machine by its kernel hostname, read as lossily as
    // the node reads it, so one not in UTF-8 is still known; one that
    // can't be read is none, which knows no record as this machine's.
    let here = std::fs::read("/proc/sys/kernel/hostname")
        .map(|name| String::from_utf8_lossy(&name).trim().to_owned())
        .unwrap_or_default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0));
    Heard {
        unanswered: asked.unanswered,
        answered: asked.answers.len(),
        ..judge(&asked.answers, &here, now)
    }
}

/// What one machine's records say, weakest first, so the strongest of
/// its realms' records wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Said {
    Undated,
    Unseen,
    Untold,
    NoCall,
    Call,
}

/// The most characters of a machine's name kept, a host name's most: a
/// longer one is cut there, so no record can make a fault or a line as
/// long as it likes.
const NAMED_IN: usize = 64;

/// The most machines the records may name: a person's realms hold a
/// handful, so more says something lists what isn't theirs.
pub const MACHINES_AT_MOST: usize = 64;

/// What the nodes' answers to a `Machines` request say of every machine
/// but the one whose host name is `here`, `now` in seconds since the
/// epoch. An answer that isn't a node's list of machines says nothing;
/// the caller counts a node that couldn't answer.
pub fn judge(answers: &[Value], here: &str, now: i64) -> Heard {
    // A node goes by its host name up to the first dot, unless it was
    // named otherwise, which core never does.
    let own = here.split_once('.').map_or(here, |(short, _)| short);
    let held_here = host_name(own);
    // What the kernel calls it whole, which no node's name can be, since a
    // mesh name holds no dot: a record so written can't be told from it.
    let held_whole = host_name(here);
    let mut machines: BTreeMap<String, Said> = BTreeMap::new();
    // Each machine past the most named, by its strongest record, so one
    // seen in several realms counts once, and not at all when any says it's
    // on no call.
    let mut past: BTreeMap<String, Said> = BTreeMap::new();
    let mut a_nameless_call = false;
    let mut nameless = 0;
    let mut here_twice = false;
    let records = answers
        .iter()
        .filter_map(|answer| answer["Ok"]["Machines"].as_array())
        .flat_map(|records| {
            let listed: Vec<(&str, Option<Said>)> = records
                .iter()
                .map(|record| {
                    let written = record["name"].as_str().unwrap_or_default();
                    (written, said(record, now))
                })
                .collect();
            // Its own record, by its name as written, when the answer holds
            // one record so written, of any age: a node lists its own
            // machine first, measured as it answers, and drops any other of
            // its name, so a second, stale or not, is a node that doesn't,
            // and which is this machine's can't be told. Then neither is
            // passed over, so no switch cuts a call for want of a name. An
            // empty name is no match, as when this machine's own can't be
            // read.
            let as_own = move |written: &str| !written.is_empty() && written == own;
            let own_records = listed
                .iter()
                .filter(|&&(written, _)| as_own(written))
                .count();
            here_twice |= own_records > 1;
            listed
                .into_iter()
                .filter_map(|(written, said)| Some((written, said?)))
                .filter(move |&(written, _)| own_records != 1 || !as_own(written))
        });
    for (written, said) in records {
        // Read before its name is refused, so a call under none still
        // holds a switch back. One holding to this machine's name, short
        // or whole, is a peer that can't be named apart from it.
        let name = host_name(written);
        if name.is_empty() || name == held_here || name == held_whole {
            match said {
                Said::Call => a_nameless_call = true,
                Said::NoCall => {}
                Said::Untold | Said::Unseen | Said::Undated => nameless += 1,
            }
            continue;
        }
        if said != Said::Call && machines.len() >= MACHINES_AT_MOST && !machines.contains_key(&name)
        {
            let strongest = past.entry(name).or_insert(said);
            *strongest = (*strongest).max(said);
            continue;
        }
        let strongest = machines.entry(name).or_insert(said);
        *strongest = (*strongest).max(said);
    }
    // A call past the most is named all the same, and a machine that said
    // it's on no call goes unnamed anyway.
    let unnamed = past
        .iter()
        .filter(|(name, said)| **said != Said::NoCall && !machines.contains_key(*name))
        .count();
    let mut heard = Heard {
        nameless_call: a_nameless_call,
        unnamed,
        nameless,
        here_twice,
        ..Heard::default()
    };
    for (name, said) in machines {
        let list = match said {
            Said::Call => &mut heard.calls,
            Said::Untold => &mut heard.untold,
            Said::Unseen => &mut heard.unseen,
            Said::Undated => &mut heard.undated,
            Said::NoCall => &mut heard.no_call,
        };
        list.push(name);
    }
    heard
}

/// `name` held to a host name's letters, or none when what's left doesn't
/// open with a letter or digit: no control, bidi or zero-width character
/// from a peer reaches a line or the day, nor a `<` opening a journal
/// line's priority or a `,` a list's next name, nor a name of dots, dashes
/// or underscores alone that reads as names left out, nor one that reads
/// as another's once its opening is dropped, as `-cistern` would.
fn host_name(name: &str) -> String {
    let held: String = name
        .chars()
        .filter(|&c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'))
        .take(NAMED_IN)
        .collect();
    if held.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        held
    } else {
        String::new()
    }
}

/// What one machine's record says, or nothing when it's gone stale.
fn said(record: &Value, now: i64) -> Option<Said> {
    let Some(measured) = record["measured_at"].as_str().and_then(seconds_of) else {
        return Some(Said::Undated);
    };
    if measured > now + 60 {
        return Some(Said::Undated);
    }
    if measured < now - FRESH {
        return None;
    }
    let reached = &record["reached"]["call"];
    if *reached == Value::Bool(true) {
        return Some(Said::Call);
    }
    if record["declared"]["probes"].get("call").is_none() {
        return Some(Said::Unseen);
    }
    Some(if *reached == Value::Bool(false) {
        Said::NoCall
    } else {
        Said::Untold
    })
}

/// The seconds since the epoch of an RFC 3339 time in UTC, as mycelium
/// writes it, `2026-11-17T14:16:00.36Z`; any other shape is none, as is
/// a year before 1970 or past 9999, whose days would overflow. The jobs
/// sorter reads its peers' records with this too, so both readers of one
/// record take its time alike.
#[must_use]
pub fn seconds_of(stamp: &str) -> Option<i64> {
    let stamp = stamp.strip_suffix('Z')?;
    let (date, time) = stamp.split_once('T')?;
    let time = time.split_once('.').map_or(time, |(whole, _)| whole);
    let figures = |text: &str| -> Option<Vec<i64>> {
        text.split(['-', ':'])
            .map(|figure| figure.parse().ok())
            .collect()
    };
    let (date, time) = (figures(date)?, figures(time)?);
    let ([year, month, day], [hour, minute, second]) = (date.as_slice(), time.as_slice()) else {
        return None;
    };
    let in_range = (1970..=9999).contains(year)
        && (1..=12).contains(month)
        && (1..=31).contains(day)
        && (0..24).contains(hour)
        && (0..60).contains(minute)
        && (0..=60).contains(second);
    in_range.then(|| {
        days_from_civil(*year, *month, *day) * 86_400 + hour * 3_600 + minute * 60 + second
    })
}

/// Days since 1970-01-01 of a date in the proleptic Gregorian calendar
/// (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_cycle - 719_468
}

#[cfg(test)]
mod tests;
