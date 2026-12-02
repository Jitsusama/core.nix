//! How often the Wi-Fi carried best effort slowly, from wifid's minute
//! lines, judged. Joel's calls ride best effort (his call of 1 Dec 2026
//! went out unmarked, every socket of it), and wifid judges its radios by
//! best effort alone, so a slow best-effort minute is one his call would
//! have stuttered in. wifid times its own echoes, so a minute it spent
//! waiting on the CPU can read slow with the air clear: such a minute is
//! set aside, as is one slowed by what the card itself moved, which wifid
//! keeps to its radio for too.

use std::collections::BTreeMap;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use super::super::{Class, Measure, count, lines};
use super::headed;

/// What the measure is known by from one hour to the next.
pub const KEY: &str = "wifi-best-effort-slow";

/// The most slow minutes an hour may hold. From 29 Nov to 05:00 on 1 Dec
/// 2026, while video still swayed wifid's choice, 20 of 53 hours held more
/// than 5; from then to 01:00 on 2 Dec, after it stopped, one of 21 did.
pub const TARGET: f64 = 5.0;

/// The fewest judged minutes an hour is held to `TARGET` on: half the
/// hour. As the target counts minutes rather than a share of them, an
/// hour judging fewer could read as met with every minute it judged slow.
const ENOUGH: usize = 30;

/// Who keeps wifid, which chooses the radio.
const OWNER: &str = "F8TT8O";

/// Past either, a minute carried best effort slowly: wifid's own bars for
/// leaving a radio (`SLOW` and `LOSSY` in its chooser), a p95 near three
/// times the better radio's on 14 Nov, or a loss a call hears.
const SLOW_MS: f64 = 40.0;
const LOSSY: f64 = 2.0;

/// Past this, wifid waited on the CPU long enough in a minute to have
/// slowed its own timing past `SLOW_MS`. A line's p95 covers wifid's span
/// of two minutes at an echo a second, so its slowest 5% is six of about
/// 120 echoes; each held about 30 ms past a quick radio's 10 ms is 180 ms
/// over the span, about 90 ms a minute. It's derived, not yet seen in a
/// starved minute.
const STARVED_MS: f64 = 100.0;

/// How far apart two of a card's minute lines may be and still be
/// neighbours: each line's figures reach two minutes back, so a slow one
/// can come from a wait the line before it said.
const NEIGHBOURS: i64 = 90;

const SAYS: &str = "minutes the Wi-Fi carried best effort past 40 ms at p95 or lost over 2% \
                    of it, this hour";

/// One minute of best effort, as wifid writes it: `wlp0s20f3 on <bssid>:
/// gateway 5.1 ms at p50, 15.0 ms at p95, 0.0% of 120 echoes lost; ...;
/// wifid waited on the CPU 38.9 ms of the minute; signal ...`. Its p95 is
/// none where every echo went unanswered, and its wait none where wifid
/// couldn't read it or was too old to write it.
#[derive(Debug, PartialEq)]
struct Minute {
    at: i64,
    card: String,
    bssid: String,
    p95: Option<f64>,
    lost: f64,
    wait: Option<f64>,
    own: bool,
    call: bool,
}

impl Minute {
    fn slow(&self) -> bool {
        self.lost > LOSSY || self.p95.is_none_or(|p95| p95 > SLOW_MS)
    }

    fn starved(&self) -> bool {
        self.wait.is_some_and(|wait| wait > STARVED_MS)
    }

    /// How slow it was, for choosing an access point's worst minute: none
    /// answered first, then its p95, then its loss.
    fn worse(&self, other: &Self) -> std::cmp::Ordering {
        let p95 = |m: &Self| m.p95.unwrap_or(f64::INFINITY);
        p95(self)
            .total_cmp(&p95(other))
            .then(self.lost.total_cmp(&other.lost))
    }
}

/// A time as wifid writes it, `15.0 ms`, or none for anything else.
fn time(said: &str) -> Option<f64> {
    said.strip_suffix(" ms")?.parse().ok()
}

/// A minute read from one journal entry, or none for any other line.
fn minute(entry: &Value) -> Option<Minute> {
    let message = entry["MESSAGE"].as_str()?;
    let micros: i64 = entry["__REALTIME_TIMESTAMP"].as_str()?.parse().ok()?;
    let (card, bssid, rest) = headed(message)?;
    let (_, rest) = rest.split_once(" at p50, ")?;
    let (p95, rest) = rest.split_once(" at p95, ")?;
    let (lost, _) = rest.split_once("% of ")?;
    let p95 = match p95 {
        "none" => None,
        p95 => Some(time(p95)?),
    };
    let wait = message
        .split_once("; wifid waited on the CPU ")
        .and_then(|(_, wait)| wait.split_once(" of the minute"))
        .and_then(|(wait, _)| time(wait));
    Some(Minute {
        at: micros / 1_000_000,
        card: card.to_owned(),
        bssid: bssid.to_owned(),
        p95,
        lost: lost.parse().ok()?,
        wait,
        own: message.contains(", slowed by what it moves"),
        call: message.ends_with(", during a call"),
    })
}

/// The hour's slow minutes, from wifid's journal as journalctl printed it,
/// or none where it couldn't be read. A slow minute is set aside where the
/// card's own traffic slowed it, or where wifid waited on the CPU past
/// `STARVED_MS` in it or in the card's minute before, as its figures reach
/// back two minutes. A slow minute judged with its own wait or the minute
/// before's unread, or with no minute before it here, so with nothing to
/// show it wasn't starved, is counted beside the figure.
/// Behind the figure, each access point with slow minutes, most first,
/// with its worst. An hour judging under half its Wi-Fi minutes, or
/// under `ENOUGH`, still shows what those held, but is held to no target,
/// so an hour set aside, unread or short isn't read as met. One with the
/// journal unread, no wifid line or no Wi-Fi minute is unjudged and says
/// why.
#[must_use]
pub fn slow(journal: Option<&str>, zone: &TimeZone) -> Measure {
    let Some(journal) = journal else {
        return unjudged(": wifid's journal unread");
    };
    let mut lines_read = 0;
    let mut wifi = 0;
    let mut minutes = Vec::new();
    for entry in lines(journal) {
        lines_read += 1;
        if entry["MESSAGE"]
            .as_str()
            .is_none_or(|m| headed(m).is_none())
        {
            continue;
        }
        wifi += 1;
        minutes.extend(minute(&entry));
    }
    if lines_read == 0 {
        return unjudged(": no wifid line, as when wired or asleep, or the journal unread here");
    }
    if wifi == 0 {
        return unjudged(": no Wi-Fi minute");
    }
    minutes.sort_by_key(|m| m.at);
    let unread = wifi - minutes.len();
    let Sorted {
        judged,
        own,
        starved,
        unguarded,
    } = sorted(&minutes);
    let mut points: BTreeMap<&str, Vec<&Minute>> = BTreeMap::new();
    for m in &judged {
        points.entry(&m.bssid).or_default().push(m);
    }
    let mut behind: Vec<(usize, String)> = points
        .into_iter()
        .filter_map(|(bssid, read)| {
            let slow: Vec<&&Minute> = read.iter().filter(|m| m.slow()).collect();
            let worst = slow.iter().max_by(|a, b| a.worse(b))?;
            Some((slow.len(), said(bssid, slow.len(), read.len(), worst, zone)))
        })
        .collect();
    behind.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let slow: usize = behind.iter().map(|(n, _)| n).sum();
    let left: Vec<String> = [
        (own, "set aside, slowed by what the card moved"),
        (starved, "set aside, wifid waiting on the CPU"),
        (unread, "unread"),
        // Unseen where no minute before it was read here, as the hour's
        // first, whose wait reaches back past what this read holds.
        (unguarded, "slow judged with wifid's wait unread or unseen"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, why)| format!("{n} {why}"))
    .collect();
    let left = if left.is_empty() {
        String::new()
    } else {
        format!(" ({})", left.join("; "))
    };
    let enough = judged.len() * 2 >= wifi && judged.len() >= ENOUGH;
    let few = if enough {
        ""
    } else {
        ", too few to hold to a target"
    };
    Measure {
        key: KEY.to_owned(),
        class: Class::Apps,
        says: format!(
            "{SAYS}, {} of {wifi} Wi-Fi minutes judged{left}{few}",
            judged.len()
        ),
        now: count(slow),
        target: enough.then_some(TARGET),
        owner: OWNER.to_owned(),
        behind: behind.into_iter().map(|(_, line)| line).collect(),
    }
}

/// An hour's minutes, those judged and how many were set aside by why.
struct Sorted<'a> {
    judged: Vec<&'a Minute>,
    own: usize,
    starved: usize,
    /// Of those judged, the slow ones whose own wait, or their card's
    /// minute before's, went unread or wasn't read here, so nothing shows
    /// wifid wasn't starved in the two minutes their figures reach back
    /// over.
    unguarded: usize,
}

/// `minutes`, in the order wifid wrote them, judged or set aside: each
/// slowed by what its card moved, and each slow one with wifid waiting on
/// the CPU in it or in its card's minute before.
fn sorted(minutes: &[Minute]) -> Sorted<'_> {
    let mut sorted = Sorted {
        judged: Vec::new(),
        own: 0,
        starved: 0,
        unguarded: 0,
    };
    for (i, m) in minutes.iter().enumerate() {
        let before = minutes[..i]
            .iter()
            .rev()
            .find(|b| b.card == m.card)
            .filter(|b| m.at - b.at <= NEIGHBOURS);
        if m.own {
            sorted.own += 1;
        } else if m.slow() && (m.starved() || before.is_some_and(Minute::starved)) {
            sorted.starved += 1;
        } else {
            // A minute with no neighbour before it in the read, as the
            // hour's first, reaches back over a wait none of this saw.
            let unread = |b: &Minute| b.wait.is_none();
            if m.slow() && (unread(m) || before.is_none_or(unread)) {
                sorted.unguarded += 1;
            }
            sorted.judged.push(m);
        }
    }
    sorted
}

/// The measure unjudged, saying `why`.
fn unjudged(why: &str) -> Measure {
    Measure::unjudged(KEY, Class::Apps, format!("{SAYS}{why}"), OWNER)
}

/// One access point's slow minutes, as the card names them.
fn said(bssid: &str, slow: usize, read: usize, worst: &Minute, zone: &TimeZone) -> String {
    let when = Timestamp::from_second(worst.at)
        .map(|at| at.to_zoned(zone.clone()).strftime(" at %H:%M").to_string())
        .unwrap_or_default();
    let call = if worst.call { ", during a call" } else { "" };
    let p95 = worst.p95.map_or("none answered".to_owned(), |p95| {
        format!("{p95:.1} ms at p95")
    });
    let lost = worst.lost;
    format!(
        "on {bssid}, {slow} of {read} minutes slow, the worst {p95} and {lost:.1}% lost\
         {when}{call}"
    )
}

#[cfg(test)]
mod tests;
