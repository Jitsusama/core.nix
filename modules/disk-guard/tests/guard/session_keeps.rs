//! What a session that lives keeps on a disk that fills: the builds
//! and the store roots in the trees its quest lists or its broker's
//! record holds, up to a day unused, where a tree nobody works in
//! keeps one two hours or six. On 11 December a disk that sat nearly
//! full all day took each build two hours unused, and the session
//! that wanted it built it again, which freed nothing that lasted.

#[cfg(target_os = "linux")]
use crate::daemon::{CALM, Home, held_tree, tick, tick_at, touch};
use crate::discover::{dir, file};
use crate::survey::{DAY, real};
use disk_guard::band::Band;
use disk_guard::parks::Parks;
use disk_guard::pass::{SessionKept, session_kept, session_kept_line};
use disk_guard::plan::{Candidate, Class, kept_for_a_session, plan, ripens, windows};
use disk_guard::workspaces::{Quests, session_trees};
use std::path::{Path, PathBuf};

const HOUR: f64 = 3600.0;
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

// Only a build nobody sits in and no quest has finished with is kept
// so, and a store root; what someone sits in has its own, longer
// clock, a spent build serves no one, and an install or a temporary
// folder is no working set a session's quest names.
#[test]
fn a_session_keeps_nothing_of_what_is_sat_in_or_spent_or_no_build() {
    let mut sat_in = kept(Class::Target, 0.0, Some(24.0));
    sat_in.occupied = true;
    let mut spent = kept(Class::Target, 0.0, Some(24.0));
    spent.spent = true;
    let others = [Class::Install, Class::Temp, Class::Variant, Class::Trash];
    let others = others.map(|class| kept(class, 0.0, Some(24.0)));
    for candidate in [sat_in, spent].into_iter().chain(others) {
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

/// A quest in `quests` that lists the tree `tree`, going or `over`.
fn listing(quests: &Path, id: &str, tree: &Path, over: bool) {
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
fn recorded(sessions: &Path, id: &str, pid: u32, boot: &str) {
    file(
        &sessions.join(format!("s-{id}.json")),
        &format!(
            r#"{{"quest":"{id}","process":{{"pid":{pid},"bootToken":"{boot}","startTicks":9000}}}}"#
        ),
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
        &sessions,
        (Some(&rosters), &parks),
        "now",
        |pid, _| pid == 7,
    );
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

// A machine with no folder of sessions' records has the rosters and
// the parks alone to say who lives. One whose folder is there and
// won't list rules no quest out, so every going quest's trees are
// taken as worked in: that keeps a build a while longer, and loses
// nothing.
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
    let found = |sessions: &Path| {
        session_trees(&read, sessions, (Some(&rosters), &parks), "now", |_, _| {
            false
        })
    };
    assert_eq!(
        found(&home.join("absent")),
        [tree("hosted")],
        "with no folder of records, other than the hosted quest's tree"
    );
    // A file where the folder should be lists as no folder does.
    let unlistable = home.join("sessions");
    file(&unlistable, "not a folder");
    assert_eq!(
        found(&unlistable),
        [tree("hosted"), tree("nobody")],
        "with records that won't list, other than every going quest's trees"
    );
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

/// The cases beside a guard, which only Linux runs.
#[cfg(target_os = "linux")]
mod beside_a_guard {
    use super::*;
    use crate::parked::parking;
    use crate::store_roots::tree_linking;
    use disk_guard::config::{Config, Source};
    use disk_guard::units::{Size, Span};
    use std::fs;

    /// Set where a case runs again as a process of its own, since a
    /// guard says its log's lines on its process's standard error.
    const SAYING: &str = "DISK_GUARD_TEST_SESSIONS_SAID";
    const QUEST: &str = "QEST-20200101-LISTED";

    /// As `parking`, on a disk that reads nearly full, or critically
    /// full where `critically`.
    fn full(home: &Home, critically: bool) -> Config {
        let mut config = parking(home);
        config.bands.filling = Size::Percent(100.0);
        config.bands.target = Size::Percent(100.0);
        config.bands.nearly_full = Size::Percent(100.0);
        if critically {
            config.bands.critically_full = Size::Percent(100.0);
        }
        config
    }

    /// Who works in the tree `held_tree` builds.
    #[derive(Clone, Copy, Debug)]
    enum Works {
        /// Nobody: no record of its cutting, and no quest lists it.
        Nobody,
        /// A session that lives on a quest that lists it.
        Quest,
        /// A process that runs, by the broker's record of who cut it.
        Holder,
        /// A live session's quest that lists the folder walked for
        /// builds, the tree's parent, and not the tree.
        QuestOfAll,
    }

    /// A home whose one tree has a build last built `hours` ago, and
    /// `works` in it: the build's one file.
    fn built(home: &Home, works: Works, hours: f64) -> PathBuf {
        let built = held_tree(home, 400);
        if !matches!(works, Works::Holder) {
            fs::remove_file(home.root.join("cut/app.json")).unwrap();
        }
        let listed = match works {
            Works::Quest => Some("trees/app"),
            Works::QuestOfAll => Some("trees"),
            Works::Nobody | Works::Holder => None,
        };
        if let Some(listed) = listed {
            listing(
                &home.root.join("quests"),
                QUEST,
                &home.root.join(listed),
                false,
            );
            recorded(&home.root.join("sessions"), QUEST, 400, "test");
        }
        unused_for(&built, hours);
        built
    }

    /// Dates the build whose file is `built` as last built `hours` ago.
    fn unused_for(built: &Path, hours: f64) {
        let target = built.parent().and_then(Path::parent).unwrap();
        touch(target, crate::whole_seconds(tick().wall - hours * HOUR));
    }

    // The fault itself: on a nearly full disk a build three hours
    // unused went, though a session lived on the quest that lists its
    // tree, or held the tree by its broker's record. Now it stays for
    // either, goes past the day, and goes as before where nobody
    // works in its tree or the disk is critically full. A quest that
    // lists the whole folder walked for builds names no tree, and
    // would keep every build beneath it, so it keeps none.
    #[test]
    fn a_nearly_full_disk_leaves_a_live_sessions_build_up_to_a_day_unused() {
        for (works, hours, critically, stays) in [
            (Works::Nobody, 3.0, false, false),
            (Works::Quest, 3.0, false, true),
            (Works::Holder, 3.0, false, true),
            (Works::Quest, 25.0, false, false),
            (Works::Holder, 25.0, false, false),
            (Works::Quest, 3.0, true, false),
            (Works::QuestOfAll, 3.0, false, false),
        ] {
            let home = Home::new();
            let built = built(&home, works, hours);
            let mut guard = home.guard(full(&home, critically));
            guard.step(&tick(), &CALM).unwrap();
            assert_eq!(
                built.exists(),
                stays,
                "a build {hours} hours unused, {works:?} at work in its tree, on a disk \
                 critically full ({critically}), stayed or went wrongly"
            );
        }
    }

    // A tree a finished quest lists is spent, and its build went at
    // once, though a session lived on another quest that lists the
    // same tree: a build is its nearest listed tree's, and one a
    // session works in is no finished quest's to spend.
    #[test]
    fn a_finished_quests_listing_spends_no_build_in_a_tree_a_live_session_works_in() {
        for (lives, stays) in [(false, false), (true, true)] {
            let home = Home::new();
            let built = held_tree(&home, 400);
            fs::remove_file(home.root.join("cut/app.json")).unwrap();
            let (quests, tree) = (home.root.join("quests"), home.root.join("trees/app"));
            listing(&quests, "QEST-20200101-ISOVER", &tree, true);
            if lives {
                listing(&quests, QUEST, &tree, false);
                recorded(&home.root.join("sessions"), QUEST, 400, "test");
            }
            unused_for(&built, 0.5);
            let mut guard = home.guard(full(&home, false));
            guard.step(&tick(), &CALM).unwrap();
            assert_eq!(
                built.exists(),
                stays,
                "a build half an hour unused in a finished quest's tree, a session living \
                 on another quest that lists it ({lives}), stayed or went wrongly"
            );
        }
    }

    /// A config as `full`'s that takes the development shells' links
    /// under the trees a day unused, its roots in `gcroots`.
    fn rooted(home: &Home, gcroots: &Path) -> Config {
        let mut config = full(home, false);
        gcroots.clone_into(&mut config.nix.roots);
        config.nix.store = dir(&home.root.join("store"));
        config.sources.insert(
            "envs".to_owned(),
            Source::StoreRoots {
                roots: vec![home.root.join("trees")],
                pattern: r"^(?P<place>.*/\.dev)/shell-envs/[^/]+$".to_owned(),
                unused: Span::parse("1d").unwrap(),
            },
        );
        config
    }

    // A development shell's link, entered eight hours ago, is past the
    // six hours a nearly full disk waits: it goes where nobody works
    // in its tree, and the shell's environment with it at the next
    // collection, which the session then fetches again. It stays
    // where a session lives on the quest that lists the tree.
    #[test]
    fn a_nearly_full_disk_leaves_a_live_sessions_store_root() {
        for (works, stays) in [(Works::Nobody, false), (Works::Quest, true)] {
            let home = Home::new();
            built(&home, works, 1.0);
            let gcroots = dir(&home.root.join("gcroots"));
            dir(&gcroots.join("auto"));
            let env = dir(&home.root.join("store/abc-env"));
            let trees = home.root.join("trees");
            let link = tree_linking(&gcroots, &trees, "app", 8.0 * HOUR, env.to_str().unwrap());
            let mut guard = home.guard(rooted(&home, &gcroots));
            guard.step(&tick(), &CALM).unwrap();
            assert_eq!(
                link.symlink_metadata().is_ok(),
                stays,
                "a shell's link eight hours unused, {works:?} at work in its tree, stayed \
                 or went wrongly"
            );
        }
    }

    /// How many passes that reached for room `home`'s journal tells of.
    fn passes(home: &Home) -> usize {
        let journal = home.journal();
        let passes = journal.iter().filter(|line| line["event"] == "pass");
        passes.filter(|line| line["why"] == "reach").count()
    }

    /// Four passes of a nearly full disk beside a live session's
    /// build: two that leave it for the session, one after it was
    /// built again, which leaves it as any build so lately used, and
    /// one more that leaves it for the session.
    fn passes_beside_a_live_sessions_build() {
        let home = Home::new();
        let built = built(&home, Works::Quest, 3.0);
        let mut guard = home.guard(full(&home, false));
        for (step, hours) in [3.0, 3.0, 0.0, 3.0].into_iter().enumerate() {
            unused_for(&built, hours);
            let monotonic = 3600.0 + 4000.0 * disk_guard::units::float(step as u64);
            guard.step(&tick_at(monotonic), &CALM).unwrap();
            let journal = home.journal();
            assert_eq!(
                passes(&home),
                step + 1,
                "no pass at step {step}: {journal:?}"
            );
        }
        assert!(built.exists(), "a live session's build went");
    }

    // A nearly full disk passes every few minutes, and the same builds
    // left is one fact: the line is said as the count changes, so
    // once for two passes alike, and anew after a pass that left none
    // for a session.
    #[test]
    fn what_a_pass_left_for_sessions_is_said_once_until_it_changes() {
        if std::env::var_os(SAYING).is_some() {
            return passes_beside_a_live_sessions_build();
        }
        let case = "session_keeps::beside_a_guard::\
                    what_a_pass_left_for_sessions_is_said_once_until_it_changes";
        let said = crate::quests_unread::said_in(case, SAYING, "all");
        let lines: Vec<_> = said
            .lines()
            .filter(|line| line.contains("only because a session that lives works in"))
            .collect();
        assert_eq!(
            lines.len(),
            2,
            "said other than twice in four passes: {said}"
        );
        for line in lines {
            assert!(
                line.starts_with("disk-guard: at ")
                    && line.contains("a pass while nearly full left 1 build of ")
                    && line.contains(" and 0 store roots only because"),
                "the line counts other than the one build: {line}"
            );
        }
    }
}
