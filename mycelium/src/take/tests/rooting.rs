//! What nix holds for a node: the build its link named before the last
//! take, and the build taken last. A build that is refused changes
//! neither, and is held by nothing once it is.

use super::started::Started;
use super::*;

/// What the root called `name` beside `tern`'s link names.
fn rooted(tern: &Stood, name: &str) -> Option<PathBuf> {
    std::fs::read_link(tern.given.links.join(name)).ok()
}

#[tokio::test]
async fn a_build_refused_leaves_what_nix_holds_as_it_was() {
    let mut tern = stood();
    let first = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&first, tern.links().join(pointed::LINK)).expect("its link");
    let second = tern.build("bbb-mycelium", true);
    here(&tern.given, &mycelium_at(&second))
        .await
        .expect("the second is taken");
    pointed::proven(&tern.given.links).expect("and proves itself");
    tern.given.runs = second.join("bin/mycelium");

    let refused = [
        // By nix, which finds it unsigned.
        tern.build("ccc-unsigned-mycelium", true),
        // By the floor, once nix has found it signed.
        tern.build_at("ddd-mycelium", true, Some("999\n")),
        // By what it says of itself, last of all.
        tern.build("eee-mycelium", false),
    ];
    for path in refused {
        here(&tern.given, &mycelium_at(&path))
            .await
            .expect_err("it is refused");
        assert_eq!(
            rooted(&tern, pointed::BEFORE),
            Some(first.clone()),
            "the build before the one running is held still, after {}",
            path.display()
        );
        assert_eq!(
            rooted(&tern, pointed::TAKEN),
            Some(second.clone()),
            "as is the build running, and not {}",
            path.display()
        );
        assert_eq!(
            rooted(&tern, pointed::FETCHED),
            None,
            "and nothing holds {} once it is refused",
            path.display()
        );
    }
    assert_eq!(tern.linked(), Some(second), "the link names what it did");
}

#[tokio::test]
async fn a_build_taken_is_held_with_the_build_before_it_and_by_nothing_else() {
    let tern = stood();
    let first = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&first, tern.links().join(pointed::LINK)).expect("its link");
    let second = tern.build("bbb-mycelium", true);
    here(&tern.given, &mycelium_at(&second))
        .await
        .expect("the second is taken");
    assert_eq!(rooted(&tern, pointed::BEFORE), Some(first));
    assert_eq!(rooted(&tern, pointed::TAKEN), Some(second));
    assert_eq!(
        rooted(&tern, pointed::FETCHED),
        None,
        "what held it while it was checked is let go"
    );
}

#[tokio::test]
async fn a_take_whose_link_cant_be_pointed_leaves_what_nix_holds_as_it_was() {
    let mut tern = stood();
    // A folder that holds something sits where a link is written before
    // it is moved into place, so no link can be pointed.
    let stuck = tern.links().join(".mycelium.new");
    let in_the_way = || std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    in_the_way();
    let first = tern.build("aaa-mycelium", true);
    here(&tern.given, &mycelium_at(&first))
        .await
        .expect_err("its link can't be pointed");
    assert_eq!(
        (
            rooted(&tern, pointed::BEFORE),
            rooted(&tern, pointed::TAKEN)
        ),
        (None, None),
        "a node's first take, refused, leaves nothing held"
    );
    std::fs::remove_dir_all(&stuck).expect("the way is cleared");
    let second = tern.build("bbb-mycelium", true);
    for path in [&first, &second] {
        here(&tern.given, &mycelium_at(path))
            .await
            .expect("it is taken");
        pointed::proven(&tern.given.links).expect("and proves itself");
        tern.given.runs = path.join("bin/mycelium");
    }

    in_the_way();
    let third = tern.build("ccc-mycelium", true);
    here(&tern.given, &mycelium_at(&third))
        .await
        .expect_err("its link can't be pointed");
    assert_eq!(
        (
            rooted(&tern, pointed::BEFORE),
            rooted(&tern, pointed::TAKEN)
        ),
        (Some(first), Some(second.clone())),
        "the build before and the build running are held as they were"
    );
    assert_eq!(rooted(&tern, pointed::FETCHED), None);
    assert_eq!(
        tern.linked(),
        Some(second),
        "and the link names what it did"
    );
}

/// A node that took two builds, the second running, and was then asked
/// a third whose link couldn't be pointed, with `root` unable to be
/// put back: a folder that holds something sits where a link is
/// written, and another where `root` is written back. Answers the
/// node, the build it runs, the build asked, and where `root` is
/// written back.
async fn unmade_with_stuck(root: &str) -> (Stood, PathBuf, PathBuf, PathBuf) {
    let mut tern = stood();
    let first = tern.build("aaa-mycelium", true);
    let second = tern.build("bbb-mycelium", true);
    for path in [&first, &second] {
        here(&tern.given, &mycelium_at(path))
            .await
            .expect("it is taken");
        pointed::proven(&tern.given.links).expect("and proves itself");
        tern.given.runs = path.join("bin/mycelium");
    }
    let back = tern.links().join(format!(".{root}.back"));
    for stuck in [&tern.links().join(".mycelium.new"), &back] {
        std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    }
    let third = tern.build("ccc-mycelium", true);
    here(&tern.given, &mycelium_at(&third))
        .await
        .expect_err("its link can't be pointed");
    assert_eq!(tern.linked(), Some(second.clone()), "the link names it");
    (tern, second, third, back)
}

/// Whether the log holds a line that opens with `opening`.
fn said_opening(opening: &str) -> bool {
    crate::lines::said()
        .iter()
        .any(|line| line.starts_with(opening))
}

// Our council 000137, F1, 7 December 2026: a take that isn't made put
// the root of the build before back first. Until the root of the
// build taken followed, the build the node runs was held by neither,
// and for good where that one couldn't be put back; and a mark laid
// while nix holds a passed build made of this an ordinary path.
// Our council 000141, F2: one line said both roots' failures, and of
// the root of the build taken it said "what nix holds beside it is
// left as it stands", which names neither root nor how long.
#[tokio::test]
async fn a_root_that_cant_be_put_back_leaves_the_build_running_held() {
    let (tern, second, third, back) = unmade_with_stuck(pointed::TAKEN).await;
    let held = [pointed::BEFORE, pointed::TAKEN].map(|root| rooted(&tern, root));
    assert!(
        held.contains(&Some(second.clone())),
        "the build the node runs is held by a root still: {held:?}"
    );
    let left = format!(
        "mycelium: {} isn't put back as it was before a take that wasn't made, so it and {} \
         stand as that take left them until one that is made moves them: ",
        tern.links().join(pointed::TAKEN).display(),
        tern.links().join(pointed::BEFORE).display()
    );
    assert!(
        said_opening(&left),
        "and the log says which roots stand as the take left them: {:?}",
        crate::lines::said()
    );

    // The same council, F7: nothing showed the room whole again once
    // what was in the way is gone. The next take is made, and nix
    // holds its build and the build the node ran.
    for stuck in [&tern.links().join(".mycelium.new"), &back] {
        std::fs::remove_dir_all(stuck).expect("what was in the way goes");
    }
    here(&tern.given, &mycelium_at(&third))
        .await
        .expect("it is taken");
    assert_eq!(
        [pointed::TAKEN, pointed::BEFORE].map(|root| rooted(&tern, root)),
        [Some(third), Some(second)],
        "the roots name the build taken and the build before it"
    );
}

// Our council 000141, F2 and F11: where the root of the build before
// is the one that can't be put back, the other is back already, and
// the one line said of both that what nix holds "is left as it
// stands", so whoever read it couldn't tell which root to look at.
#[tokio::test]
async fn a_root_of_the_build_before_that_cant_be_put_back_is_said_for_itself() {
    let (tern, second, _, _) = unmade_with_stuck(pointed::BEFORE).await;
    assert_eq!(
        [pointed::TAKEN, pointed::BEFORE].map(|root| rooted(&tern, root)),
        [Some(second.clone()), Some(second)],
        "the root of the build taken is back, and the other names the build it runs still"
    );
    let left = format!(
        "mycelium: {} isn't put back as it was before a take that wasn't made, and stands as \
         that take left it until one that is made moves it; {} is back as it was: ",
        tern.links().join(pointed::BEFORE).display(),
        tern.links().join(pointed::TAKEN).display()
    );
    assert!(
        said_opening(&left),
        "the log says which root stands, and that the other is back: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_build_this_node_took_is_never_left_for_nix_to_collect() {
    let mut tern = stood();
    // One nix won't hold as the build before another.
    let first = tern.build("unheld-mycelium", true);
    here(&tern.given, &mycelium_at(&first))
        .await
        .expect("the first is taken");
    pointed::proven(&tern.given.links).expect("and proves itself");
    tern.given.runs = first.join("bin/mycelium");
    let second = tern.build("bbb-mycelium", true);
    let refused = here(&tern.given, &mycelium_at(&second))
        .await
        .expect_err("holding the second would leave the first held by nothing");
    assert!(
        refused.contains("is the build this node took last") && refused.contains("isn't taken"),
        "it says why: {refused}"
    );
    assert_eq!(
        (rooted(&tern, pointed::TAKEN), tern.linked()),
        (Some(first.clone()), Some(first)),
        "the build it runs is held and linked as it was"
    );
    assert_eq!(pointed::read(&tern.given.links), None, "and no take waits");

    // A link a hand pointed may name what nix can't hold, and held it
    // by nothing before: a take goes on from it.
    let by_hand = tern.build("unheld-by-hand-mycelium", true);
    let link = tern.links().join(pointed::LINK);
    std::fs::remove_file(&link).expect("the link is taken away");
    std::os::unix::fs::symlink(&by_hand, &link).expect("and pointed by hand");
    let older = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&older, tern.links().join(pointed::BEFORE))
        .expect("what an older take held as the build before");
    tern.given.runs = by_hand.join("bin/mycelium");
    here(&tern.given, &mycelium_at(&second))
        .await
        .expect("the second is taken from a link pointed by hand");
    assert_eq!(rooted(&tern, pointed::TAKEN), Some(second));
    assert_eq!(
        rooted(&tern, pointed::BEFORE),
        None,
        "nothing is held as the build before, since nix holds no build the link named: \
         the way back by hand would lead to an older take's build"
    );
}

// After a point-back the root of the build before is all that holds
// the build the node runs, so a take that can't make it again leaves it.
#[tokio::test]
async fn a_build_held_only_as_the_build_before_stays_held_where_nix_cant_hold_it_again() {
    let mut tern = stood();
    let first = tern.build("unheld-mycelium", true);
    for name in [pointed::LINK, pointed::BEFORE] {
        std::os::unix::fs::symlink(&first, tern.links().join(name)).expect("as a point-back left");
    }
    tern.given.runs = first.join("bin/mycelium");
    let second = tern.build("bbb-mycelium", true);
    here(&tern.given, &mycelium_at(&second))
        .await
        .expect("the second is taken, since this node's last take holds nothing");
    assert_eq!(
        (
            rooted(&tern, pointed::BEFORE),
            rooted(&tern, pointed::TAKEN)
        ),
        (Some(first), Some(second)),
        "the build it ran is held as the build before, as it was, and the second as taken"
    );
}

#[tokio::test]
async fn a_build_nix_cant_hold_as_the_one_taken_leaves_what_nix_holds_as_it_was() {
    let mut tern = stood();
    let first = tern.build("aaa-mycelium", true);
    let second = tern.build("bbb-mycelium", true);
    for path in [&first, &second] {
        here(&tern.given, &mycelium_at(path))
            .await
            .expect("it is taken");
        pointed::proven(&tern.given.links).expect("and proves itself");
        tern.given.runs = path.join("bin/mycelium");
    }
    // It passes every check, and nix then holds the build the link
    // names as the build before, but not this one as the build taken.
    let third = tern.build("ccc-unrooted-mycelium", true);
    let refused = here(&tern.given, &mycelium_at(&third))
        .await
        .expect_err("nix can't hold it");
    assert!(
        refused.starts_with(&format!("nix couldn't hold {}", third.display())),
        "it says why: {refused}"
    );
    let held_before = format!(
        "nix-store --add-root {} --realise {}",
        tern.given.links.join(pointed::BEFORE).display(),
        second.display()
    );
    assert!(
        tern.asked_of_nix().contains(&held_before),
        "the root of the build before had moved by then: {:?}",
        tern.asked_of_nix()
    );
    assert_eq!(
        (
            rooted(&tern, pointed::BEFORE),
            rooted(&tern, pointed::TAKEN)
        ),
        (Some(first), Some(second.clone())),
        "the build before and the build running are held as they were"
    );
    assert_eq!(rooted(&tern, pointed::FETCHED), None);
    assert_eq!(
        tern.linked(),
        Some(second),
        "and the link names what it did"
    );
    assert_eq!(pointed::read(&tern.given.links), None, "and no take waits");
}

#[test]
fn a_root_left_by_a_check_its_node_was_stopped_in_is_let_go_at_the_next_start() {
    let tern = stood();
    let path = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::FETCHED)).expect("left held");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert_eq!(
        rooted(&tern, pointed::FETCHED),
        None,
        "no check runs as a node starts, so what one held is held no more"
    );
}
