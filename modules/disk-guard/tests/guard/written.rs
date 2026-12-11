//! What each disk was written each day: what a beat adds to a day from
//! the kernel's counts since boot, across guards and boots, what a disk
//! says of its wear, how long days are kept, and what the machine's
//! guard keeps at its heartbeat.

use disk_guard::disks::DiskStatus;
use disk_guard::written::{
    Count, Disk, FILE, KEPT, Reading, Written, began_today, load, note, swapped_out,
};
use std::collections::BTreeMap;

const GB: u64 = 1_000_000_000;
const DAY: f64 = 86_400.0;

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// One disk's counts by its name: written, and discarded twice that.
fn counts(name: &str, written: u64) -> BTreeMap<String, Count> {
    let count = Count {
        written,
        discarded: Some(2 * written),
    };
    BTreeMap::from([(name.to_owned(), count)])
}

/// A beat at `now` in the boot `boot`, begun today or not, with one
/// disk at `written` and `swapped` swapped out, and nothing said of wear.
fn beat(kept: &mut Written, now: f64, boot: (&str, Option<bool>), written: u64, swapped: u64) {
    let counts = counts("nvme0n1", written);
    let reading = Reading {
        boot: boot.0,
        began_today: boot.1,
        counts: &counts,
        said: &[],
        swapped_out: Some(swapped),
    };
    note(kept, now, &reading);
}

/// What `kept` holds of `nvme0n1` on `day`: written, discarded, and
/// what was swapped out.
fn on(kept: &Written, day: &str) -> (u64, Option<u64>, u64) {
    let day = &kept.days[day];
    let disk = day.disks["nvme0n1"];
    (disk.written, disk.discarded, day.swapped_out)
}

#[test]
fn a_first_guard_starts_from_the_counts_as_they_are_and_adds_what_they_rise_by() {
    let mut kept = Written::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    // Ten days into a boot, whether or not the kernel says how long.
    beat(&mut kept, noon, ("one", Some(false)), 19_000 * GB, 400 * GB);
    assert_eq!(
        on(&kept, "2026-12-09"),
        (0, Some(0), 0),
        "a count over days is no one day's: {kept:?}"
    );
    beat(
        &mut kept,
        noon + 30.0,
        ("one", Some(false)),
        19_003 * GB,
        401 * GB,
    );
    beat(
        &mut kept,
        noon + 60.0,
        ("one", Some(false)),
        19_004 * GB,
        401 * GB,
    );
    assert_eq!(
        on(&kept, "2026-12-09"),
        (4 * GB, Some(8 * GB), GB),
        "what each count rose by since, summed: {kept:?}"
    );
    // A first guard in a boot begun today starts from the count too: it
    // kept none before, so whether a guard before it kept some is unknown.
    let mut fresh = Written::default();
    beat(&mut fresh, noon, ("one", Some(true)), 5 * GB, GB);
    assert_eq!(on(&fresh, "2026-12-09"), (0, Some(0), 0), "{fresh:?}");
}

#[test]
fn a_guard_restarted_in_a_boot_goes_on_from_the_count_the_last_one_kept() {
    let mut kept = Written::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    beat(&mut kept, noon, ("one", None), 100 * GB, 10 * GB);
    // As a guard that starts reads it from the file.
    let text = serde_json::to_string(&kept).unwrap();
    let mut kept: Written = serde_json::from_str(&text).unwrap();
    beat(&mut kept, noon + 600.0, ("one", None), 130 * GB, 12 * GB);
    assert_eq!(
        on(&kept, "2026-12-09"),
        (30 * GB, Some(60 * GB), 2 * GB),
        "what was written while no guard ran is the day's it came back on: {kept:?}"
    );
}

#[test]
fn another_boots_count_is_the_days_only_where_the_boot_began_that_day() {
    let noon = DECEMBER_9 + DAY / 2.0;
    let before = |kept: &mut Written| beat(kept, noon, ("one", Some(false)), 100 * GB, 10 * GB);
    let mut kept = Written::default();
    before(&mut kept);
    beat(&mut kept, noon + 600.0, ("two", Some(true)), 7 * GB, GB);
    assert_eq!(
        on(&kept, "2026-12-09"),
        (7 * GB, Some(14 * GB), GB),
        "a boot begun today wrote all its count today: {kept:?}"
    );
    assert_eq!(kept.boot, "two", "the boot the counts are since: {kept:?}");
    for began in [Some(false), None] {
        let mut kept = Written::default();
        before(&mut kept);
        beat(&mut kept, noon + 600.0, ("two", began), 7 * GB, GB);
        assert_eq!(
            on(&kept, "2026-12-09"),
            (0, Some(0), 0),
            "a boot begun {began:?} today starts from its count as it is: {kept:?}"
        );
        beat(&mut kept, noon + 630.0, ("two", began), 9 * GB, 3 * GB);
        assert_eq!(
            on(&kept, "2026-12-09"),
            (2 * GB, Some(4 * GB), 2 * GB),
            "and goes on from it, not from the boot before's: {kept:?}"
        );
    }
}

#[test]
fn swap_first_read_within_a_boot_is_the_days_only_where_the_boot_began_that_day() {
    let noon = DECEMBER_9 + DAY / 2.0;
    for (began, whole) in [(Some(false), 0), (None, 0), (Some(true), 5 * GB)] {
        let mut kept = Written::default();
        beat(&mut kept, noon - 60.0, ("one", Some(false)), GB, 0);
        // The new boot's first beat reads the disk and no swap.
        let counts = counts("nvme0n1", GB);
        let unread = Reading {
            boot: "two",
            began_today: began,
            counts: &counts,
            said: &[],
            swapped_out: None,
        };
        note(&mut kept, noon, &unread);
        beat(&mut kept, noon + 30.0, ("two", began), GB, 5 * GB);
        assert_eq!(
            on(&kept, "2026-12-09").2,
            whole,
            "swap first read in a boot begun {began:?} today: a disk that came brings \
             its count, and swap only what the day swapped out: {kept:?}"
        );
        beat(&mut kept, noon + 60.0, ("two", began), GB, 6 * GB);
        assert_eq!(
            on(&kept, "2026-12-09").2,
            whole + GB,
            "and what it rises by after is the day's: {kept:?}"
        );
    }
}

#[test]
fn a_count_that_went_back_or_a_disk_that_came_brings_its_whole_count() {
    fn reading(counts: &BTreeMap<String, Count>) -> Reading<'_> {
        Reading {
            boot: "one",
            began_today: Some(false),
            counts,
            said: &[],
            swapped_out: None,
        }
    }
    let mut kept = Written::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    beat(&mut kept, noon, ("one", Some(false)), 100 * GB, 0);
    beat(&mut kept, noon + 30.0, ("one", Some(false)), 3 * GB, 0);
    assert_eq!(
        on(&kept, "2026-12-09").0,
        3 * GB,
        "another disk under the name wrote all it counts: {kept:?}"
    );
    // A stick put in mid-boot counts from when it came.
    let main = kept.counts["nvme0n1"];
    let with_stick = |written| {
        let discarded = None;
        let stick = Count { written, discarded };
        BTreeMap::from([("nvme0n1".to_owned(), main), ("sda".to_owned(), stick)])
    };
    note(&mut kept, noon + 60.0, &reading(&with_stick(2 * GB)));
    let stick = kept.days["2026-12-09"].disks["sda"];
    assert_eq!(
        (stick.written, stick.discarded),
        (2 * GB, None),
        "all a disk that came wrote, and no discards from a disk that counts none: {kept:?}"
    );
    // Left out of a read, its day stands and its count is kept for the
    // boot: a disk only unread goes on from it, and a stick put back,
    // counting from nothing, brings its whole count.
    let one = counts("nvme0n1", 3 * GB);
    let stick = |kept: &Written| kept.days["2026-12-09"].disks["sda"].written;
    note(&mut kept, noon + 90.0, &reading(&one));
    assert_eq!(stick(&kept), 2 * GB, "its day stands: {kept:?}");
    note(&mut kept, noon + 120.0, &reading(&with_stick(3 * GB)));
    assert_eq!(
        stick(&kept),
        3 * GB,
        "a disk a read left out goes on from its count, not from nothing: {kept:?}"
    );
    note(&mut kept, noon + 150.0, &reading(&one));
    note(&mut kept, noon + 180.0, &reading(&with_stick(GB)));
    assert_eq!(stick(&kept), 4 * GB, "a stick put back: {kept:?}");
    assert_eq!(
        kept.days["2026-12-09"].swapped_out, 0,
        "a kernel that says nothing of swap leaves the day's as it was"
    );
}

#[test]
fn each_day_is_its_own_and_thirty_are_kept() {
    let mut kept = Written::default();
    let late = DECEMBER_9 + DAY - 15.0;
    beat(&mut kept, late - 30.0, ("one", None), 100 * GB, 0);
    beat(&mut kept, late, ("one", None), 110 * GB, 0);
    let counts = counts("nvme0n1", 125 * GB);
    let reading = Reading {
        boot: "one",
        began_today: None,
        counts: &counts,
        said: &[],
        swapped_out: Some(0),
    };
    assert!(
        note(&mut kept, late + 30.0, &reading),
        "a day's first beat is written at once"
    );
    assert!(
        !note(&mut kept, late + 60.0, &reading),
        "a beat within a day waits its ten minutes"
    );
    assert_eq!(on(&kept, "2026-12-09").0, 10 * GB, "{kept:?}");
    assert_eq!(
        on(&kept, "2026-12-10").0,
        15 * GB,
        "what rose across midnight is the day's it was read on: {kept:?}"
    );
    // Thirty days are kept, by count: the thirtieth, 7 January, still
    // holds the first, and the next lets it go.
    assert_eq!(KEPT, 30, "the days kept");
    let next = late + 30.0;
    for day in 1..=28 {
        note(&mut kept, next + f64::from(day) * DAY, &reading);
    }
    let ends = |kept: &Written| {
        let days: Vec<&String> = kept.days.keys().collect();
        (days.len(), days[0].clone(), days[days.len() - 1].clone())
    };
    let held = |days: usize, first: &str, last: &str| (days, first.to_owned(), last.to_owned());
    assert_eq!(
        ends(&kept),
        held(30, "2026-12-09", "2027-01-07"),
        "thirty days, the newest among them"
    );
    note(&mut kept, next + 29.0 * DAY, &reading);
    assert_eq!(
        ends(&kept),
        held(30, "2026-12-10", "2027-01-08"),
        "a day past the thirty is let go"
    );
    // By count and not by the calendar: a clock a year ahead for a
    // beat lets go of one day, and one at 1970 of none, until more
    // than thirty are ahead of it.
    note(&mut kept, next + 395.0 * DAY, &reading);
    assert_eq!(
        ends(&kept),
        held(30, "2026-12-11", "2028-01-09"),
        "a clock far ahead for a beat lets go of one day, not thirty"
    );
    note(&mut kept, 1.5 * DAY, &reading);
    assert_eq!(
        ends(&kept),
        held(31, "1970-01-02", "2028-01-09"),
        "a clock far behind for a beat lets go of none"
    );
    note(&mut kept, DAY / 2.0, &reading);
    assert_eq!(
        ends(&kept),
        held(31, "1970-01-01", "2027-01-08"),
        "of thirty-one days ahead, the furthest is let go"
    );
    note(&mut kept, next + 30.0 * DAY, &reading);
    assert_eq!(
        ends(&kept),
        held(30, "2026-12-11", "2027-01-09"),
        "the next day lets go of those a clock left behind, and keeps thirty up to it"
    );
}

#[test]
fn a_day_keeps_what_its_disk_last_said_of_its_wear() {
    let mut kept = Written::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    let counts = counts("nvme0n1", GB);
    let said = |used: Option<u8>| DiskStatus {
        name: "nvme0n1".into(),
        written_this_boot: 0,
        written_per_hour: None,
        used_percent: used,
        written_in_life: used.map(|_| 177_900 * GB),
        hours_on: used.map(|_| 1_161),
        rated_wear_in: None,
    };
    let at = |kept: &mut Written, now: f64, said: &[DiskStatus]| {
        let reading = Reading {
            boot: "one",
            began_today: None,
            counts: &counts,
            said,
            swapped_out: None,
        };
        note(kept, now, &reading);
    };
    at(&mut kept, noon, &[]);
    assert_eq!(
        kept.days["2026-12-09"].disks["nvme0n1"],
        Disk {
            written: 0,
            discarded: Some(0),
            used_percent: None,
            written_in_life: None,
            hours_on: None,
        },
        "before its health is read, nothing of its wear"
    );
    at(&mut kept, noon + 30.0, &[said(Some(11))]);
    // A status from before the health is asked again, or of a disk that
    // stopped answering, says none: what it last said stands.
    at(&mut kept, noon + 60.0, &[said(None)]);
    let disk = kept.days["2026-12-09"].disks["nvme0n1"];
    assert_eq!(
        (disk.used_percent, disk.written_in_life, disk.hours_on),
        (Some(11), Some(177_900 * GB), Some(1_161)),
        "what it last said: {kept:?}"
    );
    // Another disk's wear is not this one's.
    let other = DiskStatus {
        name: "nvme1n1".into(),
        ..said(Some(40))
    };
    at(&mut kept, noon + DAY, &[other]);
    assert_eq!(
        kept.days["2026-12-10"].disks["nvme0n1"].used_percent, None,
        "a day it said nothing in holds none: {kept:?}"
    );
}

#[test]
fn the_kernels_count_of_pages_swapped_out_is_read_in_bytes() {
    let vmstat = "pgpgout 813\npswpin 12\npswpout 1000\npswpout_extra 7\n";
    assert_eq!(swapped_out(vmstat, 4096), Some(4_096_000));
    assert_eq!(swapped_out("pswpin 12\n", 4096), None, "no such line");
    assert_eq!(swapped_out("pswpout many\n", 4096), None, "not a count");
    assert_eq!(swapped_out("pswpout 9\n", u64::MAX), None, "past what fits");
}

#[test]
fn a_boot_began_today_where_its_uptime_reaches_back_no_further_than_midnight() {
    let noon = DECEMBER_9 + DAY / 2.0;
    assert_eq!(began_today("43199.50 500000.00\n", noon), Some(true));
    assert_eq!(
        began_today("43201.00 500000.00\n", noon),
        Some(false),
        "a boot begun a second before midnight"
    );
    assert_eq!(began_today("", noon), None, "an empty file");
    assert_eq!(began_today("soon 1.0\n", noon), None, "not seconds");
}

#[test]
fn a_file_that_wont_read_or_isnt_there_is_no_days() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load(dir.path()), Written::default(), "no file");
    std::fs::write(dir.path().join(FILE), "{ not json").unwrap();
    assert_eq!(load(dir.path()), Written::default(), "one that won't read");
    // One from a guard that kept less reads, with nothing for the rest.
    std::fs::write(
        dir.path().join(FILE),
        r#"{"days": {"2026-12-09": {"disks": {"nvme0n1": {"written": 5}}}}}"#,
    )
    .unwrap();
    let kept = load(dir.path());
    assert_eq!(
        kept.days["2026-12-09"].disks["nvme0n1"].written, 5,
        "{kept:?}"
    );
    assert_eq!(kept.boot, "", "and no boot, so the next beat starts afresh");
}

#[cfg(target_os = "linux")]
mod beats {
    use super::{FILE, GB, load};
    use crate::least_beats::today;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    /// A kernel's `stat` of a disk with `written` and `discarded` sectors.
    fn stat(written: u64, discarded: u64) -> String {
        format!("5 0 80 9 7 0 {written} 11 0 20 30 3 0 {discarded} 4 2 1\n")
    }

    /// The kernel's files under `root`: a boot, begun a minute ago, with
    /// 1,000 pages swapped out, and one disk.
    fn kernel(root: &Path, boot: &str, written: u64) {
        let proc = root.join("proc");
        fs::create_dir_all(proc.join("sys/kernel/random")).unwrap();
        fs::write(proc.join("sys/kernel/random/boot_id"), format!("{boot}\n")).unwrap();
        fs::write(proc.join("uptime"), "0.00 400.00\n").unwrap();
        fs::write(proc.join("vmstat"), "pswpin 3\npswpout 1000\n").unwrap();
        let disk = root.join("sys/block/nvme0n1");
        fs::create_dir_all(&disk).unwrap();
        fs::write(disk.join("stat"), stat(written, 2 * written)).unwrap();
        if disk.join("device").symlink_metadata().is_err() {
            std::os::unix::fs::symlink("../../nvme0", disk.join("device")).unwrap();
        }
    }

    #[test]
    fn the_machines_guard_keeps_what_its_disks_were_written_and_an_accounts_keeps_none() {
        let home = crate::daemon::Home::new();
        let sectors = 2 * GB / 512;
        kernel(&home.root, "one", sectors);
        let mut config = home.config("0%", "0%");
        config.scope = disk_guard::config::Scope::System;
        let guard = home.guard(config);
        let state = home.root.join("state");
        let mut beat = guard.beats();
        // Read on the day before the beat or the one after it.
        let before = today();
        beat();
        let file = state.join(FILE);
        let mode = fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "every account's to read");
        let kept = load(&state);
        assert_eq!(kept.boot, "one", "the boot, without its line's end");
        let day = [before, today()]
            .into_iter()
            .find_map(|day| kept.days.get(&day))
            .unwrap_or_else(|| panic!("no day kept today: {kept:?}"));
        assert_eq!(
            (day.disks["nvme0n1"].written, day.swapped_out),
            (0, 0),
            "a first guard starts from the counts as they are: {kept:?}"
        );
        // The same keeper, a beat on: what rose is kept in memory, and
        // written only at a day's first beat or ten minutes on.
        kernel(&home.root, "one", sectors + 2);
        fs::write(home.root.join("proc/vmstat"), "pswpout 1003\n").unwrap();
        beat();
        assert_eq!(load(&state), kept, "not written again within ten minutes");
        // A guard started after a reboot that day reads the file, and
        // takes the new boot's whole count as the day's.
        kernel(&home.root, "two", 6);
        guard.beats()();
        let kept = load(&state);
        assert_eq!(kept.boot, "two", "{kept:?}");
        let (days, disk) = (kept.days.len(), kept.days.values().next_back());
        let disk = disk.map(|day| (day.disks["nvme0n1"], day.swapped_out));
        let page = disk.map_or(0, |(_, swapped)| swapped / 1000);
        assert!(
            days <= 2
                && disk.is_some_and(
                    |(disk, _)| disk.written == 6 * 512 && disk.discarded == Some(12 * 512)
                ),
            "the boot's count in bytes, written and discarded: {kept:?}"
        );
        assert!(
            page >= 4096 && page.is_power_of_two(),
            "a thousand pages swapped out, in bytes: {kept:?}"
        );
        // An account's guard beats too, and keeps none: only the
        // machine's reads the disks.
        let account = crate::daemon::Home::new();
        kernel(&account.root, "one", sectors);
        let guard = account.guard(account.config("0%", "0%"));
        guard.beats()();
        assert!(
            !account.root.join("state").join(FILE).exists(),
            "none kept by an account's guard"
        );
    }

    #[test]
    fn what_rises_within_a_day_is_written_at_most_each_ten_minutes() {
        use disk_guard::written::Keeper;
        let home = crate::daemon::Home::new();
        kernel(&home.root, "one", 100);
        let state = home.root.join("state");
        let (proc, block) = (home.root.join("proc"), home.root.join("sys/block"));
        let mut keeper = Keeper::new(state.clone(), proc, block);
        let noon = super::DECEMBER_9 + super::DAY / 2.0;
        let written = |kept: &super::Written| kept.days["2026-12-09"].disks["nvme0n1"].written;
        keeper.beat(noon, &[]);
        let first = load(&state);
        assert_eq!(written(&first), 0, "{first:?}");
        kernel(&home.root, "one", 102);
        keeper.beat(noon + 570.0, &[]);
        assert_eq!(load(&state), first, "nine and a half minutes on, not yet");
        keeper.beat(noon + 600.0, &[]);
        assert_eq!(
            written(&load(&state)),
            2 * 512,
            "ten minutes on, what rose since is written"
        );
        // Nothing moved since: nothing is written, however long passes.
        let file = state.join(FILE);
        fs::remove_file(&file).unwrap();
        keeper.beat(noon + 1800.0, &[]);
        assert!(!file.exists(), "a file as it stands isn't written again");
        // A clock set back writes what moved, rather than wait out the
        // time it was set back by.
        kernel(&home.root, "one", 105);
        keeper.beat(noon + 300.0, &[]);
        assert_eq!(
            written(&load(&state)),
            5 * 512,
            "written under a clock set back"
        );
    }

    #[test]
    fn a_day_that_begins_is_written_at_once() {
        use disk_guard::written::Keeper;
        let home = crate::daemon::Home::new();
        kernel(&home.root, "one", 100);
        let state = home.root.join("state");
        let (proc, block) = (home.root.join("proc"), home.root.join("sys/block"));
        let mut keeper = Keeper::new(state.clone(), proc, block);
        let midnight = super::DECEMBER_9 + super::DAY;
        keeper.beat(midnight - 60.0, &[]);
        kernel(&home.root, "one", 102);
        keeper.beat(midnight + 30.0, &[]);
        let kept = load(&state);
        let begun = kept.days.get("2026-12-10");
        assert_eq!(
            begun.map(|day| day.disks["nvme0n1"].written),
            Some(2 * 512),
            "a minute and a half after the last write, the day that began is in the \
             file: {kept:?}"
        );
    }

    /// One disk that says it is 11% worn.
    struct Worn;

    impl disk_guard::disks::Disks for Worn {
        fn read(&mut self, health: bool) -> Vec<disk_guard::disks::Reading> {
            let wear = disk_guard::disks::Wear {
                used: 11,
                written: 7,
                hours_on: 1_161,
            };
            vec![disk_guard::disks::Reading {
                name: "nvme0n1".into(),
                written: 0,
                wear: health.then_some(wear),
            }]
        }
    }

    #[test]
    fn the_machines_guard_keeps_what_its_status_says_of_a_disks_wear() {
        let home = crate::daemon::Home::new();
        kernel(&home.root, "one", 8);
        let mut config = home.config("0%", "0%");
        config.scope = disk_guard::config::Scope::System;
        let mut guard = home.guard(config);
        guard.watch_disks(Box::new(Worn));
        guard
            .step(&crate::daemon::tick(), &crate::daemon::CALM)
            .unwrap();
        guard.beats()();
        let kept = load(&home.root.join("state"));
        let newest = kept.days.values().next_back();
        let disk = newest.map(|day| day.disks["nvme0n1"]);
        assert_eq!(
            disk.map(|disk| (disk.used_percent, disk.written_in_life, disk.hours_on)),
            Some((Some(11), Some(7), Some(1_161))),
            "what the guard's status holds of the disk's wear is kept with its day: {kept:?}"
        );
    }

    #[test]
    fn a_machine_with_no_boot_id_or_no_disks_keeps_no_day() {
        for (boot, disks) in [(false, true), (true, false)] {
            let home = crate::daemon::Home::new();
            kernel(&home.root, "one", 8);
            if !boot {
                fs::remove_file(home.root.join("proc/sys/kernel/random/boot_id")).unwrap();
            }
            if !disks {
                fs::remove_dir_all(home.root.join("sys")).unwrap();
            }
            let mut config = home.config("0%", "0%");
            config.scope = disk_guard::config::Scope::System;
            home.guard(config).beats()();
            assert!(
                !home.root.join("state").join(FILE).exists(),
                "boot id {boot}, disks {disks}: nothing to keep a day of"
            );
        }
    }
}

#[cfg(target_os = "linux")]
pub(crate) mod said {
    use super::{Count, DAY, DECEMBER_9, DiskStatus, GB, Reading, Written, note};
    use crate::cli::Machine;
    use disk_guard::written::FILE;
    use serde_json::Value;
    use std::collections::BTreeMap;

    const TIB: u64 = 1 << 40;
    /// Midnight in UTC as 9 November 2026 began: the account says no
    /// day after today, and no clock these run by is before these.
    const NOVEMBER_9: f64 = DECEMBER_9 - 30.0 * DAY;
    const GIB: u64 = 1 << 30;

    /// A machine whose guard kept `days` days of one disk, written
    /// 1 TiB more each day than the day before from 1 TiB, told to
    /// discard twice that, and the last day 512 GiB with 64 GiB of it
    /// swapped out; 11% worn, when `worn`.
    fn kept(days: u32, worn: bool) -> Machine {
        let mut kept = Written::default();
        let said = DiskStatus {
            name: "nvme0n1".into(),
            written_this_boot: 0,
            written_per_hour: None,
            used_percent: Some(11),
            written_in_life: Some(177_900 * GB),
            hours_on: Some(1_161),
            rated_wear_in: None,
        };
        let said = if worn { vec![said] } else { Vec::new() };
        let (mut written, mut swapped) = (0, 0);
        let mut at = |now: f64, more: u64, swap: u64| {
            written += more;
            swapped += swap;
            let count = Count {
                written,
                discarded: Some(2 * written),
            };
            let counts = BTreeMap::from([("nvme0n1".to_owned(), count)]);
            let reading = Reading {
                boot: "one",
                began_today: Some(false),
                counts: &counts,
                said: &said,
                swapped_out: Some(swapped),
            };
            note(&mut kept, now, &reading);
        };
        at(NOVEMBER_9, 0, 0);
        for day in 0..days {
            let noon = NOVEMBER_9 + f64::from(day) * DAY + DAY / 2.0;
            if day + 1 == days {
                at(noon, 512 * GIB, 64 * GIB);
            } else {
                at(noon, u64::from(day + 1) * TIB, 0);
            }
        }
        keeping(&kept)
    }

    /// A machine whose guard kept `kept`.
    fn keeping(kept: &Written) -> Machine {
        let machine = Machine::new();
        std::fs::create_dir_all(&machine.env.system_state).unwrap();
        let text = serde_json::to_string(kept).unwrap();
        std::fs::write(machine.env.system_state.join(FILE), text).unwrap();
        machine
    }

    /// The account of `machine`'s disk, in words on one line.
    pub(crate) fn account(machine: &Machine) -> String {
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn an_account_says_what_each_disk_was_written_by_day_and_its_wear() {
        let machine = kept(4, true);
        let said = account(&machine);
        let disk = "nvme0n1 was written 512.0 GiB and told to discard 1.0 TiB on 2026-11-12, \
                    the newest day kept. Over the 3 days kept before it, it was written 2.0 \
                    TiB a day, and 3.0 TiB at the most (2026-11-11). It says 11% of its rated \
                    life is used, after 161.8 TiB written in 1161 hours powered on.";
        assert!(said.contains(disk), "{said}");
        let swapped = "Of what the machine's disks were written on 2026-11-12, 64.0 GiB was \
                       memory swapped out.";
        assert!(said.contains(swapped), "{said}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        let days = answer["written"].as_array().unwrap();
        assert_eq!(days.len(), 4, "{out}");
        assert_eq!(days[0]["day"], "2026-11-09", "oldest first: {out}");
        assert_eq!(
            days[3],
            serde_json::json!({
                "day": "2026-11-12", "swapped_out_bytes": 64 * GIB,
                "disks": [{
                    "name": "nvme0n1", "written_bytes": 512 * GIB,
                    "discarded_bytes": 1024 * GIB, "used_percent": 11,
                    "written_in_life_bytes": 177_900 * GB, "hours_on": 1_161,
                }],
            }),
            "{out}"
        );
    }

    #[test]
    fn an_account_says_the_wear_last_said_and_swap_only_beside_a_disk_it_was_written_to() {
        use disk_guard::written::{Day, Disk};
        let worn = |used: u8, hours: u64| Disk {
            written: GIB,
            discarded: None,
            used_percent: Some(used),
            written_in_life: Some(TIB),
            hours_on: Some(hours),
        };
        let day = |disk: Option<Disk>, swapped_out: u64| Day {
            swapped_out,
            disks: disk
                .into_iter()
                .map(|disk| ("nvme0n1".to_owned(), disk))
                .collect(),
        };
        let mut kept = Written::default();
        let days = &mut kept.days;
        days.insert("2026-11-09".to_owned(), day(Some(worn(10, 1_100)), GIB));
        days.insert("2026-11-10".to_owned(), day(Some(worn(11, 1_161)), 0));
        // A day after today, as a clock that ran ahead leaves.
        days.insert("2999-01-01".to_owned(), day(Some(worn(99, 9)), GIB));
        let said = account(&keeping(&kept));
        assert!(
            !said.contains("2999"),
            "a day after today isn't said: {said}"
        );
        let wear = "It says 11% of its rated life is used, after 1.0 TiB written in 1161 hours \
                    powered on.";
        assert!(said.contains(wear), "the newest day's wear: {said}");
        assert!(
            !said.contains("told to discard"),
            "a disk whose discards the kernel doesn't count says none: {said}"
        );
        assert!(
            !said.contains("swapped out"),
            "a newest day that swapped nothing out says nothing of swap: {said}"
        );
        // A newest day with swap and no disk: nothing it was written to.
        kept.days.insert("2026-11-11".to_owned(), day(None, GIB));
        let said = account(&keeping(&kept));
        assert!(
            !said.contains("swapped out") && !said.contains("was written"),
            "swap is said beside the disks it was written to, and none are: {said}"
        );
        // One day up to today, and one after it.
        kept.days.retain(|on, _| !on.starts_with("2026-11-1"));
        let said = account(&keeping(&kept));
        assert!(said.contains("the one day kept"), "{said}");
    }

    #[test]
    fn an_account_of_few_days_or_none_says_only_what_was_kept() {
        let said = account(&kept(2, false));
        let disk = "nvme0n1 was written 512.0 GiB and told to discard 1.0 TiB on 2026-11-10, \
                    the newest day kept. On the day before it kept, 2026-11-09, it was \
                    written 1.0 TiB.";
        assert!(said.contains(disk), "{said}");
        assert!(
            !said.contains("rated life"),
            "it said nothing of wear: {said}"
        );
        let said = account(&kept(1, false));
        let disk = "nvme0n1 was written 512.0 GiB and told to discard 1.0 TiB on 2026-11-09, \
                    the one day kept. Of what";
        assert!(said.contains(disk), "{said}");
        // A machine whose guard kept none, as where none runs.
        let machine = Machine::new();
        let said = account(&machine);
        assert!(!said.contains("was written"), "{said}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["written"], serde_json::json!([]), "{out}");
    }
}
