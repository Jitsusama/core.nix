//! A take of mycelium never goes back: a build older than the one the
//! node runs, or one that says no revision, is refused before any link
//! moves and before anything of it runs. Nor is one timed more than a
//! day ahead taken, which would raise the floor past every build made
//! before then.

use super::*;

/// A machine whose node runs a build of its store at `revision`.
fn running_at(revision: &str) -> Stood {
    let mut tern = stood();
    let ran = tern.build_at("aaa-running", true, Some(revision));
    tern.given.runs = ran.join("bin/mycelium");
    tern
}

#[tokio::test]
async fn a_build_older_than_the_one_running_isnt_taken() {
    let tern = running_at("2000\n");
    let path = tern.build_at("bbb-older", true, Some("1999\n"));
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "{} is revision 1999, older than the 2000 this node runs, so it isn't taken: \
             a take never goes back to an older build",
            path.display()
        ))
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(pointed::read(&tern.given.links), None);
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_build_the_floor_refuses_is_never_run_to_ask_what_it_knows() {
    let tern = running_at("2000\n");
    let path = tern.build_at("fff-older", true, Some("1999\n"));
    let ran = tern.dir.path().join("ran");
    crate::stand_in::program(
        &path.join("bin/mycelium"),
        &format!("#!/bin/sh\n: > '{}'\necho 'frame Take'\n", ran.display()),
    );
    assert!(
        here(&tern.given, &mycelium_at(&path))
            .await
            .is_err_and(|why| why.contains("older than the 2000 this node runs")),
        "the floor refuses it"
    );
    assert!(
        !ran.exists(),
        "and its own program, which the node would run as itself, never ran"
    );
}

/// A day, in the seconds a revision counts.
const DAY: u64 = 24 * 60 * 60;

#[test]
fn a_build_timed_more_than_a_day_ahead_isnt_taken() {
    let tern = stood();
    let now = 1_800_000_000;
    let ahead = now + DAY + 1;
    let path = tern.build_at("ggg-ahead", true, Some(&format!("{ahead}\n")));
    assert_eq!(
        floor(&path, None, now),
        Err(format!(
            "{} is revision {ahead}, more than a day after {now}, the time by this machine's \
             clock, so it isn't taken: once it was, no build timed before it could be",
            path.display()
        ))
    );
    let soon = tern.build_at("hhh-soon", true, Some(&format!("{}\n", now + DAY)));
    assert_eq!(
        floor(&soon, None, now),
        Ok(()),
        "a clock a little behind the builder's refuses nothing"
    );
}

#[tokio::test]
async fn a_take_times_a_build_by_the_machines_own_clock() {
    let tern = stood();
    // Some three thousand years on.
    let path = tern.build_at("iii-ahead", true, Some("99999999999\n"));
    assert!(
        here(&tern.given, &mycelium_at(&path))
            .await
            .is_err_and(|why| why.contains("is revision 99999999999, more than a day after")),
        "a build timed far ahead is refused"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
}

#[tokio::test]
async fn a_build_as_new_as_the_one_running_or_newer_is_taken() {
    for revision in ["2000\n", "2001\n", "2000"] {
        let tern = running_at("2000\n");
        let path = tern.build_at("ccc-newer", true, Some(revision));
        assert_eq!(
            here(&tern.given, &mycelium_at(&path)).await,
            Ok(Taken::now(&mycelium_at(&path), RESTARTING, None).value()),
            "{revision:?}"
        );
        assert_eq!(tern.linked(), Some(path), "{revision:?}");
    }
}

#[tokio::test]
async fn a_build_that_says_no_revision_isnt_taken_even_where_the_node_says_none() {
    for running in [Some("2000\n"), None] {
        // A build from a tree with no commit to time says 0.
        for said in [None, Some("soon\n"), Some(""), Some("-1\n"), Some("0\n")] {
            let mut tern = stood();
            let ran = tern.build_at("aaa-running", true, running);
            tern.given.runs = ran.join("bin/mycelium");
            let path = tern.build_at("ddd-unsaid", true, said);
            assert_eq!(
                here(&tern.given, &mycelium_at(&path)).await,
                Err(format!(
                    "{} says no revision in share/mycelium/revision, as every build that \
                     keeps take's floor does, so it isn't taken: one that says none could \
                     be any build, of any age",
                    path.display()
                )),
                "{running:?} {said:?}"
            );
            assert_eq!(tern.linked(), None, "{running:?} {said:?}");
            assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
        }
    }
}

#[tokio::test]
async fn a_node_running_no_build_with_a_revision_takes_one_that_says_its_own() {
    // The image's own mycelium, as `stood` runs, predates the floor.
    let tern = stood();
    let path = tern.build_at("eee-first", true, Some("5\n"));
    assert!(here(&tern.given, &mycelium_at(&path)).await.is_ok());
    assert_eq!(tern.linked(), Some(path));
}
