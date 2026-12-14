//! How the guard tells of something that won't read, for as long as
//! it won't: once as it begins, again a day on, and once when it reads
//! again.

use crate::clock::Tick;

/// How long after its last failure a read ends an outage, in seconds.
/// With descriptors short a read fails at one step and not at the
/// next, and each read between two failures ended the outage: its
/// line was said at every other step, five seconds apart.
const SETTLED: f64 = 60.0;

/// How long after it was last said an outage that lasts is said again,
/// in seconds. Said the once, the line is hours back in the journal by
/// the time the disk fills, and weeks back while the guard runs on.
const SAID_AGAIN: f64 = 86_400.0;

/// Something that won't read, from its first failure until it has read
/// for `SETTLED`.
#[derive(Default)]
pub(super) struct Outage {
    open: Option<Open>,
}

struct Open {
    /// When it began, in wall seconds.
    since: f64,
    /// When it was last said, and when it last failed, by the clock
    /// that only runs on.
    said: f64,
    failed_at: f64,
    /// How many tries have failed in it, and why the last did.
    failed: u32,
    why: String,
    /// Whether the last try failed.
    unread: bool,
}

/// Something unread at its last try, as the status file says it: since
/// when, in wall seconds, and why that try failed.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Unread {
    pub since: f64,
    pub why: String,
}

/// What is to be said of a failure.
#[derive(Debug, PartialEq)]
pub(super) enum Told {
    /// It is the first since the thing read.
    Begins,
    /// It lasts a day on from when it was last said: since when, in
    /// wall seconds, and how many tries have failed.
    Lasts { since: f64, failed: u32 },
}

/// An outage over: since when it lasted, in wall seconds, and how many
/// tries failed in it.
#[derive(Debug, PartialEq)]
pub(super) struct Over {
    pub(super) since: f64,
    pub(super) failed: u32,
}

impl Outage {
    /// Takes a try that failed at `tick` for `why`, and gives what is
    /// to be said of it, where anything is.
    pub(super) fn failed(&mut self, tick: &Tick, why: &str) -> Option<Told> {
        let Some(open) = self.open.as_mut() else {
            self.open = Some(Open {
                since: tick.wall,
                said: tick.monotonic,
                failed_at: tick.monotonic,
                failed: 1,
                why: why.to_owned(),
                unread: true,
            });
            return Some(Told::Begins);
        };
        open.failed = open.failed.saturating_add(1);
        open.failed_at = tick.monotonic;
        open.unread = true;
        why.clone_into(&mut open.why);
        if tick.monotonic - open.said < SAID_AGAIN {
            return None;
        }
        open.said = tick.monotonic;
        Some(Told::Lasts {
            since: open.since,
            failed: open.failed,
        })
    }

    /// Takes a try that read at `tick`, and gives the outage it ends,
    /// where it ends one: the thing has read for `SETTLED`.
    pub(super) fn read(&mut self, tick: &Tick) -> Option<Over> {
        let open = self.open.as_mut()?;
        open.unread = false;
        if tick.monotonic - open.failed_at < SETTLED {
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
        })
    }

    /// The thing as unread, where its last try failed.
    pub(super) fn unread(&self) -> Option<Unread> {
        let open = self.open.as_ref().filter(|open| open.unread)?;
        Some(Unread {
            since: open.since,
            why: open.why.clone(),
        })
    }
}

/// How an outage `over` is said to have lasted: its tries that failed,
/// counted as `tries`, and when the first did.
pub(super) fn lasted(over: &Over, tries: &str) -> String {
    let Over { since, failed } = over;
    let since = crate::clock::stamp(*since);
    match failed {
        1 => format!("1 {tries} went unread, at {since}"),
        _ => format!("{failed} {tries}s went unread, the first at {since}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Outage, Over, SAID_AGAIN, SETTLED, Told, Unread, lasted};
    use crate::clock::Tick;

    fn at(seconds: f64) -> Tick {
        Tick {
            wall: 1_000_000.0 + seconds,
            monotonic: 500.0 + seconds,
            suspended: 0.0,
            boot: String::new(),
        }
    }

    #[test]
    fn a_failure_is_said_as_it_begins_and_no_more_until_a_day_on() {
        let mut outage = Outage::default();
        let said: Vec<_> = [0.0, 5.0, SAID_AGAIN - 1.0, SAID_AGAIN, SAID_AGAIN + 5.0]
            .into_iter()
            .map(|seconds| outage.failed(&at(seconds), "refused"))
            .collect();
        let again = Told::Lasts {
            since: 1_000_000.0,
            failed: 4,
        };
        assert_eq!(
            said,
            [Some(Told::Begins), None, None, Some(again), None],
            "a failure that lasts is said other than as it begins and a day on"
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
            None,
            "what read at its last try is told as unread"
        );
        assert_eq!(
            outage.failed(&at(10.0), "short"),
            None,
            "a failure after one read was said as a new outage"
        );
        let short = Unread {
            since: 1_000_000.0,
            why: "short".to_owned(),
        };
        assert_eq!(
            outage.unread(),
            Some(short),
            "what is unread isn't told since its first failure, for why its last failed"
        );
        assert_eq!(
            outage.read(&at(10.0 + SETTLED - 1.0)),
            None,
            "an outage ended before it had read for as long as settles it"
        );
        let over = outage.read(&at(10.0 + SETTLED));
        assert_eq!(
            over,
            Some(Over {
                since: 1_000_000.0,
                failed: 2
            }),
            "an outage that read for as long as settles it didn't end with its two failures"
        );
        assert_eq!(
            outage.failed(&at(100.0), "refused"),
            Some(Told::Begins),
            "a failure after an outage ended wasn't said as one that begins"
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
            },
            "look",
        );
        assert_eq!(
            more,
            format!("12 looks went unread, the first at {stamp}"),
            "several failures weren't said with their count and their first"
        );
    }
}
