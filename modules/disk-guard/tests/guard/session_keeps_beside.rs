//! What a session that lives keeps, beside a guard: the cases of
//! `session_keeps` that run a guard's steps, which only Linux runs.

use crate::daemon::{CALM, Home, held_tree, tick, tick_at, touch};
use crate::discover::{dir, file};
use crate::parked::parking;
use crate::quests_unread::begun;
use crate::session_keeps::{HOUR, listing, recorded};
use crate::store_roots::tree_linking;
use disk_guard::config::{Config, Source};
use disk_guard::units::{Size, Span};
use std::fs;
use std::path::{Path, PathBuf};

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
    /// A process that runs, by a broker's record that names the
    /// folder walked for builds, and not the tree.
    HolderOfAll,
    /// A quest that lists it, with no session's record, while
    /// the folder of records is a file, which won't list.
    Unlisted,
    /// Nobody a guard can name: no quest lists it, while the
    /// folder of the brokers' records is a file, which won't list.
    Unheld,
    /// A quest that lists it, with no session's record, while the
    /// folder of the parked sessions' markers is a file, which
    /// won't list.
    Unparked,
    /// Both a session on a quest that lists it and a holder.
    Both,
}

/// A home whose one tree has a build last built `hours` ago, and
/// `works` in it: the build's one file.
fn built(home: &Home, works: Works, hours: f64) -> PathBuf {
    let built = held_tree(home, 400);
    let record = home.root.join("cut/app.json");
    match works {
        Works::Holder | Works::Both => (),
        Works::HolderOfAll => {
            let named = fs::read_to_string(&record).unwrap();
            file(&record, &named.replace("/trees/app\"", "/trees\""));
        }
        Works::Unheld => {
            fs::remove_dir_all(home.root.join("cut")).unwrap();
            file(&home.root.join("cut"), "not a folder");
        }
        _ => fs::remove_file(record).unwrap(),
    }
    let listed = match works {
        Works::Quest | Works::Unlisted | Works::Unparked | Works::Both => Some("trees/app"),
        Works::QuestOfAll => Some("trees"),
        Works::Nobody | Works::Holder | Works::HolderOfAll | Works::Unheld => None,
    };
    let sessions = home.root.join("sessions");
    if let Some(listed) = listed {
        listing(
            &home.root.join("quests"),
            QUEST,
            &home.root.join(listed),
            false,
        );
    }
    match works {
        Works::Unlisted => file(&sessions, "not a folder"),
        Works::Unparked => file(&home.root.join("parked"), "not a folder"),
        _ if listed.is_some() => recorded(&sessions, QUEST, 400, "test"),
        _ => (),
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
// would keep every build beneath it, so it keeps none; nor does
// a broker's record that names that folder. Records that won't
// list rule no quest out, so a quest that lists the tree keeps
// its build with no session's record at all. A broker's records
// that won't list may name any tree as held, so a build no quest
// lists stays as a live session's does, and goes past the day.
// Markers that won't list rule no session out as parked, so a guard
// started under that fault keeps the build of a tree a quest lists
// with no session's record, and lets it go past the day.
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
        (Works::HolderOfAll, 3.0, false, false),
        (Works::Unlisted, 3.0, false, true),
        (Works::Unheld, 3.0, false, true),
        (Works::Unheld, 25.0, false, false),
        (Works::Unparked, 3.0, false, true),
        (Works::Unparked, 25.0, false, false),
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
// session works in is no finished quest's to spend. Nor is one
// while that session's quest says nothing, its README cut short
// as it is written: it lists trees nobody can name, and a quest
// that says nothing with nobody living on it keeps none. Records
// that won't list rule no quest out of being lived on, one that
// says nothing among them.
#[test]
fn a_finished_quests_listing_spends_no_build_in_a_tree_a_live_session_works_in() {
    for (lives, reads, stays) in [
        ("no", true, false),
        ("yes", true, true),
        ("yes", false, true),
        ("no", false, false),
        ("unlisted", false, true),
    ] {
        let home = Home::new();
        let built = held_tree(&home, 400);
        fs::remove_file(home.root.join("cut/app.json")).unwrap();
        let (quests, tree) = (home.root.join("quests"), home.root.join("trees/app"));
        listing(&quests, "QEST-20200101-ISOVER", &tree, true);
        if lives == "yes" || !reads {
            listing(&quests, QUEST, &tree, false);
        }
        if !reads {
            let readme = quests.join(QUEST).join("README.md");
            file(&readme, "---\nstatus: active\ntrees:\n");
        }
        match lives {
            "yes" => recorded(&home.root.join("sessions"), QUEST, 400, "test"),
            "unlisted" => file(&home.root.join("sessions"), "not a folder"),
            _ => (),
        }
        unused_for(&built, 0.5);
        let mut guard = home.guard(full(&home, false));
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            stays,
            "a build half an hour unused in a finished quest's tree, a session living \
             ({lives}) on another quest that lists it, whose README reads ({reads}), \
             stayed or went wrongly"
        );
    }
}

// A finished quest's tree a live session keeps the builds of was
// counted among the spent all the same: it had a pass that took
// nothing, and none when that session ended, so its build waited
// for upkeep, six hours off on a healthy disk. Left out until the
// session ends, that end is the tree's, with a pass of its own.
#[test]
fn a_finished_quests_tree_has_its_pass_once_the_session_that_kept_it_ends() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_file(home.root.join("cut/app.json")).unwrap();
    let (quests, tree) = (home.root.join("quests"), home.root.join("trees/app"));
    listing(&quests, "QEST-20200101-ISOVER", &tree, true);
    listing(&quests, QUEST, &tree, false);
    recorded(&home.root.join("sessions"), QUEST, 400, "test");
    let mut guard = home.guard(parking(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert!(built.exists(), "taken while a session lives in its tree");
    let before = begun(&home, Some("ended"));
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(
        begun(&home, Some("ended")),
        before + 1,
        "the passes begun for a tree's end, as its session ended"
    );
    assert!(!built.exists(), "kept, the session that kept it gone");
}

// A tree keeps its build as it resolves, which is how the build's
// checkout is named: on a home reached through a link, whose
// config, READMEs and records all spell the link, a quest's README
// or a broker's record named no tree a build lay in, and the build
// went as one nobody works in. A held tree is no finished quest's
// to spend either: held as its record spelled it, a finished
// quest's listing of the same tree spent what its holder ran in.
#[test]
fn a_tree_spelled_through_a_link_keeps_its_build_for_a_session_or_a_holder() {
    for works in [Works::Quest, Works::Holder] {
        let home = Home::new();
        let built = built(&home, works, 3.0);
        let linked = home.root.join("linked");
        std::os::unix::fs::symlink(home.root.join("trees"), &linked).unwrap();
        let (quests, spelled) = (home.root.join("quests"), linked.join("app"));
        if matches!(works, Works::Quest) {
            listing(&quests, QUEST, &spelled, false);
        } else {
            let record = home.root.join("cut/app.json");
            let named = fs::read_to_string(&record).unwrap();
            file(&record, &named.replace("/trees/app\"", "/linked/app\""));
            listing(&quests, "QEST-20200101-ISOVER", &spelled, true);
        }
        let mut config = full(&home, false);
        for source in config.sources.values_mut() {
            if let Source::Cargo { roots, .. } = source {
                *roots = vec![linked.clone()];
            }
        }
        let mut guard = home.guard(config);
        guard.step(&tick(), &CALM).unwrap();
        assert!(
            built.exists(),
            "a build three hours unused went on a nearly full disk, {works:?} at work in \
             its tree, which is spelled through a link"
        );
    }
}

/// A source of `config`'s kind, as the text `source` says it.
fn source(name: &str, source: &str) -> (String, Source) {
    let mut parsed = crate::survey::config(&format!(r#""{name}": {{ {source} }}"#));
    (name.to_owned(), parsed.sources.remove(name).unwrap())
}

/// A build kept away from the tree `held_tree` makes, in a folder
/// walked for builds by a source of its own, as cargo's builds
/// have where a machine gives them one: its dep-info names the
/// tree's source, so the tree is its checkout. Last built `hours`
/// ago: the build's one file, and the config that walks it.
fn built_outside(home: &Home, hours: f64) -> (PathBuf, Config) {
    let source_file = home.root.join("trees/app/src/lib.rs");
    file(&source_file, "");
    let target = home.root.join("builds/app");
    file(&target.join("CACHEDIR.TAG"), crate::discover::CARGO_TAG);
    let deps = target.join("debug/deps");
    file(
        &deps.join("app-0123456789abcdef.d"),
        &format!("{}: {}\n", deps.display(), source_file.display()),
    );
    let built = target.join("debug/app");
    file(&built, &"x".repeat(8192));
    // What cargo writes its builds into dates the build.
    touch(&deps, crate::whole_seconds(tick().wall - hours * HOUR));
    let mut config = full(home, false);
    let roots = format!(
        r#""kind": "cargo", "roots": ["{}"]"#,
        target.parent().unwrap().display()
    );
    config.sources.extend([source("builds", &roots)]);
    (built, config)
}

// Where cargo's builds have a folder of their own, every build a
// session makes lies outside its tree, and is its tree's by the
// sources it was built from. So it waits as one inside does.
#[test]
fn a_build_kept_outside_its_tree_waits_as_its_checkouts_does() {
    for (works, stays) in [
        (Works::Nobody, false),
        (Works::Quest, true),
        (Works::Holder, true),
    ] {
        let home = Home::new();
        built(&home, works, 3.0);
        let (outside, config) = built_outside(&home, 3.0);
        let mut guard = home.guard(config);
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            outside.exists(),
            stays,
            "a build three hours unused, kept outside the tree {works:?} works in, \
             stayed or went wrongly"
        );
    }
}

// A broker's record is of no one source, so a tree it holds is
// kept the longest any source says; and a tree a quest lists
// too is kept the longest of the two. A source that keeps six
// hours beside one that keeps a day leaves a build eight hours
// unused, where the six hours' source alone lets it go.
#[test]
fn a_tree_held_and_listed_is_kept_the_longest_any_source_says() {
    for (another, stays) in [(false, false), (true, true)] {
        let home = Home::new();
        let built = built(&home, Works::Both, 8.0);
        let mut config = full(&home, false);
        match config.sources.get_mut("workspaces") {
            Some(Source::Workspaces { session_keeps, .. }) => {
                *session_keeps = Span::parse("6h").unwrap();
            }
            other => panic!("no workspaces source: {other:?}"),
        }
        if another {
            let elsewhere = format!(
                r#""kind": "workspaces", "path": "{0}/more", "quests": "{0}/more-quests""#,
                home.root.display()
            );
            config.sources.extend([source("more", &elsewhere)]);
        }
        let mut guard = home.guard(config);
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            built.exists(),
            stays,
            "a build eight hours unused in a tree held and listed, another source \
             keeping a day ({another}), stayed or went wrongly"
        );
    }
}

/// A config as `full`'s that takes the development shells' links
/// under `envs` a day unused, its roots in `gcroots`: a folder
/// searched for links and walked for no build.
fn rooted(home: &Home, gcroots: &Path, envs: &Path) -> Config {
    let mut config = full(home, false);
    gcroots.clone_into(&mut config.nix.roots);
    config.nix.store = dir(&home.root.join("store"));
    config.sources.insert(
        "envs".to_owned(),
        Source::StoreRoots {
            roots: vec![envs.to_owned()],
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
// where a session lives on the quest that lists the tree, though
// the tree lies in a folder searched for links alone, which no
// source walks for builds.
#[test]
fn a_nearly_full_disk_leaves_a_live_sessions_store_root() {
    for (lived, stays) in [(false, false), (true, true)] {
        let home = Home::new();
        built(&home, Works::Nobody, 1.0);
        let gcroots = dir(&home.root.join("gcroots"));
        dir(&gcroots.join("auto"));
        let env = dir(&home.root.join("store/abc-env"));
        let envs = dir(&home.root.join("envs"));
        let link = tree_linking(&gcroots, &envs, "tool", 8.0 * HOUR, env.to_str().unwrap());
        if lived {
            listing(&home.root.join("quests"), QUEST, &envs.join("tool"), false);
            recorded(&home.root.join("sessions"), QUEST, 400, "test");
        }
        let mut guard = home.guard(rooted(&home, &gcroots, &envs));
        guard.step(&tick(), &CALM).unwrap();
        assert_eq!(
            link.symlink_metadata().is_ok(),
            stays,
            "a shell's link eight hours unused, a session living on the quest that \
             lists its tree ({lived}), stayed or went wrongly"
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
/// one more that leaves it for the session. Answers their home.
fn passes_beside_a_live_sessions_build() -> Home {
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
    home
}

// The log's line is said as the count changes, so the second pass that
// left the build says nothing there: each pass's row in the journal
// carries the count, with the build's bytes, and the one that left
// none for a session says none.
#[test]
fn each_pass_s_row_says_what_it_left_only_for_sessions() {
    let home = passes_beside_a_live_sessions_build();
    let journal = home.journal();
    let passes = journal.iter().filter(|line| line["event"] == "pass");
    let left: Vec<_> = passes
        .filter(|line| line["why"] == "reach")
        .map(|line| &line["left_for_sessions"])
        .collect();
    let counts: Vec<_> = left
        .iter()
        .map(|left| (left["builds"].as_u64(), left["roots"].as_u64()))
        .collect();
    let (one, none) = ((Some(1), Some(0)), (Some(0), Some(0)));
    assert_eq!(
        counts,
        [one, one, none, one],
        "four passes' rows said other than the build left, left, used again and left: {left:?}"
    );
    let bytes: Vec<_> = left.iter().map(|left| left["bytes"].as_u64()).collect();
    assert!(
        bytes[0] > Some(0) && bytes[0] == bytes[1] && bytes[2] == Some(0),
        "the rows said other than the build's bytes while it was left, and none after: {left:?}"
    );
}

// A nearly full disk passes every few minutes, and the same builds
// left is one fact: the line is said as the count changes, so
// once for two passes alike. The pass that then leaves none for a
// session says so, once, and the next that leaves one says it anew.
#[test]
fn what_a_pass_left_for_sessions_is_said_once_until_it_changes() {
    if std::env::var_os(SAYING).is_some() {
        drop(passes_beside_a_live_sessions_build());
        return;
    }
    let case = "session_keeps_beside::\
                what_a_pass_left_for_sessions_is_said_once_until_it_changes";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let lines: Vec<_> = said
        .lines()
        .filter(|line| line.contains("only because a session that lives works in"))
        .collect();
    let [left, none, anew] = lines.as_slice() else {
        panic!("said other than three times in four passes: {said}");
    };
    for line in [left, anew] {
        assert!(
            line.starts_with("disk-guard: at ")
                && line.contains("a pass while nearly full left 1 build of ")
                && line.contains(" and 0 store roots only because"),
            "the line counts other than the one build: {line}"
        );
    }
    assert!(
        none.contains("a pass while nearly full no longer left a build or a store root"),
        "the pass that left none for a session said other than that: {none}"
    );
}

/// Three passes of a nearly full disk beside a build a quest
/// lists: two while the folder of sessions' records is a file,
/// and one once it is a folder again.
fn passes_beside_records_that_wont_list() {
    let home = Home::new();
    built(&home, Works::Unlisted, 3.0);
    let mut guard = home.guard(full(&home, false));
    for step in 0..3_u64 {
        if step == 2 {
            let sessions = home.root.join("sessions");
            fs::remove_file(&sessions).unwrap();
            dir(&sessions);
        }
        let monotonic = 3600.0 + 4000.0 * disk_guard::units::float(step);
        guard.step(&tick_at(monotonic), &CALM).unwrap();
    }
}

// Records that won't list keep every going quest's builds as a
// live session's, which the line of what a pass left for sessions
// would lay on sessions nobody can name. So the guard says why
// they won't, asking for a hand, once while it stands, and once
// more when they list again.
#[test]
fn records_that_wont_list_are_said_once_and_once_more_as_they_list() {
    if std::env::var_os(SAYING).is_some() {
        return passes_beside_records_that_wont_list();
    }
    let case = "session_keeps_beside::\
                records_that_wont_list_are_said_once_and_once_more_as_they_list";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let of_records: Vec<_> = said
        .lines()
        .filter(|line| line.contains("what says which sessions go on"))
        .collect();
    let [wont, again] = of_records.as_slice() else {
        panic!("said other than twice of the records in three passes: {said}");
    };
    let asks_a_hand = format!(
        "{}disk-guard: what says which sessions go on won't read (",
        disk_guard::WARNING_LEVEL
    );
    assert!(
        wont.starts_with(&asks_a_hand) && wont.contains("/sessions"),
        "the line asks no hand or names no folder: {wont}"
    );
    assert!(
        again.starts_with("disk-guard: what says which sessions go on reads again"),
        "the line as they list again: {again}"
    );
}
