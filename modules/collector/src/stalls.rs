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
//! stood beside it: the kinds of memory wait the kernel counted in its
//! stalled seconds, each set against the second before, and the least
//! the machine had free in them (src/beside.rs); and which app waited
//! and which cgroups' memory grew, between a reading of every cgroup
//! taken before the stall and one as it ends (src/cgroups.rs).
//!
//! The reading before is the one a quiet machine takes every ten seconds,
//! so it's at most that old when a stall starts, and covers the seconds
//! leading up to it, in which whatever the apps waited behind took its
//! memory. A stall takes one more as it ends, however long it ran, so
//! every cgroup is read once in four seconds at the most: on a machine
//! of 800 cgroups that stalls a little in most seconds, reading them all
//! each stalled second would cost more than the stalls do.
//!
//! The apps' own waits are read in each stalled second too, the slice's
//! cgroups alone, 61 of the laptop's 522 on 18 December 2026. At 05:45Z
//! that day the apps waited 6,159 µs and the stall named no app: a
//! timer's run of three seconds in the slice had ended before the
//! reading the stall took as it ended, three quiet seconds on. An app a
//! stalled second saw is named by what it had waited then, and a stall
//! whose app was gone before even that says so. A unit started again
//! inside a stall, as 61 were by an update at 07:40Z that day, is named
//! by what both its runs waited (`cgroups::Waits`).
//!
//! What the kinds' counts rose by in those seconds leading up to it is
//! kept too, apart from the stalled seconds' own. At 19:35Z that day the
//! apps waited 477 ms as a probe took 796 MiB, and 53 of the 65
//! compactions around it stood before the probe's unit had started: a
//! stall named by what rose in its seconds and by who grew says nothing
//! of a kind already rising before either, which is the difference
//! between what a grower set off and what it landed on.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::beside::{Counts, Free};
use crate::cgroups::{self, Reading, Waits};
use crate::otlp::Span;
use crate::pressure::Totals;

/// The slice whose stalls are kept: what Joel runs.
pub const SLICE: &str = "app.slice";

/// Quiet seconds in a row that end a stall, as they end a wait.
const QUIET: u32 = 3;

const SECOND: i64 = 1_000_000_000;

/// The longest a stall goes before it's kept, in nanoseconds.
const LONGEST: i64 = 60 * SECOND;

/// Quiet seconds between two readings of every cgroup, so the one a
/// stall is measured from is at most this old.
const EVERY: u32 = 10;

/// What a stall says stalled when no app that waited was there to read
/// in any of its stalled seconds or as it ended: an app whose run was
/// over inside the second it waited in.
const GONE: &str = "one that ended before it was read";

/// A stall that ended, from the reading that came before its first
/// stalled second to the one that saw its last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stall {
    /// Unix nanoseconds.
    pub start: i64,
    pub end: i64,
    pub waited_us: u64,
    pub full_us: u64,
    /// What each count rose by over the stalled seconds, and what the
    /// kernel says late (`Counts::late`) over the quiet ones in and
    /// after them too.
    pub counted: Counts,
    /// What each count rose by in the quiet seconds between the reading
    /// before and the stall's first stalled second.
    pub rose_before: Counts,
    /// The least the machine had free in any stalled second.
    pub free: Free,
    /// How long each app had waited before the stall and as each of
    /// its stalled seconds read it.
    pub seen: Waits,
    /// Every cgroup before the stall, and as it ended.
    pub before: Reading,
    pub after: Reading,
}

/// The slice's readings, and the stall they're in.
#[derive(Debug, Default)]
pub struct Stalls {
    last: Option<(i64, Totals)>,
    /// The counts last read, which the next are set against.
    counted: Option<Counts>,
    /// Every cgroup at the last quiet reading, or at the end of the last
    /// stall.
    standing: Reading,
    /// What each count has risen by in the quiet seconds since that
    /// reading.
    rising: Counts,
    open: Option<Stall>,
    quiet: u32,
}

impl Stalls {
    /// Takes the slice's memory pressure and the counts at `at`, Unix
    /// nanoseconds, and gives the stall it ends, if it ends one. `counts`
    /// is none when they couldn't be read, and that second counts
    /// nothing. `free` reads what the machine has free, `apps` how long
    /// each app has waited and `beside` every cgroup, each asked only
    /// for a second that needs it.
    pub fn read(
        &mut self,
        at: i64,
        totals: Totals,
        counts: Option<Counts>,
        free: impl FnOnce() -> Free,
        apps: impl FnOnce() -> BTreeMap<String, u64>,
        beside: impl FnOnce() -> Reading,
    ) -> Option<Stall> {
        // Counts that couldn't be read rose by nothing, and the next
        // that can are set against the last that were.
        let rose = match (counts, self.counted) {
            (Some(now), Some(then)) => now.since(then),
            _ => Counts::default(),
        };
        self.counted = counts.or(self.counted);
        let Some((then, before)) = self.last.replace((at, totals)) else {
            self.standing = beside();
            return None;
        };
        let waited = totals.some.saturating_sub(before.some);
        if waited > 0 {
            self.quiet = 0;
            let stall = self.open.get_or_insert_with(|| Stall {
                // A reading comes a second after the last, or after as
                // long as the machine slept, which the stall didn't last.
                start: then.max(at - SECOND),
                end: at,
                waited_us: 0,
                full_us: 0,
                counted: Counts::default(),
                rose_before: self.rising,
                free: Free::default(),
                seen: Waits {
                    last: self.standing.waited.clone(),
                    ..Waits::default()
                },
                before: self.standing.clone(),
                after: Reading::default(),
            });
            stall.end = at;
            stall.waited_us += waited;
            stall.full_us += totals.full.saturating_sub(before.full);
            stall.counted = stall.counted.with(rose);
            stall.free = stall.free.least(free());
            stall.seen.read(&apps());
            let lasted = at - stall.start >= LONGEST;
            return if lasted { self.ended(beside) } else { None };
        }
        self.quiet += 1;
        if let Some(stall) = &mut self.open {
            stall.counted = stall.counted.with(rose.late());
            return if self.quiet >= QUIET {
                self.ended(beside)
            } else {
                None
            };
        }
        // A second's rise came before the reading the same second takes.
        if self.quiet >= EVERY {
            self.quiet = 0;
            self.standing = beside();
            self.rising = Counts::default();
        } else {
            self.rising = self.rising.with(rose);
        }
        None
    }

    /// Ends the open stall with a reading of every cgroup, which the
    /// next stall is measured from.
    fn ended(&mut self, beside: impl FnOnce() -> Reading) -> Option<Stall> {
        let mut stall = self.open.take()?;
        stall.after = beside();
        self.quiet = 0;
        self.standing = stall.after.clone();
        self.rising = Counts::default();
        Some(stall)
    }
}

/// The span a stall is kept as, in a trace of its own: how long the
/// slice waited, what the wait is named by, and each figure the name was
/// read from. The counts are of the stalled seconds; the apps that
/// stalled and the cgroups that grew are over `grew_over_ms`, up to the
/// stall's end. The `_before` counts are of the `before_ms` between the
/// reading before the stall and its first stalled second, and name
/// nothing: they say whether a kind was rising before the apps waited.
pub fn span(place: &str, stall: &Stall, ids: (String, String)) -> Span {
    let grew = stall.after.grew(&stall.before);
    let listed = |named: &[(String, u64)], unit: &str, each: u64| {
        named
            .iter()
            .map(|(cgroup, amount)| format!("{} {} {unit}", cgroups::short(cgroup), amount / each))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let stalled = stall.after.stalled(&stall.before, &stall.seen);
    let stalled = if stalled.is_empty() {
        GONE.to_owned()
    } else {
        listed(&stalled, "us", 1)
    };
    let (counted, before) = (stall.counted, stall.rose_before);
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
            ("stalled".into(), json!(stalled)),
            ("grew".into(), json!(listed(&grew, "MiB", 1 << 20))),
            ("direct_reclaims".into(), json!(counted.direct_reclaims)),
            ("compactions".into(), json!(counted.compactions)),
            ("huge_pages".into(), json!(counted.huge_pages)),
            (
                "huge_page_fallbacks".into(),
                json!(counted.huge_page_fallbacks),
            ),
            ("restores".into(), json!(counted.restores)),
            ("refaults".into(), json!(counted.refaults)),
            ("major_faults".into(), json!(counted.major_faults)),
            ("ceiling_hits".into(), json!(counted.ceiling_hits)),
            ("disk_wait_us".into(), json!(counted.disk_wait_us)),
            ("free_huge_blocks".into(), json!(stall.free.huge_blocks)),
            (
                "free_mib".into(),
                json!(stall.free.kib.map(|kib| kib / 1024)),
            ),
            (
                "grew_over_ms".into(),
                json!((stall.after.at - stall.before.at) / 1_000_000),
            ),
            (
                "direct_reclaims_before".into(),
                json!(before.direct_reclaims),
            ),
            ("compactions_before".into(), json!(before.compactions)),
            (
                "huge_page_fallbacks_before".into(),
                json!(before.huge_page_fallbacks),
            ),
            (
                "before_ms".into(),
                json!((stall.start - stall.before.at).max(0) / 1_000_000),
            ),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    // No app that waited was there to read, in a stalled second or as
    // the stall ended: it says so, rather than naming nobody.
    #[test]
    fn a_stall_whose_app_was_gone_before_any_reading_says_so() {
        let stall = Stall {
            start: 0,
            end: SECOND,
            waited_us: 6159,
            full_us: 6159,
            counted: Counts::default(),
            rose_before: Counts::default(),
            free: Free::default(),
            seen: Waits::default(),
            before: Reading::default(),
            after: Reading::default(),
        };

        let kept = span("app.slice", &stall, ("t".into(), "s".into()));

        assert_eq!(
            kept.attributes["stalled"],
            json!("one that ended before it was read")
        );
    }

    // At 07:40Z on 18 December 2026 an update started 61 of the
    // account's units again inside a stall of 77,966 µs, which named
    // 24,070 of it. A unit started again is another cgroup under the
    // old name, whose total starts from nothing, under what the old one
    // had waited since boot: 500 µs by the old and 450 by the new here.
    #[test]
    fn an_app_started_again_inside_a_stall_is_named_by_what_both_its_runs_waited() {
        let app = |us| BTreeMap::from([("user@1000.service/app.slice/a.service".to_owned(), us)]);
        let all = |us| Reading {
            waited: app(us),
            ..Reading::default()
        };
        let mut stalls = Stalls::default();
        let seconds = [
            (0, 9000),
            (500, 9500),
            (800, 300),
            (800, 450),
            (800, 450),
            (800, 450),
        ];
        let mut ended = None;
        for (second, (some, us)) in (0..).zip(seconds) {
            let totals = Totals { some, full: 0 };
            let at = second * SECOND;
            ended = stalls.read(at, totals, None, Free::default, || app(us), || all(us));
        }

        let stall = ended.expect("the third quiet second ended the stall");
        let kept = span("app.slice", &stall, ("t".into(), "s".into()));

        assert_eq!(
            kept.attributes["stalled"],
            json!("app.slice/a.service 950 us")
        );
    }

    /// What reading a run of seconds gave: the stall each ended, and how
    /// many times the free memory, the apps' waits and every cgroup were
    /// read.
    struct Read {
        ended: Vec<Option<Stall>>,
        frees: u32,
        waits: u32,
        readings: u32,
    }

    /// The stalls each second's total ends, a second apart from 0, each
    /// with that second's counts. Each reading of every cgroup is marked
    /// with the second it was taken in, and the machine has a MiB less
    /// free each second, and a huge block more. One app has waited all
    /// the slice has, and one born each second has waited that second's
    /// number of microseconds and is gone by the next.
    fn through(seconds: &[(u64, Option<Counts>)]) -> Read {
        let mut stalls = Stalls::default();
        let (frees, waits, readings) = (Cell::new(0), Cell::new(0), Cell::new(0));
        let ended = seconds
            .iter()
            .zip(0..)
            .map(|(&(some, counts), second)| {
                let totals = Totals {
                    some,
                    full: some / 2,
                };
                stalls.read(
                    second * SECOND,
                    totals,
                    counts,
                    || {
                        frees.set(frees.get() + 1);
                        free(second)
                    },
                    || {
                        waits.set(waits.get() + 1);
                        waited(second, some)
                    },
                    || {
                        readings.set(readings.get() + 1);
                        reading(second)
                    },
                )
            })
            .collect();
        Read {
            ended,
            frees: frees.get(),
            waits: waits.get(),
            readings: readings.get(),
        }
    }

    fn seen(last: BTreeMap<String, u64>) -> Waits {
        Waits {
            last,
            ..Waits::default()
        }
    }

    fn waited(second: i64, some: u64) -> BTreeMap<String, u64> {
        [
            ("app.slice/stays.scope".to_owned(), some),
            (
                format!("app.slice/born-{second}.service"),
                second.unsigned_abs(),
            ),
        ]
        .into()
    }

    /// As `through`, with two tasks reclaiming for themselves every
    /// second, stalled or not.
    fn over(totals: &[u64]) -> Read {
        let seconds: Vec<(u64, Option<Counts>)> = totals
            .iter()
            .zip(0..)
            .map(|(&some, second)| (some, Some(reclaims(2 * second))))
            .collect();
        through(&seconds)
    }

    fn reading(second: i64) -> Reading {
        Reading {
            at: second * SECOND,
            ..Reading::default()
        }
    }

    fn free(second: i64) -> Free {
        Free {
            kib: Some(1024 * (900 - second.unsigned_abs())),
            huge_blocks: Some(second.unsigned_abs()),
        }
    }

    fn reclaims(so_far: u64) -> Counts {
        Counts {
            direct_reclaims: so_far,
            ..Counts::default()
        }
    }

    // 5,901 µs in the third second and nothing after: the stall runs over
    // that second alone, with the two reclaims of that second and not the
    // four since the reading the first second took, and what was free in
    // it; the third quiet second ends it, and every cgroup is read then.
    #[test]
    fn a_second_the_apps_waited_at_all_is_a_stall_with_what_that_second_counted() {
        let read = over(&[100, 100, 6001, 6001, 6001, 6001]);

        assert_eq!(read.ended[..5], [const { None }; 5]);
        assert_eq!(
            read.ended[5],
            Some(Stall {
                start: SECOND,
                end: 2 * SECOND,
                waited_us: 5901,
                full_us: 2950,
                counted: reclaims(2),
                rose_before: reclaims(2),
                free: free(2),
                seen: seen(waited(2, 6001)),
                before: reading(0),
                after: reading(5),
            })
        );
    }

    // Stalled at the 1st and the 4th second, with two quiet ones between:
    // the apps' waits are read in those two seconds and no other, and an
    // app each saw is kept as it last stood, though it was gone a second
    // on.
    #[test]
    fn each_stalled_second_keeps_how_long_each_app_had_waited_then() {
        let read = over(&[0, 10, 10, 10, 30, 30, 30, 30]);

        let stall = read.ended[7].as_ref().expect("the stall ended");
        assert_eq!(
            stall.seen.last.clone().into_iter().collect::<Vec<_>>(),
            [
                ("app.slice/born-1.service".to_owned(), 1),
                ("app.slice/born-4.service".to_owned(), 4),
                ("app.slice/stays.scope".to_owned(), 30),
            ]
        );
        assert_eq!(read.waits, 2);
    }

    // Two tasks reclaim each second. A stall in the second after a
    // reading had nothing rise before it; one at the 14th second is
    // measured from the 10th's reading, and the reclaims of the 11th,
    // 12th and 13th rose before it, not those of the ten seconds before
    // that reading nor of its own.
    #[test]
    fn a_stall_says_what_rose_between_the_reading_before_and_its_first_second() {
        let at_once = over(&[0, 7, 7, 7, 7]);
        let mut totals = vec![0; 14];
        totals.extend([7, 7, 7, 7]);
        let later = over(&totals);

        let stall = at_once.ended[4].as_ref().expect("the first ended");
        assert_eq!(stall.rose_before, Counts::default());
        let stall = later.ended[17].as_ref().expect("the later ended");
        assert_eq!((&stall.before, stall.start), (&reading(10), 13 * SECOND));
        assert_eq!(stall.rose_before, reclaims(6));
    }

    // The first stall ends at the 6th second, which is the reading the
    // second is measured from: the 7th second's reclaims rose before the
    // second stall, and neither the first's own nor those before it did.
    #[test]
    fn what_rose_before_a_stall_or_in_it_didnt_rise_before_the_next() {
        let read = over(&[0, 0, 0, 5, 5, 5, 5, 5, 9, 9, 9, 9]);

        let first = read.ended[6].as_ref().expect("the first ended");
        let second = read.ended[11].as_ref().expect("the second ended");
        assert_eq!(first.rose_before, reclaims(4));
        assert_eq!(second.before, reading(6));
        assert_eq!(second.rose_before, reclaims(2));
    }

    // The quiet seconds between two stalled ones are in the stall, and
    // the reclaims they counted aren't. What was free is the least of
    // the two stalled seconds: the memory of the later, the huge blocks
    // of the earlier.
    #[test]
    fn a_stall_runs_on_through_fewer_than_three_quiet_seconds() {
        let read = over(&[0, 10, 10, 10, 30, 30, 30, 30]);

        let kept: Vec<&Stall> = read.ended.iter().flatten().collect();
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].start, kept[0].end), (0, 4 * SECOND));
        assert_eq!((kept[0].waited_us, kept[0].full_us), (30, 15));
        assert_eq!(kept[0].counted, reclaims(4));
        assert_eq!(
            kept[0].free,
            Free {
                kib: free(4).kib,
                huge_blocks: free(1).huge_blocks
            }
        );
        assert_eq!(
            (&kept[0].before, &kept[0].after),
            (&reading(0), &reading(7))
        );
        assert_eq!(read.ended[7].as_ref(), Some(kept[0]));
    }

    // The first reading, then one each tenth quiet second: the 10th and
    // the 20th of 25. What's free is asked of no quiet second.
    #[test]
    fn a_quiet_machine_reads_every_cgroup_once_in_ten_seconds() {
        let read = over(&[0; 26]);

        assert_eq!(read.ended, [const { None }; 26]);
        assert_eq!((read.readings, read.frees, read.waits), (3, 0, 0));
    }

    // Sixty stalled seconds: the free memory is read in each, and every
    // cgroup at the first reading and as the minute is kept.
    #[test]
    fn a_stalled_second_reads_what_is_free_and_not_every_cgroup() {
        let totals: Vec<u64> = (0..=60).map(|second| second * 50).collect();

        let read = over(&totals);

        assert_eq!((read.frees, read.readings), (60, 2));
    }

    // A stall at the 12th second is measured from the 10th's reading,
    // not the first's.
    #[test]
    fn a_stall_is_measured_from_the_newest_quiet_reading() {
        let mut totals = vec![0; 12];
        totals.extend([7, 7, 7, 7]);

        let read = over(&totals);

        let stall = read.ended[15].as_ref().expect("the stall ended");
        assert_eq!(stall.before, reading(10));
    }

    // The second stall starts within ten seconds of the first's end, so
    // nothing was read between them: it's measured from where the first
    // left, and what grew between the two is in neither twice.
    #[test]
    fn a_stall_soon_after_another_is_measured_from_where_that_one_ended() {
        let read = over(&[0, 5, 5, 5, 5, 5, 9, 9, 9, 9]);

        let first = read.ended[4].as_ref().expect("the first ended");
        let second = read.ended[9].as_ref().expect("the second ended");
        assert_eq!(first.after, reading(4));
        assert_eq!(second.before, reading(4));
        assert_eq!(second.after, reading(9));
        assert_eq!(second.counted, reclaims(2));
        assert_eq!(read.readings, 3);
    }

    // A stall that doesn't end is kept each minute, as a wait is, and the
    // next minute's starts where it ended, measured from its last reading.
    #[test]
    fn a_stall_that_lasts_is_kept_each_minute() {
        let mut totals: Vec<u64> = (0..=62).map(|second| second * 50).collect();
        totals.extend([3100; 3]);

        let read = over(&totals);

        let kept: Vec<(usize, &Stall)> = read
            .ended
            .iter()
            .enumerate()
            .filter_map(|(second, stall)| Some((second, stall.as_ref()?)))
            .collect();
        assert_eq!(kept.len(), 2);
        let (second, stall) = kept[0];
        assert_eq!(second, 60);
        assert_eq!((stall.start, stall.end), (0, 60 * SECOND));
        assert_eq!(stall.waited_us, 3000);
        assert_eq!(stall.counted, reclaims(120));
        assert_eq!(stall.after, reading(60));
        let (second, next) = kept[1];
        assert_eq!(second, 65);
        assert_eq!((next.start, next.end), (60 * SECOND, 62 * SECOND));
        assert_eq!(next.waited_us, 100);
        assert_eq!((&next.before, &next.after), (&reading(60), &reading(65)));
    }

    // Three pages were read back in the stalled second and the kernel
    // says so a second late, beside five reclaims of that later second:
    // the pages are the stall's and the reclaims aren't.
    #[test]
    fn what_the_kernel_says_late_is_counted_through_the_quiet_seconds_after() {
        let quiet = Counts::default();
        let late = Counts {
            restores: 3,
            direct_reclaims: 5,
            ..Counts::default()
        };

        let read = through(&[
            (0, Some(quiet)),
            (6012, Some(quiet)),
            (6012, Some(late)),
            (6012, Some(late)),
            (6012, Some(late)),
        ]);

        let stall = read.ended[4].as_ref().expect("the stall ended");
        assert_eq!(
            stall.counted,
            Counts {
                restores: 3,
                ..Counts::default()
            }
        );
    }

    // The counts couldn't be read in the first stalled second: it counts
    // nothing, rather than all the 10 reclaims since boot, and the next
    // second's are set against the last that were read.
    #[test]
    fn a_second_whose_counts_cant_be_read_counts_nothing() {
        let read = through(&[
            (0, Some(reclaims(10))),
            (50, None),
            (90, Some(reclaims(13))),
            (90, None),
            (90, Some(reclaims(13))),
            (90, Some(reclaims(13))),
        ]);

        let stall = read.ended[5].as_ref().expect("the stall ended");
        assert_eq!((stall.waited_us, stall.counted), (90, reclaims(3)));
    }

    // The laptop slept an hour between two readings, and the apps
    // stalled as it woke: the stall starts a second before the reading
    // that saw it, not an hour.
    #[test]
    fn a_stall_seen_after_a_gap_starts_a_second_before_its_reading() {
        let mut stalls = Stalls::default();
        let mut read = |at: i64, some: u64| {
            let totals = Totals { some, full: 0 };
            stalls.read(
                at,
                totals,
                None,
                Free::default,
                BTreeMap::new,
                Reading::default,
            )
        };
        let woke = 3600 * SECOND;
        read(0, 0);
        read(woke, 700);
        read(woke + SECOND, 700);
        read(woke + 2 * SECOND, 700);

        let stall = read(woke + 3 * SECOND, 700).expect("the stall ended");

        assert_eq!((stall.start, stall.end), (woke - SECOND, woke));
    }

    #[test]
    fn a_stall_is_kept_as_the_kernels_span_naming_what_stood_beside_it() {
        let mib = 1u64 << 20;
        let manager = "user.slice/user-1000.slice/user@1000.service";
        let backup = format!("{manager}/background.slice/quest-backup.service");
        let chrome = format!("{manager}/app.slice/app-chrome.scope");
        // A timer's run of three seconds, seen in a stalled second and
        // gone by the reading the stall ended with.
        let login = format!("{manager}/app.slice/os-login.service");
        let before = Reading {
            at: 0,
            held: [(backup.clone(), 88 * mib)].into(),
            waited: [(chrome.clone(), 40)].into(),
        };
        let after = Reading {
            at: 12 * SECOND + SECOND / 2,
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
                restores: 12,
                refaults: 374,
                major_faults: 5,
                ceiling_hits: 0,
                disk_wait_us: 4100,
            },
            rose_before: Counts {
                direct_reclaims: 7,
                compactions: 53,
                huge_page_fallbacks: 2,
                restores: 9,
                ..Counts::default()
            },
            free: Free {
                kib: Some(660_332),
                huge_blocks: Some(3),
            },
            seen: seen([(login.clone(), 6159)].into()),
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
                "stalled": "app.slice/os-login.service 6159 us, \
                            app.slice/app-chrome.scope 5901 us",
                "grew": "background.slice/quest-backup.service 1312 MiB, \
                         app.slice/app-chrome.scope 100 MiB",
                "direct_reclaims": 2,
                "compactions": 1,
                "huge_pages": 3,
                "huge_page_fallbacks": 1,
                "restores": 12,
                "refaults": 374,
                "major_faults": 5,
                "ceiling_hits": 0,
                "disk_wait_us": 4100,
                "free_huge_blocks": 3,
                "free_mib": 644,
                "grew_over_ms": 12500,
                "direct_reclaims_before": 7,
                "compactions_before": 53,
                "huge_page_fallbacks_before": 2,
                "before_ms": 8000,
            })
        );
    }
}
