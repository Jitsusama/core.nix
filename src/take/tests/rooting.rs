//! What nix holds for a node: the build its link named before the last
//! take, and the build taken last. A build that is refused changes
//! neither, and is held by nothing once it is.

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
