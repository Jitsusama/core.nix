//! What a session that lives keeps on a disk that fills: the builds
//! and the store roots in the trees its quest lists or its broker's
//! record holds, up to a day unused, where a tree nobody works in
//! keeps one two hours or six. By the table alone a disk nearly
//! full takes each build two hours unused, and one its session wants
//! again is built again, which frees nothing that lasts: read from
//! the table, not yet measured.

use crate::discover::{dir, file};
use crate::survey::{DAY, real};
use disk_guard::band::Band;
use disk_guard::parks::Parks;
use disk_guard::pass::{End, Goal, Report, SessionKept};
use disk_guard::pass::{left_for_sessions, session_kept, session_kept_line};
use disk_guard::plan::{Candidate, Class, kept_for_a_session, plan, ripens, windows};
use disk_guard::workspaces::{Began, Quests, session_trees};
use std::path::{Path, PathBuf};

pub(crate) const HOUR: f64 = 3600.0;
const GIB: u64 = 1 << 30;
const BANDS: [Band; 4] = [
    Band::Healthy,
    Band::Filling,
    Band::NearlyFull,
    Band::CriticallyFull,
];

/// A candidate of `class`, `idle` hours unused, that a session keeps
/// for `keeps` hours, or none does.
fn kept(class: Class, idle: f64, keeps: Option<f64>) -> Candidate {
    Candidate {
        path: PathBuf::from("/home/u/tree/target"),
        class,
        idle: idle * HOUR,
        size: GIB,
        occupied: false,
        session_keeps: keeps.map(|hours| hours * HOUR),
        spent: false,
        checkout: None,
    }
}

/// The hours each band waits for `candidate`, none where it never
/// takes it.
fn waits(candidate: &Candidate) -> [Option<f64>; 4] {
    windows(candidate)
        .1
        .map(|window| window.map(|seconds| seconds / HOUR))
}

// A session's day is the longest a filling disk and a nearly full one
// wait, where their own clocks are six hours and two. A healthy disk
// waits its week as before, and a critically full one waits for
// nothing, as before. A session that keeps less than a band's own
// clock shortens nothing.
#[test]
fn a_live_sessions_build_waits_its_day_on_a_disk_that_fills_and_no_other() {
    let alone = waits(&kept(Class::Target, 0.0, None));
    assert_eq!(
        alone,
        [Some(168.0), Some(6.0), Some(2.0), Some(0.0)],
        "the table for a build no session keeps moved, so nothing here shows what one adds"
    );
    assert_eq!(
        waits(&kept(Class::Target, 0.0, Some(24.0))),
        [Some(168.0), Some(24.0), Some(24.0), Some(0.0)],
        "a live session's build didn't wait a day where the disk fills, or waited where \
         the disk is healthy or critically full other than a build nobody keeps does"
    );
    assert_eq!(
        waits(&kept(Class::Target, 0.0, Some(3.0))),
        [Some(168.0), Some(6.0), Some(3.0), Some(0.0)],
        "a session that keeps three hours shortened a band's own clock, or didn't lengthen \
         the nearly full one"
    );
}

// Only a build no quest has finished with is kept so, and a store
// root: a spent build serves no one. The ruling that set this named
// builds and store roots, so an install, a temporary folder and the
// trash keep their own clocks, and so does a crate's incremental
// directory, as in a tree someone sits in: a session that iterates
// on a crate writes it, and its last write is its clock. Two days
// tell where a day couldn't: the trash's own clock is a day. A
// spent build someone sits in goes only as one sat in, however
// finished its quest is, so a session keeps it as it keeps that.
#[test]
fn a_session_keeps_nothing_of_what_is_spent_or_no_build() {
    let mut sat_in = kept(Class::Target, 0.0, Some(48.0));
    (sat_in.spent, sat_in.occupied) = (true, true);
    assert_eq!(
        waits(&sat_in),
        [None, None, Some(48.0), Some(0.0)],
        "a spent build someone sits in wasn't kept as any build sat in is"
    );
    let mut spent = kept(Class::Target, 0.0, Some(48.0));
    spent.spent = true;
    let others = [Class::Install, Class::Temp, Class::Variant, Class::Trash];
    let others = others.map(|class| kept(class, 0.0, Some(48.0)));
    for candidate in [spent].into_iter().chain(others) {
        let alone = Candidate {
            session_keeps: None,
            ..candidate.clone()
        };
        assert_eq!(
            windows(&candidate),
            windows(&alone),
            "a live session changed what the bands wait for {candidate:?}"
        );
    }
}

// A build someone sits in waits a day on a nearly full disk by its
// own clock, and as long as a session keeps an empty tree's where
// that is longer: the stronger sign of use never has the shorter
// clock. A filling disk never takes it, as before. No band waits
// longer for a build than a healthy disk does, so a keeping past its
// week is the week, and a keeping of no time leaves every clock.
#[test]
fn a_sat_in_build_waits_as_long_as_an_empty_trees_and_none_past_a_healthy_disks_week() {
    let sat_in = |keeps| {
        let mut sat_in = kept(Class::Target, 0.0, keeps);
        sat_in.occupied = true;
        waits(&sat_in)
    };
    assert_eq!(
        (sat_in(None), sat_in(Some(24.0))),
        (
            [None, None, Some(24.0), Some(0.0)],
            [None, None, Some(24.0), Some(0.0)]
        ),
        "the table for a build someone sits in moved, or a session's day moved it"
    );
    assert_eq!(
        sat_in(Some(48.0)),
        [None, None, Some(48.0), Some(0.0)],
        "a build someone sits in went sooner than an empty tree's a session keeps two days"
    );
    assert_eq!(
        waits(&kept(Class::Target, 0.0, Some(48.0))),
        [Some(168.0), Some(48.0), Some(48.0), Some(0.0)],
        "an empty tree's build a session keeps two days"
    );
    assert_eq!(
        waits(&kept(Class::Target, 0.0, Some(192.0))),
        [Some(168.0), Some(168.0), Some(168.0), Some(0.0)],
        "a session kept a build longer than a healthy disk does"
    );
    assert_eq!(
        waits(&kept(Class::Target, 0.0, Some(0.0))),
        waits(&kept(Class::Target, 0.0, None)),
        "a keeping of no time moved a band's own clock"
    );
}

// A store root's source says how long unused it is kept at all, and a
// session keeps it no longer than that: a nearly full disk, which
// otherwise waits six hours, waits the source's time where that is
// under a day and a day where it is over. A critically full disk
// waits its six hours either way.
#[test]
fn a_live_sessions_store_root_waits_no_longer_than_its_source_keeps_it() {
    let root = |unused: f64, keeps| {
        let unused = unused * HOUR;
        waits(&kept(Class::StoreRoot { unused }, 0.0, keeps))
    };
    assert_eq!(
        root(72.0, None),
        [Some(72.0), Some(72.0), Some(6.0), Some(6.0)],
        "the table for a store root no session keeps moved"
    );
    assert_eq!(
        root(72.0, Some(24.0)),
        [Some(72.0), Some(72.0), Some(24.0), Some(6.0)],
        "a live session's store root didn't wait a day on a nearly full disk"
    );
    assert_eq!(
        root(12.0, Some(24.0)),
        [Some(12.0), Some(12.0), Some(12.0), Some(6.0)],
        "a live session kept a store root longer than its source keeps one"
    );
}

// What a pass leaves only for a session is what its band would take
// were no session there: three hours unused that is a nearly full
// disk alone, seven hours a filling one too, and past the day
// nothing, since the session keeps it no more. The plan takes it and
// leaves it by the same reading, and what ripens says when it goes.
#[test]
fn a_build_is_kept_for_a_session_only_where_its_band_would_take_it_otherwise() {
    let left = |idle: f64, keeps| {
        let candidate = kept(Class::Target, idle, keeps);
        BANDS.map(|band| kept_for_a_session(&candidate, band))
    };
    for (idle, keeps, only_for_a_session) in [
        (3.0, Some(24.0), [false, false, true, false]),
        (7.0, Some(24.0), [false, true, true, false]),
        (25.0, Some(24.0), [false; 4]),
        (1.0, Some(24.0), [false; 4]),
        (3.0, None, [false; 4]),
    ] {
        assert_eq!(
            left(idle, keeps),
            only_for_a_session,
            "a build {idle} hours unused, kept {keeps:?} hours by a session, was or wasn't \
             said to be left only for it, band by band"
        );
    }
    let build = [kept(Class::Target, 3.0, Some(24.0))];
    let taken = |band| plan(&build, band, None, |_| 1.0).len();
    assert_eq!(
        (taken(Band::NearlyFull), taken(Band::CriticallyFull)),
        (0, 1),
        "the plan took a live session's build on a nearly full disk, or left it on a \
         critically full one"
    );
    assert_eq!(
        ripens(&build, Band::NearlyFull, GIB, |_| 1.0),
        Some(21.0 * HOUR),
        "a live session's build three hours unused doesn't ripen as its day ends"
    );
}

// The pass's line counts what was left only for a session: the builds
// with their bytes, and the store roots, whose bytes are the store's.
// It names the setting that says how long, which is what its reader
// moves.
#[test]
fn a_pass_counts_what_it_left_only_for_a_session_and_says_it_in_a_line() {
    let mut larger = kept(Class::Target, 4.0, Some(24.0));
    larger.size = 2 * GIB;
    let candidates = [
        kept(Class::Target, 3.0, Some(24.0)),
        larger,
        kept(Class::StoreRoot { unused: DAY }, 8.0, Some(24.0)),
        // Too lately used for the band, kept or not.
        kept(Class::Target, 1.0, Some(24.0)),
        // Taken, since no session keeps it.
        kept(Class::Target, 3.0, None),
    ];
    let left = session_kept(&candidates, Band::NearlyFull);
    let counted = SessionKept {
        builds: 2,
        bytes: 3 * GIB,
        roots: 1,
    };
    assert_eq!(left, counted, "what a nearly full pass left for sessions");
    assert_eq!(
        session_kept(&candidates, Band::CriticallyFull),
        SessionKept::default(),
        "a critically full pass leaves nothing for a session"
    );
    assert_eq!(
        session_kept_line(&left, Band::NearlyFull, "2026-12-12T08:00:00Z"),
        "disk-guard: at 2026-12-12T08:00:00Z a pass while nearly full left 2 builds of \
         3.0 GiB and 1 store root only because a session that lives works in their trees; \
         each goes once unused as long as its source's session_keeps says",
        "the line that says what a pass left for sessions"
    );
    let one = SessionKept {
        builds: 1,
        bytes: GIB,
        roots: 0,
    };
    let line = session_kept_line(&one, Band::Filling, "then");
    assert!(
        line.contains("while filling left 1 build of 1.0 GiB and 0 store roots only"),
        "one build and no root were counted in other words: {line}"
    );
}

// Only a pass over a survey of every source judged every build, and
// only one that ran out short of its room left any for a session
// alone. A healthy disk's upkeep, however it ended, and a reach that
// got its room left none, and say so, which ends what was said. A
// collect's reach, a producers' pass and a clear's judge their own
// offers, and a reach that stopped, stalled, waited or ran out of
// time judged part: each says nothing, or it would end what a whole
// pass said and have it said anew at the next.
#[test]
fn only_a_whole_pass_that_ran_its_course_says_what_it_left_for_sessions() {
    let candidates = [kept(Class::Target, 3.0, Some(24.0))];
    let builds = |goal, end: End, whole| {
        let report = Report {
            end,
            band: Band::NearlyFull,
            freed: 0,
            unmeasured: 0,
            settles: 0,
            settled: 0.0,
            due: 0,
            unmeasured_for: None,
            actions: Vec::new(),
            measured: None,
            space: None,
        };
        left_for_sessions(&candidates, &report, (goal, whole)).map(|kept| kept.builds)
    };
    for (goal, end, whole, said) in [
        (Goal::Reach, End::Exhausted, true, Some(1)),
        (Goal::Reach, End::Reached, true, Some(0)),
        (Goal::Upkeep, End::Exhausted, true, Some(0)),
        (Goal::Upkeep, End::Stopped, true, Some(0)),
        (Goal::Upkeep, End::Failed("no".to_owned()), true, Some(0)),
        (Goal::Upkeep, End::Stopped, false, None),
        (Goal::Reach, End::Exhausted, false, None),
        (Goal::Produce, End::Exhausted, false, None),
        (Goal::Clear, End::Exhausted, false, None),
        (Goal::Reach, End::Waiting, true, None),
        (Goal::Reach, End::Stopped, true, None),
        (Goal::Reach, End::Stalled, true, None),
        (Goal::Reach, End::Unfinished, true, None),
        (Goal::Reach, End::Failed("no".to_owned()), true, None),
    ] {
        assert_eq!(
            builds(goal, end.clone(), whole),
            said,
            "the builds a pass towards {goal:?} that ended {end:?}, whole ({whole}), said it \
             left for sessions"
        );
    }
}

/// A quest in `quests` that lists the tree `tree`, going or `over`.
pub(crate) fn listing(quests: &Path, id: &str, tree: &Path, over: bool) {
    let status = if over { "concluded" } else { "active" };
    file(
        &quests.join(format!("{id}/README.md")),
        &format!(
            "---\nstatus: {status}\ntrees:\n  - path: {}\n---\n",
            tree.display()
        ),
    );
}

/// The record in `sessions` of a session on quest `id`, run by
/// process `pid` in the boot `boot`.
pub(crate) fn recorded(sessions: &Path, id: &str, pid: u32, boot: &str) {
    let process = format!(r#""pid":{pid},"bootToken":"{boot}","startTicks":9000"#);
    recorded_as(sessions, id, &process);
}

/// The record in `sessions` of a session on quest `id` whose process
/// is as `process` says, in the harness's keys.
fn recorded_as(sessions: &Path, id: &str, process: &str) {
    file(
        &sessions.join(format!("s-{id}.json")),
        &format!(r#"{{"quest":"{id}","process":{{{process}}}}}"#),
    );
}

// A session lives as it does for a quest's scratch: its process runs
// in this boot, a host's roster holds it, or it is parked. A quest
// that is over lists no working set, whoever lives on it, and a quest
// no session lives on lists none either.
#[test]
fn the_trees_a_session_works_in_are_those_a_going_quest_it_lives_on_lists() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let sessions = dir(&home.join("sessions"));
    let rosters = dir(&home.join("rosters"));
    let tree = |name: &str| home.join("trees").join(name);
    for (id, pid, boot, over) in [
        ("QEST-20200101-LIVING", 7, "now", false),
        ("QEST-20200101-ENDEDA", 8, "now", false),
        ("QEST-20200101-BEFORE", 7, "then", false),
        ("QEST-20200101-OVERAA", 7, "now", true),
    ] {
        listing(&quests, id, &tree(id), over);
        recorded(&sessions, id, pid, boot);
    }
    for id in [
        "QEST-20200101-HOSTED",
        "QEST-20200101-PARKED",
        "QEST-20200101-NOBODY",
    ] {
        listing(&quests, id, &tree(id), false);
    }
    file(
        &rosters.join("background.json"),
        r#"{"sessions":[{"sessionId":"s-hosted","quest":"QEST-20200101-HOSTED"}]}"#,
    );
    let mut parks = Parks::default();
    parks.quests.insert("QEST-20200101-PARKED".to_owned());
    let read = Quests::read(&quests, true);
    let found = session_trees(
        &read,
        Some(&sessions),
        (Some(&rosters), &parks),
        "now",
        |pid, _| pid == 7,
    );
    let found = found.trees;
    let lived = [
        "QEST-20200101-HOSTED",
        "QEST-20200101-LIVING",
        "QEST-20200101-PARKED",
    ];
    assert_eq!(
        found,
        lived.map(tree),
        "the trees of quests a session lives on, by a process, a roster or a park, and of \
         no quest that is over, that nobody lives on, or whose session ended or ran in \
         another boot"
    );
}

// A Mac's record notes the second its process started, keeps no
// ticks and may name no boot. It lives while its pid runs as the
// process that started that second, as the scratch's reading has it
// (`workspaces::worked_on`), whether it names this boot or none:
// read by its boot alone, one naming this boot would live until the
// next whether its process ended or not, and one naming none never
// would. Another boot's is no live one's, one of this boot that says
// no start can't be ruled out, and one that says neither says nothing.
#[test]
fn a_record_that_notes_its_second_lives_while_its_process_runs_as_started_then() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let sessions = dir(&home.join("sessions"));
    let tree = |name: &str| home.join("trees").join(name);
    let noted = r#""startToken":"Sun Nov 15 17:43:08 2026""#;
    for (id, process) in [
        ("QEST-20200101-NOBOOT", format!(r#""pid":7,{noted}"#)),
        (
            "QEST-20200101-BOOTED",
            format!(r#""pid":7,"bootToken":"now",{noted}"#),
        ),
        ("QEST-20200101-ENDEDA", format!(r#""pid":8,{noted}"#)),
        (
            "QEST-20200101-ENDBOO",
            format!(r#""pid":8,"bootToken":"now",{noted}"#),
        ),
        (
            "QEST-20200101-BEFORE",
            format!(r#""pid":7,"bootToken":"then",{noted}"#),
        ),
        ("QEST-20200101-SILENT", r#""pid":7"#.to_owned()),
        (
            "QEST-20200101-UNTIME",
            r#""pid":7,"bootToken":"now""#.to_owned(),
        ),
    ] {
        listing(&quests, id, &tree(id), false);
        recorded_as(&sessions, id, &process);
    }
    let second = crate::quest_temp::lstart_wall(2026, 11, 15, [17, 43, 8]);
    let second = disk_guard::units::float(second);
    let alive = |pid: u32, began: Began| pid == 7 && began == Began::Wall(second);
    let read = Quests::read(&quests, true);
    let found = session_trees(
        &read,
        Some(&sessions),
        (None, &Parks::default()),
        "now",
        alive,
    );
    let lived = [
        "QEST-20200101-BOOTED",
        "QEST-20200101-NOBOOT",
        "QEST-20200101-UNTIME",
    ];
    assert_eq!(
        found.trees,
        lived.map(tree),
        "the trees of quests whose session's process runs as it started at the second its \
         record notes, in this boot or none named, or is of this boot and says no start"
    );
}

// A machine with no folder of sessions' records, or a source that
// names none, has the rosters and the parks alone to say who lives.
// One whose folder is there and won't list rules no quest out, so
// every going quest's trees are taken as worked in: that keeps a
// build a while longer, and loses nothing. Why it won't list goes
// with them, for the guard to say.
#[test]
fn records_that_wont_list_keep_every_going_quests_trees_and_none_there_keeps_the_hosted() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let rosters = dir(&home.join("rosters"));
    let tree = |name: &str| home.join("trees").join(name);
    listing(&quests, "QEST-20200101-HOSTED", &tree("hosted"), false);
    listing(&quests, "QEST-20200101-NOBODY", &tree("nobody"), false);
    listing(&quests, "QEST-20200101-OVERAA", &tree("over"), true);
    file(
        &rosters.join("background.json"),
        r#"{"sessions":[{"sessionId":"s-hosted","quest":"QEST-20200101-HOSTED"}]}"#,
    );
    let read = Quests::read(&quests, true);
    let parks = Parks::default();
    let found = |sessions: Option<&Path>| {
        let resting = (Some(rosters.as_path()), &parks);
        let found = session_trees(&read, sessions, resting, "now", |_, _| false);
        (found.trees, found.unlisted)
    };
    for none in [None, Some(home.join("absent"))] {
        assert_eq!(
            found(none.as_deref()),
            (vec![tree("hosted")], None),
            "with no folder of records ({none:?}), other than the hosted quest's tree"
        );
    }
    // A file where the folder should be is there and won't list.
    let unlistable = home.join("sessions");
    file(&unlistable, "not a folder");
    let (trees, unlisted) = found(Some(&unlistable));
    assert_eq!(
        trees,
        [tree("hosted"), tree("nobody")],
        "with records that won't list, other than every going quest's trees"
    );
    let unlisted = unlisted.expect("records that wouldn't list went unsaid");
    assert!(
        unlisted.contains("/sessions") && unlisted.contains("directory"),
        "why the records wouldn't list names other than the folder and its error: {unlisted}"
    );
}

// A session that lives on a quest that says nothing works in trees
// nobody can name, which is told with the trees: by the quest's id
// where its README won't read, and by any session that lives where
// the folder of quests is lost, since any quest may be in it.
#[test]
fn a_session_living_on_a_quest_that_says_nothing_is_told_with_the_trees() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let quests = dir(&home.join("quests"));
    let sessions = dir(&home.join("sessions"));
    let none = Parks::default();
    let unsaid = |read: &Quests, runs: u32| {
        let resting = (None, &none);
        session_trees(read, Some(&sessions), resting, "now", |pid, _| pid == runs).unsaid
    };
    listing(
        &quests,
        "QEST-20200101-READSA",
        &home.join("trees/a"),
        false,
    );
    recorded(&sessions, "QEST-20200101-READSA", 7, "now");
    recorded(&sessions, "QEST-20200101-UNREAD", 8, "now");
    let read = Quests::read(&quests, true);
    assert!(!unsaid(&read, 8), "with every quest reading");
    file(&quests.join("QEST-20200101-UNREAD/README.md"), "---\ncut");
    let read = Quests::read(&quests, true);
    assert!(unsaid(&read, 8), "with a session on the quest unread");
    assert!(!unsaid(&read, 7), "with a session on another quest alone");
    assert!(!unsaid(&read, 9), "with no session living");
    let lost = Quests::read(&home.join("gone"), true);
    assert!(
        unsaid(&lost, 7),
        "with the folder lost and a session living"
    );
    assert!(!unsaid(&lost, 9), "with the folder lost and none living");
}

// The setting is a day where a source says nothing, and what it says
// where it does.
#[test]
fn a_workspaces_source_keeps_a_day_for_a_session_unless_it_says_otherwise() {
    let parsed = |more: &str| {
        let config = crate::survey::config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "/w", "quests": "/q" {more} }}"#
        ));
        match &config.sources["workspaces"] {
            disk_guard::config::Source::Workspaces { session_keeps, .. } => {
                session_keeps.0.as_secs_f64() / HOUR
            }
            other => panic!("no workspaces source: {other:?}"),
        }
    };
    assert_eq!(
        (parsed(""), parsed(r#", "session_keeps": "6h""#)),
        (24.0, 6.0),
        "how long a session keeps a build, unsaid and said"
    );
}
