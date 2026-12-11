//! What the guard's log says of a measure of what holds the disks: as
//! it begins, since it reads gigabytes, as a hold has it stand down,
//! and as it ends, with when one cut short goes on. On 10 December two
//! read 7 GB each and the log said nothing from before either began
//! until after it ended.

use super::Ended;
use crate::disk_reads::Walked;
use crate::holders::RESTS;
use crate::hours::Hours;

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
/// left short; or that it was cut short, and when it `goes_on`.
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
    // Gone, as most that won't open are, or kept from being opened.
    let unopened = match ended.places.saturating_sub(walks + rested + spared) {
        0 => String::new(),
        unopened => format!(", {unopened} not there to walk"),
    };
    let short = match ended.short {
        0 => String::new(),
        short => format!("; {short} of its places weren't sized whole"),
    };
    format!(
        "the measure of what holds the disks begun at {began} read {read} in {seconds:.0} s: \
         of {} places it walked {walks}, {rested} resting on their last walk and {spared} \
         spared by their stamps{unopened}{short}",
        ended.places
    )
}

/// As the thread of the measure begun at `at`, in wall seconds, ends
/// with nothing to say for itself, having panicked. It isn't made
/// again at once: whatever felled it would again, at gigabytes a try.
pub(super) fn unheard(at: f64) -> String {
    format!(
        "the measure of what holds the disks begun at {} ended without a word, its thread \
         having failed: what the last whole one sized stands, and the next begins in its \
         hours or as a clear is asked for",
        crate::clock::stamp(at)
    )
}

/// As a measure's thread won't start, for `error`: it is owed still,
/// and tried at the next step it may begin at.
pub(super) fn unbegun(error: &std::io::Error) -> String {
    format!(
        "the measure of what holds the disks couldn't begin, and is tried again at the \
         next step: {error}"
    )
}

#[cfg(test)]
mod tests {
    use super::{Ended, begins, ended, goes_on, resting, stood_down};
    use crate::disk_reads::Walked;
    use crate::holders::RESTS;
    use crate::hours::Hours;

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
