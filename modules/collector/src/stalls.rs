//! Every second Joel's apps waited for memory at all, kept as a span that
//! names what the wait was and behind whom, so a minute of small stalls
//! says why by itself.
//!
//! On 17 December 2026 his apps waited 5,901, 6,012 and 12,031 µs for
//! memory in three separate minutes, each past the 5,000 µs a minute may
//! cost them, and nothing kept said why: a wait is kept only from a tenth
//! of a second in one (src/pressure.rs), and the recorders that ran read
//! the apps' memory.pressure once a minute and the machine's counts
//! apart from it, so the stalled second itself was on no record. Here any
//! second in which app.slice's memory.pressure rises starts a stall, and
//! three quiet seconds end it, as they end a wait. It's kept with what
//! stood beside it (src/beside.rs): the kinds of memory wait the kernel
//! counted in its stalled seconds, each set against the second before,
//! and which app waited and which cgroups' memory grew, between a reading
//! of every cgroup taken before the stall and one at its last stalled
//! second.
//!
//! The reading before is the one a quiet machine takes every ten seconds,
//! so it's at most that old when a stall starts, and covers the seconds
//! leading up to it, in which whatever the apps waited behind took its
//! memory. A stalled second takes one more reading, and a quiet one none.

use serde_json::{Map, Value, json};

use crate::beside::{self, Counts, Reading};
use crate::otlp::Span;
use crate::pressure::Totals;

/// The slice whose stalls are kept: what Joel runs.
pub const SLICE: &str = "app.slice";

/// Quiet seconds in a row that end a stall, as they end a wait.
const QUIET: u32 = 3;

/// The longest a stall goes before it's kept, in nanoseconds.
const LONGEST: i64 = 60_000_000_000;

/// Quiet seconds between two readings of every cgroup, so the one a
/// stall is measured from is at most this old.
const EVERY: u32 = 10;

/// A stall that ended, from the reading before its first stalled second
/// to its last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stall {
    /// Unix nanoseconds.
    pub start: i64,
    pub end: i64,
    pub waited_us: u64,
    pub full_us: u64,
    /// What each count rose by over the stalled seconds alone.
    pub counted: Counts,
    /// Every cgroup before the stall, and at its last stalled second.
    pub before: Reading,
    pub after: Reading,
}

/// The slice's readings, and the stall they're in.
#[derive(Debug, Default)]
pub struct Stalls {
    last: Option<(i64, Totals, Counts)>,
    /// Every cgroup at the last quiet reading, or at the end of the last
    /// stall.
    standing: Reading,
    open: Option<Stall>,
    quiet: u32,
}

impl Stalls {
    /// Takes the slice's memory pressure and the counts at `at`, Unix
    /// nanoseconds, and gives the stall it ends, if it ends one. `beside`
    /// reads every cgroup, and is asked only for a second that needs it.
    pub fn read(
        &mut self,
        at: i64,
        totals: Totals,
        counts: Counts,
        beside: impl FnOnce() -> Reading,
    ) -> Option<Stall> {
        let Some((then, before, counted)) = self.last.replace((at, totals, counts)) else {
            self.standing = beside();
            return None;
        };
        let waited = totals.some.saturating_sub(before.some);
        if waited > 0 {
            self.quiet = 0;
            let after = beside();
            let stall = self.open.get_or_insert_with(|| Stall {
                start: then,
                end: at,
                waited_us: 0,
                full_us: 0,
                counted: Counts::default(),
                before: self.standing.clone(),
                after: Reading::default(),
            });
            stall.end = at;
            stall.waited_us += waited;
            stall.full_us += totals.full.saturating_sub(before.full);
            stall.counted = stall.counted.with(counts.since(counted));
            stall.after = after;
            let lasted = at - stall.start >= LONGEST;
            return if lasted { self.ended() } else { None };
        }
        self.quiet += 1;
        if self.open.is_some() {
            return if self.quiet >= QUIET {
                self.ended()
            } else {
                None
            };
        }
        if self.quiet >= EVERY {
            self.quiet = 0;
            self.standing = beside();
        }
        None
    }

    /// Ends the open stall, whose last reading the next is measured from.
    fn ended(&mut self) -> Option<Stall> {
        let stall = self.open.take()?;
        self.quiet = 0;
        self.standing = stall.after.clone();
        Some(stall)
    }
}

/// The span a stall is kept as, in a trace of its own: how long the
/// slice waited, what the wait is named by, and each figure the name was
/// read from. The counts are of the stalled seconds alone; the apps that
/// stalled and the cgroups that grew are over `grew_over_ms`, up to the
/// stall's last second.
pub fn span(place: &str, stall: &Stall, ids: (String, String)) -> Span {
    let grew = stall.after.grew(&stall.before);
    let listed = |named: &[(String, u64)], unit: &str, each: u64| {
        named
            .iter()
            .map(|(cgroup, amount)| format!("{} {} {unit}", beside::short(cgroup), amount / each))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let counted = stall.counted;
    Span {
        trace: ids.0,
        id: ids.1,
        parent: None,
        name: format!("memory stalls in {place}"),
        service: "kernel".into(),
        start: stall.start,
        end: stall.end,
        status: None,
        attributes: Map::<String, Value>::from_iter([
            ("waited_us".into(), json!(stall.waited_us)),
            ("full_us".into(), json!(stall.full_us)),
            ("named".into(), json!(counted.named(&grew))),
            (
                "stalled".into(),
                json!(listed(&stall.after.stalled(&stall.before), "us", 1)),
            ),
            ("grew".into(), json!(listed(&grew, "MiB", 1 << 20))),
            ("direct_reclaims".into(), json!(counted.direct_reclaims)),
            ("compactions".into(), json!(counted.compactions)),
            ("huge_pages".into(), json!(counted.huge_pages)),
            (
                "huge_page_fallbacks".into(),
                json!(counted.huge_page_fallbacks),
            ),
            ("refaults".into(), json!(counted.refaults)),
            ("major_faults".into(), json!(counted.major_faults)),
            ("ceiling_hits".into(), json!(counted.ceiling_hits)),
            ("disk_wait_us".into(), json!(counted.disk_wait_us)),
            ("free_huge_blocks".into(), json!(stall.after.huge_blocks)),
            (
                "free_mib".into(),
                json!(stall.after.free_kib.map(|kib| kib / 1024)),
            ),
            (
                "grew_over_ms".into(),
                json!((stall.after.at - stall.before.at) / 1_000_000),
            ),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const SECOND: i64 = 1_000_000_000;

    /// The stalls each second's total ends, a second apart from 0, and
    /// how many readings of every cgroup were taken, each marked with the
    /// second it was taken in. Two tasks reclaim for themselves every
    /// second, stalled or not.
    fn over(totals: &[u64]) -> (Vec<Option<Stall>>, u32) {
        let mut stalls = Stalls::default();
        let taken = Cell::new(0);
        let ended = totals
            .iter()
            .zip(0..)
            .map(|(&some, second)| {
                let totals = Totals {
                    some,
                    full: some / 2,
                };
                stalls.read(second * SECOND, totals, reclaims(2 * second), || {
                    taken.set(taken.get() + 1);
                    reading(second)
                })
            })
            .collect();
        (ended, taken.get())
    }

    fn reading(second: i64) -> Reading {
        Reading {
            at: second * SECOND,
            ..Reading::default()
        }
    }

    fn reclaims(so_far: i64) -> Counts {
        Counts {
            direct_reclaims: so_far.unsigned_abs(),
            ..Counts::default()
        }
    }

    // 5,901 µs in the third second and nothing after: the stall runs over
    // that second alone, with the two reclaims of that second and not the
    // four since the reading the first second took, and the third quiet
    // second ends it.
    #[test]
    fn a_second_the_apps_waited_at_all_is_a_stall_with_what_that_second_counted() {
        let (ended, _) = over(&[100, 100, 6001, 6001, 6001, 6001]);

        assert!(ended[..5].iter().all(Option::is_none), "{ended:?}");
        assert_eq!(
            ended[5],
            Some(Stall {
                start: SECOND,
                end: 2 * SECOND,
                waited_us: 5901,
                full_us: 2950,
                counted: reclaims(2),
                before: reading(0),
                after: reading(2),
            })
        );
    }

    // The quiet seconds between two stalled ones are in the stall, and
    // what they counted isn't.
    #[test]
    fn a_stall_runs_on_through_fewer_than_three_quiet_seconds() {
        let (ended, _) = over(&[0, 10, 10, 10, 30, 30, 30, 30]);

        let kept: Vec<&Stall> = ended.iter().flatten().collect();
        assert_eq!(kept.len(), 1, "{ended:?}");
        assert_eq!((kept[0].start, kept[0].end), (0, 4 * SECOND));
        assert_eq!((kept[0].waited_us, kept[0].full_us), (30, 15));
        assert_eq!(kept[0].counted, reclaims(4));
        assert_eq!(
            (&kept[0].before, &kept[0].after),
            (&reading(0), &reading(4))
        );
        assert!(ended[7].is_some(), "{ended:?}");
    }

    // The first reading, then one each tenth quiet second: the 10th and
    // the 20th of 25.
    #[test]
    fn a_quiet_machine_reads_every_cgroup_once_in_ten_seconds() {
        let (ended, taken) = over(&[0; 26]);

        assert!(ended.iter().all(Option::is_none), "{ended:?}");
        assert_eq!(taken, 3);
    }

    // A stall at the 12th second is measured from the 10th's reading,
    // not the first's.
    #[test]
    fn a_stall_is_measured_from_the_newest_quiet_reading() {
        let mut totals = vec![0; 12];
        totals.extend([7, 7, 7, 7]);

        let (ended, _) = over(&totals);

        let stall = ended[15].as_ref().expect("the stall ended");
        assert_eq!(stall.before, reading(10));
    }

    // The second stall starts within ten seconds of the first's end, so
    // nothing was read between them: it's measured from where the first
    // left, and what grew between the two is in neither twice.
    #[test]
    fn a_stall_soon_after_another_is_measured_from_where_that_one_ended() {
        let (ended, taken) = over(&[0, 5, 5, 5, 5, 5, 9, 9, 9, 9]);

        let first = ended[4].as_ref().expect("the first ended");
        let second = ended[9].as_ref().expect("the second ended");
        assert_eq!(first.after, reading(1));
        assert_eq!(second.before, reading(1));
        assert_eq!(second.after, reading(6));
        assert_eq!(second.counted, reclaims(2));
        assert_eq!(taken, 3);
    }

    // A stall that doesn't end is kept each minute, as a wait is, and the
    // next minute's starts from its last reading.
    #[test]
    fn a_stall_that_lasts_is_kept_each_minute() {
        let totals: Vec<u64> = (0..=62).map(|second| second * 50).collect();

        let (ended, _) = over(&totals);

        let kept: Vec<(usize, &Stall)> = ended
            .iter()
            .enumerate()
            .filter_map(|(second, stall)| Some((second, stall.as_ref()?)))
            .collect();
        assert_eq!(kept.len(), 1, "{kept:?}");
        let (second, stall) = kept[0];
        assert_eq!(second, 60);
        assert_eq!((stall.start, stall.end), (0, 60 * SECOND));
        assert_eq!(stall.waited_us, 3000);
        assert_eq!(stall.counted, reclaims(120));
        assert_eq!(stall.after, reading(60));
    }

    #[test]
    fn a_stall_is_kept_as_the_kernels_span_naming_what_stood_beside_it() {
        let mib = 1u64 << 20;
        let manager = "user.slice/user-1000.slice/user@1000.service";
        let backup = format!("{manager}/background.slice/quest-backup.service");
        let chrome = format!("{manager}/app.slice/app-chrome.scope");
        let before = Reading {
            at: 0,
            free_kib: Some(900_000),
            huge_blocks: Some(40),
            held: [(backup.clone(), 88 * mib)].into(),
            waited: [(chrome.clone(), 40)].into(),
        };
        let after = Reading {
            at: 9 * SECOND + SECOND / 2,
            free_kib: Some(660_332),
            huge_blocks: Some(3),
            held: [(backup, 1400 * mib), (chrome.clone(), 100 * mib)].into(),
            waited: [(chrome, 5941)].into(),
        };
        let stall = Stall {
            start: 8 * SECOND,
            end: 9 * SECOND,
            waited_us: 5901,
            full_us: 5900,
            counted: Counts {
                direct_reclaims: 2,
                compactions: 1,
                huge_pages: 3,
                huge_page_fallbacks: 1,
                refaults: 374,
                major_faults: 5,
                ceiling_hits: 0,
                disk_wait_us: 4100,
            },
            before,
            after,
        };

        let kept = span("app.slice", &stall, ("t".into(), "s".into()));

        assert_eq!(kept.name, "memory stalls in app.slice");
        assert_eq!(kept.service, "kernel");
        assert_eq!((kept.trace.as_str(), kept.id.as_str()), ("t", "s"));
        assert_eq!((kept.start, kept.end), (8 * SECOND, 9 * SECOND));
        assert_eq!(
            Value::Object(kept.attributes),
            json!({
                "waited_us": 5901,
                "full_us": 5900,
                "named": "direct reclaim, compaction, pages read back behind \
                          background.slice/quest-backup.service",
                "stalled": "app.slice/app-chrome.scope 5901 us",
                "grew": "background.slice/quest-backup.service 1312 MiB, \
                         app.slice/app-chrome.scope 100 MiB",
                "direct_reclaims": 2,
                "compactions": 1,
                "huge_pages": 3,
                "huge_page_fallbacks": 1,
                "refaults": 374,
                "major_faults": 5,
                "ceiling_hits": 0,
                "disk_wait_us": 4100,
                "free_huge_blocks": 3,
                "free_mib": 644,
                "grew_over_ms": 9500,
            })
        );
    }
}
