//! A wait for a quest to reach a worker where a quest kept above it
//! has come to say it is none of this machine's realm.

use super::*;

/// The quest above [`QUEST`], and the one above that.
const ABOVE: [&str; 2] = ["QEST-20261013-4UHC5Q", "QEST-20261026-IZH11J"];

/// A README under `parent`, a quest's id or `null`, with `more`
/// lines of front matter before that one.
fn under(parent: &str, more: &str) -> String {
    format!("---\n{more}parent: {parent}\n---\n# Under\n")
}

// The link serves a worker the README of a quest kept above only as
// far as the first that says now that it is none of this machine's
// realm, so a wait that counted one past there would read behind
// until its bound.
#[test]
fn a_wait_for_a_session_counts_no_readme_from_a_quest_above_marked_home_since() {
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
    put(
        places.record(near).join("README.md"),
        &under(top, "documents: home\n"),
    );
    says_skiff_holds(
        &places,
        holds_here(&places, QUEST, "kestrel").expect("read"),
    );
    let mut worker = Clock {
        worker: true,
        ..clock(true)
    };
    let within = Duration::from_secs(3);
    let reached = reach(&places, QUEST, ("kestrel", "skiff"), within, &mut worker).expect("waited");
    assert!(
        reached.held,
        "held by the quest's own files, with no README from the marked quest up: {reached:?}"
    );
}
