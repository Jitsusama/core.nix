use disk_guard::band::Band;
use disk_guard::plan::{Candidate, Class, Group, clears, plan, ripens, windows};
use disk_guard::units::{float, whole};
use std::path::PathBuf;

/// A small seeded generator, so a failing case can be named and replayed.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A draw below `n`, as an index or a count.
    fn index(&mut self, n: usize) -> usize {
        usize::try_from(self.below(n as u64)).unwrap()
    }

    fn band(&mut self) -> Band {
        [
            Band::Healthy,
            Band::Filling,
            Band::NearlyFull,
            Band::CriticallyFull,
        ][self.index(4)]
    }

    fn class(&mut self) -> Class {
        let bool = |draw: &mut Draw| draw.below(2) == 0;
        match self.below(21) {
            0 => Class::Target,
            1 => Class::Install,
            2 => Class::Variant,
            3 => Class::Scratch {
                healthy: bool(self).then_some(30.0 * DAY),
            },
            4 => Class::Snapshot,
            5 => Class::Workspace,
            6 => Class::Temp,
            7 => Class::Trash,
            8 => Class::Cache {
                rank: u8::try_from(self.below(40)).unwrap(),
                from: self.band(),
            },
            9 => Class::Coredump,
            10 => Class::NixBuild,
            11 => Class::Replaced,
            12 => Class::Garbage {
                kept: bool(self),
                order: u16::try_from(self.below(20)).unwrap(),
            },
            13 => Class::Generations { kept: bool(self) },
            14 => Class::Producer {
                every: bool(self).then_some(6.0 * HOUR),
                from: bool(self).then(|| self.band()),
            },
            15 => Class::Log,
            16 => Class::QuestTemp {
                keeps: [DAY, 7.0 * DAY][self.index(2)],
            },
            17 => Class::QuestScratch,
            18 => Class::QuestRoot,
            19 => Class::StoreRoot {
                unused: [DAY, 7.0 * DAY][self.index(2)],
            },
            _ => Class::Podman { unused: bool(self) },
        }
    }

    fn candidate(&mut self, n: usize) -> Candidate {
        Candidate {
            path: PathBuf::from(format!("/home/u/{n}")),
            class: self.class(),
            // From fresh to a fortnight, often at a window's very edge.
            idle: HOUR * EDGES[self.index(7)]
                + float(self.below(2)) * float(self.below(14 * whole(DAY))),
            size: self.below(4 * GIB),
            occupied: self.below(4) == 0,
            session_keeps: [None, Some(DAY)][self.index(2)],
            spent: self.below(4) == 0,
            checkout: None,
        }
    }
}

const HOUR: f64 = 3600.0;
const DAY: f64 = 86400.0;
/// The idle hours a draw begins from, most of them a window's very edge.
const EDGES: [f64; 7] = [0.0, 1.0, 2.0, 6.0, 24.0, 25.0, 168.0];
const GIB: u64 = 1 << 30;

fn candidate(name: &str, class: Class, idle: f64) -> Candidate {
    Candidate {
        path: PathBuf::from(format!("/home/u/{name}")),
        class,
        idle,
        size: GIB,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    }
}

fn occupied(mut candidate: Candidate) -> Candidate {
    candidate.occupied = true;
    candidate
}

fn spent(mut candidate: Candidate) -> Candidate {
    candidate.spent = true;
    candidate
}

/// The names a plan takes, in order, with the whole shortfall unbounded.
fn taken(candidates: &[Candidate], band: Band) -> Vec<String> {
    plan(candidates, band, None, |_| 1.0)
        .iter()
        .map(|step| {
            candidates[step.index]
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

/// One of each kind, aged so each band takes a different share.
fn everything() -> Vec<Candidate> {
    vec![
        candidate("target-5h", Class::Target, 5.0 * HOUR),
        candidate("target-7h", Class::Target, 7.0 * HOUR),
        spent(candidate("target-merged", Class::Target, 0.0)),
        occupied(candidate("target-shell-23h", Class::Target, 23.0 * HOUR)),
        occupied(candidate("target-shell-25h", Class::Target, 25.0 * HOUR)),
        candidate("install-7h", Class::Install, 7.0 * HOUR),
        occupied(candidate("install-shell-2d", Class::Install, 2.0 * DAY)),
        candidate("variant-8d", Class::Variant, 8.0 * DAY),
        candidate("variant-2d", Class::Variant, 2.0 * DAY),
        candidate(
            "cache-go",
            Class::Cache {
                rank: 0,
                from: Band::NearlyFull,
            },
            0.0,
        ),
        candidate("temp-2d", Class::Temp, 2.0 * DAY),
        candidate("trash-31d", Class::Trash, 31.0 * DAY),
        candidate("trash-8d", Class::Trash, 8.0 * DAY),
        candidate("core-2d", Class::Coredump, 2.0 * DAY),
        candidate("core-1h", Class::Coredump, HOUR),
        candidate("replaced-2d", Class::Replaced, 2.0 * DAY),
        candidate("scratch-2d", Class::Scratch { healthy: None }, 2.0 * DAY),
        candidate(
            "scratch-31d",
            Class::Scratch {
                healthy: Some(30.0 * DAY),
            },
            31.0 * DAY,
        ),
    ]
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[test]
fn healthy_takes_only_waste_and_week_old_leftovers() {
    let names = sorted(taken(&everything(), Band::Healthy));
    let expected = [
        "scratch-31d",
        "target-merged",
        "temp-2d",
        "trash-31d",
        "variant-8d",
    ];
    assert_eq!(names, expected);
}

/// A coredump a day old goes too: on 9 November two of Nix's from two
/// days before held 3.7 GB of a disk filling for days, their crashes long
/// since in the journal.
#[test]
fn filling_adds_idle_targets_but_not_installs_or_occupied_trees() {
    let names = sorted(taken(&everything(), Band::Filling));
    let expected = [
        "core-2d",
        "replaced-2d",
        "scratch-2d",
        "scratch-31d",
        "target-7h",
        "target-merged",
        "temp-2d",
        "trash-31d",
        "trash-8d",
        "variant-2d",
        "variant-8d",
    ];
    assert_eq!(names, expected);
}

#[test]
fn nearly_full_adds_caches_idle_installs_old_cores_and_trees_occupied_a_day() {
    let names = taken(&everything(), Band::NearlyFull);
    for name in [
        "cache-go",
        "install-7h",
        "core-2d",
        "target-shell-25h",
        "target-5h",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} stayed: {names:?}");
    }
    for name in ["target-shell-23h", "install-shell-2d", "core-1h"] {
        assert!(!names.iter().any(|n| n == name), "{name} went: {names:?}");
    }
}

#[test]
fn critically_full_takes_everything_offered() {
    assert_eq!(
        taken(&everything(), Band::CriticallyFull).len(),
        everything().len()
    );
}

#[test]
fn a_clear_takes_what_a_critically_full_disk_would_but_nothing_in_use() {
    let mut all = everything();
    all.push(candidate("temp-1h", Class::Temp, HOUR));
    all.push(candidate(
        "garbage",
        Class::Garbage {
            kept: false,
            order: 0,
        },
        DAY,
    ));
    let names: Vec<_> = all
        .iter()
        .filter(|candidate| clears(candidate))
        .map(|candidate| {
            candidate
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    for name in [
        "target-shell-23h",
        "target-shell-25h",
        "install-shell-2d",
        "core-1h",
    ] {
        assert!(
            !names.iter().any(|n| n == name),
            "{name} is in use: {names:?}"
        );
    }
    assert!(
        !names.iter().any(|n| n == "temp-1h"),
        "a young temporary may still be its maker's"
    );
    assert!(
        !names.iter().any(|n| n == "garbage"),
        "the store's garbage is the store's to collect"
    );
    assert_eq!(
        names.len(),
        everything().len() - 4,
        "the rest all go: {names:?}"
    );
}

#[test]
fn a_finished_tree_someone_sits_in_is_judged_as_occupied() {
    let tree = occupied(spent(candidate("merged-shell", Class::Target, HOUR)));
    assert_eq!(
        taken(std::slice::from_ref(&tree), Band::Filling),
        Vec::<String>::new()
    );
    assert_eq!(
        plan(&[tree], Band::CriticallyFull, None, |_| 1.0)[0].group,
        Group::Occupied
    );
}

#[test]
fn a_cache_is_taken_from_its_own_band_on() {
    let soon = candidate(
        "soon",
        Class::Cache {
            rank: 0,
            from: Band::Filling,
        },
        0.0,
    );
    let late = candidate(
        "late",
        Class::Cache {
            rank: 0,
            from: Band::CriticallyFull,
        },
        0.0,
    );
    let both = [soon, late];
    assert_eq!(taken(&both, Band::Healthy), Vec::<String>::new());
    assert_eq!(taken(&both, Band::Filling), ["soon"]);
    assert_eq!(taken(&both, Band::NearlyFull), ["soon"]);
    assert_eq!(taken(&both, Band::CriticallyFull), ["soon", "late"]);
}

#[test]
fn what_a_quest_at_work_left_in_its_tmp_goes_after_a_week_or_sooner_nearly_full() {
    // A quest's tmp/ may hold what its session still means to read, so
    // only a week with nothing written takes it, where its source says
    // a week, on a disk that's merely filling too; one nearly full takes
    // a day's, and one critically full six hours'.
    let left = |name, idle| candidate(name, Class::QuestTemp { keeps: 7.0 * DAY }, idle);
    let all = [
        left("week", 8.0 * DAY),
        left("days", 2.0 * DAY),
        left("hours", 7.0 * HOUR),
    ];
    assert_eq!(taken(&all, Band::Healthy), ["week"]);
    assert_eq!(taken(&all, Band::Filling), ["week"]);
    assert_eq!(sorted(taken(&all, Band::NearlyFull)), ["days", "week"]);
    assert_eq!(
        sorted(taken(&all, Band::CriticallyFull)),
        ["days", "hours", "week"]
    );
}

#[test]
fn what_a_quest_at_work_left_beside_its_tmp_goes_after_a_week_or_two_days_nearly_full() {
    // A lab or a run beside tmp/ is likelier to be read again than what's
    // in it, so a nearly full disk waits two days for one, and a
    // critically full one twelve hours; healthy or filling, a week.
    let left = |name, idle| candidate(name, Class::QuestScratch, idle);
    let all = [
        left("week", 8.0 * DAY),
        left("days", 3.0 * DAY),
        left("day", 1.5 * DAY),
        left("hours", 13.0 * HOUR),
        left("young", 7.0 * HOUR),
    ];
    assert_eq!(taken(&all, Band::Healthy), ["week"]);
    assert_eq!(taken(&all, Band::Filling), ["week"]);
    assert_eq!(sorted(taken(&all, Band::NearlyFull)), ["days", "week"]);
    assert_eq!(
        sorted(taken(&all, Band::CriticallyFull)),
        ["day", "days", "hours", "week"]
    );
}

#[test]
fn a_build_a_quest_at_work_linked_into_its_tmp_goes_after_a_day() {
    // What the link keeps from collection, a build makes again in minutes,
    // so a day unwritten is enough healthy, and six hours nearly full.
    let root = |name, idle| candidate(name, Class::QuestRoot, idle);
    let all = [
        root("days", 2.0 * DAY),
        root("hours", 7.0 * HOUR),
        root("young", 5.0 * HOUR),
    ];
    assert_eq!(taken(&all, Band::Healthy), ["days"]);
    assert_eq!(taken(&all, Band::Filling), ["days"]);
    assert_eq!(sorted(taken(&all, Band::NearlyFull)), ["days", "hours"]);
    assert_eq!(sorted(taken(&all, Band::CriticallyFull)), ["days", "hours"]);
}

#[test]
fn a_tools_link_goes_by_its_sources_window_and_six_hours_nearly_full() {
    // Its source says how long its tool's builds are worth keeping; a disk
    // nearly full waits no more than six hours for them, as for a quest's.
    let root = |name, idle| candidate(name, Class::StoreRoot { unused: 7.0 * DAY }, idle);
    let all = [
        root("week", 8.0 * DAY),
        root("days", 2.0 * DAY),
        root("hours", 7.0 * HOUR),
        root("young", 5.0 * HOUR),
    ];
    assert_eq!(taken(&all, Band::Healthy), ["week"]);
    assert_eq!(taken(&all, Band::Filling), ["week"]);
    assert_eq!(
        sorted(taken(&all, Band::NearlyFull)),
        ["days", "hours", "week"]
    );
    assert_eq!(
        sorted(taken(&all, Band::CriticallyFull)),
        ["days", "hours", "week"]
    );
}

#[test]
fn a_cache_nothing_wrote_to_for_a_week_goes_while_filling() {
    // On 11 November a laptop's guard sat filling at 18% free and said it
    // had cleared all it may, with 14 GiB of lima images and Go's build
    // cache it could fetch or build again, since a cache went only once
    // the disk was nearly full. One in use is written to, so it stays.
    let cache = |name, idle| {
        candidate(
            name,
            Class::Cache {
                rank: 0,
                from: Band::NearlyFull,
            },
            idle,
        )
    };
    let both = [cache("idle", 8.0 * DAY), cache("used", 6.0 * DAY)];
    assert_eq!(taken(&both, Band::Healthy), Vec::<String>::new());
    assert_eq!(taken(&both, Band::Filling), ["idle"]);
    assert_eq!(taken(&both, Band::NearlyFull), ["idle", "used"]);
}

#[test]
fn the_plan_goes_cheapest_loss_first() {
    let candidates = vec![
        occupied(candidate("occupied", Class::Target, 0.0)),
        candidate("replaced", Class::Replaced, 2.0 * DAY),
        candidate("idle-newer", Class::Target, HOUR),
        candidate("idle-older", Class::Target, 9.0 * HOUR),
        candidate(
            "cache-modules",
            Class::Cache {
                rank: 5,
                from: Band::NearlyFull,
            },
            0.0,
        ),
        candidate(
            "cache-build",
            Class::Cache {
                rank: 0,
                from: Band::NearlyFull,
            },
            0.0,
        ),
        candidate(
            "producer",
            Class::Producer {
                every: None,
                from: Some(Band::Filling),
            },
            2.0 * HOUR,
        ),
        candidate("variant", Class::Variant, 3.0 * HOUR),
        candidate(
            "garbage",
            Class::Garbage {
                kept: true,
                order: 0,
            },
            0.0,
        ),
        candidate("snapshot", Class::Snapshot, 0.0),
    ];
    let order = taken(&candidates, Band::CriticallyFull);
    let expected = [
        "snapshot",
        "garbage",
        "variant",
        "producer",
        "cache-build",
        "cache-modules",
        "idle-older",
        "idle-newer",
        "replaced",
        "occupied",
    ];
    assert_eq!(order, expected);
}

#[test]
fn waste_goes_largest_first() {
    // Waste costs nothing to lose, so what frees most goes first: taken
    // longest idle first on 28 October, six thousand small temp entries
    // from before the boot kept a pass from 185 GiB of spent builds for an
    // hour.
    let sized = |mut candidate: Candidate, size: u64| {
        candidate.size = size;
        candidate
    };
    let candidates = vec![
        sized(candidate("temp-old", Class::Temp, 10.0 * DAY), 4096),
        sized(
            spent(candidate("build", Class::Target, 8.0 * HOUR)),
            50 * GIB,
        ),
        sized(candidate("trash-old", Class::Trash, 31.0 * DAY), GIB),
    ];
    assert_eq!(
        taken(&candidates, Band::Healthy),
        ["build", "trash-old", "temp-old"]
    );
}

#[test]
fn a_plan_stops_once_its_predicted_free_covers_the_shortfall() {
    let candidates: Vec<_> = (0..10)
        .map(|n| candidate(&format!("t{n}"), Class::Target, f64::from(10 + n) * HOUR))
        .collect();
    let steps = plan(&candidates, Band::Filling, Some(3 * GIB), |_| 1.0);
    assert_eq!(steps.len(), 3);
    // Compressed targets free half their size, so twice as many are planned.
    let steps = plan(&candidates, Band::Filling, Some(3 * GIB), |class| {
        if class == Class::Target { 0.5 } else { 1.0 }
    });
    assert_eq!(steps.len(), 6);
    assert_eq!(steps[0].predicted, GIB / 2);
}

#[test]
fn a_producer_runs_on_its_schedule_and_from_its_band_at_most_hourly() {
    let runs = |every: Option<f64>, from: Option<Band>, idle: f64, band: Band| {
        let producer = [candidate("gc", Class::Producer { every, from }, idle)];
        !plan(&producer, band, None, |_| 1.0).is_empty()
    };
    let six = Some(6.0 * HOUR);
    assert!(runs(six, None, 7.0 * HOUR, Band::Healthy), "due");
    assert!(!runs(six, None, 5.0 * HOUR, Band::Healthy), "not yet due");
    assert!(
        !runs(six, None, 5.0 * HOUR, Band::CriticallyFull),
        "no band of its own"
    );
    let filling = Some(Band::Filling);
    assert!(
        !runs(None, filling, f64::INFINITY, Band::Healthy),
        "before its band"
    );
    assert!(
        runs(None, filling, 2.0 * HOUR, Band::Filling),
        "in its band"
    );
    assert!(
        !runs(None, filling, 0.5 * HOUR, Band::Filling),
        "ran within the hour"
    );
    assert!(
        runs(None, filling, 2.0 * HOUR, Band::CriticallyFull),
        "in a band past its own"
    );
    assert!(
        runs(six, filling, 7.0 * HOUR, Band::Healthy),
        "either says when"
    );
}

/// On 9 November 16.6 of podman's 16.9 GB was images no container used,
/// growing 3 GB a day, on a disk filling for days: only a critically full
/// one pruned them.
#[test]
fn podman_prunes_its_cache_hourly_and_its_unused_images_daily_once_filling() {
    let dangling = Class::Podman { unused: false };
    let unused = Class::Podman { unused: true };
    let cache = Class::Cache {
        rank: 200,
        from: Band::NearlyFull,
    };
    let candidates = [
        candidate("podman-unused", unused, 2.0 * HOUR),
        candidate("podman", dangling, 2.0 * HOUR),
        candidate("cache", cache, 0.0),
        candidate("idle", Class::Target, 7.0 * HOUR),
    ];
    assert_eq!(taken(&candidates, Band::Healthy), [] as [&str; 0]);
    assert_eq!(taken(&candidates, Band::Filling), ["podman", "idle"]);
    assert_eq!(
        taken(&candidates, Band::NearlyFull),
        ["cache", "podman", "idle", "podman-unused"]
    );
    assert_eq!(
        taken(&candidates, Band::CriticallyFull),
        ["cache", "podman", "idle", "podman-unused"]
    );
    let a_day = [candidate("podman-unused", unused, DAY)];
    assert_eq!(taken(&a_day, Band::Filling), ["podman-unused"]);
    assert_eq!(taken(&a_day, Band::Healthy), [] as [&str; 0]);
    let recent = [
        candidate("podman-unused", unused, 0.5 * HOUR),
        candidate("podman", dangling, 0.5 * HOUR),
    ];
    assert!(
        taken(&recent, Band::CriticallyFull).is_empty(),
        "at most hourly"
    );
    assert!(
        dangling.command() && unused.command(),
        "a prune isn't measured as a command"
    );
}

#[test]
fn garbage_goes_in_its_own_order_and_healthy_keeps_what_its_budget_allows() {
    let garbage = |kept, order| Class::Garbage { kept, order };
    // Idle says nothing of garbage's order: the policy already set it.
    let candidates = [
        candidate("second", garbage(false, 1), 9.0 * HOUR),
        candidate("kept", garbage(true, 2), 10.0 * HOUR),
        candidate("first", garbage(false, 0), 1.0 * HOUR),
    ];
    assert_eq!(taken(&candidates, Band::Healthy), ["first", "second"]);
    assert_eq!(
        taken(&candidates, Band::Filling),
        ["first", "second", "kept"]
    );
    assert!(garbage(true, 0).command(), "measured alone");
}

#[test]
fn an_oversized_log_is_trimmed_as_waste_in_every_band() {
    let log = [candidate("app.log", Class::Log, 0.0)];
    for band in [
        Band::Healthy,
        Band::Filling,
        Band::NearlyFull,
        Band::CriticallyFull,
    ] {
        let steps = plan(&log, band, None, |_| 1.0);
        assert_eq!(steps.len(), 1, "{band:?}");
        assert_eq!(steps[0].group, Group::Waste, "{band:?}");
    }
}

/// Whether a band's window has passed for a candidate, read from the table
/// alone.
fn due(candidate: &Candidate, band: Band) -> bool {
    windows(candidate).1[band as usize].is_some_and(|window| candidate.idle >= window)
}

#[test]
fn property_a_plan_takes_only_what_is_due_cheapest_first_and_stops_once_covered() {
    for case in 1..=3000_u64 {
        let mut draw = Draw(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let band = draw.band();
        let candidates: Vec<Candidate> = (0..draw.index(40)).map(|n| draw.candidate(n)).collect();
        let ratio = |class: Class| if class == Class::Target { 0.5 } else { 1.0 };
        let all = plan(&candidates, band, None, ratio);
        let mut indices: Vec<usize> = all.iter().map(|step| step.index).collect();
        indices.sort_unstable();
        indices.dedup();
        assert_eq!(indices.len(), all.len(), "case {case}: a candidate twice");
        let wanted: Vec<usize> = (0..candidates.len())
            .filter(|&index| due(&candidates[index], band))
            .collect();
        assert_eq!(indices, wanted, "case {case}: what's due in {band:?}");
        for step in &all {
            assert_eq!(
                step.group,
                windows(&candidates[step.index]).0,
                "case {case}"
            );
        }
        assert!(
            all.windows(2).all(|pair| pair[0].group <= pair[1].group),
            "case {case}: cheapest loss first"
        );
        let shortfall = draw.below(16 * GIB);
        let bounded = plan(&candidates, band, Some(shortfall), ratio);
        assert_eq!(bounded, all[..bounded.len()], "case {case}: a prefix");
        let predicted = |steps: &[_]| -> u64 {
            steps
                .iter()
                .map(|step: &disk_guard::plan::Step| step.predicted)
                .sum()
        };
        if let Some((_, before)) = bounded.split_last() {
            assert!(
                predicted(before) < shortfall,
                "case {case}: went on past covering the shortfall"
            );
        }
        if predicted(&all) >= shortfall {
            assert!(
                predicted(&bounded) >= shortfall,
                "case {case}: stopped short"
            );
        } else {
            assert_eq!(bounded.len(), all.len(), "case {case}: took all it could");
        }
    }
}

fn sized(mut candidate: Candidate, size: u64) -> Candidate {
    candidate.size = size;
    candidate
}

fn scratch(name: &str, idle: f64) -> Candidate {
    candidate(name, Class::Scratch { healthy: None }, idle)
}

/// Every kind freeing all of its size, as one never measured is predicted.
fn at_size(_: Class) -> f64 {
    1.0
}

#[test]
fn what_ripens_answers_when_enough_the_band_waits_on_will_have_idled() {
    // A filling disk takes scratch a day idle: the first ripens in an
    // hour with a third of a gigabyte, the second in three with another
    // two thirds, so a gigabyte has ripened in three hours. What the band
    // takes already, or never does, counts for nothing.
    let candidates = [
        sized(scratch("ripens-3h", 21.0 * HOUR), GIB - GIB / 3),
        sized(scratch("ripens-1h", 23.0 * HOUR), GIB / 3),
        sized(scratch("ripens-5h", 19.0 * HOUR), GIB),
        sized(candidate("target-ripe", Class::Target, 7.0 * HOUR), 9 * GIB),
        sized(
            occupied(candidate("target-shell", Class::Target, 0.0)),
            9 * GIB,
        ),
    ];
    let seconds = ripens(&candidates, Band::Filling, GIB, at_size).unwrap();
    assert!(
        (seconds - 3.0 * HOUR).abs() < 1.0,
        "a gigabyte ripened other than in three hours: {seconds} s"
    );
}

#[test]
fn what_ripens_holds_what_its_kind_frees_of_its_size() {
    // Scratch measured to free a twentieth of its size holds about 100 MiB
    // of its 2 GiB toward a gigabyte, so it ripening in an hour isn't
    // enough, and the gigabyte comes with the dump in three.
    let candidates = [
        sized(scratch("compressed-1h", 23.0 * HOUR), 2 * GIB),
        sized(candidate("nix.zst", Class::Coredump, 21.0 * HOUR), GIB),
    ];
    let frees = |class: Class| match class {
        Class::Scratch { .. } => 0.05,
        _ => 1.0,
    };
    let seconds = ripens(&candidates, Band::Filling, GIB, frees).unwrap();
    assert!(
        (seconds - 3.0 * HOUR).abs() < 1.0,
        "what frees a gigabyte ripened other than in three hours: {seconds} s"
    );
}

#[test]
fn nothing_ripens_when_all_that_would_holds_less_than_asked() {
    // A survey reads gigabytes, so two kilobytes ripening is no reason
    // for one, nor are offers of no size, whose bytes no survey knows.
    let candidates = [
        sized(scratch("ripens-1h", 23.0 * HOUR), 1024),
        sized(scratch("ripens-2h", 22.0 * HOUR), 1024),
        sized(scratch("producer-1h", 23.0 * HOUR), 0),
    ];
    let ripening = ripens(&candidates, Band::Filling, GIB, at_size);
    assert_eq!(ripening, None, "two kilobytes ripened a gigabyte");
}

#[test]
fn a_dump_under_a_day_ripens_at_a_day() {
    // Under a day no band but the worst takes a dump, and from a day a
    // filling disk takes it at once: on 9 November two of Nix's held
    // 3.7 GB of a disk filling for days.
    let candidates = [sized(
        candidate("nix.zst", Class::Coredump, 23.0 * HOUR),
        2 * GIB,
    )];
    let seconds = ripens(&candidates, Band::Filling, GIB, at_size).unwrap();
    assert!(
        (seconds - HOUR).abs() < 1.0,
        "a dump 23 hours old ripened other than in an hour: {seconds} s"
    );
}

#[test]
fn nothing_ripens_where_the_band_takes_all_it_ever_will() {
    let candidates = [
        candidate("target-ripe", Class::Target, 7.0 * HOUR),
        occupied(candidate("target-shell", Class::Target, 0.0)),
    ];
    let ripening = ripens(&candidates, Band::Filling, GIB, at_size);
    assert_eq!(ripening, None, "something the band never waits on ripened");
    assert_eq!(
        ripens(&[], Band::Filling, GIB, at_size),
        None,
        "nothing ripened"
    );
}
