//! Each day's most swap in use: what the kernel's `/proc/meminfo` says
//! of swap, which readings a day keeps, how long days are kept, and what
//! `disk-guard account` says of them.

use disk_guard::swap::{FILE, Keeper, Peak, Peaks, Reading, STEP, day, load, note, reading};
use std::fs;

const GIB: u64 = 1 << 30;
const DAY: f64 = 86_400.0;

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// What a kernel with a 128 GiB swap file says, 32 GiB of it in use and
/// 8 GiB of that still compressed in memory, beside 48 GiB of programs'
/// memory in RAM, 1 GiB of which keeps its place in swap.
const MEMINFO: &str = "MemTotal:       130903140 kB\n\
                       Active(anon):    41943040 kB\n\
                       Inactive(anon):   8388608 kB\n\
                       Active(file):    20971520 kB\n\
                       SwapCached:       1048576 kB\n\
                       SwapTotal:      134217724 kB\n\
                       SwapFree:       100663292 kB\n\
                       Zswap:            2097152 kB\n\
                       Zswapped:         8388608 kB\n";

#[test]
fn swap_in_use_is_its_total_less_whats_free_and_zswaps_share_isnt_on_the_disk() {
    assert_eq!(
        reading(MEMINFO),
        Some(Reading {
            used: 32 * GIB,
            on_disk: 24 * GIB,
            programs: Some(79 * GIB),
        }),
        "in bytes, from the kernel's KiB, with programs' memory, each page once"
    );
    for line in [
        "Active(anon):    41943040 kB\n",
        "Inactive(anon):   8388608 kB\n",
        "SwapCached:       1048576 kB\n",
    ] {
        assert!(MEMINFO.contains(line), "the kernel's lines hold no {line}");
        assert_eq!(
            reading(&MEMINFO.replace(line, "")),
            Some(Reading {
                used: 32 * GIB,
                on_disk: 24 * GIB,
                programs: None,
            }),
            "a part of programs' memory unsaid leaves no sum, and swap as it reads: {line}"
        );
    }
    let cached = MEMINFO.replace("SwapCached:       1048576", "SwapCached:     999999999");
    assert_eq!(
        reading(&cached).and_then(|read| read.programs),
        Some(0),
        "a swap cache past the sum, which no kernel says, leaves nothing rather than wraps"
    );
    let without = MEMINFO.replace("Zswapped:         8388608 kB\n", "");
    assert_eq!(
        reading(&without).map(|read| read.on_disk),
        Some(32 * GIB),
        "a kernel without zswap writes all it swaps"
    );
}

#[test]
fn a_machine_with_no_swap_or_no_such_lines_has_no_reading() {
    let none = "SwapTotal:             0 kB\nSwapFree:              0 kB\n";
    assert_eq!(reading(none), None, "nothing to keep a peak of");
    assert_eq!(reading("Pages free: 12\n"), None, "not the kernel's lines");
    assert_eq!(reading(""), None, "an empty file");
}

fn read(used: u64, on_disk: u64) -> Reading {
    Reading {
        used,
        on_disk,
        programs: None,
    }
}

/// A reading with `held` of programs' memory, and little swap in use.
fn holding(held: u64) -> Reading {
    Reading {
        programs: Some(held),
        ..read(GIB, 0)
    }
}

#[test]
fn a_day_keeps_the_most_of_programs_memory_at_one_moment() {
    let mut peaks = Peaks::new();
    let noon = DECEMBER_9 + DAY / 2.0;
    // Kept by a guard from before the sum was read: the day has none.
    assert!(note(&mut peaks, noon, read(GIB, 0)), "a day's first");
    assert_eq!(peaks["2026-12-09"].programs, None, "none was read");
    assert!(
        note(&mut peaks, noon + 30.0, holding(60 * GIB)),
        "the first read of a day begun without one is kept"
    );
    assert!(
        !note(&mut peaks, noon + 60.0, holding(60 * GIB + STEP - 1)),
        "a climb under a step isn't written"
    );
    assert!(
        !note(&mut peaks, noon + 75.0, holding(GIB)),
        "less than the day's most changes nothing"
    );
    assert!(
        !note(&mut peaks, noon + 90.0, read(GIB, 0)),
        "a reading without the sum leaves the day's most standing"
    );
    assert!(
        note(&mut peaks, noon + 120.0, holding(60 * GIB + STEP)),
        "a whole step past the most is the new most"
    );
    assert_eq!(
        peaks["2026-12-09"].programs,
        Some(60 * GIB + STEP),
        "the day's most"
    );
    assert!(note(&mut peaks, noon + DAY, holding(GIB)), "the next day");
    assert_eq!(
        peaks["2026-12-10"].programs,
        Some(GIB),
        "a day of its own, though less than the day before"
    );
}

#[test]
fn a_day_keeps_its_first_reading_and_then_only_one_that_passes_its_most_by_a_step() {
    let mut peaks = Peaks::new();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert!(note(&mut peaks, noon, read(4 * GIB, GIB)), "a day's first");
    assert!(
        !note(&mut peaks, noon + 30.0, read(4 * GIB + STEP - 1, GIB)),
        "a climb under a step isn't written"
    );
    assert!(
        !note(&mut peaks, noon + 60.0, read(GIB, 0)),
        "less than the day's most changes nothing"
    );
    assert!(
        note(&mut peaks, noon + 90.0, read(4 * GIB + STEP, GIB)),
        "a whole step past the most is the new most"
    );
    assert!(
        note(&mut peaks, noon + 120.0, read(2 * GIB, GIB + STEP)),
        "what's on the disk has a most of its own moment"
    );
    let kept = Peak {
        used: 4 * GIB + STEP,
        on_disk: GIB + STEP,
        programs: None,
    };
    assert_eq!(
        peaks,
        Peaks::from([("2026-12-09".to_owned(), kept)]),
        "one day, each figure at its own most"
    );
}

#[test]
fn each_day_in_utc_has_its_own_most_and_days_past_thirty_are_let_go() {
    let mut peaks = Peaks::new();
    assert_eq!(day(DECEMBER_9 - 1.0), "2026-12-08", "a second before");
    for days in 0..31_u32 {
        let at = DECEMBER_9 + f64::from(days) * DAY;
        assert!(
            note(&mut peaks, at, read(u64::from(days) * GIB, 0)),
            "day {days}: a new day keeps its first, though less than the last day's"
        );
    }
    assert_eq!(peaks.len(), 30, "thirty days, the newest among them");
    assert_eq!(
        peaks.keys().next().map(String::as_str),
        Some("2026-12-10"),
        "the oldest went"
    );
    assert_eq!(peaks["2027-01-08"].used, 30 * GIB, "the newest is kept");
}

#[test]
fn a_keeper_writes_a_days_most_and_the_next_guard_goes_on_from_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::create_dir_all(&state).unwrap();
    let meminfo = dir.path().join("meminfo");
    let mut keeper = Keeper::new(state.clone(), meminfo.clone());
    keeper.beat(DECEMBER_9);
    assert!(
        !state.join(FILE).exists(),
        "with no meminfo to read, as on a Mac, nothing is kept"
    );
    fs::write(&meminfo, MEMINFO).unwrap();
    keeper.beat(DECEMBER_9 + 30.0);
    let most = Peak {
        used: 32 * GIB,
        on_disk: 24 * GIB,
        programs: Some(79 * GIB),
    };
    assert_eq!(load(&state)["2026-12-09"], most, "kept in the state folder");
    // A guard started again reads less in use, then more the next day.
    fs::write(&meminfo, MEMINFO.replace("100663292", "117440508")).unwrap();
    let mut keeper = Keeper::new(state.clone(), meminfo);
    keeper.beat(DECEMBER_9 + 60.0);
    assert_eq!(load(&state)["2026-12-09"], most, "the day's most stands");
    keeper.beat(DECEMBER_9 + DAY);
    let kept = load(&state);
    assert_eq!(kept.len(), 2, "a day of its own: {kept:?}");
    assert_eq!(kept["2026-12-10"].used, 16 * GIB, "{kept:?}");
}

/// Waits for `path` to be there, a few seconds at most.
#[cfg(target_os = "linux")]
fn there(path: &std::path::Path) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !path.exists() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    path.exists()
}

#[cfg(target_os = "linux")]
#[test]
fn the_accounts_guard_keeps_swaps_most_at_its_heartbeat_and_the_machines_keeps_none() {
    let home = crate::daemon::Home::new();
    fs::write(home.root.join("proc/meminfo"), MEMINFO).unwrap();
    let guard = home.guard(home.config("0%", "0%"));
    guard.beat_always().unwrap();
    let state = home.root.join("state");
    assert!(there(&state.join(FILE)), "kept at the guard's first beat");
    let kept = load(&state);
    let today = kept.values().next().copied();
    assert_eq!(
        today.map(|peak| (peak.used, peak.on_disk)),
        Some((32 * GIB, 24 * GIB)),
        "what the kernel said of swap: {kept:?}"
    );
    // The machine's guard beats too, and keeps no swap: one keeper is
    // enough for a machine.
    let machine = crate::daemon::Home::new();
    fs::write(machine.root.join("proc/meminfo"), MEMINFO).unwrap();
    let mut config = machine.config("0%", "0%");
    config.scope = disk_guard::config::Scope::System;
    let guard = machine.guard(config);
    guard.beat_always().unwrap();
    // Its first beat is made as its thread starts, as the account's was.
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(
        !machine.root.join("state").join(FILE).exists(),
        "no swap is kept by it"
    );
}

#[cfg(target_os = "linux")]
mod said {
    use super::{DAY, DECEMBER_9, MEMINFO};
    use crate::cli::{Machine, write_file};
    use disk_guard::swap::Keeper;
    use serde_json::Value;

    /// A machine swapping to a file on its disk, whose guard kept two
    /// days' most: 32 GiB in use on the first, 16 GiB on the second, when
    /// programs held 24 GiB more in memory, so their most is that day's.
    fn kept() -> Machine {
        let machine = Machine::new();
        let swap = machine.root.join("swap/swapfile");
        write_file(&swap, "");
        let swaps = format!(
            "Filename\tType\tSize\tUsed\tPriority\n{}\tfile\t134217724\t16777216\t-1\n",
            swap.display()
        );
        write_file(&machine.env.processes.join("swaps"), &swaps);
        let meminfo = machine.env.processes.join("meminfo");
        write_file(&meminfo, MEMINFO);
        let mut keeper = Keeper::new(machine.env.state.clone(), meminfo.clone());
        keeper.beat(DECEMBER_9);
        let second = MEMINFO
            .replace("SwapFree:       100663292", "SwapFree:       117440508")
            .replace("Active(anon):    41943040", "Active(anon):    67108864");
        assert_ne!(second.len(), MEMINFO.len() + 1, "both lines were found");
        write_file(&meminfo, &second);
        keeper.beat(DECEMBER_9 + DAY);
        machine
    }

    #[test]
    fn an_account_says_the_most_swap_in_use_and_on_the_disk_over_the_days_kept() {
        let machine = kept();
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let most = "Over the 2 days kept, the most swap in use was 32.0 GiB (2026-12-09) and the \
                    most written to the disk was 24.0 GiB (2026-12-09). Programs' memory at \
                    one moment, in memory and swapped, was at its most 87.0 GiB (2026-12-10). \
                    A hibernation has the swap file hold that, and its image's other pages \
                    beside: up to two fifths of the machine's memory, more only where the \
                    kernel can't free it.";
        let prose = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(prose.contains(most), "{out}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let said: Value = serde_json::from_str(&out).unwrap();
        let peaks = said["swap_peaks"].as_array().unwrap();
        assert_eq!(peaks.len(), 2, "{out}");
        assert_eq!(peaks[1]["day"], "2026-12-10", "oldest first: {out}");
        assert_eq!(peaks[1]["used_bytes"], 16_u64 << 30, "{out}");
        assert_eq!(peaks[1]["on_disk_bytes"], 8_u64 << 30, "{out}");
        assert_eq!(peaks[0]["programs_bytes"], 79_u64 << 30, "{out}");
        assert_eq!(peaks[1]["programs_bytes"], 87_u64 << 30, "{out}");
    }

    #[test]
    fn days_kept_before_programs_memory_was_read_say_swaps_most_alone() {
        let machine = kept();
        // As a guard from before the sum was read kept them.
        let before = r#"{"2026-12-08": {"used": 1073741824, "on_disk": 0}}"#;
        write_file(&machine.env.state.join("swap.json"), before);
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(out.contains("On the one day kept"), "{out}");
        assert!(!out.contains("hibernation"), "no day holds one: {out}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            said["swap_peaks"][0]["programs_bytes"],
            Value::Null,
            "{out}"
        );
    }

    /// What the account of `machine` says of programs' memory, in one
    /// line, from the sentence that names it.
    fn of_programs(machine: &Machine) -> String {
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let prose = out.split_whitespace().collect::<Vec<_>>().join(" ");
        let from = prose
            .find("Programs' memory")
            .unwrap_or_else(|| panic!("{out}"));
        let to = prose[from..]
            .find(". A hibernation")
            .unwrap_or_else(|| panic!("{out}"));
        prose[from..from + to].to_owned()
    }

    // Every machine holds this mix for thirty days from its switch.
    #[test]
    fn days_that_hold_programs_memory_beside_days_that_dont_say_how_many_do() {
        let machine = kept();
        let file = machine.env.state.join("swap.json");
        let mut days: Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        // The day with the most swap in use, kept before the sum was read.
        days["2026-12-08"] = serde_json::json!({ "used": 40_u64 << 30, "on_disk": 0 });
        write_file(&file, &days.to_string());
        assert_eq!(
            of_programs(&machine),
            "Programs' memory at one moment, in memory and swapped, was at its most 87.0 GiB \
             (2026-12-10), by the 2 of those days that hold it",
            "the most among the days that say, with how many they are"
        );
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let said: Value = serde_json::from_str(&out).unwrap();
        let held: Vec<_> = said["swap_peaks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|day| day["programs_bytes"].as_u64())
            .collect();
        assert_eq!(held, [None, Some(79 << 30), Some(87 << 30)], "{out}");
        days.as_object_mut().unwrap().remove("2026-12-10");
        write_file(&file, &days.to_string());
        assert_eq!(
            of_programs(&machine),
            "Programs' memory at one moment, in memory and swapped, was at its most 79.0 GiB \
             (2026-12-09), by the one of those days that holds it",
            "one day's evidence says it is one day's"
        );
    }

    #[test]
    fn an_account_with_no_days_kept_says_none_and_its_json_holds_an_empty_list() {
        let machine = Machine::new();
        let (code, out, _) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!(code, 0, "{out}");
        assert!(!out.contains("days kept"), "{out}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["swap_peaks"], serde_json::json!([]), "{out}");
    }
}
