//! The memory's own tests, kept beside it so `memory.rs` reads as the
//! gate's steps alone.

use super::*;
use std::cell::Cell;
use std::path::PathBuf;

/// A stand-in root under the temp folder, empty, named for its case.
fn stand_in(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cul-memory-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("proc")).unwrap();
    root
}

/// Writes `says` as the kernel's word on memory under `root`.
fn meminfo(root: &Path, says: &str) {
    fs::write(root.join(MEMINFO), says).unwrap();
}

/// The kernel's word on memory with `kb` free, between lines whose
/// figures a reader mustn't take for it.
fn with_free(kb: u64) -> String {
    format!(
        "MemTotal:       32559044 kB\nMemFree:          {kb} kB\n\
         MemAvailable:   12001000 kB\nSwapFree:        8000000 kB\n"
    )
}

/// What the gate says of a run told `least` on a machine whose kernel
/// says `says` of its memory, or nothing where `says` is none.
fn told(case: &str, says: Option<&str>, least: Option<&str>) -> (Gate, PathBuf) {
    let root = stand_in(case);
    if let Some(says) = says {
        meminfo(&root, says);
    }
    let gate = free(&root, least);
    fs::remove_dir_all(&root).unwrap();
    (gate, root.join(MEMINFO))
}

const MIB: u64 = 1024;

#[test]
fn a_run_held_to_no_least_begins_whatever_is_free_and_says_it() {
    for (case, kb, free) in [
        ("plenty", 1583 * MIB, 1583),
        // 19:35 UTC on 17 December, when the start stalled Joel's apps.
        ("little", 896 * MIB, 896),
        ("a kB under a MiB more", 897 * MIB - 1, 896),
        ("none", 0, 0),
    ] {
        let (gate, _) = told("unheld", Some(&with_free(kb)), None);
        assert_eq!(
            gate,
            Gate::Begins(format!(
                "{free} MiB of memory are free as the run begins; it's held to no least"
            )),
            "{case} free, {kb} kB"
        );
    }
    let (gate, file) = told("unheld", None, None);
    assert_eq!(
        gate,
        Gate::Begins(format!(
            "the memory free as the run begins is unread: {} can't be read (No such file or \
             directory (os error 2)); it's held to no least",
            file.display()
        )),
        "a run held to no least, with no word of the kernel's on its memory"
    );
    let (gate, file) = told("unheld", Some("MemTotal: 32559044 kB\n"), None);
    assert_eq!(
        gate,
        Gate::Begins(format!(
            "the memory free as the run begins is unread: {} names no MemFree in kB; it's \
             held to no least",
            file.display()
        )),
        "a run held to no least, whose kernel names no memory free"
    );
}

#[test]
fn a_run_begins_at_or_over_its_least_and_is_passed_over_under_it() {
    let begins = |free: u64| {
        Gate::Begins(format!(
            "{free} MiB of memory are free as the run begins; it's passed over under 1280"
        ))
    };
    let stops = |free: u64| {
        Gate::Stops(format!(
            "passed over: memory; {free} MiB are free, under the 1280 MiB the run is held to"
        ))
    };
    for (case, kb, says) in [
        ("over", 1583 * MIB, begins(1583)),
        ("a kB over", 1280 * MIB + 1, begins(1280)),
        ("at", 1280 * MIB, begins(1280)),
        ("a kB under", 1280 * MIB - 1, stops(1279)),
        ("under", 896 * MIB, stops(896)),
        ("none free", 0, stops(0)),
    ] {
        let (gate, _) = told("bound", Some(&with_free(kb)), Some("1280"));
        assert_eq!(gate, says, "{case} its least, with {kb} kB free");
    }
    let (gate, _) = told("moved", Some(&with_free(896 * MIB)), Some("512"));
    assert_eq!(
        gate,
        Gate::Begins(
            "896 MiB of memory are free as the run begins; it's passed over under 512".to_owned()
        ),
        "a machine that names another least isn't held to its own"
    );
}

#[test]
fn a_run_held_to_a_least_whose_memory_can_t_be_read_doesn_t_begin() {
    let (gate, file) = told("unread", None, Some("1280"));
    assert_eq!(
        gate,
        Gate::Stops(format!(
            "passed over: memory; {} can't be read (No such file or directory (os error 2)), \
             and a run held to 1280 MiB free that can't tell what's free doesn't begin",
            file.display()
        )),
        "a run held to a least, with no word of the kernel's on its memory"
    );
}

#[test]
fn a_run_held_to_a_least_whose_kernel_names_no_memory_free_doesn_t_begin() {
    for (case, says) in [
        (
            "no line of it",
            "MemTotal: 32559044 kB\nMemAvailable: 12001000 kB\n",
        ),
        ("nothing at all", ""),
        ("no figure", "MemFree:\n"),
        ("no count", "MemFree: lots kB\n"),
        ("no unit", "MemFree: 4096000\n"),
        ("another unit", "MemFree: 4096000 MB\n"),
        ("only a longer name", "MemFreeish: 4096000 kB\n"),
    ] {
        let (gate, file) = told("unnamed", Some(says), Some("1280"));
        assert_eq!(
            gate,
            Gate::Stops(format!(
                "passed over: memory; {} names no MemFree in kB, and a run held to 1280 \
                 MiB free that can't tell what's free doesn't begin",
                file.display()
            )),
            "{case}: {says:?}"
        );
    }
}

#[test]
fn a_run_held_to_a_least_it_can_t_count_doesn_t_begin() {
    let plenty = with_free(16_000 * MIB);
    for said in ["", "lots", "-5", "1280.5", "1280 MiB"] {
        let (gate, _) = told("uncounted", Some(&plenty), Some(said));
        assert_eq!(
            gate,
            Gate::Stops(format!(
                "passed over: memory; CALL_UNDER_LOAD_LEAST_FREE_MIB is {said:?}, not a count \
                 of MiB, and a run that can't tell its least doesn't begin"
            )),
            "a run told {said:?} as its least, with plenty free"
        );
    }
}

/// A supply named `name` under `root` whose files say `files`.
fn supply(root: &Path, name: &str, files: &[(&str, &str)]) {
    let at = root.join("sys/class/power_supply").join(name);
    fs::create_dir_all(&at).unwrap();
    for (file, says) in files {
        fs::write(at.join(file), format!("{says}\n")).unwrap();
    }
}

/// 23:46:40 UTC on 14 November 2026.
const NOW: u64 = 1_794_700_000;

#[test]
fn the_memory_is_read_after_the_battery_and_the_tick() {
    let root = stand_in("place");
    let folder = root.join("apps-under-load");
    meminfo(&root, &with_free(896 * MIB));
    supply(&root, "AC", &[("type", "Mains"), ("online", "1")]);
    let asked = Cell::new(0);
    let late = || {
        asked.set(asked.get() + 1);
        Some("its timer ticked at :48, not at :35".to_owned())
    };
    let on_time = || {
        asked.set(asked.get() + 1);
        None
    };
    let short = gate(&root, &folder, NOW, on_time, Some("1280")).unwrap();
    assert_eq!(
        short,
        Gate::Stops(
            "passed over: memory; 896 MiB are free, under the 1280 MiB the run is held to"
                .to_owned()
        ),
        "a run on mains power and on its tick, short of memory"
    );
    assert_eq!(asked.get(), 1, "its tick wasn't asked of before its memory");
    // What this hour keeps for cadence is no rest: see `memory.rs`.
    assert!(
        !folder.exists(),
        "an hour passed over for memory kept something for cadence"
    );
    let off = gate(&root, &folder, NOW, late, Some("1280")).unwrap();
    assert_eq!(
        off,
        Gate::Stops("its timer ticked at :48, not at :35".to_owned()),
        "a run off its tick and short of memory isn't stopped for its tick"
    );
    // A run off its tick is stopped before its least is looked at.
    let off = gate(&root, &folder, NOW, late, Some("lots")).unwrap();
    assert_eq!(
        off,
        Gate::Stops("its timer ticked at :48, not at :35".to_owned()),
        "a run off its tick and told no least it can count isn't stopped for its tick"
    );
    supply(&root, "AC", &[("type", "Mains"), ("online", "0")]);
    supply(
        &root,
        "BAT0",
        &[("type", "Battery"), ("status", "Discharging")],
    );
    asked.set(0);
    let resting = gate(&root, &folder, NOW, late, Some("1280")).unwrap();
    assert!(
        matches!(resting, Gate::Stops(ref why)
            if why.starts_with("this machine runs on its battery, BAT0, ")),
        "a run on battery and short of memory isn't stopped for its battery: {resting:?}"
    );
    assert_eq!(asked.get(), 0, "a run on battery asked of its tick");
    assert!(
        folder.join("on-battery.json").exists(),
        "a run on battery and short of memory kept no rest"
    );
    supply(&root, "AC", &[("type", "Mains"), ("online", "1")]);
    meminfo(&root, &with_free(1583 * MIB));
    let begins = gate(&root, &folder, NOW + 3600, on_time, Some("1280")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        begins,
        Gate::Begins(
            "1583 MiB of memory are free as the run begins; it's passed over under 1280".to_owned()
        ),
        "a run on mains power, on its tick and with memory to spare"
    );
}

/// Where an account's manager keeps the test call's service in the
/// cgroup tree, as the run's own line names it.
const SERVICE: &str =
    "/user.slice/user-1000.slice/user@1000.service/app.slice/call-under-load.service";

/// That service's stall in the kernel's lines, with the totals read
/// by hand at 02:37:11 UTC on 18 December, while the run lived.
const PRESSURE: &str = "some avg10=0.00 avg60=0.11 avg300=0.02 total=9114\n\
                        full avg10=0.00 avg60=0.10 avg300=0.02 total=8989\n";

/// Writes `lines` as the kernel's word on the cgroups this runs in,
/// under `root`.
fn cgroup(root: &Path, lines: &str) {
    fs::create_dir_all(root.join("proc/self")).unwrap();
    fs::write(root.join(CGROUP), lines).unwrap();
}

/// Where the stall of the cgroup at `path` is kept under `root`.
fn stall_file(root: &Path, path: &str) -> PathBuf {
    root.join(CGROUPS)
        .join(path.trim_start_matches('/'))
        .join(STALL)
}

/// Writes `says` as the memory stall of the cgroup at `path` under `root`.
fn stall(root: &Path, path: &str, says: &str) {
    let file = stall_file(root, path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, says).unwrap();
}

#[test]
fn a_run_says_the_stall_on_memory_of_the_unit_it_runs_in() {
    let root = stand_in("stalled");
    cgroup(&root, &format!("0::{SERVICE}\n"));
    stall(&root, SERVICE, PRESSURE);
    assert_eq!(
        stalled(&root),
        "the run's own memory stall since call-under-load.service began: some 9114 µs, \
         full 8989 µs; app.slice's some holds its some",
        "the test call's own service, in his apps' slice"
    );
    // Another unit's stall beside it, which a name written in would read.
    let other = "/system.slice/measure.service";
    cgroup(&root, &format!("1:name=systemd:/elsewhere\n0::{other}\n"));
    stall(
        &root,
        other,
        "some avg10=1.50 avg60=0.40 avg300=0.09 total=120\n\
         full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n",
    );
    assert_eq!(
        stalled(&root),
        "the run's own memory stall since measure.service began: some 120 µs, full 0 µs; \
         system.slice's some holds its some",
        "a run in another service, in another slice"
    );
    cgroup(&root, "0::/lone.service\n");
    stall(&root, "/lone.service", PRESSURE);
    let said = stalled(&root);
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        said, "the run's own memory stall since lone.service began: some 9114 µs, full 8989 µs",
        "a service under the root, which keeps no stall of its own to hold it"
    );
}

#[test]
fn the_unit_a_run_is_in_comes_from_its_own_line_of_the_cgroup_tree() {
    assert_eq!(
        service(&format!("0::{SERVICE}\n")),
        Ok(SERVICE),
        "a line shaped as a unit's of an account's manager"
    );
    assert_eq!(
        service(&format!(
            "12:memory:/user.slice\n1:name=systemd:/user.slice\n0::{SERVICE}\n"
        )),
        Ok(SERVICE),
        "the one tree's line among an older kernel's others"
    );
    for (case, lines, why) in [
        (
            "only an older kernel's trees",
            "12:memory:/user.slice\n1:name=systemd:/user.slice\n",
            "the kernel names the run no cgroup of the one tree (cgroup v2)",
        ),
        (
            "nothing at all",
            "",
            "the kernel names the run no cgroup of the one tree (cgroup v2)",
        ),
        (
            "a terminal's scope, which holds more than the run",
            "0::/user.slice/user-1000.slice/session-3.scope\n",
            "the run is in /user.slice/user-1000.slice/session-3.scope, no service of its own",
        ),
        (
            "a slice",
            "0::/user.slice\n",
            "the run is in /user.slice, no service of its own",
        ),
        (
            "the root",
            "0::/\n",
            "the run is in /, no service of its own",
        ),
    ] {
        assert_eq!(service(lines), Err(why.to_owned()), "{case}: {lines:?}");
    }
}

#[test]
fn a_run_that_can_t_read_its_own_stall_says_why_in_a_line() {
    let root = stand_in("unstalled");
    let unread = |why: String| format!("the run's own memory stall is unread: {why}");
    let missing = "can't be read (No such file or directory (os error 2))";
    let named = root.join(CGROUP);
    assert_eq!(
        stalled(&root),
        unread(format!("{} {missing}", named.display())),
        "a machine that names no cgroup of the run's"
    );
    cgroup(&root, "12:memory:/user.slice\n");
    assert_eq!(
        stalled(&root),
        unread("the kernel names the run no cgroup of the one tree (cgroup v2)".to_owned()),
        "a kernel with no cgroup v2"
    );
    cgroup(&root, "0::/user.slice/user-1000.slice/session-3.scope\n");
    stall(
        &root,
        "/user.slice/user-1000.slice/session-3.scope",
        PRESSURE,
    );
    assert_eq!(
        stalled(&root),
        unread(
            "the run is in /user.slice/user-1000.slice/session-3.scope, no service of its own"
                .to_owned()
        ),
        "a run under no unit of its own said a terminal's stall as its own"
    );
    cgroup(&root, &format!("0::{SERVICE}\n"));
    let file = stall_file(&root, SERVICE);
    assert_eq!(
        stalled(&root),
        unread(format!("{} {missing}", file.display())),
        "a kernel that keeps no stall"
    );
    for (case, says) in [
        ("nothing at all", ""),
        (
            "no full line",
            "some avg10=0.00 avg60=0.00 avg300=0.00 total=9114\n",
        ),
        (
            "no some line",
            "full avg10=0.00 avg60=0.00 avg300=0.00 total=8989\n",
        ),
        ("no totals", "some avg10=0.00\nfull avg10=0.00\n"),
        (
            "a total that's no count",
            "some total=lots\nfull total=8989\n",
        ),
        (
            "only longer names",
            "somewhat total=9114\nfuller total=8989\n",
        ),
    ] {
        stall(&root, SERVICE, says);
        assert_eq!(
            stalled(&root),
            unread(format!("{} names no some and full totals", file.display())),
            "{case}: {says:?}"
        );
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_rest_that_can_t_be_kept_fails_the_run_before_its_memory_is_read() {
    let root = stand_in("unkept");
    let folder = root.join("apps-under-load");
    meminfo(&root, &with_free(1583 * MIB));
    supply(
        &root,
        "BAT0",
        &[("type", "Battery"), ("status", "Discharging")],
    );
    // A file where the folder goes, so nothing can be kept in it.
    fs::write(&folder, "").unwrap();
    let unkept = gate(&root, &folder, NOW, || None, Some("1280"));
    fs::remove_dir_all(&root).unwrap();
    assert!(
        unkept.is_err(),
        "a rest that couldn't be kept was passed over: {unkept:?}"
    );
}
