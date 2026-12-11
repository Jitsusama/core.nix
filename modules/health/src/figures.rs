//! The day's figures, worked out from the tally and written beside it, so
//! cadence day holds the machine to its bars and its past days without
//! counting anything a second way. Health judges nothing itself.
//!
//! Each figure says its side: Joel's, what he waited for or saw, or ours,
//! a stand-in for it, such as a count of errors he may never have seen or
//! a key pi-keys modelled. Only his side's figures can say a spec is met.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::day::{Boot, Day, Thing};
use crate::feel::Pain;
use crate::memory::Memory;
use crate::show::KINDS;
use crate::typing;

/// Whose side a figure is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// What Joel waited for or saw, timed as he did it.
    His,
    /// A stand-in for it.
    Ours,
}

/// The figures, by the start of their names, that are what Joel waited
/// for or saw: his boots and shutdowns, the moments that went worst for
/// him, the launcher as it answered his keys, the lines he typed, the
/// asks shown to him, and his programs' crashes.
const HIS: [&str; 9] = [
    "boot.",
    "crashes.his",
    "shutdown.",
    "feel.",
    "launcher.",
    "words.",
    "asks.shown",
    "asks.unread-yeses",
    "asks.again",
];

/// Whose side the figure `name` is from.
#[must_use]
pub fn side(name: &str) -> Side {
    if HIS.iter().any(|his| name.starts_with(his)) {
        Side::His
    } else {
        Side::Ours
    }
}

/// Each figure of the day, by its name: the slowest boot and shutdown in
/// seconds, each kind's errors, his crashes and ours, the minutes lost in
/// the day's worst moments, in all and by place, with the turns he stopped
/// and the agents he corrected in them, the most each watched program
/// held, the agents that died, the most defunct children under one parent,
/// and the asks for a secret: shown, said yes to unread, asked again,
/// avoidable; and the most any disk was in use, and each by its mount,
/// when a guard said any; each part of the launcher's median, p99, slowest and share past its bar, the same of
/// programs' openings and ends with how many outlived the wait, and the
/// worst p99 of typing into pi, when any were timed. A kind with no errors is
/// written as none, so its days have a median.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a figure only needs to be near: seconds, mebibytes and counts"
)]
pub fn of(day: &Day) -> BTreeMap<String, f64> {
    let mut figures = BTreeMap::new();
    let seconds = |micros: i64| micros as f64 / 1e6;
    if let Some(slowest) = day.boots.values().filter_map(Boot::to_ready).max() {
        figures.insert("boot.seconds".to_owned(), seconds(slowest));
    }
    if let Some(slowest) = day.boots.values().filter_map(Boot::shutdown).max() {
        figures.insert("shutdown.seconds".to_owned(), seconds(slowest));
    }
    for kind in KINDS {
        let errors: u64 = day
            .things
            .values()
            .filter(|thing| thing.kind == Some(kind))
            .map(Thing::figured_errors)
            .sum();
        figures.insert(format!("{}.errors", kind.name()), errors as f64);
    }
    // A crash in Joel's programs' or session's slice is his, and any other,
    // as of an agent's test, ours: on 12 November 39 of the day's 64 were
    // one agent's sway that never started.
    let his: u64 = day.things.values().map(|thing| thing.his_crashes).sum();
    let crashes: u64 = day.things.values().map(|thing| thing.crashes).sum();
    figures.insert("crashes.his".to_owned(), his as f64);
    figures.insert(
        "crashes.ours".to_owned(),
        crashes.saturating_sub(his) as f64,
    );
    felt(&day.feel, &mut figures);
    held(&day.memory, &mut figures);
    figures.insert("agents.died".to_owned(), day.agents.died.len() as f64);
    figures.insert(
        "defunct.most-under-one-parent".to_owned(),
        day.defunct.most as f64,
    );
    let asks = &day.asks;
    figures.insert("asks.shown".to_owned(), asks.shown as f64);
    figures.insert("asks.unread-yeses".to_owned(), asks.unread_yeses as f64);
    figures.insert("asks.again".to_owned(), asks.again as f64);
    figures.insert(
        "asks.avoidable-percent".to_owned(),
        asks.avoidable_percent(),
    );
    filled(day, &mut figures);
    for part in day.launcher.parts() {
        let timed = part.timed;
        if let (Some(median), Some(p99)) = (timed.median(), timed.p99()) {
            let mut put = |figure: &str, value: f64| {
                figures.insert(format!("launcher.{}.{figure}", part.name), value);
            };
            put("median-ms", median as f64);
            put("p99-ms", p99 as f64);
            put("slowest-ms", timed.slowest_ms as f64);
            put("late-percent", timed.late_percent());
            if !timed.pooled.is_empty() {
                put("pooled", timed.pooled_count() as f64);
            }
        }
    }
    // The searches he typed and those he gave up on, never what he sought.
    let searches = &day.launcher.searches;
    if searches.typed > 0 {
        figures.insert("launcher.searches.typed".to_owned(), searches.typed as f64);
        figures.insert(
            "launcher.searches.missed".to_owned(),
            searches.missed as f64,
        );
    }
    // Our side's: an opening from its process's start, an end from its
    // window gone, neither from Joel's ask; a daemon's ready and a pi's
    // start as each said it; and a service gone in a restart, from systemd
    // stopping it.
    for (name, spread) in [
        ("launches.opened", day.launches.openings()),
        ("launches.ended", day.launches.ends()),
        ("launches.ready", day.launches.readies()),
        ("launches.pi", day.launches.pi_starts()),
        ("switch.restart", day.launches.restarts()),
    ] {
        if let Some(spread) = spread {
            let mut put = |figure: &str, value: f64| {
                figures.insert(format!("{name}.{figure}"), value);
            };
            put("median-ms", spread.median_ms as f64);
            put("p99-ms", spread.p99_ms as f64);
            put("slowest-ms", spread.slowest.0 as f64);
            put("late-percent", spread.late_percent());
        }
    }
    if day.launches.said().is_some() {
        figures.insert(
            "launches.outlived".to_owned(),
            day.launches.outlived() as f64,
        );
    }
    if let Some(worst) = typing::worst(&day.typing) {
        figures.insert("typing.worst-p99-ms".to_owned(), worst.p99_ms);
    }
    figures
}

/// The day's worst moments as figures: the minutes they lost, in all and
/// by place, so each is owned by whoever owns where it went (pi, the
/// launcher or Chrome), and the agents' turns he stopped and the agents
/// he corrected in them.
fn felt(feel: &[Pain], figures: &mut BTreeMap<String, f64>) {
    let lost: f64 = feel.iter().map(|pain| pain.lost_seconds).sum();
    figures.insert("feel.lost-minutes".to_owned(), lost / 60.0);
    for pain in feel {
        *figures
            .entry(format!("feel.{}.lost-minutes", pain.place))
            .or_default() += pain.lost_seconds / 60.0;
    }
    let stopped: u32 = feel.iter().map(|pain| pain.signs.stopped).sum();
    let corrections: u32 = feel.iter().map(|pain| pain.signs.corrections).sum();
    figures.insert("feel.stopped".to_owned(), f64::from(stopped));
    figures.insert("feel.corrections".to_owned(), f64::from(corrections));
}

/// What each watched program held, in MiB: the most its copies held
/// together, the most one copy held, which is the figure for a program run
/// as one, since the sum counts its old and new copy both at a hand-over,
/// and a typical and a heavy copy, each the mean over the day's
/// looks, when it was seen running, beside the share of those looks that
/// counted every copy by its Pss. The share marks the scale the typical
/// and heavy copy are on: under 100 on a day partly by Rss, so a fall
/// back to Rss reads as that, not a regression. It's absent where the
/// day's looks began before they were counted, in a file written before
/// this count or by an older health, whose scale isn't known. The most
/// held is one look's, not a mean, so on a mixed day the share doesn't
/// say which measure that look took.
#[expect(
    clippy::cast_precision_loss,
    reason = "a figure only needs to be near: mebibytes and counts"
)]
fn held(memory: &BTreeMap<String, Memory>, figures: &mut BTreeMap<String, f64>) {
    for (name, memory) in memory {
        figures.insert(
            format!("memory.{name}.most-mib"),
            memory.most_kib as f64 / 1024.0,
        );
        // A day kept before the one copy's most was has none, and a 0 there
        // would read as the program holding nothing.
        if memory.most_one_kib > 0 {
            figures.insert(
                format!("memory.{name}.copy-most-mib"),
                memory.most_one_kib as f64 / 1024.0,
            );
        }
        if memory.looks > 0 {
            let mean = |sum: u64| sum as f64 / memory.looks as f64 / 1024.0;
            figures.insert(
                format!("memory.{name}.copy-median-mib"),
                mean(memory.median_sum_kib),
            );
            figures.insert(
                format!("memory.{name}.copy-p95-mib"),
                mean(memory.p95_sum_kib),
            );
            if let Some(by_pss) = memory.looks_by_pss {
                figures.insert(
                    format!("memory.{name}.looks-by-pss-percent"),
                    by_pss.min(memory.looks) as f64 * 100.0 / memory.looks as f64,
                );
            }
        }
    }
}

/// The most any disk was in use, and each by its mount, so a full one is
/// named where it is, when a guard said any.
fn filled(day: &Day, figures: &mut BTreeMap<String, f64>) {
    if !day.disks.filesystems.is_empty() {
        figures.insert(
            "disk.most-used-percent".to_owned(),
            day.disks.most_used_percent(),
        );
    }
    for (mount, disk) in &day.disks.filesystems {
        figures.insert(
            format!("disk.{mount}.most-used-percent"),
            disk.most_used_percent(),
        );
    }
}

/// The day as written: its tally, and its figures beside it under
/// `figures` and each one's side under `sides`, and the services whose
/// restarts said no ready line under `unstamped`, for cadence day to name
/// to their owners; a day read back passes over all three, since they're
/// worked out again from the tally.
pub fn written(day: &Day) -> serde_json::Result<Vec<u8>> {
    let mut whole = serde_json::to_value(day)?;
    let figures = of(day);
    let sides: BTreeMap<&String, Side> = figures.keys().map(|name| (name, side(name))).collect();
    whole["sides"] = serde_json::to_value(sides)?;
    whole["figures"] = serde_json::to_value(&figures)?;
    whole["unstamped"] = serde_json::to_value(day.launches.unstamped())?;
    serde_json::to_vec(&whole)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::Died;
    use crate::day::tests::entry;
    use crate::day::{Kind, Thing};
    use crate::disk::Filesystem;
    use crate::feel::Signs;
    use crate::journal::{Entry, Job};
    use crate::launches;
    use crate::memory::Memory;
    use crate::typing::Sample;

    #[test]
    fn the_days_figures_come_from_its_tally() {
        let mut day = Day::new("2026-11-12");
        day.boots.insert(
            "a".into(),
            Boot {
                started: 1,
                firmware: 9_000_000,
                loader: 1_000_000,
                asked: Some(2_000_000),
                opened: Some(22_000_000),
                ready: Some(37_000_000),
                stopping: Some(100_000_000),
                ended: Some(104_500_000),
                ..Boot::default()
            },
        );
        day.things.insert(
            "chrome".into(),
            Thing {
                kind: Some(Kind::Programs),
                errors: 9,
                agents_errors: 2,
                crashes: 3,
                his_crashes: 1,
                ..Thing::default()
            },
        );
        day.memory.insert(
            "pi".into(),
            Memory {
                most_kib: 30 << 20,
                ..Memory::default()
            },
        );
        day.agents.died.insert("s".into(), Died::default());
        day.asks.shown = 4;
        day.asks.again = 2;
        day.disks.filesystems.insert(
            "/".into(),
            Filesystem {
                size: 200,
                least_free: 30,
                ..Filesystem::default()
            },
        );
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("boot.seconds"),
                figure("shutdown.seconds"),
                figure("programs.errors"),
                figure("devices.errors"),
                figure("memory.pi.most-mib"),
                figure("agents.died"),
                figure("asks.shown"),
                figure("asks.again"),
                figure("disk.most-used-percent"),
                (figure("crashes.his"), figure("crashes.ours")),
            ),
            (
                Some(27.0),
                Some(4.5),
                Some(4.0),
                Some(0.0),
                Some(30_720.0),
                Some(1.0),
                Some(4.0),
                Some(2.0),
                Some(85.0),
                (Some(1.0), Some(2.0)),
            ),
            "a figure wasn't worked out from the day's tally: {figures:?}"
        );
    }

    #[test]
    fn the_most_one_copy_held_is_figured_apart_from_the_sum() {
        let mut day = Day::new("2026-12-11");
        day.memory.insert(
            "quickshell".into(),
            Memory {
                most_kib: 863 << 10,
                most_one_kib: 478 << 10,
                ..Memory::default()
            },
        );
        day.memory.insert(
            "pi".into(),
            Memory {
                most_kib: 30 << 20,
                ..Memory::default()
            },
        );
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("memory.quickshell.most-mib"),
                figure("memory.quickshell.copy-most-mib"),
                figure("memory.pi.copy-most-mib"),
            ),
            (Some(863.0), Some(478.0), None),
            "the sum of two shells at a hand-over was figured as one's, or a day \
             kept before one copy's most was figured as holding nothing: {figures:?}"
        );
    }

    #[test]
    fn a_typical_and_a_heavy_copy_are_figured_over_the_days_looks() {
        let mut day = Day::new("2026-11-21");
        day.memory.insert(
            "pi-conversation".into(),
            Memory {
                looks: 4,
                median_sum_kib: (4 * 300) << 10,
                p95_sum_kib: (2 * (500 + 700)) << 10,
                looks_by_pss: Some(3),
                ..Memory::default()
            },
        );
        day.memory.insert("quickshell".into(), Memory::default());
        let looked = |looks_by_pss| Memory {
            looks: 2,
            looks_by_pss,
            ..Memory::default()
        };
        day.memory.insert("overcounted".into(), looked(Some(5)));
        day.memory.insert("resumed".into(), looked(None));
        day.memory.insert("by-rss".into(), looked(Some(0)));
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("memory.pi-conversation.copy-median-mib"),
                figure("memory.pi-conversation.copy-p95-mib"),
            ),
            (Some(300.0), Some(600.0)),
            "each the mean of the day's looks, in MiB"
        );
        assert_eq!(
            figure("memory.pi-conversation.looks-by-pss-percent"),
            Some(75.0),
            "three of the four looks counted every copy by its share"
        );
        assert_eq!(
            figure("memory.quickshell.looks-by-pss-percent"),
            None,
            "no looks, so no share of them"
        );
        assert_eq!(
            figure("memory.overcounted.looks-by-pss-percent"),
            Some(100.0),
            "a kept day saying more looks by Pss than it had reads as all of them"
        );
        assert_eq!(
            figure("memory.resumed.looks-by-pss-percent"),
            None,
            "looks kept before they were counted, so no share is known"
        );
        assert_eq!(
            figure("memory.by-rss.looks-by-pss-percent"),
            Some(0.0),
            "looks counted, none of them by Pss, read as none rather than unknown"
        );
        assert_eq!(
            (
                figure("memory.quickshell.copy-median-mib"),
                figure("memory.quickshell.copy-p95-mib"),
            ),
            (None, None),
            "never seen running, so no typical or heavy copy"
        );
    }

    #[test]
    fn the_launcher_and_typing_are_figured_when_timed() {
        let mut day = Day::new("2026-11-12");
        day.launcher.took(
            "launcher: 4 drawers in home presented a median 42 ms from the key, the slowest \
             134 ms, the p99 134 ms, 3 within 50 ms",
        );
        day.launcher.took(
            "launcher: 2 keys presented a median 40 ms from the key, the slowest 90 ms, \
             the p99 90 ms, 1 within 50 ms",
        );
        for took in [38, 41, 52] {
            day.launcher.keys.pool(took);
        }
        day.launcher.searches.typed = 20;
        day.launcher.searches.missed = 11;
        day.typing = vec![
            Sample {
                keys: 400,
                p99_ms: 21.0,
                ..Sample::default()
            },
            Sample {
                keys: 400,
                p99_ms: 9.0,
                ..Sample::default()
            },
        ];
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("launcher.drawers.median-ms"),
                figure("launcher.drawers.p99-ms"),
                figure("launcher.drawers.slowest-ms"),
                figure("launcher.drawers.late-percent"),
                (
                    figure("launcher.keys.p99-ms"),
                    figure("launcher.keys.pooled")
                ),
                figure("launcher.drawers.pooled"),
                figure("typing.worst-p99-ms"),
                (
                    figure("launcher.searches.typed"),
                    figure("launcher.searches.missed")
                ),
            ),
            (
                Some(42.0),
                Some(134.0),
                Some(134.0),
                Some(25.0),
                (Some(52.0), Some(3.0)),
                None,
                Some(21.0),
                (Some(20.0), Some(11.0)),
            ),
            "the launcher's parts or typing in pi weren't figured from the day: {figures:?}"
        );
    }

    #[test]
    fn openings_and_ends_are_figured_as_ours() {
        let mut day = Day::new("2026-11-12");
        for line in [
            "opened foot 212 ms after its process started",
            "opened foot 420 ms after its process started",
            "closed zoom; its process was still running 30 s later",
        ] {
            day.launches.took(launches::IDENTIFIER, line);
        }
        day.launches
            .took("dictation", "dictation: ready in 1065 ms");
        day.launches
            .took(launches::PI, "pi: ready in 4120 ms, session 01a1c28f");
        day.launches
            .restarted
            .insert("google.service".to_owned(), vec![64]);
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("launches.opened.median-ms"),
                figure("launches.opened.slowest-ms"),
                figure("launches.opened.late-percent"),
                figure("launches.ended.median-ms"),
                figure("launches.outlived"),
                figure("launches.ready.slowest-ms"),
                figure("launches.pi.late-percent"),
                figure("switch.restart.slowest-ms"),
            ),
            (
                Some(212.0),
                Some(420.0),
                Some(50.0),
                None,
                Some(1.0),
                Some(1065.0),
                Some(100.0),
                Some(64.0),
            ),
            "the day's openings and ends weren't figured: {figures:?}"
        );
        assert_eq!(
            side("launches.opened.p99-ms"),
            Side::Ours,
            "an opening timed from its process's start was taken for Joel's own wait"
        );
    }

    #[test]
    fn only_what_joel_waited_for_or_saw_is_his() {
        let sides = [
            "boot.seconds",
            "launcher.keys.late-percent",
            "words.errors",
            "asks.again",
            "crashes.his",
            "crashes.ours",
            "asks.avoidable-percent",
            "programs.errors",
            "typing.worst-p99-ms",
            "memory.pi.most-mib",
        ]
        .map(side);
        assert_eq!(
            sides,
            [
                Side::His,
                Side::His,
                Side::His,
                Side::His,
                Side::His,
                Side::Ours,
                Side::Ours,
                Side::Ours,
                Side::Ours,
                Side::Ours
            ],
            "a stand-in was counted as Joel's side, or what he waited for as ours"
        );
    }

    #[test]
    fn the_day_is_written_with_its_figures_and_read_back_without() {
        let mut day = Day::new("2026-11-12");
        day.agents.died.insert("s".into(), Died::default());
        let bytes = written(&day).expect("the day wasn't written");
        let read: serde_json::Value = serde_json::from_slice(&bytes).expect("not JSON");
        assert_eq!(
            read["figures"]["agents.died"],
            serde_json::json!(1.0),
            "the written day has no figures beside its tally: {read}"
        );
        assert_eq!(
            (
                &read["sides"]["agents.died"],
                &read["sides"]["boot.seconds"]
            ),
            (&serde_json::json!("ours"), &serde_json::Value::Null),
            "a figure written says no side, or a figure not written does: {read}"
        );
        let back: Day = serde_json::from_slice(&bytes).expect("the written day doesn't read back");
        assert_eq!(back, day, "the day read back isn't the day written");
    }

    #[test]
    fn the_day_is_written_with_its_services_that_said_no_ready_line() {
        let mut day = Day::new("2026-11-13");
        for (at, job) in [(1_000_000, Job::Stopping), (1_064_000, Job::Started)] {
            day.take(&Entry {
                at,
                since_boot: at,
                job: Some(job),
                ..entry("google.service", 6, "")
            });
        }
        let bytes = written(&day).expect("the day wasn't written");
        let read: serde_json::Value = serde_json::from_slice(&bytes).expect("not JSON");
        assert_eq!(
            read["unstamped"],
            serde_json::json!({"google.service": 1}),
            "a restart with no ready line wasn't written by its service: {read}"
        );
    }

    #[test]
    fn each_places_lost_minutes_and_his_stops_and_corrections_are_figured() {
        let mut day = Day::new("2026-11-13");
        let pain = |place: &str, lost_seconds: f64, stopped: u32, corrections: u32| Pain {
            place: place.into(),
            lost_seconds,
            signs: Signs {
                stopped,
                corrections,
                ..Signs::default()
            },
            ..Pain::default()
        };
        day.feel = vec![
            pain("pi", 600.0, 1, 0),
            pain("pi", 300.0, 1, 2),
            pain("launcher", 60.0, 0, 0),
        ];
        day.disks.filesystems.insert(
            "/var/cache/builds".into(),
            Filesystem {
                size: 100,
                least_free: 0,
                ..Filesystem::default()
            },
        );
        let figures = of(&day);
        let figure = |name: &str| figures.get(name).copied();
        assert_eq!(
            (
                figure("feel.lost-minutes"),
                figure("feel.pi.lost-minutes"),
                figure("feel.launcher.lost-minutes"),
                figure("feel.chrome.lost-minutes"),
                figure("feel.stopped"),
                figure("feel.corrections"),
                figure("disk./var/cache/builds.most-used-percent"),
            ),
            (
                Some(16.0),
                Some(15.0),
                Some(1.0),
                None,
                Some(2.0),
                Some(2.0),
                Some(100.0),
            ),
            "a place's minutes, his stops or corrections, or a disk by its mount \
             weren't figured: {figures:?}"
        );
    }
}
