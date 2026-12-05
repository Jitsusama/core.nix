//! A build that stands unproved: tried again whenever it is taken,
//! until a trial passes, whatever was taken meanwhile.

use std::sync::atomic::Ordering;

use super::proving::{beside, restarted_on};
use super::started::Started;
use super::*;

/// What follows why a build tried again should have been pointed
/// back, where its link named it before that trial too.
const NONE_BEFORE: &str =
    "; its link named it before this trial too, so there is no build to point back to";

// That a build stands unproved was said by the `taken` fact alone,
// which holds one ending: whatever was taken since wrote over it, and
// the build, taken again, answered that it took with no trial (round
// 000012 on #1012: F1, F8, F14, F20).
#[tokio::test]
async fn a_build_that_stands_unproved_is_tried_again_whatever_was_taken_since() {
    let (mut tern, _, path) = restarted_on("vvv-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    // A folder that holds something sits where a new link is made.
    let stuck = tern.given.links.join(".mycelium.new");
    std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    let health = async { Err("no node answers at work.sock".to_owned()) };
    let taken = started::settle(&tern.given, &was, health).await;
    assert_eq!(taken.ended, "unproved", "it stands unproved");
    std::fs::remove_dir_all(&stuck).expect("what was in the way goes");

    // Another build taken since fails its health and is pointed back
    // to it, so the fact says how that one ended.
    let other = tern.build("www-mycelium", true);
    let said = here(&tern.given, &mycelium_at(&other)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    tern.given.runs = other.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its start proves the other");
    };
    tern.given.taking.notify_one();
    let health = async { Err("no node answers at work.sock".to_owned()) };
    let taken = started::settle(&tern.given, &was, health).await;
    assert_eq!(taken.ended, "pointed back", "the other is pointed back");
    assert_eq!(tern.linked(), Some(path.clone()), "to the build unproved");
    tern.given.runs = path.join("bin/mycelium");
    // And a harness taken since, whose ending is the fact now.
    let harness = Take {
        kind: Kind::Harness,
        path: tern.path("xxx-harness"),
    };
    keep(&tern.given.kept, &Taken::now(&harness, TOOK, None));

    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said.expect("it is taken")["ended"],
        "restarting",
        "a build that stands unproved is tried again, whatever the fact says since"
    );
    // Tried again and failing again, it stands unproved still, with
    // no build before it to point back to (round 000019: L18, L19).
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its start tries it again");
    };
    tern.given.taking.notify_one();
    let health = async { Err("no node answers at work.sock".to_owned()) };
    let taken = started::settle(&tern.given, &was, health).await;
    let why = format!("its health failed: no node answers at work.sock{NONE_BEFORE}");
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("unproved", Some(why.as_str())),
        "failing again it stands unproved still, and says what it could be pointed back to"
    );
    keep(&tern.given.kept, &Taken::now(&harness, TOOK, None));
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said.expect("it is taken")["ended"],
        "restarting",
        "and is tried once more when taken after that"
    );
    // Tried again and its health passing, it is proved, and stands.
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its start proves it");
    };
    tern.given.taking.notify_one();
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "its health passed");
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said.expect("it is answered")["ended"],
        "took",
        "once proved it is tried no more"
    );
}

// What says a build stands unproved outlasts every take, so one left
// naming a build the link names no more, by a pass that couldn't
// remove it, must neither have the standing build tried again nor
// outlast the next pass (round 000019: L4, L12, L20).
#[tokio::test]
async fn what_says_another_build_stands_unproved_tries_nothing_and_goes_at_the_next_pass() {
    let (mut tern, before, path) = restarted_on("yyy-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "its health passed");
    std::os::unix::fs::symlink(&before, tern.links().join("mycelium.unproved"))
        .expect("left behind");
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said.expect("it is answered")["ended"],
        "took",
        "what is said of another build is no word on the build that stands"
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "so its node isn't restarted to try it"
    );

    let next = tern.build("zzz-mycelium", true);
    let said = here(&tern.given, &mycelium_at(&next)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    tern.given.runs = next.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its start proves the next");
    };
    tern.given.taking.notify_one();
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "its health passed");
    assert!(
        !beside(&tern, "mycelium.unproved"),
        "a pass lets go of what was said of a build its link names no more"
    );
}
