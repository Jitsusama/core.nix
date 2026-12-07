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

// Our council 000137, F1, 7 December 2026: a take that isn't made put
// the root of the build before back first. Until the root of the
// build taken followed, the build the node runs was held by neither,
// and for good where that one couldn't be put back; and a mark laid
// while nix holds a passed build made of this an ordinary path.
#[tokio::test]
async fn a_root_that_cant_be_put_back_leaves_the_build_running_held() {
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
    // A folder that holds something sits where a link is written, so
    // none can be pointed, and another where the root of the build
    // taken is written back, so that root can't be.
    for stuck in [".mycelium.new", ".mycelium.taken.back"] {
        std::fs::create_dir_all(tern.links().join(stuck).join("kept"))
            .expect("a folder in the way");
    }
    let third = tern.build("ccc-mycelium", true);
    here(&tern.given, &mycelium_at(&third))
        .await
        .expect_err("its link can't be pointed");
    assert_eq!(tern.linked(), Some(second.clone()), "the link names it");
    let held = [pointed::BEFORE, pointed::TAKEN].map(|root| rooted(&tern, root));
    assert!(
        held.contains(&Some(second)),
        "the build the node runs is held by a root still: {held:?}"
    );
    let left = format!(
        "mycelium: {} isn't put back as it was before a take that wasn't made, so what nix \
         holds beside it is left as it stands: ",
        tern.links().join(pointed::TAKEN).display()
    );
    assert!(
        crate::lines::said()
            .iter()
            .any(|line| line.starts_with(&left)),
        "and the log says which root stands as the take left it: {:?}",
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
