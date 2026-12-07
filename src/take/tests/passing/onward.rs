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

/// Lays beside `tern`'s link what a take that asked onward of the
/// build at `path` leaves there: the word, naming the build.
fn word_of(tern: &Stood, path: &Path) {
    std::os::unix::fs::symlink(path, tern.given.links.join("mycelium.onward"))
        .expect("the word is laid");
}

/// What a node's log says of a build it proved whose take asked for
/// no passing.
fn unasked(path: &Path) -> String {
    format!(
        "take passed on no further: mycelium at {}, which this node proved: its take asked \
         for no passing, and a build goes onward only where its take asks",
        path.display()
    )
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
    word_of(&tern, &path);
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
    word_of(&tern, &path);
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
    assert_eq!(
        std::fs::read_link(tern.links().join("mycelium.onward")).ok(),
        Some(path),
        "what it asked is kept beside the link, naming the build it asked it of, for the \
         node that starts as that build"
    );

    // A take says so only for itself: what an earlier one left there
    // is taken away by one that asks for no passing.
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    word_of(&tern, &before);
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "a take that asks for no passing leaves no word of one"
    );
}

// Our council 000133, F8, 7 December 2026: each half of the word's way
// was shown, the take laying it and the proof reading it, and nothing
// showed one take carry it from the one to the other.
#[tokio::test]
async fn a_take_that_asked_onward_is_told_to_its_node_once_its_build_proves() {
    let mut tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &onward(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");

    // The node that starts as the build taken.
    tern.given.runs = path.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    assert_eq!(
        told(&tern.given).await,
        Some(onward(&path)),
        "its node is told of the take as it was asked"
    );
}

// Our council 000131, F1, 7 December 2026: the word was an empty
// file, so it named no build. A node of a build older than the word
// neither lays it nor takes it away: one asked onward onto such a
// build left the word standing, and the next build taken there, by a
// take that asked for no passing, read it as its own and went onward
// to every room. The word names the build it was said of, and counts
// for no other.
#[tokio::test]
async fn a_word_said_of_another_build_sends_this_one_no_further() {
    // What an older node leaves standing through a take of its own:
    // the word of the build it ran before, and one that names nothing.
    for named in [true, false] {
        let (tern, before, path) = restarted_on("jjj-mycelium");
        if named {
            word_of(&tern, &before);
        } else {
            std::fs::write(tern.given.links.join("mycelium.onward"), "").expect("a file");
        }
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
        assert_eq!(taken.ended, "took", "the build stands");
        assert_eq!(
            told(&tern.given).await,
            None,
            "its node is told nothing of a build nobody asked onward (named: {named})"
        );
        assert_eq!(
            said_of_passing().last(),
            Some(&unasked(&path)),
            "and its log says why"
        );
    }
}

// Our council 000131, F19: the word was seen let go only where the
// proof passed. A trial that fails takes it too, and tells its node
// nothing, so a build pointed back from goes to no room.
#[tokio::test]
async fn a_trial_that_fails_takes_its_word_with_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    word_of(&tern, &path);
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let failed = async { Err("no answer".to_owned()) };
    let taken = started::settle(&tern.given, &was, failed).await;
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "and the word goes with the trial it was said of"
    );
}

// Our council 000133, F9: and so does one a second start ends, which
// points back before any health is asked.
#[test]
fn a_trial_started_twice_takes_its_word_with_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    word_of(&tern, &path);
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "its first start proves it"
    );
    assert!(
        matches!(started::started(&tern.given), Started::PointedBack(_)),
        "its second points back"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "and the word goes with the trial it was said of"
    );
}

// The same finding: a build on trial keeps the word its own take said.
// A room beside that passes the same build on, saying onward, is
// answered that it is on trial and adds nothing, so a sibling can't
// turn a take of the one machine into a passing.
#[tokio::test]
async fn a_build_on_trial_gains_no_word_from_a_take_passed_on_after() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("asked of the one machine, it is taken");
    let said = passed_here(&tern.given, &onward(&path))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "on trial");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the trial stands as its own take asked it"
    );
}

// And a word that stands where no take waits to be proved is read by
// nothing: a start there proves no build, so none goes onward.
#[tokio::test]
async fn a_word_beside_a_link_with_no_take_to_prove_is_read_by_nothing() {
    let tern = stood();
    let path = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    word_of(&tern, &path);
    assert!(
        matches!(started::started(&tern.given), Started::Standing),
        "no take waits to be proved"
    );
    assert_eq!(
        told(&tern.given).await,
        None,
        "and its node is told nothing"
    );
}
