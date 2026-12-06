//! Whether the record the train keeps of an excused red lets its
//! candidate, cut again on a main that moved, land as a passed one's
//! would (`spoken_for`), and what `land` does and says over a main that
//! moved beside it.
//!
//! `spoken_for` moves the whole process into the train's checkout while
//! it asks git, as the train does nothing else meanwhile. Tests run beside
//! one another in one process, and some read the process's folder, so the
//! judging runs alone, in a run of this test binary of its own, even
//! where `--include-ignored` runs every test in one.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::super::flaky::{Blame, Red};
use super::super::tests::{based, change, git_in, merging, root};
use super::super::{Merging, RECUTS, beside, checkout_in, cut, excused};
use super::tests::{Fake, hubbed_in, proposed};
use super::{Landing, Speaker, kept_moving_said, land, spoken_for};
use crate::state::short;

/// What `alone` tells the run it starts, naming the test it runs alone.
const ALONE: &str = "MERGE_NET_TEST_ALONE";

/// How many runs `alone` has started, so each has a state of its own.
static RUNS: AtomicUsize = AtomicUsize::new(0);

/// Run `test`, one of this file's tests marked ignored, alone in a run of
/// this test binary of its own, and fail unless it passed: what it said.
fn alone(test: &str) -> String {
    let path = module_path!().split_once("::").map_or("", |(_, path)| path);
    let alone = format!("{path}::{test}");
    // An empty state of the account's own, so no record nix-offload kept
    // there is read beside the train's; one of each run's own, since under
    // `--include-ignored` a test and its runner both start one of it.
    let run = RUNS.fetch_add(1, Ordering::Relaxed);
    let state = root(&format!("spoken-for-state-{test}-{run}"));
    fs::create_dir_all(&state).unwrap();
    let ran = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "--ignored",
            "--test-threads=1",
            "--nocapture",
            &alone,
        ])
        .env("XDG_STATE_HOME", &state)
        .env(ALONE, test)
        .output()
        .unwrap();
    fs::remove_dir_all(&state).unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    let errors = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success() && said.contains("1 passed"),
        "{test} run alone didn't pass once: {said}{errors}"
    );
    said.into_owned()
}

/// Whether `test` runs in a run of its own, as `alone` starts one. A run
/// with `--include-ignored` runs it beside every other test, where its
/// move of the process's folder would race theirs, so there it runs
/// itself alone instead.
fn in_a_run_of_its_own(test: &str) -> bool {
    std::env::var(ALONE).is_ok_and(|alone| alone == test)
}

/// An excused red's record speaks for its candidate cut again on a main
/// that moved none of its files, as a pass's would; no record, or one of
/// another candidate, doesn't.
#[test]
fn an_excused_reds_record_speaks_for_its_recut_as_a_pass() {
    alone("an_excused_reds_record_judged_alone");
}

/// The record is found from a checkout named relative to the process's
/// folder, as a relative `MERGE_NET_STATE` names it, though the judging
/// moves the process into the checkout.
#[test]
fn a_relative_checkout_still_finds_its_record() {
    alone("a_relative_checkout_judged_alone");
}

/// A record that exists but can't be read speaks for no recut, so it's
/// built again, as one with no record is.
#[test]
fn an_unreadable_record_speaks_for_no_recut() {
    let said = alone("an_unreadable_record_judged_alone");
    assert!(
        said.contains("couldn't be read, so it speaks for no recut of it"),
        "a record that couldn't be read wasn't said unread when judged: {said}"
    );
}

/// What a run alone said it wanted said, on the line it began `wanted: `.
fn wanted(said: &str) -> &str {
    said.lines()
        .find_map(|line| line.strip_prefix("wanted: "))
        .unwrap_or("the run alone named no line it wanted")
}

/// A candidate whose pass still speaks for it, cut again on a main that
/// moved beside its run, lands with no run again, and the train says
/// where main moved and whose run spoke, as on 5 December it didn't.
#[test]
fn a_candidate_cut_again_lands_and_says_whose_run_spoke() {
    let said = alone("a_recut_landed_alone");
    assert!(
        said.contains(&format!("merge-net: {}", wanted(&said)))
            && said.contains("which the train lands with no run again"),
        "a candidate landed cut again wasn't said so, naming main and its run: {said}"
    );
}

/// With no pass speaking for the candidate cut again, the train runs
/// again and says nothing of landing.
#[test]
fn a_candidate_cut_again_that_no_pass_speaks_for_runs_again() {
    let said = alone("a_recut_unspoken_for_alone");
    assert!(
        said.contains(&format!("merge-net: {}", wanted(&said)))
            && !said.contains("which the train lands"),
        "a recut no pass spoke for wasn't said to run again, or was said to land: {said}"
    );
}

/// A main that moves at each of the train's looks lands nothing, so the
/// train says it runs again and never that it lands a candidate.
#[test]
fn a_main_that_keeps_moving_is_said_to_run_again_and_never_to_land() {
    let said = alone("a_main_that_keeps_moving_alone");
    assert!(
        said.contains(&format!("merge-net: {}", kept_moving_said()))
            && !said.contains("which the train lands"),
        "a landing main moved under at every look was said to land, or not to run again: \
         {said}"
    );
}

/// One rider, pull request 1, cut into a candidate on main in the train's
/// checkout under `place`, with the origin it pushes to.
struct Riding {
    checkout: PathBuf,
    origin: PathBuf,
    base: String,
    candidate: String,
    riders: [Merging; 1],
    merged: Vec<String>,
}

fn riding_under(place: &Path) -> Riding {
    let checkout = checkout_in(place);
    let (origin, base) = hubbed_in(place, &checkout);
    let riders = [merging(&proposed(&checkout, &base, "one", 1), 1)];
    let git = |arguments: &[&str]| git_in(&checkout, arguments);
    let merged = cut(&git, &base, &riders).unwrap().merged;
    let candidate = git(&["rev-parse", "HEAD"]).unwrap();
    Riding {
        checkout,
        origin,
        base,
        candidate,
        riders,
        merged,
    }
}

impl Riding {
    /// What `land` makes of its candidate, asking `git` and `hub`.
    fn lands(&self, git: &dyn Fn(&[&str]) -> Result<String, String>, hub: &Fake) -> Landing {
        let cut = (self.base.as_str(), self.candidate.as_str());
        let (riders, merged) = (&self.riders, &self.merged);
        land(
            &beside::Closed::no_run(),
            &self.checkout,
            git,
            hub,
            cut,
            riders,
            merged,
        )
    }
}

/// Keep, as the train does once it excuses one, the record of `rode`'s
/// candidate under `place`.
fn excuse_riding(place: &Path, rode: &Riding) {
    let log = place.join("gate.log");
    let red = Red {
        checkout: &rode.checkout,
        base: &rode.base,
        candidate: &rode.candidate,
        log: &log,
    };
    excused::keep(place, &red, &[("vm-pi".to_owned(), Blame::Flaky)]);
}

/// The landing over a main that moved once, which the test above runs
/// alone, as `land` judges through `spoken_for`.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn a_recut_landed_alone() {
    if !in_a_run_of_its_own("a_recut_landed_alone") {
        alone("a_recut_landed_alone");
        return;
    }
    let place = root("land-recut");
    let rode = riding_under(&place);
    excuse_riding(&place, &rode);
    let hub = Fake::of(&place, &rode.origin);
    hub.lands("elsewhere").unwrap();
    let moved = git_in(&rode.origin, &["rev-parse", "main"]).unwrap();
    let git = |arguments: &[&str]| git_in(&rode.checkout, arguments);
    let landing = rode.lands(&git, &hub);
    assert!(
        matches!(landing, Landing::Landed(_)),
        "a candidate its excused red spoke for, cut again, didn't land: {landing:?}"
    );
    // Main and the speaker in their places leave the third for the
    // candidate cut again, which only `land` knows.
    say!(
        "wanted: main moved beside the train to {}, which ready judges apart from its \
         riders' changes, so the excused red at {} speaks for ",
        short(&moved),
        short(&rode.candidate)
    );
    fs::remove_dir_all(&place).unwrap();
}

/// The same landing with no record kept, which the test above runs alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn a_recut_unspoken_for_alone() {
    if !in_a_run_of_its_own("a_recut_unspoken_for_alone") {
        alone("a_recut_unspoken_for_alone");
        return;
    }
    let place = root("land-unspoken");
    let rode = riding_under(&place);
    let hub = Fake::of(&place, &rode.origin);
    hub.lands("elsewhere").unwrap();
    let moved = git_in(&rode.origin, &["rev-parse", "main"]).unwrap();
    let git = |arguments: &[&str]| git_in(&rode.checkout, arguments);
    let landing = rode.lands(&git, &hub);
    assert_eq!(
        landing,
        Landing::Moved,
        "a recut no pass spoke for didn't go back to run again"
    );
    say!(
        "wanted: main moved beside the train at {}, so it runs again",
        short(&moved)
    );
    fs::remove_dir_all(&place).unwrap();
}

/// A landing whose main moves before each look, which the test above
/// runs alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn a_main_that_keeps_moving_alone() {
    if !in_a_run_of_its_own("a_main_that_keeps_moving_alone") {
        alone("a_main_that_keeps_moving_alone");
        return;
    }
    let place = root("land-keeps-moving");
    let rode = riding_under(&place);
    excuse_riding(&place, &rode);
    let hub = Fake::of(&place, &rode.origin);
    let looks = Cell::new(0);
    // Another change lands just before each look at main.
    let git = |arguments: &[&str]| {
        if arguments.first() == Some(&"fetch") {
            looks.set(looks.get() + 1);
            hub.lands(&format!("elsewhere-{}", looks.get()))?;
        }
        git_in(&rode.checkout, arguments)
    };
    let landing = rode.lands(&git, &hub);
    assert_eq!(
        landing,
        Landing::Moved,
        "a landing main moved under at each look didn't go back to run again"
    );
    assert!(
        looks.get() >= RECUTS,
        "main was looked at {} times, fewer than the {RECUTS} the train cuts again for",
        looks.get()
    );
    fs::remove_dir_all(&place).unwrap();
}

/// A candidate and another cut on `base` in the train's checkout under
/// `place`, and the candidate's riders cut again on a main that moved
/// none of their files.
struct Cuts {
    checkout: PathBuf,
    base: String,
    candidate: String,
    another: String,
    main: String,
    recut: String,
}

fn cuts_under(place: &Path) -> Cuts {
    cuts_moved_by(place, "elsewhere")
}

/// As `cuts_under`, the main that moved having changed `file`.
fn cuts_moved_by(place: &Path, file: &str) -> Cuts {
    let checkout = checkout_in(place);
    let git = |arguments: &[&str]| git_in(&checkout, arguments);
    let base = based(&checkout);
    let riding = [merging(&change(&checkout, &base, "one", "one\n"), 1)];
    let other = [merging(&change(&checkout, &base, "two", "two\n"), 2)];
    cut(&git, &base, &riding).unwrap();
    let candidate = git(&["rev-parse", "HEAD"]).unwrap();
    cut(&git, &base, &other).unwrap();
    let another = git(&["rev-parse", "HEAD"]).unwrap();
    let main = change(&checkout, &base, file, &format!("{file}\n"));
    cut(&git, &main, &riding).unwrap();
    let recut = git(&["rev-parse", "HEAD"]).unwrap();
    Cuts {
        checkout,
        base,
        candidate,
        another,
        main,
        recut,
    }
}

/// Keep, as the train does once it excuses one, the record of the red
/// `which` candidate of `cuts` under `place`.
fn excuse(place: &Path, cuts: &Cuts, which: &str) {
    let log = place.join("gate.log");
    let red = Red {
        checkout: &cuts.checkout,
        base: &cuts.base,
        candidate: which,
        log: &log,
    };
    excused::keep(place, &red, &[("vm-pi".to_owned(), Blame::Flaky)]);
}

/// The judging itself, which the first test above runs alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn an_excused_reds_record_judged_alone() {
    if !in_a_run_of_its_own("an_excused_reds_record_judged_alone") {
        alone("an_excused_reds_record_judged_alone");
        return;
    }
    let place = root("spoken-for");
    let cuts = cuts_under(&place);
    assert_eq!(
        spoken_for(&cuts.checkout, &cuts.recut, &cuts.main),
        None,
        "a recut whose candidate's red has no record was taken as passed"
    );
    excuse(&place, &cuts, &cuts.another);
    assert_eq!(
        spoken_for(&cuts.checkout, &cuts.recut, &cuts.main),
        None,
        "the record of another candidate's excused red spoke for this one's recut"
    );
    excuse(&place, &cuts, &cuts.candidate);
    // The candidate is named, not another whose red was excused too, and
    // as a red the train excused, as the train's log says whose run spoke
    // for what it landed.
    let excused = Speaker {
        commit: cuts.candidate.clone(),
        excused: true,
    };
    assert_eq!(
        spoken_for(&cuts.checkout, &cuts.recut, &cuts.main),
        Some(excused),
        "an excused red's record didn't speak for its candidate cut again on a main that \
         moved none of its files"
    );
    fs::remove_dir_all(&place).unwrap();
}

/// The judging from a relative checkout, which the second test above runs
/// alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn a_relative_checkout_judged_alone() {
    if !in_a_run_of_its_own("a_relative_checkout_judged_alone") {
        alone("a_relative_checkout_judged_alone");
        return;
    }
    let place = root("spoken-for-relative");
    let cuts = cuts_under(&place);
    excuse(&place, &cuts, &cuts.candidate);
    let here = std::env::current_dir().unwrap();
    std::env::set_current_dir(&place).unwrap();
    let relative = checkout_in(Path::new(""));
    assert!(
        relative.is_relative() && relative.join(".git").exists(),
        "{} isn't the checkout named from the state folder",
        relative.display()
    );
    let passes = spoken_for(&relative, &cuts.recut, &cuts.main).is_some();
    std::env::set_current_dir(here).unwrap();
    assert!(
        passes,
        "the record kept beside a checkout named relative to the process's folder wasn't \
         found once the judging moved into it"
    );
    fs::remove_dir_all(&place).unwrap();
}

/// The recut asks whether main moved a file of its riders', and knows
/// nothing of the files every check is evaluated by: a main that moved
/// the flake's lock is spoken for by the run before it. That is why
/// `ready` holds such a move at its door and the landing judges one
/// between the train's merges by files alone (`beside::apart`): a
/// landing that reverted for it would be undone by the recut a moment
/// later. The day the recut learns those files this goes red, and the
/// landing's judge is to learn them with it.
#[test]
fn a_recut_on_a_main_that_moved_what_every_check_evaluates_is_spoken_for() {
    alone("a_main_that_moved_the_lock_judged_alone");
}

/// The judging of the test above, which it runs alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn a_main_that_moved_the_lock_judged_alone() {
    if !in_a_run_of_its_own("a_main_that_moved_the_lock_judged_alone") {
        alone("a_main_that_moved_the_lock_judged_alone");
        return;
    }
    for file in ["flake.lock", "flake.nix", "checks.nix"] {
        let place = root(&format!("spoken-for-{file}"));
        let cuts = cuts_moved_by(&place, file);
        excuse(&place, &cuts, &cuts.candidate);
        assert!(
            spoken_for(&cuts.checkout, &cuts.recut, &cuts.main).is_some(),
            "a recut on a main that moved {file} wasn't spoken for by the run before it: \
             the recut has learnt what every check is evaluated by, so the landing's \
             judge of a move between the train's merges is to learn it too"
        );
        fs::remove_dir_all(&place).unwrap();
    }
}

/// The judging of a record that can't be read, which the third test above
/// runs alone.
#[test]
#[ignore = "it moves the process's folder, so it runs alone, from a test above or itself"]
fn an_unreadable_record_judged_alone() {
    if !in_a_run_of_its_own("an_unreadable_record_judged_alone") {
        alone("an_unreadable_record_judged_alone");
        return;
    }
    let place = root("spoken-for-unreadable");
    let cuts = cuts_under(&place);
    excuse(&place, &cuts, &cuts.candidate);
    assert!(
        spoken_for(&cuts.checkout, &cuts.recut, &cuts.main).is_some(),
        "the candidate's readable record didn't speak for its recut, so this tests nothing"
    );
    // A folder where the record was is a record that exists but can't be
    // read as text.
    let record = excused::beside(&cuts.checkout).join(&cuts.candidate);
    fs::remove_file(&record).unwrap();
    fs::create_dir(&record).unwrap();
    assert_eq!(
        spoken_for(&cuts.checkout, &cuts.recut, &cuts.main),
        None,
        "a record that couldn't be read spoke for the recut, so it wasn't built again"
    );
    fs::remove_dir_all(&place).unwrap();
}
