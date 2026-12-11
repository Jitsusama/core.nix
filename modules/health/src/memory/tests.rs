//! Cases for what the watched programs held.

use super::*;

/// A process in a stand-in `/proc`, started `started` ticks after boot.
fn process(proc: &Path, pid: u32, started_by: &str, kib: Option<u64>, started: u64) {
    let path = proc.join(pid.to_string());
    fs::create_dir_all(&path).expect("a process");
    fs::write(path.join("cmdline"), started_by).expect("its command");
    let held = kib.map_or(String::new(), |kib| {
        format!("VmRSS:\t {kib} kB\nVmSwap:\t 24 kB\n")
    });
    fs::write(
        path.join("status"),
        format!("Name:\tx\n{held}Threads:\t1\n"),
    )
    .expect("status");
    let fields = format!("S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {started} 0 0");
    fs::write(path.join("stat"), format!("{pid} (a name) {fields}\n")).expect("stat");
}

#[test]
fn the_watched_programs_are_found_in_proc() {
    let proc = tempfile::tempdir().expect("a stand-in /proc");
    fs::write(proc.path().join("uptime"), "7200.55 14000.10\n").expect("uptime");
    process(proc.path(), 10, "pi\0--resume\0", Some(1_000), 360_000);
    process(
        proc.path(),
        11,
        "/nix/store/x-quickshell/bin/quickshell\0-p\0",
        Some(500),
        0,
    );
    process(proc.path(), 12, "bash\0", Some(9), 0);
    process(proc.path(), 13, "", None, 0);
    process(proc.path(), 14, "pi\0", None, 0);
    let seen = look(proc.path());
    assert_eq!(
        seen["pi"],
        vec![Held {
            kib: 1_000,
            swap_kib: 24,
            age: 3_600,
            by_rss: true
        }],
        "pi, an hour old; the copy holding nothing of its own passed over"
    );
    assert_eq!(seen["quickshell"][0].age, 7_200, "the shell, by its path");
    assert_eq!(seen.len(), 2, "nothing else is watched: {seen:?}");
}

#[test]
fn a_copy_is_counted_by_its_own_share_where_the_kernel_says_it() {
    let proc = tempfile::tempdir().expect("a stand-in /proc");
    fs::write(proc.path().join("uptime"), "7200.55 14000.10\n").expect("uptime");
    process(proc.path(), 10, "pi\0", Some(1_000), 0);
    fs::write(
        proc.path().join("10/smaps_rollup"),
        concat!(
            "00400000-7fff00000000 ---p 00000000 00:00 0    [rollup]\n",
            "Rss:                1000 kB\n",
            "Pss:                 700 kB\n",
            "Pss_Anon:            650 kB\n",
            "Pss_File:             50 kB\n",
            "Swap:                 40 kB\n",
            "SwapPss:              30 kB\n",
        ),
    )
    .expect("its rollup");
    process(proc.path(), 11, "pi\0", Some(2_000), 0);
    process(proc.path(), 12, "pi\0", Some(3_000), 0);
    fs::write(proc.path().join("12/smaps_rollup"), "").expect("an empty rollup");
    let mut seen = look(proc.path()).remove("pi").expect("pi");
    seen.sort_unstable_by_key(|held| held.kib);
    assert_eq!(
        seen,
        vec![
            Held {
                kib: 700,
                swap_kib: 40,
                age: 7_200,
                by_rss: false
            },
            Held {
                kib: 2_000,
                swap_kib: 24,
                age: 7_200,
                by_rss: true
            },
            Held {
                kib: 3_000,
                swap_kib: 24,
                age: 7_200,
                by_rss: true
            },
        ],
        "by its rollup's Pss and Swap, not Pss_Anon or SwapPss; by its \
         status where the rollup can't be read or says nothing"
    );
}

#[test]
fn a_hosts_conversations_and_the_host_are_found_by_the_program_they_run() {
    let proc = tempfile::tempdir().expect("a stand-in /proc");
    fs::write(proc.path().join("uptime"), "7200.55 14000.10\n").expect("uptime");
    let node = "/nix/store/y-pi-host-runtime-1.5.0/libexec/pi-host/node";
    let flags = "--disable-sigusr1\0--max-old-space-size=4096";
    process(
        proc.path(),
        20,
        &format!("{node}\0{flags}\0scripts/pi-host.ts\0--child\0"),
        Some(300_000),
        0,
    );
    process(
        proc.path(),
        21,
        &format!("{node}\0{flags}\0/srv/harness/scripts/pi-host.ts\0--child\0"),
        Some(200_000),
        0,
    );
    process(
        proc.path(),
        22,
        &format!("{node}\0{flags}\0scripts/pi-host.ts\0realm\0"),
        Some(900_000),
        0,
    );
    process(
        proc.path(),
        23,
        &format!("{node}\0server.js\0"),
        Some(50),
        0,
    );
    process(
        proc.path(),
        24,
        &format!("{node}\0server.js\0--child\0"),
        Some(60),
        0,
    );
    process(
        proc.path(),
        25,
        &format!("{node}\0scripts/not-pi-host.ts\0--child\0"),
        Some(70),
        0,
    );
    process(
        proc.path(),
        26,
        "/nix/store/z-nodejs-22/bin/node22\0scripts/pi-host.ts\0--child\0",
        Some(100_000),
        0,
    );
    process(proc.path(), 27, "vim\0scripts/pi-host.ts\0", Some(80), 0);
    process(
        proc.path(),
        28,
        &format!("{node}\0scripts/tool.js\0scripts/pi-host.ts\0--child\0"),
        Some(90),
        0,
    );
    process(
        proc.path(),
        29,
        &format!("{node}\0--child\0scripts/pi-host.ts\0realm\0"),
        Some(400_000),
        0,
    );
    let seen = look(proc.path());
    // /proc lists its processes in no order a test can count on.
    let kib = |name: &str| -> Vec<u64> {
        let mut kib: Vec<u64> = seen[name].iter().map(|held| held.kib).collect();
        kib.sort_unstable();
        kib
    };
    assert_eq!(
        kib("pi-conversation"),
        vec![100_000, 200_000, 300_000],
        "each conversation's own process, by the host's program and --child, \
         whatever its node is called"
    );
    assert_eq!(
        kib("pi-host"),
        vec![400_000, 900_000],
        "the host, by its program alone, a --child before it being node's"
    );
    assert_eq!(
        seen.len(),
        2,
        "another node program, one named like the host's, or the host's \
         program open in an editor isn't pi: {seen:?}"
    );
}

#[test]
fn a_host_and_its_conversations_started_by_the_mjs_entry_are_found_too() {
    let proc = tempfile::tempdir().expect("a stand-in /proc");
    fs::write(proc.path().join("uptime"), "7200.55 14000.10\n").expect("uptime");
    let node = "/nix/store/y-pi-host-runtime-1.5.0/libexec/pi-host/node";
    let flags = "--disable-sigusr1\0--max-old-space-size=4096";
    process(
        proc.path(),
        30,
        &format!("{node}\0{flags}\0/srv/harness/scripts/pi-host.mjs\0--child\0"),
        Some(500_000),
        0,
    );
    process(
        proc.path(),
        31,
        &format!("{node}\0{flags}\0scripts/pi-host.mjs\0realm\0"),
        Some(600_000),
        0,
    );
    process(
        proc.path(),
        32,
        &format!("{node}\0scripts/not-pi-host.mjs\0--child\0"),
        Some(75),
        0,
    );
    let seen = look(proc.path());
    let kib = |name: &str| -> Vec<u64> { seen[name].iter().map(|held| held.kib).collect() };
    assert_eq!(
        kib("pi-conversation"),
        vec![500_000],
        "a conversation's own process, by the .mjs entry and --child"
    );
    assert_eq!(
        kib("pi-host"),
        vec![600_000],
        "the host, by the .mjs entry alone"
    );
    assert_eq!(
        seen.len(),
        2,
        "a program only named like the .mjs entry isn't pi: {seen:?}"
    );
}

#[test]
fn the_watched_programs_are_found_in_what_ps_says() {
    let said = concat!(
        "  1000 01:00:00 /nix/store/x-pi/bin/pi\n",
        "443328 04-20:03:50 pi\n",
        "   512 05:07 /Users/someone/My Tools/pi\n",
        "  2048 00:09 /Applications/Some App.app/Contents/MacOS/Some App\n",
        "    20 00:09 /bin/bash\n",
        "a line ps never says\n",
    );
    let held = |kib, age| Held {
        kib,
        swap_kib: 0,
        age,
        by_rss: true,
    };
    let seen = from_ps(said);
    assert_eq!(
        seen.get("pi"),
        Some(&vec![
            held(1_000, 3_600),
            held(443_328, 4 * 86_400 + 20 * 3_600 + 3 * 60 + 50),
            held(512, 5 * 60 + 7),
        ]),
        "each pi, by its path or its bare name, with its days, hours and minutes"
    );
    assert_eq!(seen.len(), 1, "nothing else is watched: {seen:?}");
}

#[test]
fn copies_are_kept_by_age_and_the_days_most() {
    let copy = |kib, age| Held {
        kib,
        swap_kib: 1,
        age,
        by_rss: false,
    };
    let mut memory = Memory::default();
    memory.saw(1, &[copy(10, 60), copy(20, 7_200), copy(30, 90_000)]);
    memory.saw(2, &[copy(10, 120)]);
    assert_eq!(memory.copies, 1, "the last look");
    assert_eq!((memory.most_kib, memory.most_at), (63, 1), "the day's most");
    assert_eq!(memory.largest_kib, 11, "the largest copy now");
    memory.saw(3, &[copy(10, 60), copy(20, 7_200), copy(30, 90_000)]);
    assert_eq!(
        memory.by_age,
        vec![
            Aged { copies: 1, kib: 11 },
            Aged { copies: 1, kib: 21 },
            Aged::default(),
            Aged { copies: 1, kib: 31 }
        ],
        "under an hour, to six, to a day, and older"
    );
    assert_eq!(
        memory.most_at, 1,
        "held as much, not more, so kept as first"
    );
}

#[test]
fn the_most_one_copy_held_is_kept_apart_from_the_sum() {
    let copy = |kib| Held {
        kib,
        swap_kib: 1,
        age: 60,
        by_rss: false,
    };
    let mut memory = Memory::default();
    memory.saw(1, &[copy(40)]);
    // A hand-over: the old copy and the new one both live at one look.
    memory.saw(2, &[copy(40), copy(30)]);
    memory.saw(3, &[copy(35)]);
    assert_eq!(
        (memory.most_kib, memory.most_at),
        (72, 2),
        "the sum counts both copies of the hand-over"
    );
    assert_eq!(
        (memory.most_one_kib, memory.most_one_at),
        (41, 1),
        "one copy's most is its own, kept as first where a later one held as much"
    );
    memory.saw(4, &[copy(50)]);
    assert_eq!(
        (memory.most_one_kib, memory.most_one_at),
        (51, 4),
        "a later copy that held more is the day's most one held"
    );
    assert_eq!(memory.most_kib, 72, "and the sum's most stands");
}

#[test]
fn a_typical_copy_and_a_heavy_one_are_kept_each_look_and_over_the_day() {
    let copy = |kib| Held {
        kib,
        swap_kib: kib / 10,
        age: 60,
        by_rss: false,
    };
    let mut memory = Memory::default();
    // Twenty-one copies, out of order, so the middle and the heavy one
    // fall between ranks and only a sort finds them.
    let out_of_order: Vec<Held> = (1..=21).map(|n| copy(((n + 6) % 21 + 1) * 10)).collect();
    memory.saw(1, &out_of_order);
    assert_eq!(
        (memory.median_kib, memory.p95_kib),
        (121, 220),
        "the eleventh of twenty-one and the twentieth, by nearest rank, each \
         in memory and swap together"
    );
    let mut even = Memory::default();
    even.saw(1, &(1..=20).map(|n| copy(n * 10)).collect::<Vec<_>>());
    assert_eq!(
        (even.median_kib, even.p95_kib),
        (110, 209),
        "the tenth of twenty and the nineteenth, where an index rounded \
         down would take the eleventh and the twentieth"
    );
    memory.saw(2, &[copy(20)]);
    memory.saw(3, &[]);
    assert_eq!(
        (memory.median_kib, memory.p95_kib),
        (0, 0),
        "none running now"
    );
    assert_eq!(
        (memory.looks, memory.median_sum_kib, memory.p95_sum_kib),
        (2, 143, 242),
        "a look with no copy running says nothing of a copy's size"
    );
}

#[test]
fn the_last_look_counts_its_copies_by_pss_and_the_day_its_looks() {
    let copy = |by_rss| Held {
        kib: 10,
        swap_kib: 0,
        age: 60,
        by_rss,
    };
    let mut memory = Memory::default();
    memory.saw(1, &[copy(true), copy(false), copy(true)]);
    assert_eq!(memory.by_pss, 1, "one of three by Pss");
    memory.saw(2, &[copy(false)]);
    assert_eq!(memory.by_pss, 1, "the last look's, not the day's");
    assert_eq!(measure(&memory), "by Pss");
    memory.saw(3, &[]);
    assert_eq!(measure(&memory), "", "none running");
    let kept: Memory = serde_json::from_str(r#"{"copies": 2, "kib": 20}"#).expect("a day");
    assert_eq!(
        measure(&kept),
        "by Rss",
        "a day kept before shares were read"
    );
    memory.saw(3, &[copy(true), copy(true)]);
    assert_eq!(measure(&memory), "by Rss");
    memory.saw(4, &[copy(true), copy(false), copy(false)]);
    assert_eq!(measure(&memory), "by Pss (1 by Rss)");
    assert_eq!(
        (memory.looks, memory.looks_by_pss),
        (4, Some(1)),
        "only the look whose one copy was by Pss counted every copy by it"
    );
    let mut resumed: Memory =
        serde_json::from_str(r#"{"copies": 1, "by_pss": 1, "looks": 3}"#).expect("a day");
    resumed.saw(5, &[copy(false)]);
    assert_eq!(
        (resumed.looks, resumed.looks_by_pss),
        (4, None),
        "a day kept with looks before the count can't say how many were by Pss"
    );
    let overcounted: Memory = serde_json::from_str(r#"{"copies": 2, "by_pss": 5}"#).expect("a day");
    assert_eq!(
        measure(&overcounted),
        "by Pss",
        "more by Pss than copies reads as all, not a wrapped count"
    );
}

#[test]
fn a_day_of_unknown_count_reads_back_on_a_build_that_counts_plainly() {
    /// The day as a build holding the count as a plain number reads it.
    #[derive(Debug, Default, Deserialize)]
    #[serde(default)]
    struct Plain {
        looks: u64,
        looks_by_pss: u64,
    }
    let unknown = Memory {
        looks: 3,
        ..Memory::default()
    };
    let written = serde_json::to_string(&unknown).expect("a day written");
    assert!(
        !written.contains("looks_by_pss"),
        "an unknown count is left out, not null: {written}"
    );
    let plain: Plain = serde_json::from_str(&written).expect("the plain build reads it");
    assert_eq!((plain.looks, plain.looks_by_pss), (3, 0));
    let counted = Memory {
        looks: 3,
        looks_by_pss: Some(2),
        ..Memory::default()
    };
    let written = serde_json::to_string(&counted).expect("a day written");
    let again: Memory = serde_json::from_str(&written).expect("read back");
    assert_eq!(
        again.looks_by_pss,
        Some(2),
        "a known count reads back: {written}"
    );
    let plain: Plain = serde_json::from_str(&written).expect("the plain build reads it");
    assert_eq!(plain.looks_by_pss, 2);
}

#[test]
fn memory_and_age_are_said_in_plain_words() {
    assert_eq!(size(961_536), "939 MiB");
    assert_eq!(size(29_465_395), "28.1 GiB");
    assert_eq!(age(1_800), "30 min");
    assert_eq!(age(79_200), "22 h");
    assert_eq!(aged(0), "under 1 h");
    assert_eq!(aged(1), "1 h to 6 h");
    assert_eq!(aged(3), "over 24 h");
}
