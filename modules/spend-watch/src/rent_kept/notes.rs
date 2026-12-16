//! What rent's figures leave out or rest on, a sentence each: the
//! notes the collection says beside them.

use std::collections::BTreeSet;

use super::gaps::Gaps;
use super::{LAST, LINES_UNREAD, MET, NAME, NAMED, met_of};
use crate::history::History;
use crate::rent::{Renting, Short, UNSEEN};
use crate::time::{Zone, rfc3339};

/// Why no last sample speaks of `now`: none is `kept`, or the one kept
/// is stamped `ahead` of the clock, or it doesn't read. One ahead is
/// said with its stamp and what the clock read when a pass first `met`
/// it so ([`super::met_ahead`]), both to the second and in UTC, so how
/// far apart they are shows; which of the two is wrong isn't known.
/// The pass's own clock is never said: the collection is written only
/// when its text differs, and a note that moved with the clock had it
/// written again every pass for as long as a clock stayed wrong.
/// Before a pass has met it, the stamp is said alone.
fn unlisted(kept: bool, ahead: Option<f64>, met: Option<f64>) -> String {
    match ahead {
        Some(at) => {
            let read = met.map_or_else(String::new, |met| {
                format!(
                    ", which read {} when that was first seen",
                    rfc3339(met.floor())
                )
            });
            format!(
                "The last sample counted is stamped {}, ahead of the clock{read}: nothing is \
                 said of now, and a reading from the file's start passes over every line the \
                 file has held whole since that reading began while the stamp stays ahead.",
                rfc3339(at.floor())
            )
        }
        None if kept => "The last sample kept doesn't read, so nothing is said of now: the \
                         next sample read takes its place, and a file read from its start \
                         is counted again."
            .to_owned(),
        None => "No sample has been read yet, so nothing is counted.".to_owned(),
    }
}

/// What the notes say where no last sample is kept and hours counted
/// are, as only other hands leave a history: not that no sample was
/// read.
const HOURS_ALONE: &str = "No last sample is kept, though hours counted are, so nothing is said \
                           of now: the next sample read takes its place, and a file read from \
                           its start is counted again.";

/// What the figures leave out or rest on, a sentence each, of the last
/// sample counted, or where none speaks of now, why ([`unlisted`]).
/// Whether `hours` counted are kept is the summing's own answer,
/// handed in: asked again here, an arm for hours that couldn't be
/// asked stood that no pass reached, since the summing fails on them
/// first (round 000435, F4, F10). That answer and the journal's own
/// (`place.rs`) are one under the watch's table, whose hour is never
/// null; a table of another shape, left by other hands, may part them
/// (round 000440, F11). What the last sample's rate is `short` of is
/// handed in too, the one answer rent's own key is said by, and so
/// are the gaps of the hours kept, which rent's key and its figures'
/// floors are said by: asked again here, a note could say a day short
/// that its figure said whole. They come with when the `last` sample
/// was read, the one they were measured to, so there are none to say
/// without it.
pub(super) fn notes(
    history: &History,
    renting: &Renting,
    (last, ahead, hours): (Option<(f64, Gaps)>, Option<f64>, bool),
    short: &Short,
    zone: &Zone,
    now: f64,
) -> Vec<String> {
    let mut notes = vec![
        "Priced by a table of rates and not read from a bill, so every figure is about.".to_owned(),
        "A machine that started or stopped between two samples counts half that span.".to_owned(),
    ];
    let found = std::fs::metadata(&renting.samples);
    if found.is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
        notes.push("The samples file isn't there, so nothing new is counted.".to_owned());
    }
    let passed = history
        .meta(LINES_UNREAD)
        .and_then(|count| count.parse::<u64>().ok());
    if let Some(passed) = passed.filter(|passed| *passed > 0) {
        notes.push(format!(
            "Lines of the samples as they stand that didn't read, or were stamped ahead of \
             the clock: {passed}."
        ));
    }
    let Some((seen, gaps)) = last else {
        let kept = history.meta(LAST).is_some();
        let met = ahead.and_then(|at| met_of(history.meta(MET).as_deref(), at));
        // The hours speak only where no last sample is kept.
        notes.push(if hours && !kept {
            HOURS_ALONE.to_owned()
        } else {
            unlisted(kept, ahead, met)
        });
        return notes;
    };
    let stale = now - seen > UNSEEN;
    if stale {
        notes.push(format!(
            "The machines were last listed at {}, so what they cost an hour now isn't said.",
            zone.clock(seen, now)
        ));
    }
    // The minutes are counted up to the last listing while it speaks
    // of now, and up to now once it doesn't, and say which.
    let upto = if stale { "now" } else { "the last listing" };
    let unseen = gaps.minutes;
    if unseen.today >= 1 {
        notes.push(format!(
            "Of today up to {upto}, {} minutes lay between no two samples and count nothing.",
            unseen.today
        ));
    }
    // The month's are said where they are more than the day's, which
    // the line above has said, and in hours once minutes are no
    // figure to read.
    if unseen.month >= 1 && unseen.month > unseen.today {
        let span = if unseen.month < 90 {
            format!("{} minutes", unseen.month)
        } else {
            // The nearest hour, a half going up.
            format!("{} hours", (unseen.month + 30) / 60)
        };
        notes.push(format!(
            "Of this month up to {upto}, {span} lay between no two samples and count nothing."
        ));
    }
    if gaps.over > 0 {
        notes.push(format!(
            "Hours kept that hold more seconds than an hour has, whose rent may be counted \
             more than once: {}.",
            gaps.over
        ));
    }
    if !short.unpriced.is_empty() {
        notes.push(format!(
            "The table has no rate for {}, which counts as nothing.",
            named(short.unpriced.iter())
        ));
    }
    let dropped = short.disks_dropped();
    if dropped > 0 {
        // Each holder once, as the list first has it, wherever its
        // disks are listed: the count is of disks, the names say
        // where to look, and «held by» parts the two, so that «and 2
        // more» past the first eight reads of holders: after a count
        // and names in brackets it read of disks, of which the count
        // already told (round 000486, F11, F18). One already named
        // is found by a set: a scan
        // of those named for each made a line of many holders the
        // square of its length to read (round 000486, F13, F17).
        let mut seen = BTreeSet::new();
        let holders = short.dropped.iter().map(|(holder, _)| holder);
        let holders: Vec<&String> = holders
            .filter(|holder| seen.insert(holder.as_str()))
            .collect();
        notes.push(format!(
            "Disks listed at a size below nothing or over a million GB, which count as \
             nothing: {dropped}, held by {}.",
            named(holders.into_iter())
        ));
    }
    notes
}

/// The first [`NAMED`] of `names`, each cut to [`NAME`] characters,
/// and how many more there are.
fn named<'a>(names: impl ExactSizeIterator<Item = &'a String>) -> String {
    let all = names.len();
    let cut = |name: &String| name.chars().take(NAME).collect::<String>();
    let said: Vec<String> = names.take(NAMED).map(cut).collect();
    match all - said.len() {
        0 => said.join(", "),
        more => format!("{} and {more} more", said.join(", ")),
    }
}
