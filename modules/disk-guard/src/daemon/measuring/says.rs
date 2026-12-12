//! What the guard's log says of a measure of what holds the disks: as
//! it begins, since it reads gigabytes, as a hold has it stand down,
//! and as it ends, with when one cut short goes on. On 10 December two
//! read 7 GB each and the log said nothing from before either began
//! until after it ended.

use super::Ended;
use crate::disk_reads::Walked;
use crate::holders::RESTS;
use crate::hours::Hours;
use std::path::Path;

/// As a measure of `places` places begins at `at`, in wall seconds,
/// for `why`: what it reads for, and what its places may `rest` on.
/// It carries its time, as its end does: a Mac's log stamps nothing,
/// and a measure that hangs leaves no end to date it by.
pub(super) fn begins(at: f64, why: &str, places: usize, rest: Option<f64>) -> String {
    format!(
        "the measure of what holds the disks begins at {}, {why}: it sizes {places} places \
         to say what holds each disk, {}, and takes nothing",
        crate::clock::stamp(at),
        resting(rest)
    )
}

/// How many of the kinds a guard doesn't know its line names: the
/// rest are counted, a journal being read back from a file.
const KINDS_NAMED: usize = 3;

/// That the journal a guard started from holds lines of `kinds` it
/// doesn't know, each with when its newest was written, which may be
/// clears another version of it made: none where it holds none
/// within the day of `now`. What such a clear took from isn't read,
/// so a place there rests on, and nothing else shows that it does.
pub(super) fn passed_over(kinds: &[(String, f64)], now: f64) -> Option<String> {
    // No walk a day old rests, so a line a day old leaves no place
    // resting: said at every start while the journal held it, the
    // line named a cause that could be none.
    let within: Vec<&String> = kinds
        .iter()
        .filter(|(_, at)| now - at < RESTS)
        .map(|(kind, _)| kind)
        .collect();
    if within.is_empty() {
        return None;
    }
    let named: Vec<String> = within
        .iter()
        .take(KINDS_NAMED)
        .map(|kind| crate::quoted(Path::new(kind)))
        .collect();
    let more = match within.len() - named.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Some(format!(
        "the journal holds lines of kinds this guard doesn't know ({}{more}), as a guard \
         of another version writes of what it cleared: where each took from isn't read, so \
         a place one took from rests on its size from before, a day at the most",
        named.join(", ")
    ))
}

/// What a measure's places rest on, by how old a walk they may `rest`
/// on: it is what tells a night's measure, which walks what the night
/// hasn't, from one by day.
fn resting(rest: Option<f64>) -> &'static str {
    match rest {
        None => "none resting on its last walk, a disk being nearly full",
        Some(rest) if rest < RESTS => "a costly one resting only on a walk made in these hours",
        Some(_) => "a costly one resting on a walk within the day",
    }
}

/// When a measure cut short goes on: at once where a clear `asked`
/// for it or it keeps to no hours, and in its `hours` otherwise, which
/// a hold's end may fall outside. A night's measure a call cut short
/// at 06:50 would say it began again as the hold ended, and begin the
/// next night.
pub(super) fn goes_on(asked: bool, hours: Option<Hours>) -> String {
    match hours.filter(|_| !asked) {
        Some(hours) => format!("goes on in its hours, {hours}"),
        None => "begins again as the hold ends".to_owned(),
    }
}

/// As a clear someone asked for is made outside a measure's `hours`
/// on disks that owe none: what it changed is read in them, and never
/// by day for the clear alone.
pub(super) fn cleared_waits(hours: Hours) -> String {
    format!(
        "what a clear asked for changed is measured in the measure's hours, {hours}: no disk \
         has been short of room since the last whole measure, so none begins by day for the \
         clear alone"
    )
}

/// As a clear someone asked for is made on disks that owe no measure
/// by a guard that keeps its measures to no hours, and the least
/// spacing between measures has it wait until `at`, in wall seconds:
/// the clear's pass ended in the log, and nothing said why no measure
/// began for hours after it.
pub(super) fn cleared_spaced(at: f64) -> String {
    format!(
        "what a clear asked for changed is measured from {}, once the least spacing between \
         measures allows: no disk has been short of room since the last whole measure, and \
         it keeps to no hours, so none begins at once for the clear alone",
        crate::clock::stamp(at)
    )
}

/// As a writers' hold has a measure stand down, with when it
/// `goes_on`.
pub(super) fn stood_down(goes_on: &str) -> String {
    format!(
        "the measure of what holds the disks stands down for the writers' hold, keeping \
         what it sized, and {goes_on}"
    )
}

/// As the measure begun at `at`, in wall seconds, ends: what it read
/// and how long it took, and of its places how many it walked, rested
/// and spared, how many weren't there to walk and how many a fault
/// left short; or that it was cut short, and when it `goes_on`. A
/// place that wouldn't open for a fault is there, and is said once,
/// among those not sized whole: counted as not there too, one such
/// place read as two in trouble, the one that matters gone.
pub(super) fn ended(at: f64, walked: Walked, ended: Option<&Ended>, goes_on: &str) -> String {
    let began = crate::clock::stamp(at);
    let read = walked
        .read
        .map_or_else(|| "an amount not told here".to_owned(), crate::units::shown);
    let seconds = walked.seconds;
    let Some(ended) = ended else {
        return format!(
            "the measure of what holds the disks begun at {began} was cut short, having \
             read {read} in {seconds:.0} s: what it sized is kept, and it {goes_on}"
        );
    };
    let (walks, rested, spared) = (ended.walks, ended.rested, ended.spared);
    // Gone, as most that won't open are.
    let met = walks + rested + spared + ended.unopened;
    let gone = match ended.places.saturating_sub(met) {
        0 => String::new(),
        gone => format!(", {gone} not there to walk"),
    };
    let short = match ended.short {
        0 => String::new(),
        short => format!("; {short} of its places weren't sized whole"),
    };
    format!(
        "the measure of what holds the disks begun at {began} read {read} in {seconds:.0} s: \
         of {} places it walked {walks}, {rested} resting on their last walk and {spared} \
         spared by their stamps{gone}{short}",
        ended.places
    )
}

/// As the thread of the measure begun at `at`, in wall seconds, ends
/// with nothing to say for itself, having panicked. It isn't made
/// again at once: whatever felled it would again, at gigabytes a try.
/// It stands as the one of its `hours`, so the next is theirs next;
/// with none kept to, the next goes by how far the disks move, half
/// an hour on at the soonest.
pub(super) fn unheard(at: f64, hours: Option<Hours>) -> String {
    let next = match hours {
        Some(hours) => format!("when its hours, {hours}, next begin"),
        None => "half an hour on at the soonest, once the disks have moved".to_owned(),
    };
    format!(
        "the measure of what holds the disks begun at {} ended without a word, its thread \
         having failed: what the last whole one sized stands, and the next begins {next}, \
         or as a clear is asked for",
        crate::clock::stamp(at)
    )
}

/// As a guard's first step takes the measure begun at `at`, in wall
/// seconds, as made: the ledger holds it whole, and the guard before
/// stopped before it noted the end. Unsaid, the log held that it
/// began and nothing after, where it used to say that it began again.
pub(super) fn made(at: f64) -> String {
    format!(
        "the measure of what holds the disks begun at {} ended whole as the guard before \
         stopped, which said no end of it: what it sized stands, and none begins in its place",
        crate::clock::stamp(at)
    )
}

/// As a measure's thread won't start, for `error`: it is owed still,
/// and tried again `wait` seconds on at the soonest.
pub(super) fn unbegun(error: &std::io::Error, wait: f64) -> String {
    format!(
        "the measure of what holds the disks couldn't begin, and is tried again {wait:.0} s \
         on at the soonest: {error}"
    )
}

/// As the file of a clear's ask stays once its clear of `folder` is
/// made, for `error`, with its level: a warning, since only a person
/// ends it, and the one line `journalctl -p warning` finds a standing
/// ask by now that the step goes on past it. Both are quoted to keep
/// the line whole, any process of the account naming either, and the
/// file is said once more as a word to type: quoted for a log alone,
/// a name holding `$(…)` ran as a command when pasted after `rm`, and
/// one not UTF-8 named no file.
pub(in crate::daemon) fn stays(
    folder: &Path,
    file: &Path,
    error: &std::io::Error,
) -> (&'static str, String) {
    let line = format!(
        "the clear asked of {} is made, and its ask's file {} can't be removed \
         ({error}): this guard clears it no more and tries the file at each step, \
         the status says the folder clears no longer, and a guard started while \
         the file stands makes the clear again, and asks for its measure again, \
         so where it stays remove it to end the ask: rm -- {}",
        crate::quoted(folder),
        crate::quoted(file),
        crate::cli::shell_path(file)
    );
    (crate::WARNING_LEVEL, line)
}

/// As the file of the ask whose clear of `folder` is made stays
/// still a day on from when it was last said, for the `error` it
/// gives now, with its level, a warning. Said the once, as its clear
/// was made, the one line left the journal in weeks while the file
/// stood, and the guard started next made the clear again of a
/// folder nothing had named since: so it names the folder too.
pub(in crate::daemon) fn stays_still(
    folder: &Path,
    file: &Path,
    error: &std::io::Error,
) -> (&'static str, String) {
    let line = format!(
        "the file {} of the ask whose clear of {} is made stands still \
         ({error}): a guard started while it stands makes the clear again, and asks \
         for its measure again, so remove it to end the ask: rm -- {}",
        crate::quoted(file),
        crate::quoted(folder),
        crate::cli::shell_path(file)
    );
    (crate::WARNING_LEVEL, line)
}

/// As the file of a clear's ask that stayed is gone, with its level:
/// plain, since nothing is left for a person to do.
pub(in crate::daemon) fn gone(file: &Path) -> (&'static str, String) {
    let gone = crate::quoted(file);
    let line = format!("the file {gone} of a clear's ask, which stayed, is gone");
    ("", line)
}

#[cfg(test)]
mod tests {
    use super::{
        Ended, begins, ended, goes_on, gone, resting, stays, stays_still, stood_down, unheard,
    };
    use crate::disk_reads::Walked;
    use crate::holders::RESTS;
    use crate::hours::Hours;
    use std::path::Path;

    /// When the measure the cases speak of began, in wall seconds.
    const BEGAN: f64 = 1_796_934_056.0;

    // On 10 December a measure read 7 GB in three minutes, twice, and
    // the guard's log said nothing from before it began until after it
    // ended: what read the drive was found from its journal.
    #[test]
    fn a_measure_says_what_it_reads_for_as_it_begins_and_what_it_read_as_it_ends() {
        let began = crate::clock::stamp(BEGAN);
        assert_eq!(
            begins(
                BEGAN,
                "the first in its hours, 01:30-07:00",
                812,
                Some(90.0)
            ),
            format!(
                "the measure of what holds the disks begins at {began}, the first in its \
                 hours, 01:30-07:00: it sizes 812 places to say what holds each disk, a \
                 costly one resting only on a walk made in these hours, and takes nothing"
            ),
            "what a measure reads for, and when, isn't said as it begins"
        );
        assert_eq!(
            [None, Some(RESTS - 1.0), Some(RESTS)].map(resting),
            [
                "none resting on its last walk, a disk being nearly full",
                "a costly one resting only on a walk made in these hours",
                "a costly one resting on a walk within the day",
            ],
            "a measure's begin line doesn't say what its places rest on"
        );
        let walked = |read| Walked {
            seconds: 176.4,
            read,
        };
        // Of 812 places, nine walked, forty rested, 760 spared and
        // three gone.
        let whole = |short| Ended {
            places: 812,
            walks: 9,
            spared: 760,
            rested: 40,
            short,
            unopened: 0,
            costliest: Vec::new(),
        };
        let said = |read, ended_as: Option<Ended>| {
            ended(
                BEGAN,
                walked(read),
                ended_as.as_ref(),
                "goes on in its hours",
            )
        };
        assert_eq!(
            said(Some(7 << 30), Some(whole(0))),
            format!(
                "the measure of what holds the disks begun at {began} read 7.0 GiB in 176 s: \
                 of 812 places it walked 9, 40 resting on their last walk and 760 spared by \
                 their stamps, 3 not there to walk"
            ),
            "what a whole measure read, and of how many places, isn't said as it ends"
        );
        assert!(
            said(Some(7 << 30), Some(whole(2)))
                .ends_with("3 not there to walk; 2 of its places weren't sized whole"),
            "the places a fault left short aren't counted in the line of a measure's end"
        );
        // One of the three is there, and wouldn't open for a fault:
        // said as not there too, it read as two places in trouble.
        let faulted = Ended {
            unopened: 1,
            ..whole(1)
        };
        assert!(
            said(Some(7 << 30), Some(faulted))
                .ends_with("2 not there to walk; 1 of its places weren't sized whole"),
            "a place that wouldn't open for a fault is counted as not there too"
        );
        let all = Ended {
            places: 809,
            ..whole(0)
        };
        assert!(
            said(None, Some(all)).ends_with("and 760 spared by their stamps"),
            "a measure whose every place was there says some weren't"
        );
        assert_eq!(
            said(None, None),
            format!(
                "the measure of what holds the disks begun at {began} was cut short, having \
                 read an amount not told here in 176 s: what it sized is kept, and it goes \
                 on in its hours"
            ),
            "a measure cut short, its reads untold as on a Mac, isn't said as it ends"
        );
    }

    // With no hours kept to, as on a Mac, a measure whose thread
    // failed said the next began in its hours: it goes by how far the
    // disks move, half an hour on.
    #[test]
    fn a_measure_whose_thread_failed_says_when_the_next_begins_by_the_hours_it_keeps() {
        let night = Hours::parse("01:30-07:00").unwrap();
        let began = crate::clock::stamp(BEGAN);
        assert_eq!(
            [Some(night), None].map(|hours| unheard(BEGAN, hours)),
            [
                format!(
                    "the measure of what holds the disks begun at {began} ended without a \
                     word, its thread having failed: what the last whole one sized stands, \
                     and the next begins when its hours, 01:30-07:00, next begin, or as a \
                     clear is asked for"
                ),
                format!(
                    "the measure of what holds the disks begun at {began} ended without a \
                     word, its thread having failed: what the last whole one sized stands, \
                     and the next begins half an hour on at the soonest, once the disks \
                     have moved, or as a clear is asked for"
                ),
            ],
            "a thread that failed doesn't say when the next measure begins"
        );
    }

    // The step goes on past an ask's file that stays, so its one line
    // is what a person finds it by, and what they paste to end it.
    #[test]
    fn an_asks_file_that_stays_is_a_warning_with_a_word_to_type_and_its_going_is_plain() {
        let refused = std::io::Error::from(std::io::ErrorKind::ReadOnlyFilesystem);
        let file = Path::new("/state/clears/$(reboot).json");
        let (level, line) = stays(Path::new("/home/a b/target"), file, &refused);
        assert_eq!(
            level,
            crate::WARNING_LEVEL,
            "an ask only a person can end isn't said as a warning"
        );
        assert_eq!(
            line,
            format!(
                "the clear asked of \"/home/a b/target\" is made, and its ask's file \
                 \"/state/clears/$(reboot).json\" can't be removed ({refused}): this guard \
                 clears it no more and tries the file at each step, the status says the \
                 folder clears no longer, and a guard started while the file stands makes \
                 the clear again, and asks for its measure again, so where it stays remove \
                 it to end the ask: rm -- '/state/clears/$(reboot).json'"
            ),
            "the line doesn't name the folder, the file, why it stays and a word to type"
        );
        assert_eq!(
            stays_still(Path::new("/home/a b/target"), file, &refused),
            (
                crate::WARNING_LEVEL,
                format!(
                    "the file \"/state/clears/$(reboot).json\" of the ask whose clear of \
                     \"/home/a b/target\" is made stands still ({refused}): a guard started \
                     while it stands makes the clear again, and asks for its measure again, \
                     so remove it to end the ask: rm -- '/state/clears/$(reboot).json'"
                )
            ),
            "a file that stays a day on isn't said as a warning with its folder, why and \
             a word to type"
        );
        assert_eq!(
            gone(file),
            (
                "",
                "the file \"/state/clears/$(reboot).json\" of a clear's ask, which stayed, is gone"
                    .to_owned()
            ),
            "a file gone, which asks nothing of anybody, isn't said plainly"
        );
    }

    // A night's measure a call cut short at 06:50 said it began again
    // as the hold ended, and began the next night.
    #[test]
    fn a_measure_cut_short_says_when_it_goes_on() {
        let night = Hours::parse("01:30-07:00").unwrap();
        assert_eq!(
            [(false, Some(night)), (true, Some(night)), (false, None)]
                .map(|(asked, hours)| goes_on(asked, hours)),
            [
                "goes on in its hours, 01:30-07:00",
                "begins again as the hold ends",
                "begins again as the hold ends",
            ],
            "one no clear asked for, one a clear did, and one that keeps to no hours"
        );
        assert_eq!(
            stood_down("goes on in its hours, 01:30-07:00"),
            "the measure of what holds the disks stands down for the writers' hold, keeping \
             what it sized, and goes on in its hours, 01:30-07:00",
            "a measure standing down doesn't say when it goes on"
        );
    }
}
