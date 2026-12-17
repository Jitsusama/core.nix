//! What a daemon does beside a quest whose README won't read: it keeps
//! a build whose holder ended, since the quest may list its tree, its
//! look dates the quest and says one line as one stops reading, and
//! its log says one more when every one reads again. Linux only, as
//! the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at, touch};
use disk_guard::band::Band;
use disk_guard::daemon::Guard;
use std::fs;
use std::path::PathBuf;

/// Set where a case runs again as a process of its own, to how far it
/// goes there: a guard says its log's lines on its process's standard
/// error, which only another process can read.
const SAYING: &str = "DISK_GUARD_TEST_QUESTS_SAID";

/// A README that reads whole, and one cut short as it was written.
const WHOLE: &str = "---\nstatus: active\n---\n";
const CUT_SHORT: &str = "---\nstatus: active\n";

/// How many surveys `home`'s guard has begun for `why`, or for
/// anything where `why` is none.
pub(crate) fn begun(home: &Home, why: Option<&str>) -> usize {
    let journal = home.journal();
    let begun = journal.iter().filter(|line| line["event"] == "start");
    begun
        .filter(|line| why.is_none_or(|why| line["why"] == why))
        .count()
}

/// A user's config with no band to pass for, walking `{0}/trees` for
/// cargo's builds beside these `sources`, `{0}` the home's root.
pub(crate) fn sourced(home: &Home, sources: &str) -> disk_guard::config::Config {
    let config = format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
             "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                        "target": "0%" }},
             "nix": {{ "bin": "{{0}}/no-nix/nix", "store": "{{0}}/no-nix/store" }},
             "sources": {{ {sources} }} }}"#
    )
    .replace("{0}", &home.root.display().to_string());
    disk_guard::config::Config::parse(&config).unwrap()
}

/// What an asked clear of nothing surveys, so a step has a survey.
pub(crate) fn ask_a_survey(home: &Home) {
    let empty = home.root.join("nothing-here");
    fs::create_dir_all(&empty).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &empty, 3600.0).unwrap();
}

/// A guard's steps beside a quest whose README is cut short after the
/// first: a look alone, where the case ends if only its `look` is
/// wanted, then the tree's holder ends and two steps survey, and at
/// the last the README reads again. Its README was last written two
/// hours before, and is written again, still cut short, between the
/// surveys.
fn steps_beside_a_quest_cut_short(look: bool) {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let quest = home.root.join("quests/DEF456");
    let readme = quest.join("README.md");
    fs::create_dir_all(&quest).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    let first = begun(&home, None);
    fs::write(&readme, CUT_SHORT).unwrap();
    let before = tick().wall - 7200.0;
    touch(&readme, disk_guard::units::whole(before).cast_signed());
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(begun(&home, None), first, "the look surveyed");
    if look {
        return;
    }
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    ask_a_survey(&home);
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    let dated = |home: &Home| home.memory()["quests_unread"][quest.to_str().unwrap()].as_f64();
    assert_eq!(dated(&home), Some(before.floor()), "by its last write");
    fs::write(&readme, CUT_SHORT).unwrap();
    ask_a_survey(&home);
    guard.step(&tick_at(3783.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("clear")), 2, "each step surveyed");
    assert!(built.exists(), "kept while a quest's README is cut short");
    assert_eq!(dated(&home), Some(before.floor()), "written again");
    fs::write(&readme, WHOLE).unwrap();
    ask_a_survey(&home);
    guard.step(&tick_at(3844.0), &CALM).unwrap();
    assert!(!built.exists(), "gone once every quest reads");
    let dated = home.memory()["quests_unread"].clone();
    assert!(dated.is_null(), "dated still, once it reads: {dated}");
}

/// What a guard's process says on its standard error as the case
/// named `case`, of this file, runs again there, going as far as
/// `far` says.
fn said_by(case: &str, far: &str) -> String {
    said_in(&format!("quests_unread::{case}"), SAYING, far)
}

pub(crate) use crate::said_in;

/// The lines among `said` that say a quest won't read, each checked
/// to ask for a hand and to name the quest.
fn wont_read(said: &str) -> usize {
    let asks_a_hand = format!("{}disk-guard: ", disk_guard::WARNING_LEVEL);
    let wont = said
        .lines()
        .filter(|line| line.contains("so no tree's builds are cleared"));
    wont.inspect(|line| {
        assert!(line.starts_with(&asks_a_hand), "{line}");
        assert!(line.contains("quests/DEF456/README.md"), "{line}");
    })
    .count()
}

// The guard's own pass clears by the same reading as the plan's: a
// tree nobody holds may be one the quest that won't read lists. The
// quest is dated by its last write as the look first found it, which
// a later write leaves, so the account's day isn't begun anew by it.
#[test]
fn a_build_whose_holder_ended_stays_until_every_quest_reads() {
    steps_beside_a_quest_cut_short(false);
}

// The look is where the stop begins: on a healthy disk the next survey
// may be hours off, and the line that asks for a hand would wait for it.
#[test]
fn a_daemons_look_says_that_a_quest_wont_read_before_any_survey() {
    if std::env::var_os(SAYING).is_some() {
        return steps_beside_a_quest_cut_short(true);
    }
    let said = said_by(
        "a_daemons_look_says_that_a_quest_wont_read_before_any_survey",
        "look",
    );
    assert_eq!(wont_read(&said), 1, "the look didn't say so once: {said}");
}

#[test]
fn a_daemon_says_once_that_a_quest_wont_read_and_once_that_all_read_again() {
    if std::env::var_os(SAYING).is_some() {
        return steps_beside_a_quest_cut_short(false);
    }
    let said = said_by(
        "a_daemon_says_once_that_a_quest_wont_read_and_once_that_all_read_again",
        "all",
    );
    assert_eq!(wont_read(&said), 1, "said other than once: {said}");
    let again = said
        .lines()
        .filter(|line| line.starts_with("disk-guard: every hypha's README reads again"))
        .count();
    assert_eq!(again, 1, "said other than once that all read again: {said}");
}

// A survey reads every quest too, and one between two looks may be
// the first to find a quest unread: it clears nothing for it from
// then, so it says why without waiting for the look.
#[test]
fn a_survey_between_two_looks_says_that_a_quest_wont_read() {
    if std::env::var_os(SAYING).is_none() {
        let said = said_by(
            "a_survey_between_two_looks_says_that_a_quest_wont_read",
            "survey",
        );
        return assert_eq!(wont_read(&said), 1, "the survey didn't say so: {said}");
    }
    let home = Home::new();
    held_tree(&home, 400);
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::write(&readme, CUT_SHORT).unwrap();
    ask_a_survey(&home);
    // Ten seconds on no look is due, so only the survey reads it.
    guard.step(&tick_at(3610.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("clear")), 1, "the step surveyed");
    let dated = home.memory()["quests_unread"].clone();
    assert!(dated.is_null(), "a look ran, and dated it: {dated}");
}

// A plan's guard and an explain's survey as a daemon's does, and would
// say the line each run, a level mark and all, to a terminal.
#[test]
fn a_plans_guard_says_nothing_of_a_quest_that_wont_read() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let built = held_tree(&home, 400);
        let readme = home.root.join("quests/DEF456/README.md");
        fs::create_dir_all(readme.parent().unwrap()).unwrap();
        fs::write(&readme, CUT_SHORT).unwrap();
        let mut guard = home.guard(owned_trees(&home));
        let previewed = guard.preview(&tick(), Some(Band::Filling), None, true);
        previewed.unwrap();
        guard.explain(&tick(), &built).unwrap();
        return;
    }
    let said = said_by(
        "a_plans_guard_says_nothing_of_a_quest_that_wont_read",
        "plan",
    );
    assert!(!said.contains("so no tree's builds"), "{said}");
}

// A README restored or synced from a clock that runs fast is dated
// ahead of this one's, and kept so would never be a day old.
#[test]
fn a_quest_written_ahead_of_the_clock_is_unread_from_the_look_that_found_it() {
    let home = Home::new();
    held_tree(&home, 400);
    let quest = home.root.join("quests/DEF456");
    fs::create_dir_all(&quest).unwrap();
    fs::write(quest.join("README.md"), CUT_SHORT).unwrap();
    let at = tick();
    let ahead = disk_guard::units::whole(at.wall + 86_400.0).cast_signed();
    touch(&quest.join("README.md"), ahead);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&at, &CALM).unwrap();
    let dated = home.memory()["quests_unread"][quest.to_str().unwrap()].as_f64();
    assert_eq!(dated, Some(at.wall), "dated other than by the look");
}

// A user's guard is started again at each switch. Dated anew by the
// guard that started, a README written daily while still cut short
// would never be a day unread, which is when the account says it.
#[test]
fn a_quest_dated_by_a_guard_keeps_its_date_under_the_guard_started_after() {
    let home = Home::new();
    held_tree(&home, 400);
    let quest = home.root.join("quests/DEF456");
    let readme = quest.join("README.md");
    fs::create_dir_all(&quest).unwrap();
    fs::write(&readme, CUT_SHORT).unwrap();
    let before = tick().wall - 7200.0;
    touch(&readme, disk_guard::units::whole(before).cast_signed());
    let dated = |home: &Home| home.memory()["quests_unread"][quest.to_str().unwrap()].as_f64();
    {
        let mut guard = home.guard(owned_trees(&home));
        ask_a_survey(&home);
        guard.step(&tick(), &CALM).unwrap();
    }
    assert_eq!(dated(&home), Some(before.floor()), "by its last write");
    fs::write(&readme, CUT_SHORT).unwrap();
    let mut again = home.guard(owned_trees(&home));
    ask_a_survey(&home);
    again.step(&tick_at(61.0), &CALM).unwrap();
    assert_eq!(dated(&home), Some(before.floor()), "dated anew");
}

// A README is text a session wrote, and a build is a spent tree's by
// lying under it. An entry left empty, the root, or a folder walked
// for builds or one above it would make every build beneath it the
// quest's, idle or over, where a tree inside a folder walked gives
// its own.
#[test]
fn a_quest_idle_or_over_listing_a_folder_walked_for_builds_or_one_above_spends_no_build() {
    for status in ["active", "concluded"] {
        listing_spends_its_own_tree_alone(status);
    }
}

/// A quest of `status` no session is at lists every folder that is
/// no tree of its own, then its tree.
fn listing_spends_its_own_tree_alone(status: &str) {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    fs::remove_file(home.root.join("cut/app.json")).unwrap();
    fs::create_dir_all(home.root.join("sessions")).unwrap();
    let readme = home.root.join("quests/QEST-20200101-LISTED/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    let listing = |trees: &[String]| {
        let trees = trees.iter().map(|tree| format!("  - path: {tree}\n"));
        let trees: String = trees.collect();
        format!("---\nstatus: {status}\ntrees:\n{trees}---\n")
    };
    let walked = home.root.join("trees").display().to_string();
    let above = [
        String::new(),
        "/".to_owned(),
        home.root.display().to_string(),
        walked.clone(),
        format!("{walked}/app/.."),
    ];
    fs::write(&readme, listing(&above)).unwrap();
    {
        let mut guard = home.guard(crate::parked::parking(&home));
        guard.step(&tick(), &CALM).unwrap();
    }
    assert!(
        built.exists(),
        "a build went as that of a tree its {status} quest never cut: {above:?}"
    );
    fs::write(&readme, listing(&[format!("{walked}/app")])).unwrap();
    let mut guard = home.guard(crate::parked::parking(&home));
    guard.step(&tick_at(7300.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a {status} quest's own tree kept its build"
    );
}

// The folders walked for builds are those of every source that walks
// any, each as it resolves, which is how a build found beneath one is
// named. Held to cargo's roots as they are spelled, a tree under a
// root spelled through a link, or under one walked for installs
// alone, was no tree to clear by, and its quest's end spent nothing.
#[test]
fn a_tree_is_spent_under_a_root_spelled_through_a_link_and_one_walked_for_installs() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    fs::remove_file(home.root.join("cut/app.json")).unwrap();
    std::os::unix::fs::symlink(home.root.join("trees"), home.root.join("linked")).unwrap();
    let web = home.root.join("webs/web");
    let installed = web.join("node_modules/left-pad");
    fs::create_dir_all(&installed).unwrap();
    fs::create_dir_all(web.join(".git")).unwrap();
    fs::write(web.join("package.json"), "{}").unwrap();
    fs::write(web.join("pnpm-lock.yaml"), "").unwrap();
    fs::write(installed.join("index.js"), "x".repeat(8192)).unwrap();
    let readme = home.root.join("quests/QEST-20200101-LISTED/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    let listed =
        "---\nstatus: concluded\ntrees:\n  - path: {0}/trees/app\n  - path: {0}/webs/web\n---\n";
    fs::write(&readme, listed.replace("{0}", home.root.to_str().unwrap())).unwrap();
    let sources = r#""src": { "kind": "cargo", "roots": ["{0}/linked"] },
        "installs": { "kind": "installs", "roots": ["{0}/webs"] },
        "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                        "quests": "{0}/quests" }"#;
    let mut guard = home.guard(sourced(&home, sources));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a build under a root spelled through a link stayed"
    );
    assert!(
        !installed.exists(),
        "an install under a root walked for installs stayed"
    );
}

// The guard's own ask of git, through a step: a tree whose quest ended
// is spent, so its installs go at once, and a test's fixture git
// tracks under an install's name went with them.
#[test]
fn a_fixture_git_tracks_stays_when_its_trees_quest_ends() {
    let home = Home::new();
    let web = home.root.join("webs/web");
    let fixture = web.join("test/fixtures/rails");
    let tracked = fixture.join("node_modules/test_module.js");
    let installed = web.join("node_modules/left-pad/index.js");
    for file in [&tracked, &installed] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "x".repeat(8192)).unwrap();
    }
    for beside in [&web, &fixture] {
        fs::write(beside.join("package.json"), "{}").unwrap();
        fs::write(beside.join("pnpm-lock.yaml"), "").unwrap();
    }
    crate::finished::repository(&web);
    crate::finished::git(&web, &["add", "-f", "test"]);
    crate::finished::git(&web, &["commit", "-q", "-m", "a fixture"]);
    let readme = home.root.join("quests/QEST-20200101-LISTED/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::create_dir_all(home.root.join("workspaces")).unwrap();
    let listed = "---\nstatus: concluded\ntrees:\n  - path: {0}/webs/web\n---\n";
    fs::write(&readme, listed.replace("{0}", home.root.to_str().unwrap())).unwrap();
    let sources = r#""installs": { "kind": "installs", "roots": ["{0}/webs"] },
        "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                        "quests": "{0}/quests" }"#;
    let mut guard = home.guard(sourced(&home, sources));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        (tracked.exists(), installed.exists()) == (true, false),
        "of a fixture git tracks and an install it tracks nothing in, the fixture alone \
         stays: fixture {}, install {}",
        tracked.exists(),
        installed.exists()
    );
}

// A quest that says nothing may list a tree another source's records
// name: gated source by source, the one whose quests all read went on
// calling the tree nobody's.
#[test]
fn a_quest_unread_in_another_sources_folder_keeps_the_build_too() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let readme = home.root.join("elsewhere/quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::create_dir_all(home.root.join("elsewhere/workspaces")).unwrap();
    fs::write(&readme, CUT_SHORT).unwrap();
    let sources = r#""src": { "kind": "cargo", "roots": ["{0}/trees"] },
        "workspaces": { "kind": "workspaces", "path": "{0}/workspaces",
                        "quests": "{0}/quests", "trees": "{0}/cut" },
        "elsewhere": { "kind": "workspaces", "path": "{0}/elsewhere/workspaces",
                       "quests": "{0}/elsewhere/quests" }"#;
    let mut guard = home.guard(sourced(&home, sources));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(built.exists(), "taken beside another source's quest unread");
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert!(!built.exists(), "kept once every quest reads");
}

// While a quest says nothing no tree is spent, so once every quest read
// again each tree that had ended long before read as ended anew, and
// was walked again: for a README read part way through its writing.
// A guard out of open files reads no broker's record at that look
// either, and records unread say of no tree that it was taken up.
#[test]
fn a_tree_spent_before_a_quest_went_unread_is_not_walked_again_once_all_read() {
    for records_too in [false, true] {
        let home = Home::new();
        held_tree(&home, 400);
        let readme = home.root.join("quests/DEF456/README.md");
        let (records, away) = (home.root.join("cut"), home.root.join("cut-away"));
        fs::create_dir_all(readme.parent().unwrap()).unwrap();
        fs::write(&readme, WHOLE).unwrap();
        let mut guard = home.guard(owned_trees(&home));
        guard.step(&tick(), &CALM).unwrap();
        fs::remove_dir_all(home.root.join("proc/400")).unwrap();
        guard.step(&tick_at(3661.0), &CALM).unwrap();
        assert_eq!(begun(&home, Some("ended")), 1, "as its holder ended");
        fs::write(&readme, CUT_SHORT).unwrap();
        if records_too {
            fs::rename(&records, &away).unwrap();
            fs::write(&records, "not a folder").unwrap();
        }
        guard.step(&tick_at(3722.0), &CALM).unwrap();
        fs::write(&readme, WHOLE).unwrap();
        if records_too {
            fs::remove_file(&records).unwrap();
            fs::rename(&away, &records).unwrap();
        }
        guard.step(&tick_at(3783.0), &CALM).unwrap();
        assert_eq!(
            begun(&home, Some("ended")),
            1,
            "once all read again, the brokers' records unread with the quest ({records_too})"
        );
    }
}

// What was found spent in another boot says nothing of this one: a
// tree spent then may be held again now, and kept as found it would
// end during the stop unseen, never walked as ended.
#[test]
fn a_tree_spent_in_another_boot_and_ended_while_a_quest_is_unread_is_walked() {
    let home = Home::new();
    held_tree(&home, 400);
    let holder = home.root.join("proc/400");
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(&holder).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "as its holder ended");
    // Another boot, an hour on by the wall so that it has settled:
    // the tree is built in and held again, and a quest says nothing.
    let next = |monotonic: f64| disk_guard::clock::Tick {
        boot: "another".to_owned(),
        wall: tick().wall + monotonic,
        ..tick_at(monotonic)
    };
    let built = held_tree(&home, 400);
    fs::write(&readme, CUT_SHORT).unwrap();
    guard.step(&next(3722.0), &CALM).unwrap();
    fs::remove_dir_all(&holder).unwrap();
    guard.step(&next(3783.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "with a quest unread");
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&next(3844.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 2, "once all read again");
    assert!(
        !built.exists(),
        "kept, its holder gone and every quest read"
    );
}

// A stop can last days, and a tree found spent before it may be taken
// up again meanwhile: carried as spent while it was held, its holder's
// end during the stop was never new, and nothing walked it as ended.
#[test]
fn a_tree_held_again_and_ended_while_a_quest_is_unread_is_walked_once_all_read() {
    let home = Home::new();
    held_tree(&home, 400);
    let guard = home.guard(owned_trees(&home));
    ends_again_around_a_stop(&home, guard, &|| held_tree(&home, 400));
}

/// Steps `guard` through the end of the tree's holder, process 400,
/// a quest going unread, the tree taken up `again` and left, and
/// every quest reading: it is walked as ended the once before the
/// stop, at no step of it, and once more as all read again.
fn ends_again_around_a_stop(home: &Home, mut guard: Guard, again: &dyn Fn() -> PathBuf) {
    let holder = home.root.join("proc/400");
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(&holder).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(begun(home, Some("ended")), 1, "as its holder ended");
    fs::write(&readme, CUT_SHORT).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    let built = again();
    guard.step(&tick_at(3783.0), &CALM).unwrap();
    fs::remove_dir_all(&holder).unwrap();
    guard.step(&tick_at(3844.0), &CALM).unwrap();
    assert_eq!(begun(home, Some("ended")), 1, "with a quest unread");
    assert!(built.exists(), "taken with a quest unread");
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick_at(3905.0), &CALM).unwrap();
    assert_eq!(begun(home, Some("ended")), 2, "once all read again");
    assert!(
        !built.exists(),
        "kept, its holder gone and every quest read"
    );
}

/// Writes the README of quest `id` in `home`: its `status`, and the
/// tree `held_tree` builds as the one it lists.
fn lists_the_tree(home: &Home, id: &str, status: &str) {
    let readme = home.root.join("quests").join(id).join("README.md");
    let tree = home.root.join("trees/app");
    let said = format!(
        "---\nstatus: {status}\ntrees:\n  - path: {}\n---\n",
        tree.display()
    );
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, said).unwrap();
}

// A tree an idle quest lists has no record, so no holder to read: a
// session that took its quest up and ended within the stop left it
// carried as spent throughout, its end was never new, and nothing
// walked it as ended once every quest read.
#[test]
fn a_quests_tree_lived_in_again_and_left_while_a_quest_is_unread_is_walked_once_all_read() {
    let home = Home::new();
    // Held by a session's process and by no record of a broker's.
    let unrecorded = || {
        let built = held_tree(&home, 400);
        fs::remove_file(home.root.join("cut/app.json")).unwrap();
        built
    };
    unrecorded();
    lists_the_tree(&home, "ABC123", "active");
    let on_it = r#"{"quest":"ABC123","process":{"pid":400,"bootToken":"test","startTicks":9000}}"#;
    fs::create_dir_all(home.root.join("sessions")).unwrap();
    fs::write(home.root.join("sessions/a.json"), on_it).unwrap();
    let guard = home.guard(crate::parked::parking(&home));
    ends_again_around_a_stop(&home, guard, &unrecorded);
}

// A finished quest's tree is spent whoever else is unread, and a
// survey offers its builds: held back with the trees nobody holds
// while a quest said nothing, its pass waited for every quest to
// read, or for upkeep, six hours on a healthy disk.
#[test]
fn a_quest_concluded_beside_one_unread_has_its_trees_pass_without_waiting() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_file(home.root.join("cut/app.json")).unwrap();
    lists_the_tree(&home, "ABC123", "active");
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, CUT_SHORT).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 0, "with its quest going");
    lists_the_tree(&home, "ABC123", "concluded");
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "as its quest concluded");
    assert!(!built.exists(), "kept beside a quest that says nothing");
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "owed a pass once more");
}

// A tree's pass waits for a moment the machine can spare, and a quest
// may stop reading before one comes: run then, the pass found nothing
// of the tree's to offer and the tree was owed no pass after it.
#[test]
fn a_pass_owed_a_tree_as_a_quest_goes_unread_waits_until_all_read() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let saving = disk_guard::daemon::Senses {
        saver: true,
        ..CALM
    };
    guard.step(&tick_at(3661.0), &saving).unwrap();
    assert_eq!(begun(&home, Some("ended")), 0, "with nothing to spare");
    fs::write(&readme, CUT_SHORT).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 0, "with a quest unread");
    assert!(built.exists(), "taken with a quest unread");
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick_at(3783.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "once all read again");
    assert!(
        !built.exists(),
        "kept, its holder gone and every quest read"
    );
}

// The pass's own survey may be the first to find a quest unread, no
// look being due between the two: it offers nothing of the tree then,
// and a tree dropped from the note for it was owed no pass once every
// quest read.
#[test]
fn a_pass_whose_own_survey_first_finds_a_quest_unread_is_owed_again_once_all_read() {
    let home = Home::new();
    let built = held_tree(&home, 400);
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let saving = disk_guard::daemon::Senses {
        saver: true,
        ..CALM
    };
    guard.step(&tick_at(3661.0), &saving).unwrap();
    assert_eq!(begun(&home, Some("ended")), 0, "with nothing to spare");
    fs::write(&readme, CUT_SHORT).unwrap();
    // Ten seconds on no look is due, so only the pass's survey reads it.
    guard.step(&tick_at(3671.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "no look having found it");
    assert!(built.exists(), "taken with a quest unread");
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick_at(3732.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 2, "once all read again");
    assert!(
        !built.exists(),
        "kept, its holder gone and every quest read"
    );
}
