//! A build goes onward only where its take asked: what a take that
//! says so lays beside the link, and what a proof does by it.

use super::super::proving::beside;
use super::*;

/// The take of the build of mycelium at `path` that asks for it to go
/// onward, read as it crosses a socket or a link.
fn onward(path: &Path) -> Take {
    serde_json::from_value(json!({"kind": "mycelium", "path": path, "onward": true}))
        .expect("a take reads")
}

// KP0L6A ae8eebc8, 6 December 2026: a proof passed its build on
// whoever asked its take and whatever they meant by it, and then no
// proof did, since a take had no word to ask a passing with. The word
// is `onward`, kept beside the link across the restart the take ends
// in: a proof tells its node only of a take that said it, and tells it
// the take as it was said, so each room asked is asked the same.
#[tokio::test]
async fn a_build_proved_goes_onward_where_its_take_asked_and_no_mark_holds_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    // What its take laid beside the link as it asked for the passing.
    std::fs::write(tern.given.links.join("mycelium.onward"), "").expect("the word is laid");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    assert_eq!(
        told(&tern.given).await,
        Some(onward(&path)),
        "its node is told of the proof, and of a take that goes onward"
    );
    assert_eq!(
        said_of_passing(),
        Vec::<String>::new(),
        "and its log says of no hold"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the word is let go with the trial it was said of"
    );

    // A room's own no stands over the word: the mark holds a build
    // whatever its take asked.
    let (tern, _, path) = restarted_on("kkk-mycelium");
    std::fs::write(tern.given.links.join("mycelium.onward"), "").expect("the word is laid");
    let mark = tern.given.links.join("mycelium.alone");
    std::fs::write(&mark, "").expect("the mark is laid");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands all the same");
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {}, which this node proved: {} stands, \
             and holds the build to this room",
            path.display(),
            mark.display()
        )],
        "and its log gives the mark as why"
    );
}

#[tokio::test]
async fn a_take_says_beside_the_link_that_it_goes_onward_only_where_it_asked() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &onward(&path)).await;
    assert_eq!(
        said.expect("it is taken")["ended"],
        "restarting",
        "the word decides nothing of whether the build is taken"
    );
    assert!(
        beside(&tern, "mycelium.onward"),
        "what it asked is kept beside the link for the node that starts as the build"
    );

    // A take says so only for itself: what an earlier one left there
    // is taken away by one that asks for no passing.
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    std::fs::write(tern.links().join("mycelium.onward"), "").expect("an earlier take's word");
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "a take that asks for no passing leaves no word of one"
    );
}
