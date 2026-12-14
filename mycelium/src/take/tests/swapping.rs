//! Two builds of one revision aren't swapped between two machines.
//!
//! The floor takes a build of the revision the node runs, so that the
//! machine that made another can move it sideways. Once a take crosses
//! from either end of a link, two machines that each ran a build of one
//! revision would each take the other's, prove it and pass it back,
//! without end. So a machine passed another build of the revision it
//! runs keeps its own, and says so as its answer.

use super::*;

/// A machine whose node runs a build of its store at revision 2000,
/// that build, and another in its store that says `revision`.
fn running_beside(revision: &str) -> (Stood, PathBuf, PathBuf) {
    let mut tern = stood();
    let ran = tern.build_at("aaa-running", true, Some("2000\n"));
    tern.given.runs = ran.join("bin/mycelium");
    let other = tern.build_at("bbb-other", true, Some(revision));
    (tern, ran, other)
}

#[tokio::test]
async fn a_machine_passed_another_build_of_the_revision_it_runs_keeps_its_own() {
    let (tern, ran, same) = running_beside("2000\n");
    let said = passed_here(&tern.given, &mycelium_at(&same))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "kept its own");
    assert_eq!(
        said["why"],
        format!(
            "{} is revision 2000, the revision of the build this node runs, {}: a machine \
             passed another build of the revision it runs keeps its own",
            same.display(),
            ran.display()
        )
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
    assert_eq!(tern.fact(), None, "and no fact is kept of it");
    assert!(
        !tern.given.links.join(pointed::FETCHED).exists(),
        "nor is the build held by a root of the node's"
    );
    // Our council 000126: it is kept only once nix found it signed,
    // since until then the file its revision is said in is anyone's.
    let asked = tern.asked_of_nix();
    let fetched = format!(
        "nix-store --add-root {} --realise {}",
        tern.given.links.join(pointed::FETCHED).display(),
        same.display()
    );
    assert_eq!(
        asked.first(),
        Some(&fetched),
        "the build is fetched first: {asked:?}"
    );
    assert!(
        asked.contains(&signing::asked_by_key(&same)),
        "and held to the node's key before its revision is read: {asked:?}"
    );

    let (tern, _, unsigned) = {
        let mut tern = stood();
        let ran = tern.build_at("aaa-running", true, Some("2000\n"));
        tern.given.runs = ran.join("bin/mycelium");
        let unsigned = tern.build_at("bbb-unsigned-other", true, Some("2000\n"));
        (tern, ran, unsigned)
    };
    assert_eq!(
        passed_here(&tern.given, &mycelium_at(&unsigned)).await,
        Err(format!(
            "nix couldn't find signed {0}: error: path '{0}' is untrusted",
            unsigned.display()
        )),
        "one nix doesn't find signed is refused as any is, whatever revision it says"
    );
}

#[tokio::test]
async fn only_another_build_of_the_revision_it_runs_is_kept_from_the_machine_that_passed_it() {
    let (tern, _, same) = running_beside("2000\n");
    let said = passed_here(&tern.given, &mycelium_at(&same))
        .await
        .expect("it is answered");
    assert_eq!(said["ended"], "kept its own", "one of its revision is kept");

    let (tern, _, newer) = running_beside("2001\n");
    let said = passed_here(&tern.given, &mycelium_at(&newer))
        .await
        .expect("a newer build passed on is taken");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(tern.linked(), Some(newer));

    // The very build it runs is no other build: a node that runs it
    // by no link of its own, as one its image started does, is
    // pointed at it as by any take.
    let (tern, ran, _) = running_beside("2000\n");
    let said = passed_here(&tern.given, &mycelium_at(&ran))
        .await
        .expect("the build it runs, passed on, is taken");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(tern.linked(), Some(ran));

    // What the machine that made this one asks it stays a take of that
    // build: a sideways move is its to make.
    let (tern, _, same) = running_beside("2000\n");
    let said = here(&tern.given, &mycelium_at(&same))
        .await
        .expect("a build of the same revision asked outright is taken");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(tern.linked(), Some(same));

    // A node that can't tell which build it runs takes none, passed
    // on or not.
    let (mut tern, _, same) = running_beside("2000\n");
    tern.given.runs = tern.dir.path().join("elsewhere/bin/mycelium");
    assert_eq!(
        passed_here(&tern.given, &mycelium_at(&same)).await,
        Err(floor::refused_unsaid(floor::RUNS_NO_BUILD, &same)),
        "it is told whole why it takes none"
    );
}
