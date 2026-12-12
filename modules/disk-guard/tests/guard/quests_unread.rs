//! What a daemon does beside a quest whose README won't read: it keeps
//! a build whose holder ended, since the quest may list its tree, its
//! look dates the quest and says one line as one stops reading, and
//! its log says one more when every one reads again. Linux only, as
//! the daemon's cases are.

use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at, touch};
use disk_guard::band::Band;
use std::fs;
use std::process::{Command, Stdio};

/// Set where a case runs again as a process of its own, to how far it
/// goes there: a guard says its log's lines on its process's standard
/// error, which only another process can read.
const SAYING: &str = "DISK_GUARD_TEST_QUESTS_SAID";

/// A README that reads whole, and one cut short as it was written.
const WHOLE: &str = "---\nstatus: active\n---\n";
const CUT_SHORT: &str = "---\nstatus: active\n";

/// How many surveys `home`'s guard has begun for `why`, or for
/// anything where `why` is none.
fn begun(home: &Home, why: Option<&str>) -> usize {
    let journal = home.journal();
    let begun = journal.iter().filter(|line| line["event"] == "start");
    begun
        .filter(|line| why.is_none_or(|why| line["why"] == why))
        .count()
}

/// What an asked clear of nothing surveys, so a step has a survey.
fn ask_a_survey(home: &Home) {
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
    let case = format!("quests_unread::{case}");
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--test-threads=1", &case])
        .env(SAYING, far)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (told, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(ran.status.success(), "{told}\n{said}");
    assert!(told.contains("1 passed"), "the case didn't run: {told}");
    said.into_owned()
}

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
        .filter(|line| line.starts_with("disk-guard: every quest's README reads again"))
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
    let config = format!(
        r#"{{ "version": 1, "scope": "user", "status_file": true, "notify": false,
             "bands": {{ "filling": "0%", "nearly_full": "0%", "critically_full": "0%",
                        "target": "0%" }},
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{
               "src": {{ "kind": "cargo", "roots": ["{0}/trees"] }},
               "workspaces": {{ "kind": "workspaces", "path": "{0}/workspaces",
                                "quests": "{0}/quests", "trees": "{0}/cut" }},
               "elsewhere": {{ "kind": "workspaces", "path": "{0}/elsewhere/workspaces",
                               "quests": "{0}/elsewhere/quests" }} }} }}"#,
        home.root.display()
    );
    let mut guard = home.guard(disk_guard::config::Config::parse(&config).unwrap());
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
#[test]
fn a_tree_spent_before_a_quest_went_unread_is_not_walked_again_once_all_read() {
    let home = Home::new();
    held_tree(&home, 400);
    let readme = home.root.join("quests/DEF456/README.md");
    fs::create_dir_all(readme.parent().unwrap()).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "as its holder ended");
    fs::write(&readme, CUT_SHORT).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    fs::write(&readme, WHOLE).unwrap();
    guard.step(&tick_at(3783.0), &CALM).unwrap();
    assert_eq!(begun(&home, Some("ended")), 1, "once all read again");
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
