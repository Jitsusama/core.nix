//! How the guard tells of something that won't read, for as long as
//! it won't: once as it begins, again a day on, and once when it reads
//! again.

use crate::clock::Tick;

/// How long a thing reads on, from its first read after a failure,
/// before its outage ends, in seconds. With descriptors short a read
/// fails at one try and not at the next, and each read between two
/// failures ended the outage: its line was said at every other step,
/// five seconds apart. Counted from the first read and not from the
/// last failure, since tries come a minute apart where only a look
/// reads, and further behind a long pass, and one read so long after
/// a failure is one read still.
const SETTLED: f64 = 60.0;

/// How long after it was last said an outage that lasts is said again,
/// in wall seconds. Said the once, the line is hours back in the
/// journal by the time the disk fills, and weeks back while the guard
/// runs on. By the wall's clock, which the line's own date is read
/// by: the clock that only runs on stops while a laptop sleeps, and a
/// day by it is three of somebody's.
pub(super) const SAID_AGAIN: f64 = 86_400.0;

/// Something that won't read, from its first failure until it has read
/// on for `SETTLED`.
#[derive(Default)]
pub(super) struct Outage {
    open: Option<Open>,
}

struct Open {
    /// When it began and when it was last said, in wall seconds.
    since: f64,
    said: f64,
    /// Why its try failed as it was last said. Not why the last
    /// failed: with descriptors short that is another file at each
    /// try, and a status that held it was news at every step.
    why: String,
    /// How many tries have failed in it.
    failed: u32,
    /// How many beats failed in it besides, where it is a disk's
    /// measure, which beats make between its tries.
    beats: u32,
    /// Whether the last heard of it is that it read, a try's word
    /// or the beats'.
    reads: bool,
    /// When a try of it first read since its last failure, by the
    /// clock that only runs on: none where its last try failed, or
    /// the beats have been heard of since, whose reads no try made.
    reads_since: Option<f64>,
}

/// What is to be said of a failure.
#[derive(Debug, PartialEq)]
pub(super) enum Told {
    /// It is the first since the thing read.
    Begins,
    /// It lasts a day on from when it was last said: since when, in
    /// wall seconds, and how many tries have failed, with how many
    /// beats besides.
    Lasts { since: f64, failed: u32, beats: u32 },
}

/// An outage over: since when it lasted, in wall seconds, and how many
/// tries failed in it, with how many beats besides.
#[derive(Debug, PartialEq)]
pub(super) struct Over {
    pub(super) since: f64,
    pub(super) failed: u32,
    pub(super) beats: u32,
}

impl Outage {
    /// Takes a try that failed at `tick` for `why`, and gives what is
    /// to be said of it, where anything is.
    pub(super) fn failed(&mut self, tick: &Tick, why: &str) -> Option<Told> {
        let Some(open) = self.open.as_mut() else {
            self.open = Some(Open {
                since: tick.wall,
                said: tick.wall,
                why: why.to_owned(),
                failed: 1,
                beats: 0,
                reads: false,
                reads_since: None,
            });
            return Some(Told::Begins);
        };
        open.failed = open.failed.saturating_add(1);
        (open.reads, open.reads_since) = (false, None);
        if tick.wall - open.said < SAID_AGAIN {
            return None;
        }
        open.said = tick.wall;
        why.clone_into(&mut open.why);
        Some(Told::Lasts {
            since: open.since,
            failed: open.failed,
            beats: open.beats,
        })
    }

    /// Takes the `beats` that failed from `since`, the last for `why`,
    /// as they are told of at `now`, each in wall seconds, and answers
    /// whether they begin an outage: its own tries read until then.
    /// One they find open is as old as the first failure of either,
    /// and hasn't read on since. Whether the thing `read` after the
    /// last of them is the last heard of it: taken as a failure
    /// whatever came after, a disk measured since was said unmeasured
    /// still as it went.
    pub(super) fn found(
        &mut self,
        (since, beats): (f64, u32),
        read: bool,
        why: &str,
        now: f64,
    ) -> bool {
        let Some(open) = self.open.as_mut() else {
            self.open = Some(Open {
                since,
                // A step's time is its beginning's, which a pass
                // leaves hours behind its beats': said no sooner than
                // they began, or the line a day on came that early.
                said: now.max(since),
                why: why.to_owned(),
                failed: 0,
                beats,
                reads: read,
                reads_since: None,
            });
            return true;
        };
        open.beats = open.beats.saturating_add(beats);
        open.since = open.since.min(since);
        (open.reads, open.reads_since) = (read, None);
        false
    }

    /// Takes a try that read at `tick`, and gives the outage it ends,
    /// where it ends one: the thing has read on for `SETTLED` since
    /// its first read after a failure.
    pub(super) fn read(&mut self, tick: &Tick) -> Option<Over> {
        let open = self.open.as_mut()?;
        open.reads = true;
        let since = *open.reads_since.get_or_insert(tick.monotonic);
        if tick.monotonic - since < SETTLED {
            return None;
        }
        self.ends()
    }

    /// Ends the outage there is, where the thing is tried no longer.
    pub(super) fn ends(&mut self) -> Option<Over> {
        let open = self.open.take()?;
        Some(Over {
            since: open.since,
            failed: open.failed,
            beats: open.beats,
        })
    }

    /// Whether the last heard of the thing is that it failed, a try
    /// or the beats: a read since leaves its outage open for a
    /// minute, and the thing unread no longer.
    pub(super) fn failing(&self) -> bool {
        self.open.as_ref().is_some_and(|open| !open.reads)
    }

    /// Since when the thing is unread, in wall seconds, and why its
    /// try failed as that was last said, for as long as its outage
    /// lasts: a read that ends none leaves it unread, or what says so
    /// came and went at every other step.
    pub(super) fn unread(&self) -> Option<(f64, &str)> {
        let open = self.open.as_ref()?;
        Some((open.since, &open.why))
    }
}

/// How many failed in an outage `over`: its tries, counted as
/// `tries`, and the beats where any did.
pub(super) fn counted(over: &Over, tries: &str) -> String {
    let counted = |count: u32, of: &str| match count {
        0 => None,
        1 => Some(format!("1 {of}")),
        _ => Some(format!("{count} {of}s")),
    };
    // None of either is an outage with no failure, which there isn't.
    let each = [counted(over.failed, tries), counted(over.beats, "beat")];
    each.into_iter().flatten().collect::<Vec<_>>().join(" and ")
}

/// How an outage `over` is said to have lasted: its tries that failed,
/// counted as `tries`, with the beats that did where any did, and
/// when the first of them did.
pub(super) fn lasted(over: &Over, tries: &str) -> String {
    let (went, since) = (counted(over, tries), crate::clock::stamp(over.since));
    match over.failed.saturating_add(over.beats) {
        1 => format!("{went} went unread, at {since}"),
        _ => format!("{went} went unread, the first at {since}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Outage, Over, Told, lasted};
    use crate::clock::Tick;

    /// A moment `seconds` on by both clocks.
    fn at(seconds: f64) -> Tick {
        asleep(seconds, 0.0)
    }

    /// A moment `seconds` on by the wall's clock, `slept` of them with
    /// the machine asleep, which the clock that only runs on left out.
    fn asleep(seconds: f64, slept: f64) -> Tick {
        Tick {
            wall: 1_000_000.0 + seconds,
            monotonic: 500.0 + seconds - slept,
            suspended: slept,
            boot: String::new(),
        }
    }

    const BEGAN: f64 = 1_000_000.0;

    #[test]
    fn a_failure_is_said_as_it_begins_and_no_more_until_a_day_on() {
        let mut outage = Outage::default();
        let said: Vec<_> = [0.0, 5.0, 86_399.0, 86_400.0, 86_405.0]
            .into_iter()
            .map(|seconds| outage.failed(&at(seconds), "refused"))
            .collect();
        let again = Told::Lasts {
            since: BEGAN,
            failed: 4,
            beats: 0,
        };
        assert_eq!(
            said,
            [Some(Told::Begins), None, None, Some(again), None],
            "a failure that lasts is said other than as it begins and a day on"
        );
    }

    // The clock that only runs on stops while a laptop sleeps: awake
    // eight hours a day, a day by it is three of somebody's, while the
    // line dates the outage by the wall.
    #[test]
    fn a_day_on_is_a_day_by_the_wall_however_long_the_machine_slept() {
        let mut outage = Outage::default();
        assert_eq!(outage.failed(&at(0.0), "refused"), Some(Told::Begins));
        let again = outage.failed(&asleep(86_400.0, 57_600.0), "short");
        assert_eq!(
            again,
            Some(Told::Lasts {
                since: BEGAN,
                failed: 2,
                beats: 0
            }),
            "an outage a day old wasn't said again on a machine asleep for two thirds of it"
        );
        assert_eq!(
            outage.unread(),
            Some((BEGAN, "short")),
            "what is unread isn't told since its first failure, for why it was last said"
        );
    }

    #[test]
    fn a_read_between_two_failures_ends_no_outage() {
        let mut outage = Outage::default();
        assert_eq!(outage.failed(&at(0.0), "refused"), Some(Told::Begins));
        assert_eq!(
            outage.read(&at(5.0)),
            None,
            "a read five seconds after a failure ended its outage"
        );
        assert_eq!(
            outage.unread(),
            Some((BEGAN, "refused")),
            "an outage one read ended none of is unread no longer"
        );
        assert_eq!(
            outage.failed(&at(10.0), "short"),
            None,
            "a failure after one read was said as a new outage"
        );
        // A status that held why the last try failed was news at every
        // step, with another file failing at each.
        assert_eq!(
            outage.unread(),
            Some((BEGAN, "refused")),
            "what is unread is told for why its last try failed, said by nothing"
        );
        assert_eq!(
            [15.0, 74.0].map(|seconds| outage.read(&at(seconds))),
            [None, None],
            "an outage ended before it had read on for a minute"
        );
        let over = outage.read(&at(75.0));
        assert_eq!(
            over,
            Some(Over {
                beats: 0,
                since: BEGAN,
                failed: 2
            }),
            "an outage that read on for a minute didn't end with its two failures"
        );
        assert_eq!(outage.unread(), None, "an outage over is unread still");
        assert_eq!(
            outage.failed(&at(100.0), "refused"),
            Some(Told::Begins),
            "a failure after an outage ended wasn't said as one that begins"
        );
    }

    // Tries come a minute apart where only a look reads, and further
    // behind a long pass. Counted from the last failure, one read so
    // long after it ended the outage, and the failure after began
    // another: a line at every other look.
    #[test]
    fn one_read_long_after_a_failure_ends_no_outage() {
        let mut outage = Outage::default();
        assert_eq!(outage.failed(&at(0.0), "refused"), Some(Told::Begins));
        assert_eq!(
            [60.0, 119.0].map(|seconds| outage.read(&at(seconds))),
            [None, None],
            "a read a minute after a failure, or one less than a minute on from it, ended \
             the outage"
        );
        assert_eq!(
            outage.failed(&at(120.0), "refused"),
            None,
            "a failure after reads a minute apart was said as a new outage"
        );
        assert_eq!(
            outage.read(&at(2_000.0)),
            None,
            "one read half an hour after a failure ended its outage"
        );
        let over = outage.read(&at(2_060.0));
        assert_eq!(
            over.map(|over| over.failed),
            Some(2),
            "reads a minute apart didn't end the outage with its two failures"
        );
    }

    #[test]
    fn a_read_with_no_outage_ends_none_and_one_dropped_ends_at_once() {
        let mut outage = Outage::default();
        assert_eq!(outage.read(&at(0.0)), None, "a read ended no outage at all");
        assert_eq!(outage.ends(), None, "nothing dropped ended an outage");
        assert_eq!(outage.failed(&at(0.0), "refused"), Some(Told::Begins));
        let over = outage.ends();
        assert_eq!(
            over.as_ref().map(|over| over.failed),
            Some(1),
            "an outage dropped didn't end with its one failure"
        );
        assert_eq!(outage.unread(), None, "an outage dropped is unread still");
    }

    #[test]
    fn what_lasted_is_said_by_its_count_and_its_first() {
        let one = lasted(
            &Over {
                since: 1_000_000.0,
                failed: 1,
                beats: 0,
            },
            "step",
        );
        let stamp = crate::clock::stamp(1_000_000.0);
        assert_eq!(
            one,
            format!("1 step went unread, at {stamp}"),
            "one failure wasn't said as one"
        );
        let more = lasted(
            &Over {
                since: 1_000_000.0,
                failed: 12,
                beats: 0,
            },
            "look",
        );
        assert_eq!(
            more,
            format!("12 looks went unread, the first at {stamp}"),
            "several failures weren't said with their count and their first"
        );
        let with = |failed, beats| {
            let over = Over {
                since: 1_000_000.0,
                failed,
                beats,
            };
            lasted(&over, "step")
        };
        assert_eq!(
            [with(0, 1), with(0, 3), with(1, 1), with(2, 3)],
            [
                format!("1 beat went unread, at {stamp}"),
                format!("3 beats went unread, the first at {stamp}"),
                format!("1 step and 1 beat went unread, the first at {stamp}"),
                format!("2 steps and 3 beats went unread, the first at {stamp}"),
            ],
            "the beats that failed in an outage weren't counted beside its tries, or one \
             beat alone was said with a first"
        );
    }

    // Beats measure a disk between a step's tries, and the step tells
    // of what they found: dated from its own next failure, an outage
    // two hours old was said as beginning, and one a read ended a
    // minute after its own last failure ended with beats failing on.
    #[test]
    fn beats_that_failed_begin_an_outage_or_join_the_one_there_is() {
        let mut outage = Outage::default();
        let began = outage.found((BEGAN - 30.0, 2), false, "short", BEGAN);
        let said = outage.failed(&at(5.0), "refused");
        assert_eq!(
            (began, said, outage.unread()),
            (true, None, Some((BEGAN - 30.0, "short"))),
            "beats that failed with no outage open didn't begin one from their first \
             failure, or a try that failed in it was said as its beginning"
        );
        assert_eq!(outage.read(&at(10.0)), None, "one read ended the outage");
        let joined = outage.found((BEGAN - 60.0, 1), false, "gone", BEGAN + 20.0);
        // The beats a later write tells of began after it did.
        let later = outage.found((BEGAN + 15.0, 1), false, "late", BEGAN + 20.0);
        assert_eq!(
            (joined, later, outage.read(&at(71.0))),
            (false, false, None),
            "beats that failed in an outage began another, or it ended a minute after \
             the read before they did"
        );
        let over = Over {
            since: BEGAN - 60.0,
            failed: 1,
            beats: 4,
        };
        assert_eq!(
            outage.read(&at(131.0)),
            Some(over),
            "an outage beats joined didn't end a minute on from the first read after \
             them, as old as the first failure of either, with each one's count"
        );
    }

    // What a disk's going says of it is the last heard: a try that
    // read, or beats whose last read, leave it failing no longer,
    // though its outage stays open for the minute, and the beats'
    // word is the newer wherever they are told after a try.
    #[test]
    fn the_last_heard_of_an_outage_is_a_trys_or_the_beats_whichever_is_told_last() {
        let mut outage = Outage::default();
        let mut heard = vec![outage.failing()];
        outage.failed(&at(0.0), "refused");
        heard.push(outage.failing());
        outage.read(&at(5.0));
        heard.push(outage.failing());
        outage.found((BEGAN, 1), true, "short", BEGAN + 10.0);
        heard.push(outage.failing());
        // A minute on from the read before the beats were heard of.
        let settled = outage.read(&at(66.0));
        outage.found((BEGAN, 1), false, "short", BEGAN + 70.0);
        heard.push(outage.failing());
        // Beats that begin one are its last word as those that join one.
        let mut fresh = Outage::default();
        let began = fresh.found((BEGAN, 1), true, "short", BEGAN);
        heard.push(fresh.failing());
        assert_eq!(
            (heard, began, settled),
            (vec![false, true, false, false, true, false], true, None),
            "an outage isn't failing from a try or beats that failed last until either \
             reads, whether the beats joined it or began it; or beats that joined it \
             left the minute it reads on for counted from a read before them"
        );
    }

    // The line a day on is the one a reader who missed the first
    // finds, so it counts the beats its date is from. A day from when
    // the outage was said, which is no sooner than it began: a step
    // that tells of a pass's beats is hours behind them by its time.
    #[test]
    fn an_outage_beats_began_is_said_a_day_on_from_their_first_with_them_counted() {
        let mut outage = Outage::default();
        let began = outage.found((BEGAN + 100.0, 2), false, "short", BEGAN);
        let said = [86_405.0, 86_500.0].map(|seconds| outage.failed(&at(seconds), "refused"));
        let again = Told::Lasts {
            since: BEGAN + 100.0,
            failed: 2,
            beats: 2,
        };
        assert_eq!(
            (began, said),
            (true, [None, Some(again)]),
            "an outage beats began before the time it was told at was said again under \
             a day from their first failure, or without the beats counted"
        );
    }
}
