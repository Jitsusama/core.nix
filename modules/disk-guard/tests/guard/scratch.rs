use disk_guard::clock::Awake;
use disk_guard::plan::Class;
use disk_guard::scratch::{
    Entry, Young, candidate, entries, heard_beside, heard_entry, heard_folders, heard_open,
};
use disk_guard::sizes::Sizes;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
use std::fs;
use std::path::{Path, PathBuf};

fn touch(path: &Path, seconds: i64) {
    let at = Timespec {
        tv_sec: seconds,
        tv_nsec: 0,
    };
    let times = Timestamps {
        last_access: at,
        last_modification: at,
    };
    utimensat(CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
}

#[test]
fn each_entry_is_dated_by_its_last_write() {
    let root = tempfile::tempdir().unwrap();
    let run = root.path().join("stress-run");
    fs::create_dir_all(run.join("out")).unwrap();
    fs::write(run.join("out/result.bin"), vec![0u8; 2048]).unwrap();
    touch(&run.join("out/result.bin"), 5_000);
    touch(&run.join("out"), 1_000);
    touch(&run, 1_000);
    fs::write(root.path().join("notes.txt"), "abc").unwrap();
    touch(&root.path().join("notes.txt"), 2_000);
    std::os::unix::fs::symlink("/nowhere", root.path().join("link")).unwrap();
    touch(&root.path().join("link"), 3_000);
    let mut found = entries(root.path());
    found.sort_by(|a, b| a.path.cmp(&b.path));
    let expect = |name: &str, written: f64| Entry {
        path: root.path().join(name),
        written,
    };
    assert_eq!(
        found,
        [
            expect("link", 3_000.0),
            expect("notes.txt", 2_000.0),
            expect("stress-run", 5_000.0)
        ]
    );
}

#[test]
fn what_is_opened_in_a_quests_tmp_is_filed_under_the_entry_a_survey_offers() {
    let workspaces = Path::new("/workspaces");
    let quest = workspaces.join("QEST-20200101-ABCDEF");
    let lab = quest.join("tmp/lab");
    assert_eq!(
        heard_entry(workspaces, &lab.join("bin/run.sh")),
        Some(lab.clone())
    );
    assert_eq!(heard_entry(workspaces, &lab), Some(lab));
    assert_eq!(
        heard_entry(workspaces, &quest.join("relay/on.sh")),
        Some(quest.join("relay")),
        "what is opened beside tmp/ isn't filed under its entry there"
    );
    assert_eq!(
        heard_entry(workspaces, &quest.join("lend.sh")),
        Some(quest.join("lend.sh"))
    );
    for elsewhere in [
        quest.join("tmp"),
        quest.clone(),
        PathBuf::from("/elsewhere/QEST-20200101-ABCDEF/tmp/lab"),
    ] {
        assert_eq!(
            heard_entry(workspaces, &elsewhere),
            None,
            "{}",
            elsewhere.display()
        );
    }
}

// A checkout in a quest's workspace holds builds, whose own marks hear
// opens deep within it; those date the build as well as the scratch entry,
// and only an open right in a folder the scratch marks cover dates the
// entry alone.
#[test]
fn an_open_deeper_than_the_scratch_marks_reach_dates_a_build_too() {
    let roots = [PathBuf::from("/other"), PathBuf::from("/workspaces")];
    let quest = roots[1].join("QEST-20200101-ABCDEF");
    let cases = [
        ("lend.sh", "lend.sh", true),
        ("relay/on.sh", "relay", true),
        ("tmp/run.sh", "tmp/run.sh", true),
        ("tmp/lab/run.sh", "tmp/lab", true),
        ("core.nix/target/debug/guard", "core.nix", false),
        ("relay/bin/on.sh", "relay", false),
        ("tmp/lab/bin/run.sh", "tmp/lab", false),
    ];
    for (opened, entry, alone) in cases {
        assert_eq!(
            heard_open(&roots, &quest.join(opened)),
            Some((quest.join(entry), alone)),
            "an open of {opened} wasn't filed under {entry}, dating it {}",
            if alone { "alone" } else { "and its build" }
        );
    }
    assert_eq!(
        heard_open(&roots, Path::new("/elsewhere/QEST-20200101-ABCDEF/lend.sh")),
        None
    );
}

// The listener files each open it hears through `heard_opened`, and a
// quest's open dates a file of its own only when it came deeper than the
// scratch marks reach or a build's folder there is marked too; anything
// else adds a line a file a busy quest opens.
#[test]
fn a_heard_open_dates_a_file_only_as_a_builds() {
    let roots = [PathBuf::from("/workspaces")];
    let quest = roots[0].join("QEST-20200101-ABCDEF");
    // A build's folder right in tmp/, which the scratch marks cover too.
    let marked = quest.join("tmp/lab");
    let mut uses = disk_guard::replaced::Uses::default();
    uses.marked(&marked, 10.0, vec![1]);
    let cases = [
        (
            quest.join("tmp/run.sh"),
            Some(quest.join("tmp/run.sh")),
            false,
        ),
        (
            quest.join("relay/bin/on.sh"),
            Some(quest.join("relay")),
            true,
        ),
        (marked.join("run.sh"), Some(marked.clone()), true),
        (PathBuf::from("/elsewhere/deps/libx.rlib"), None, true),
    ];
    for (opened, _, _) in &cases {
        uses.heard_opened(&roots, opened, 20.0);
    }
    for (opened, entry, dated) in cases {
        assert_eq!(
            uses.opened.contains_key(&opened),
            dated,
            "an open of {} {} as a file of its own",
            opened.display(),
            if dated { "wasn't dated" } else { "was dated" }
        );
        if let Some(entry) = entry {
            assert_eq!(
                uses.scratch_opened(&entry),
                Some(20.0),
                "an open of {} didn't date its scratch entry {}",
                opened.display(),
                entry.display()
            );
        }
    }
    assert_eq!(
        uses.scratch.len(),
        3,
        "an open outside every workspace dated a scratch entry"
    );
}

// What a link in tmp/ points at is no quest's scratch, so nothing is
// heard through it.
#[test]
fn a_quests_tmp_and_the_folders_right_in_it_are_heard_never_through_a_link() {
    let root = tempfile::tempdir().unwrap();
    let workspaces = root.path().join("workspaces");
    let tmp = workspaces.join("QEST-20200101-ABCDEF/tmp");
    fs::create_dir_all(tmp.join("lab/deeper")).unwrap();
    fs::write(tmp.join("run.sh"), "x").unwrap();
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, tmp.join("pointer")).unwrap();
    let linked = workspaces.join("QEST-20200101-LINKED");
    fs::create_dir_all(&linked).unwrap();
    std::os::unix::fs::symlink(&elsewhere, linked.join("tmp")).unwrap();
    fs::create_dir_all(workspaces.join("QEST-20200101-NOTMPS")).unwrap();
    let mut heard = heard_folders(std::slice::from_ref(&workspaces));
    heard.sort();
    assert_eq!(heard, [tmp.clone(), tmp.join("lab")]);
}

// A lab's scripts beside tmp/ are run but never written, so the folders
// holding them are heard too; what a link there points at is no quest's.
#[test]
fn a_quests_own_folder_and_the_folders_beside_its_tmp_are_heard_never_through_a_link() {
    let root = tempfile::tempdir().unwrap();
    let workspaces = root.path().join("workspaces");
    let quest = workspaces.join("QEST-20200101-ABCDEF");
    fs::create_dir_all(quest.join("tmp/lab")).unwrap();
    fs::create_dir_all(quest.join("relay/deeper")).unwrap();
    fs::write(quest.join("lend.sh"), "x").unwrap();
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, quest.join("pointer")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, workspaces.join("QEST-20200101-LINKED")).unwrap();
    let mut heard = heard_beside(std::slice::from_ref(&workspaces));
    heard.sort();
    assert_eq!(
        heard,
        [quest.clone(), quest.join("relay")],
        "a quest's folder and those beside its tmp/ weren't heard alone"
    );
}

// Fanotify groups run out before marks do, and the share goes to folders in
// the order they're listed, so a quest written lately, likeliest live, must
// come before one left for days. Six quests written in an order no listing
// by name gives, so one in the directory's own order passes 1 time in 720,
// and a seventh with nothing in its tmp/.
#[test]
fn the_quest_written_last_is_heard_first() {
    let root = tempfile::tempdir().unwrap();
    let workspaces = root.path().join("workspaces");
    let tmp = |name: &str| workspaces.join(format!("QEST-20200101-{name}/tmp"));
    // Made in one order and written in another, so the newest written
    // first (B F A D C E) is neither the order they were made in, nor its
    // reverse, as tmpfs lists them, nor their names' order either way.
    for name in ["C", "F", "A", "E", "B", "D", "G"] {
        fs::create_dir_all(tmp(name)).unwrap();
    }
    let mut newest_first = Vec::new();
    let written = ["E", "C", "D", "A", "F", "B"];
    for (at, name) in (1_000..).step_by(1_000).zip(written) {
        let log = tmp(name).join("log");
        fs::write(&log, "").unwrap();
        touch(&log, at);
        newest_first.insert(0, tmp(name));
    }
    // Each tmp/ itself is stamped the other way, as the guard's own
    // deletes in an idle quest's tmp/ would leave it: the order is the
    // entries'. G's tmp/ is the newest of all, but holds nothing, so it
    // goes last.
    for (at, name) in (10_000..).step_by(1_000).zip(written.iter().rev()) {
        touch(&tmp(name), at);
    }
    touch(&tmp("G"), 20_000);
    newest_first.push(tmp("G"));
    assert_eq!(
        heard_folders(std::slice::from_ref(&workspaces)),
        newest_first,
        "the quests' tmp/ folders weren't listed by their newest entry, newest first"
    );
}

// The share goes in one order over every root, so a root's idle quest
// mustn't claim a group before another root's quest at work.
#[test]
fn quests_are_heard_newest_first_across_their_roots() {
    let root = tempfile::tempdir().unwrap();
    let first = root.path().join("first");
    let second = root.path().join("second");
    let tmp = |workspaces: &Path, name: &str| workspaces.join(format!("QEST-20200101-{name}/tmp"));
    let quests = [
        (&first, "OLDEST", 1_000),
        (&second, "MIDDLE", 2_000),
        (&first, "NEWEST", 3_000),
    ];
    for (workspaces, name, at) in quests {
        let log = tmp(workspaces, name).join("log");
        fs::create_dir_all(tmp(workspaces, name)).unwrap();
        fs::write(&log, "").unwrap();
        touch(&log, at);
    }
    assert_eq!(
        heard_folders(&[first.clone(), second.clone()]),
        [
            tmp(&first, "NEWEST"),
            tmp(&second, "MIDDLE"),
            tmp(&first, "OLDEST")
        ],
        "the roots' quests weren't heard newest first across both"
    );
}

#[test]
fn a_missing_scratch_directory_has_nothing_in_it() {
    assert_eq!(entries(Path::new("/nonexistent/scratch")), []);
}

#[test]
fn an_entry_is_idle_since_its_last_write_with_its_sources_healthy_window() {
    let entry = Entry {
        path: PathBuf::from("/home/u/.dev/cargo/env-1"),
        written: 1_000.0,
    };
    let made = candidate(
        &entry,
        Some(30.0 * 86_400.0),
        77,
        &Awake::default(),
        5_000.0,
    );
    assert_eq!(
        made.class,
        Class::Scratch {
            healthy: Some(30.0 * 86_400.0)
        }
    );
    crate::assert_exactly(made.idle, 4_000.0);
    assert_eq!(made.size, 77);
    let unread = Entry {
        written: f64::INFINITY,
        ..entry
    };
    crate::assert_exactly(
        candidate(&unread, None, 77, &Awake::default(), 5_000.0).idle,
        0.0,
    );
}

/// An entry of a quest's scratch as a survey found it, written at
/// `written`.
fn lab(written: f64) -> Entry {
    Entry {
        path: PathBuf::from("/home/u/.cache/quests/QEST-1/tmp/lab"),
        written,
    }
}

// On 8 December a laptop's guard read 3 GB every hourly survey dating
// every entry of every working quest's scratch afresh, four levels down,
// though one found written an hour ago can't be six hours unwritten for
// another five, whatever is written to it since.
#[test]
fn an_entry_found_young_stays_young_until_its_window_from_its_write_is_up() {
    let (mut young, awake, lab) = (Young::default(), Awake::default(), lab(1_000.0));
    assert!(
        !young.still(&lab.path, 600.0, &awake, 1_100.0),
        "an entry no survey found was known young"
    );
    young.found(&lab, 1_100.0);
    assert!(
        young.still(&lab.path, 600.0, &awake, 1_599.0),
        "found written at 1,000, it was dated again within its 600 s"
    );
    assert!(
        !young.still(&lab.path, 600.0, &awake, 1_600.0),
        "600 s from its write it could be old, and wasn't dated again"
    );
    assert!(
        !young.still(&lab.path, 100.0, &awake, 1_200.0),
        "a shorter window, as a quest no session works on has, went by the longer"
    );
    assert!(
        young.still(&lab.path, 600.0, &awake, 900.0),
        "with the clock set back before its write it was dated again"
    );
}

#[test]
fn an_entry_with_too_much_to_read_is_young_from_when_it_was_found() {
    let (mut young, awake, lab) = (Young::default(), Awake::default(), lab(f64::INFINITY));
    young.found(&lab, 1_000.0);
    assert!(
        young.still(&lab.path, 600.0, &awake, 1_599.0),
        "read to its budget at 1,000, it was read again within its 600 s"
    );
    assert!(
        !young.still(&lab.path, 600.0, &awake, 1_600.0),
        "it was never read again"
    );
}

#[test]
fn what_a_whole_survey_neither_asked_of_nor_found_is_forgotten() {
    let (mut young, awake, lab) = (Young::default(), Awake::default(), lab(1_000.0));
    let gone = Entry {
        path: PathBuf::from("/home/u/.cache/quests/QEST-1/tmp/gone"),
        ..lab.clone()
    };
    young.found(&lab, 1_100.0);
    young.found(&gone, 1_100.0);
    young.ended();
    assert!(
        young.still(&lab.path, 600.0, &awake, 1_200.0),
        "an entry the survey found was forgotten at its end"
    );
    young.ended();
    assert_eq!(
        young.kept().collect::<Vec<_>>(),
        [(lab.path.as_path(), 1_000.0)],
        "only the entry the survey asked of is kept"
    );
    let mut sizes = Sizes::default();
    sizes.young.found(&lab, 1_100.0);
    sizes.ended();
    sizes.ended();
    assert_eq!(
        sizes.young.kept().count(),
        0,
        "the surveys' record never forgot what none asked of"
    );
}

// A guard is started again at every switch, several a day, and each
// would date every entry afresh.
#[test]
fn what_was_found_young_is_kept_for_a_guard_started_again() {
    let state = tempfile::tempdir().unwrap();
    let (mut sizes, awake, lab) = (Sizes::default(), Awake::default(), lab(1_000.0));
    sizes.young.found(&lab, 1_100.0);
    sizes.save(state.path()).unwrap();
    let mut again = Sizes::load(state.path());
    assert!(
        again.young.still(&lab.path, 600.0, &awake, 1_599.0),
        "a guard started again dated afresh what the last found young"
    );
    let kept = state.path().join(disk_guard::sizes::FILE);
    let record = fs::read_to_string(&kept).unwrap();
    let old = record.replace(
        ",\"young\":[[\"/home/u/.cache/quests/QEST-1/tmp/lab\",1000.0]]",
        "",
    );
    assert_ne!(
        old, record,
        "the record doesn't hold it as expected: {record}"
    );
    fs::write(&kept, old).unwrap();
    let mut before = Sizes::load(state.path());
    assert!(
        !before.young.still(&lab.path, 600.0, &awake, 1_599.0),
        "a record from before any was kept gave one"
    );
}

// On 9 December a laptop's guard read 2.3 GB of quests' scratch at a
// survey with little of it cached, most of it dating four levels down
// the 4,723 folders that quests no session worked on had left beside
// their tmp/, half a day to a week unwritten, though a healthy or
// filling disk takes none under a week. On a disk no pass reaches past
// filling for, what a survey offered of them is offered as found until a
// week from its write: here its times are set back by hand, which only
// a reading shows. What it never offered is dated, as all is for a pass
// reaching past filling.
#[test]
fn what_a_quest_left_beside_tmp_is_offered_as_found_on_a_calm_disk_and_not_dated() {
    use crate::survey::{DAY, find, now, real};
    use crate::survey_spares::{offers_calm, quest_at_work};
    use std::collections::BTreeSet;
    use std::os::unix::fs::MetadataExt;
    const HOUR: f64 = 3_600.0;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (workspace, config, aged) = quest_at_work(&home);
    let lab = aged(workspace.join("lab"), 2.0 * DAY);
    let device = fs::metadata(&workspace).unwrap().dev();
    let (calm, reached) = (BTreeSet::from([device]), BTreeSet::new());
    let began = now();
    let (found, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    assert_eq!(
        find(&found, &lab).action.surveyed_write(),
        None,
        "a calm disk's first survey offered a folder beside tmp/ as one before it found it"
    );
    aged(lab.clone(), 8.0 * DAY);
    let late = aged(workspace.join("late"), 8.0 * DAY);
    // What each was offered as: whether a week idle, and whether as an
    // earlier survey found it, to be read again before it goes.
    let offered = |found: &[disk_guard::survey::Offer], path: &Path| {
        let offer = find(found, path);
        let week = offer.candidate.idle >= 7.0 * DAY;
        (week, offer.action.surveyed_write().is_some())
    };
    let (found, _) = offers_calm(&config, began + 4.0 * HOUR, kept, &calm);
    assert_eq!(
        [&lab, &late].map(|path| offered(&found, path)),
        [(false, true), (true, false)],
        "four hours on, a calm disk's survey offered other than a folder beside tmp/ as \
         it found it before, and one it never offered as dated"
    );
    aged(lab.clone(), 2.0 * DAY);
    let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    aged(lab.clone(), 8.0 * DAY);
    let (found, _) = offers_calm(&config, began + HOUR, kept, &reached);
    assert_eq!(
        offered(&found, &lab),
        (true, false),
        "a pass reaching past filling was offered a folder beside tmp/ as a calm survey found it"
    );
    aged(lab.clone(), 2.0 * DAY);
    let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    aged(lab.clone(), 8.0 * DAY);
    let (found, _) = offers_calm(&config, began + 5.0 * DAY + HOUR, kept, &calm);
    assert_eq!(
        offered(&found, &lab),
        (true, false),
        "a week from the write a survey found, a folder beside tmp/ wasn't dated again"
    );
}

// No pass a calm disk has takes a folder under a week unwritten, and one
// offered as an earlier survey found it is under a week from that write.
// Should one be reached all the same, it's read whole again first, as a
// live quest's entry is: written since the write its survey kept, it
// stays.
// A pass reads who uses what through a `/proc`, a stand-in here as in
// every test of one, so this runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_beside_tmp_offered_as_found_and_written_since_is_kept_at_the_pass() {
    use crate::host::empty_scan;
    use crate::survey::{DAY, find, now, real};
    use crate::survey_spares::{offers_calm, quest_at_work};
    use disk_guard::host::Reclaim;
    use disk_guard::pass::{Outcome, Reclaimer};
    use std::collections::BTreeSet;
    use std::os::unix::fs::MetadataExt;
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (workspace, config, aged) = quest_at_work(&home);
    let lab = aged(workspace.join("lab"), 2.0 * DAY);
    let calm = BTreeSet::from([fs::metadata(&workspace).unwrap().dev()]);
    let began = now();
    let (_, kept) = offers_calm(&config, began, Sizes::default(), &calm);
    let (found, _) = offers_calm(&config, began + 3_600.0, kept, &calm);
    fs::write(lab.join("run.log"), "more").unwrap();
    let proc = tempfile::tempdir().unwrap();
    let mut scan = empty_scan(proc.path());
    let mut reclaim = Reclaim::new(&found, &mut scan);
    let outcome = reclaim.reclaim(&find(&found, &lab).candidate);
    assert_eq!(
        outcome,
        Outcome::Kept("written since it was surveyed".to_owned()),
        "a folder beside tmp/ offered as found went though written since"
    );
    assert!(lab.exists(), "the folder written since its survey is gone");
}
