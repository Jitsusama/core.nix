//! A wait for a quest to reach a worker where a quest kept above it
//! says no longer that it is this machine's realm's.

use super::*;

/// The quest above [`QUEST`], and the one above that.
const ABOVE: [&str; 2] = ["QEST-20261013-4UHC5Q", "QEST-20261026-IZH11J"];

/// A README that names the machine's realm, under `parent`, a
/// quest's id or `null`, with `more` lines of front matter between.
fn under(parent: &str, more: &str) -> String {
    format!("---\nrealm: work\n{more}parent: {parent}\n---\n# Under\n")
}

// The link serves a worker the README of a quest kept above only as
// far as the first that doesn't say now that it is this machine's
// realm's, so a wait that counted one past there would read behind
// until its bound.
#[test]
fn a_wait_for_a_session_counts_no_readme_from_a_quest_above_marked_home_since() {
    let [_, top] = ABOVE;
    let reached = waited_once_the_nearer_says(&under(top, "documents: home\n"));
    assert!(
        reached.held,
        "held by the quest's own files, with no README from the marked quest up: {reached:?}"
    );
}

// The wait asks of each quest on a line that it is the realm's, as the
// look does, not the mark alone: a line kept before a quest left off
// naming the realm ends before it for both.
#[test]
fn a_wait_for_a_session_counts_no_readme_from_a_quest_above_left_naming_no_realm_since() {
    let [_, top] = ABOVE;
    let reached = waited_once_the_nearer_says(&format!("---\nparent: {top}\n---\n# Under\n"));
    assert!(
        reached.held,
        "held by the quest's own files, with no README from the quest naming none up: {reached:?}"
    );
}

/// What a wait for a worker given a session on [`QUEST`], under both
/// of [`ABOVE`], finds once the nearer one's README is `since`, the
/// worker holding what the quest's own record holds.
fn waited_once_the_nearer_says(since: &str) -> Reached {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = places(dir.path());
    let [near, top] = ABOVE;
    put(places.record(top).join("README.md"), &under("null", ""));
    put(places.record(near).join("README.md"), &under(top, ""));
    put(places.record(QUEST).join("README.md"), &under(near, ""));
    places.offer(QUEST, &[]).expect("shared");
    places
        .give_a_session("skiff", QUEST)
        .expect("a session given");
    assert_eq!(
        places.above_given("skiff", QUEST),
        ABOVE,
        "both quests above are kept for the worker"
    );
    put(places.record(near).join("README.md"), since);
    says_skiff_holds(
        &places,
        holds_here(&places, QUEST, "kestrel").expect("read"),
    );
    let mut worker = Clock {
        worker: true,
        ..clock(true)
    };
    let within = Duration::from_secs(3);
    reach(&places, QUEST, ("kestrel", "skiff"), within, &mut worker).expect("waited")
}
