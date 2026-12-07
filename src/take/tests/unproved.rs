//! A build that stands unproved: tried again whenever it is taken,
//! until a trial passes, whatever was taken meanwhile.

use std::sync::atomic::Ordering;

use super::proving::{beside, restarted_on};
use super::started::Started;
use super::*;

/// What follows why a build tried again should have been pointed
/// back, where it was the build before that trial too.
const NONE_BEFORE: &str =
    "; it was the build before this trial too, so there is no build to point back to";

/// A build its link named before its trial too, held by nix, as its
/// start tries it again: where it stands, the build and its trial.
fn tried_again(name: &str) -> (Stood, PathBuf, pointed::Was) {
    let mut tern = stood();
    let path = tern.build(name, true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held by nix");
    pointed::point(&tern.given.links, &path, None, (false, &Onward::No))
        .expect("its link is pointed");
    tern.given.runs = path.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its start tries it again");
    };
    (tern, path, was)
}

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
        onward: Onward::No,
        named: false,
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
    // What says it stands unproved is left as it stands, never taken
    // away to be written again (round 000021: P6, P9).
    let written = || {
        let said = std::fs::symlink_metadata(tern.links().join("mycelium.unproved"));
        said.and_then(|said| said.modified()).ok()
    };
    let first = written();
    assert!(first.is_some(), "it is said to stand unproved");
    let health = async { Err("no node answers at work.sock".to_owned()) };
    let taken = started::settle(&tern.given, &was, health).await;
    let why = format!("its health failed: no node answers at work.sock{NONE_BEFORE}");
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("unproved", Some(why.as_str())),
        "failing again it stands unproved still, and says what it could be pointed back to"
    );
    assert_eq!(written(), first, "what said so is left as it was written");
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

// A build tried again was pointed back to itself, which let go nix's
// root of it as of a build pointed back from, while its link named it
// still, and let its trial go before what says it stands unproved was
// written; and one taken where no link was, the build its node ran,
// was said to have been named by a link (round 000021: P1, P8, P10,
// P11, P13).
#[tokio::test]
async fn a_build_tried_again_that_fails_is_left_as_taken_and_held_by_nix_still() {
    let health = || async { Err("no node answers at work.sock".to_owned()) };
    let why = format!("its health failed: no node answers at work.sock{NONE_BEFORE}");
    let unproved = |tern: &Stood| std::fs::read_link(tern.links().join("mycelium.unproved")).ok();

    // One its link named before its trial too.
    let (tern, path, was) = tried_again("ppp-mycelium");
    let taken = started::settle(&tern.given, &was, health()).await;
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("unproved", Some(why.as_str())),
        "it stands unproved"
    );
    assert_eq!(
        std::fs::read_link(tern.links().join(pointed::TAKEN)).ok(),
        Some(path.clone()),
        "nix holds the build its link names still, which was pointed back from nowhere"
    );
    assert_eq!(
        (tern.linked(), unproved(&tern)),
        (Some(path.clone()), Some(path)),
        "its link names it, and what is beside the link says it stands unproved"
    );
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "its trial is over"
    );
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0, "and none restarts");

    // One tried again whose link another hand pointed away as it
    // failed: the link is left as pointed, and neither its trial nor
    // nix's root of it is (round 000027: T1, T6, T10, T15).
    let (tern, _, was) = tried_again("rrr-mycelium");
    let other = tern.build("sss-mycelium", true);
    let link = tern.links().join(pointed::LINK);
    let moved = async {
        std::fs::remove_file(&link).expect("its link goes");
        std::os::unix::fs::symlink(&other, &link).expect("it is pointed away");
        Err("no node answers at work.sock".to_owned())
    };
    let taken = started::settle(&tern.given, &was, moved).await;
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        (
            "pointed back",
            Some(
                "its health failed: no node answers at work.sock; its link was pointed away \
                 from it meanwhile, and is left as it was pointed"
            )
        ),
        "it stands no more, and says whose link it is now"
    );
    assert_eq!(
        (tern.linked(), unproved(&tern)),
        (Some(other), None),
        "its link is left as the other hand pointed it, and nothing stands unproved"
    );
    assert!(
        !beside(&tern, "mycelium.was") && !beside(&tern, "mycelium.started"),
        "its trial is over, so the build its link names now is pointed back from by no start"
    );
    assert!(
        !beside(&tern, pointed::TAKEN),
        "nix's root of a build its link names no more is let go"
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        1,
        "and it restarts, as what its link names"
    );

    // One taken where no link was: the build its node ran, which
    // nix's root of the build taken alone holds.
    let mut tern = stood();
    let path = tern.build("qqq-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::TAKEN)).expect("held by nix");
    pointed::point(&tern.given.links, &path, Some(&path), (false, &Onward::No))
        .expect("its link is pointed");
    tern.given.runs = path.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, health()).await;
    assert_eq!(
        (taken.ended.as_str(), taken.why.as_deref()),
        ("unproved", Some(why.as_str())),
        "it stands unproved, and no link is said to have named it before"
    );
    assert_eq!(
        std::fs::read_link(tern.links().join(pointed::TAKEN)).ok(),
        Some(path.clone()),
        "nix holds it still, by the one root it has"
    );
    assert_eq!(
        (tern.linked(), unproved(&tern)),
        (Some(path.clone()), Some(path)),
        "its link names it, and what is beside the link says it stands unproved"
    );
    assert!(!beside(&tern, "mycelium.was"), "its trial is over");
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
