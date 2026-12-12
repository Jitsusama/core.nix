//! A node starting on a build it took: proved by its health, pointed
//! back, or saying what its unit pointed back from.

use std::sync::atomic::Ordering;

use super::started::Started;
use super::*;
use crate::wire::{Reply, Request, Response};

/// Why a build started twice is pointed back, as its fact says it.
const STARTED_TWICE: &str =
    "it was started a second time before its health passed, so it crashed or was stopped first";

/// What follows why a build should have been pointed back, where its
/// link couldn't be.
const LINK_STAYS: &str = "; its link couldn't be pointed back, and still names it";

/// A machine whose link a take pointed at the build `name` from the
/// build before, as its node starts again, as that build. Pointed
/// without nix, so a test of a wait runs no program on a paused clock.
pub(super) fn restarted_on(name: &str) -> (Stood, PathBuf, PathBuf) {
    let mut tern = stood();
    let before = tern.build("iii-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build(name, true);
    pointed::point(&tern.given.links, &path, None, (false, &Onward::No))
        .expect("its link is pointed");
    tern.given.runs = path.join("bin/mycelium");
    (tern, before, path)
}

/// Whether `name` is there beside the link, itself and not what it
/// may name.
pub(super) fn beside(tern: &Stood, name: &str) -> bool {
    std::fs::symlink_metadata(tern.given.links.join(name)).is_ok()
}

#[tokio::test]
async fn a_build_whose_health_passes_stands_and_says_it_took() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    assert_eq!(
        pointed::read(&tern.given.links).map(|was| was.started),
        Some(true),
        "its start is counted beside the link"
    );
    let taken = started::prove(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took");
    assert_eq!(tern.linked(), Some(path.clone()), "its link stays");
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "what says a take waits is let go"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["kind"], &fact["path"], &fact["ended"]),
        (&json!("mycelium"), &json!(path), &json!("took")),
        "its `taken` fact says it took: {fact}"
    );
    assert_eq!(fact.get("why"), None);
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "a later start finds nothing to prove"
    );
}

// Paused, so the two minutes a health has to pass are waited on no clock.
#[tokio::test(start_paused = true)]
async fn a_build_whose_health_fails_or_never_answers_is_pointed_back() {
    for (health, why) in [
        (
            Some("no node answers at work.sock"),
            "its health failed: no node answers at work.sock",
        ),
        (
            None,
            "its health didn't pass within 120s of its taking clients",
        ),
    ] {
        let (tern, before, path) = restarted_on("kkk-mycelium");
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        let restarts = tern.restarts.load(Ordering::SeqCst);
        let asked = async {
            match health {
                Some(why) => Err(why.to_owned()),
                None => std::future::pending().await,
            }
        };
        let taken = started::settle(&tern.given, &was, asked).await;
        assert_eq!(taken.why.as_deref(), Some(why), "it answers how it ended");
        assert_eq!(
            tern.linked(),
            Some(before),
            "its link names the build before"
        );
        assert_eq!(
            pointed::read(&tern.given.links),
            None,
            "nothing waits to be proved"
        );
        let fact = tern.fact().expect("its fact is kept");
        assert_eq!(
            (&fact["path"], &fact["ended"], &fact["why"]),
            (&json!(path), &json!("pointed back"), &json!(why)),
            "its `taken` fact says it was pointed back, and why: {fact}"
        );
        assert_eq!(
            tern.restarts.load(Ordering::SeqCst),
            restarts + 1,
            "its node is asked to restart, on the build before"
        );
    }
}

// Paused, so the minutes a link has to stand again are waited on no
// clock.
#[tokio::test(start_paused = true)]
async fn a_build_taken_while_linked_proves_itself_only_once_a_link_stands_again() {
    let within = started::LINKED_WITHIN;
    assert!(within > started::PROVEN_WITHIN, "a link takes longer");
    for (stands, ended, why) in [
        (true, "took", None),
        (
            false,
            "pointed back",
            Some(format!(
                "its health didn't pass within {within:?} of its taking clients: a node that \
                 stood linked with another machine when it took the build must stand linked \
                 again"
            )),
        ),
    ] {
        let (tern, before, path) = restarted_on("uuu-mycelium");
        // As a take leaves it where its node stood linked.
        std::fs::write(tern.given.links.join("mycelium.linked"), "").expect("marked");
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        assert!(was.linked, "its record says its node stood linked");
        let health = async {
            // Its socket answers at once; a link stands only later.
            tokio::time::sleep(started::PROVEN_WITHIN * 2).await;
            if stands {
                Ok(())
            } else {
                std::future::pending().await
            }
        };
        let taken = started::prove(&tern.given, &was, health).await;
        assert_eq!((taken.ended.as_str(), taken.why), (ended, why));
        assert_eq!(
            tern.linked(),
            Some(if stands { path } else { before }),
            "its link names the build only where a link stood again"
        );
        assert!(
            !beside(&tern, "mycelium.linked"),
            "and what said its node stood linked is let go"
        );
    }
}

// Paused, so the minutes a busy node reads its store for are waited on no
// clock. A node that read its first 50,000 messages for 152 s answered its
// health only then, past the two minutes counted from its start.
#[tokio::test(start_paused = true)]
async fn a_build_is_timed_from_its_node_taking_clients_not_from_its_start() {
    let read = started::PROVEN_WITHIN + Duration::from_secs(32);
    let unread = started::TAKES_CLIENTS_WITHIN;
    for (takes, ended, why) in [
        (true, "took", None),
        (
            false,
            "pointed back",
            Some(format!(
                "its health failed: it took no client within {unread:?} of its start"
            )),
        ),
    ] {
        let (mut tern, before, path) = restarted_on("ttt-mycelium");
        tern.given.taking = Arc::default();
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        let began = tokio::time::Instant::now();
        if takes {
            let taking = Arc::clone(&tern.given.taking);
            tokio::spawn(async move {
                tokio::time::sleep_until(began + read).await;
                taking.notify_one();
            });
        }
        // It answers only once its node has read its store.
        let health = async move {
            tokio::time::sleep_until(began + read).await;
            Ok(())
        };
        let taken = started::prove(&tern.given, &was, health).await;
        assert_eq!((taken.ended.as_str(), taken.why), (ended, why));
        assert_eq!(
            tern.linked(),
            Some(if takes { path } else { before }),
            "its link names the build only where its node took clients"
        );
    }
}

#[tokio::test]
async fn a_build_pointed_back_keeps_held_only_a_build_before_that_it_goes_back_to() {
    let unanswered = || async { Err("no node answers at work.sock".to_owned()) };
    // Pointed back to the build before, which stays held as that.
    let (tern, before, path) = restarted_on("xxx-mycelium");
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::BEFORE)).expect("held");
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    started::prove(&tern.given, &was, unanswered()).await;
    assert_eq!(
        std::fs::read_link(tern.given.links.join(pointed::BEFORE)).ok(),
        Some(before),
        "the build it went back to is held"
    );
    assert!(
        !beside(&tern, "mycelium.taken"),
        "and the build it went back from is held no more, which no start reads again"
    );

    // Pointed back to no build: its node ran none of the store before,
    // and what an earlier take held as the build before is no way back.
    let mut tern = stood();
    let older = tern.build("yyy-mycelium", true);
    std::os::unix::fs::symlink(&older, tern.links().join(pointed::BEFORE)).expect("held");
    let path = tern.build("zzz-mycelium", true);
    pointed::point(&tern.given.links, &path, None, (false, &Onward::No))
        .expect("its link is pointed");
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held");
    tern.given.runs = path.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::prove(&tern.given, &was, unanswered()).await;
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(tern.linked(), None, "its link is taken away");
    assert!(
        !beside(&tern, "mycelium.before"),
        "and nothing is held as a build before, where the way back by hand would lead"
    );
    assert!(
        !beside(&tern, "mycelium.taken"),
        "nor is the build it went back from"
    );
}

// A trial left behind a link taken away would be read by no start, and
// a root that can't be removed is no reason to leave one.
#[test]
fn a_link_pointed_back_to_no_build_lets_its_trial_go_though_a_root_stays() {
    let tern = stood();
    // A folder that holds something is removed as no file is.
    std::fs::create_dir_all(tern.links().join(pointed::BEFORE).join("kept"))
        .expect("a folder in the way");
    let path = tern.build("vvv-mycelium", true);
    pointed::point(&tern.given.links, &path, None, (true, &Onward::No))
        .expect("its link is pointed");
    pointed::count(&tern.given.links).expect("its start is counted");
    let was = pointed::read(&tern.given.links).expect("a take waits");
    assert_eq!(was.was, None, "its node ran no build of the store before");
    pointed::back(&tern.given.links, &was).expect("it is pointed back, whatever stays");
    assert_eq!(tern.linked(), None, "its link is taken away");
    assert!(
        !beside(&tern, "mycelium.was")
            && !beside(&tern, "mycelium.started")
            && !beside(&tern, "mycelium.linked"),
        "and nothing says a take waits"
    );
    assert!(
        beside(&tern, "mycelium.before"),
        "what couldn't be removed stays"
    );
}

// A root names what it was made to hold, so one naming another build
// than the one pointed back from is another take's, and stays.
#[tokio::test]
async fn a_build_pointed_back_lets_go_no_root_of_another_build() {
    let (tern, before, _) = restarted_on("www-mycelium");
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::TAKEN)).expect("held");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let unanswered = async { Err("no node answers at work.sock".to_owned()) };
    started::prove(&tern.given, &was, unanswered).await;
    assert_eq!(
        std::fs::read_link(tern.given.links.join(pointed::TAKEN)).ok(),
        Some(before),
        "the build its link names again is held as it was"
    );
}

#[test]
fn a_build_started_a_second_time_before_it_proved_itself_is_pointed_back() {
    let (tern, before, path) = restarted_on("lll-mycelium");
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "its first start proves it"
    );
    // It crashed before its health passed, and is started again.
    let Started::PointedBack(taken) = started::started(&tern.given) else {
        panic!("its second start points back");
    };
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(taken.why.as_deref(), Some(STARTED_TWICE));
    assert_eq!(
        tern.linked(),
        Some(before),
        "its link names the build before"
    );
    assert_eq!(
        tern.fact().map(|fact| fact["path"].clone()),
        Some(json!(path)),
        "its `taken` fact names the build that didn't stand"
    );
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "the build before starts with nothing to prove"
    );
}

#[test]
fn a_node_whose_start_was_counted_for_it_counts_none_and_only_proves() {
    let (mut tern, _, path) = restarted_on("qqq-mycelium");
    // Its unit's script counted this start before it started the node,
    // and would have pointed back itself had it been the second.
    pointed::count(&tern.given.links).expect("its unit counts the start");
    tern.given.counted = true;
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "a start its unit counted isn't taken for a second"
    );
    assert_eq!(tern.linked(), Some(path), "its link stays");
    assert_eq!(tern.fact(), None, "and nothing has ended yet");
}

#[test]
fn a_build_its_unit_pointed_back_from_is_said_by_the_node_started_next() {
    let tern = stood();
    let trial = tern.build("rrr-mycelium", true);
    // Its unit's script pointed back before it started this node, and
    // left the build it pointed back from to be said.
    std::os::unix::fs::symlink(&trial, tern.links().join("mycelium.pointed-back"))
        .expect("what its unit left");
    std::os::unix::fs::symlink(&trial, tern.links().join(pointed::TAKEN)).expect("held");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        !beside(&tern, "mycelium.taken"),
        "the build its unit pointed back from is held no more"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"], &fact["why"]),
        (&json!(trial), &json!("pointed back"), &json!(STARTED_TWICE)),
        "its `taken` fact says the build was pointed back: {fact}"
    );
    assert!(
        !beside(&tern, "mycelium.pointed-back"),
        "and what its unit left is let go, said once"
    );
}

#[test]
fn a_build_its_unit_pointed_back_from_lets_go_no_root_of_another_build() {
    let tern = stood();
    let trial = tern.build("rrr-mycelium", true);
    let other = tern.build("sss-mycelium", true);
    std::os::unix::fs::symlink(&trial, tern.links().join("mycelium.pointed-back"))
        .expect("what its unit left");
    std::os::unix::fs::symlink(&other, tern.links().join(pointed::TAKEN)).expect("held");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert_eq!(
        std::fs::read_link(tern.given.links.join(pointed::TAKEN)).ok(),
        Some(other),
        "a root naming another build than the one pointed back from is another take's"
    );
}

#[test]
fn a_node_started_as_another_build_than_the_one_taken_points_back_and_runs_on() {
    let (mut tern, before, path) = restarted_on("nnn-mycelium");
    // What starts its node reads no link, so it starts the build before.
    let runs = before.join("bin/mycelium");
    tern.given.runs.clone_from(&runs);
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it runs on as the build it is, with nothing to prove"
    );
    assert_eq!(
        tern.linked(),
        Some(before),
        "its link names the build before"
    );
    assert_eq!(
        pointed::read(&tern.given.links),
        None,
        "nothing waits to be proved"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&json!(path), &json!("pointed back")),
        "its `taken` fact never says a build it doesn't run took: {fact}"
    );
    assert_eq!(
        fact["why"],
        json!(format!(
            "its node was started as {}, not as the build taken, so what starts it doesn't \
             start what its link names",
            runs.display()
        ))
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "and isn't restarted"
    );
}

#[test]
fn a_node_is_the_build_taken_as_a_program_within_it_or_one_its_mycelium_links_to() {
    let (mut tern, _, path) = restarted_on("ttt-mycelium");
    let wrapped = path.join("bin/.mycelium-wrapped");
    std::fs::write(&wrapped, "").expect("the program its mycelium starts");
    tern.given.runs = wrapped;
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "a program within the build is the build's"
    );

    let (mut tern, _, path) = restarted_on("uuu-mycelium");
    let elsewhere = tern.dir.path().join("elsewhere");
    std::fs::rename(path.join("bin/mycelium"), &elsewhere).expect("its program is elsewhere");
    std::os::unix::fs::symlink(&elsewhere, path.join("bin/mycelium")).expect("and linked to");
    tern.given.runs = elsewhere;
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "the program its bin/mycelium links to is the build's"
    );
}

#[test]
fn a_link_that_cant_be_pointed_back_is_left_and_the_node_runs_on() {
    let (tern, _, path) = restarted_on("sss-mycelium");
    assert!(matches!(started::started(&tern.given), Started::Proving(_)));
    // A folder that holds something sits where a new link is made.
    let stuck = tern.given.links.join(".mycelium.new");
    std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it runs on, rather than end to be started on the same build again"
    );
    assert_eq!(
        tern.linked(),
        Some(path.clone()),
        "its link names the build still"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"], &fact["why"]),
        (
            &json!(path),
            &json!("unproved"),
            &json!(format!("{STARTED_TWICE}{LINK_STAYS}"))
        ),
        "its `taken` fact says the build stands unproved, not an ending that didn't happen: \
         {fact}"
    );
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "and its trial is over, so the next take isn't refused for it"
    );
    assert_eq!(started::started(&tern.given), Started::Standing);
}

// A node restarted here would start on the same build, whose link still
// names it, and find its trial still open.
#[tokio::test]
async fn a_build_failing_its_health_whose_link_cant_be_pointed_back_stands_unproved() {
    let (tern, before, path) = restarted_on("ttt-mycelium");
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held");
    // The build before stood unproved, and is said to still (round
    // 000021: P3, P5).
    let unproved = tern.links().join("mycelium.unproved");
    std::os::unix::fs::symlink(&before, &unproved).expect("said of the build before");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    // A folder that holds something sits where a new link is made.
    let stuck = tern.given.links.join(".mycelium.new");
    std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    let health = async { Err("no node answers at work.sock".to_owned()) };
    let taken = started::settle(&tern.given, &was, health).await;
    let why = format!("its health failed: no node answers at work.sock{LINK_STAYS}");
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("unproved", Some(why.as_str())),
        "it answers that the build stands unproved"
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "its node isn't asked to restart, which would start the same build again"
    );
    assert_eq!(
        tern.linked(),
        Some(path.clone()),
        "its link names the build still"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"], &fact["why"]),
        (&json!(path), &json!("unproved"), &json!(why)),
        "its `taken` fact says so, so whoever asked isn't left waiting: {fact}"
    );
    assert_eq!(
        std::fs::read_link(&unproved).ok(),
        Some(path.clone()),
        "what said another build stands unproved says this one does now"
    );
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "its trial is over"
    );
    assert!(
        beside(&tern, "mycelium.taken"),
        "the build its node runs on as is held still"
    );
    // Once what was in the way is gone, the next build is taken.
    std::fs::remove_dir_all(&stuck).expect("what was in the way goes");
    let next = tern.build("uuu-mycelium", true);
    let taken = here(&tern.given, &mycelium_at(&next)).await;
    assert!(taken.is_ok(), "a later take isn't refused: {taken:?}");
    assert_eq!(tern.linked(), Some(next), "and its link is pointed at it");
}

// Whatever pointed it away, the node runs a build its link doesn't
// name, so it never says that build took.
#[tokio::test]
async fn a_build_whose_link_was_pointed_away_before_its_health_passed_never_says_it_took() {
    let (tern, before, path) = restarted_on("www-mycelium");
    // The build before stands unproved, and its link is pointed back
    // to it (round 000021: P4).
    let unproved = tern.links().join("mycelium.unproved");
    std::os::unix::fs::symlink(&before, &unproved).expect("said of the build before");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let link = tern.given.links.join(pointed::LINK);
    let named = before.clone();
    let health = async move {
        // Another hand points the link back as its health is asked.
        std::fs::remove_file(&link).expect("the link is taken away");
        std::os::unix::fs::symlink(&named, &link).expect("and made to name the build before");
        Ok(())
    };
    let taken = started::settle(&tern.given, &was, health).await;
    let why = "its link was pointed away from it before its health passed";
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("pointed back", Some(why)),
        "it answers that it was pointed back"
    );
    assert_eq!(
        tern.linked(),
        Some(before.clone()),
        "its link is left as pointed"
    );
    assert_eq!(
        std::fs::read_link(&unproved).ok(),
        Some(before),
        "a pass of a build its link names no more proves nothing of the one it names"
    );
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "its trial is over"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"], &fact["why"]),
        (&json!(path), &json!("pointed back"), &json!(why)),
        "its `taken` fact never says a build its link doesn't name took: {fact}"
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        1,
        "its node is asked to restart, as the build its link names"
    );
}

#[test]
fn a_trial_whose_link_was_taken_away_since_is_let_go() {
    let (tern, _, _) = restarted_on("vvv-mycelium");
    std::fs::remove_file(tern.given.links.join(pointed::LINK)).expect("its link is taken away");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        !beside(&tern, "mycelium.was"),
        "nothing is on trial once the link is gone"
    );
    assert_eq!(tern.fact(), None);
}

#[tokio::test]
async fn a_machine_with_no_link_before_is_pointed_back_to_the_build_it_ran() {
    let mut tern = stood();
    let ran = tern.build("ooo-mycelium", true);
    tern.given.runs = ran.join("bin/mycelium");
    let path = tern.build("ppp-mycelium", true);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    tern.given.runs = path.join("bin/mycelium");
    assert!(matches!(started::started(&tern.given), Started::Proving(_)));
    assert!(matches!(
        started::started(&tern.given),
        Started::PointedBack(_)
    ));
    assert_eq!(
        tern.linked(),
        Some(ran),
        "its link names the build its node ran, its image's own"
    );
}

#[test]
fn a_machine_that_ran_no_build_of_its_store_is_pointed_back_to_no_link() {
    let mut tern = stood();
    let path = tern.build("mmm-mycelium", true);
    // Pointed as a take did before one was refused such a machine, so
    // a link one left then still has its way back.
    pointed::point(tern.links(), &path, None, (false, &Onward::No)).expect("it is pointed");
    tern.given.runs = path.join("bin/mycelium");
    assert!(matches!(started::started(&tern.given), Started::Proving(_)));
    assert!(matches!(
        started::started(&tern.given),
        Started::PointedBack(_)
    ));
    assert_eq!(
        tern.linked(),
        None,
        "its link is taken away, so its unit starts what it started before"
    );
}

#[tokio::test]
async fn a_nodes_own_health_is_its_socket_answering_its_machines_and_sessions() {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("work.sock");
    assert!(
        started::answers(socket.clone())
            .await
            .is_err_and(|why| why.starts_with("no node answers at")),
        "no node there fails it"
    );
    let listener = tokio::net::UnixListener::bind(&socket).expect("a node listens");
    let node = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("it is asked");
        let (reading, mut writing) = stream.into_split();
        let mut lines = BufReader::new(reading).lines();
        let mut asked = Vec::new();
        while let Some(line) = lines.next_line().await.expect("it reads") {
            let request: Request = serde_json::from_str(&line).expect("a request");
            let reply: Reply = match &request {
                Request::Machines => Ok(Response::Machines(Vec::new())),
                Request::Sessions => Ok(Response::Sessions(Vec::new())),
                other => Err(format!("{other:?} isn't its health")),
            };
            asked.push(request);
            let mut said = serde_json::to_vec(&reply).expect("a reply");
            said.push(b'\n');
            writing.write_all(&said).await.expect("it answers");
        }
        asked
    });
    assert_eq!(started::answers(socket).await, Ok(()));
    assert_eq!(
        node.await.expect("the node ends"),
        [Request::Machines, Request::Sessions],
        "it is asked what `mycelium health` asks"
    );
}
