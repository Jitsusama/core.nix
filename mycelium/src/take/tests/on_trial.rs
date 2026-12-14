//! A build on trial that a machine beside this one passes on.
//!
//! One machine at a time is each passing node's own rule, and two
//! machines may prove one build and pass it on at once. A machine asked
//! the very build it has on trial would, refused, let its asker go on
//! to the next while this one's trial may yet fail. So it answers that
//! the build is on trial, and the asker waits for its `taken` fact as
//! it does for a machine that restarts.

use super::*;

#[tokio::test]
async fn a_machine_passed_the_build_it_has_on_trial_says_so_and_takes_nothing() {
    let tern = stood();
    let first = tern.build("ggg-mycelium", true);
    let second = tern.build("hhh-mycelium", true);
    here(&tern.given, &mycelium_at(&first))
        .await
        .expect("the first is taken");
    let asked = tern.asked_of_nix();
    let fact = tern.fact();

    let said = passed_here(&tern.given, &mycelium_at(&first))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "on trial");
    assert_eq!(
        said["why"],
        format!(
            "{} is on trial here already: the `taken` fact says how that ends",
            first.display()
        )
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        1,
        "it restarts no more"
    );
    assert_eq!(tern.asked_of_nix(), asked, "nix is asked nothing more");
    assert_eq!(tern.fact(), fact, "and the trial's fact is left as it was");

    // Another build waits as ever, passed on or not, and so does the
    // build on trial where the machine that made this one asks it.
    let waits = |path: &Path| {
        Err(format!(
            "the build taken last, {}, hasn't proved itself yet, so {} waits: ask again once \
             the `taken` fact says how that ended",
            first.display(),
            path.display()
        ))
    };
    assert_eq!(
        passed_here(&tern.given, &mycelium_at(&second)).await,
        waits(&second),
        "another build passed on waits"
    );
    assert_eq!(
        here(&tern.given, &mycelium_at(&first)).await,
        waits(&first),
        "the build on trial, asked outright, is refused as before"
    );
    let harness = Take {
        kind: Kind::Harness,
        path: first.clone(),
        onward: Onward::No,
        named: false,
    };
    assert_eq!(
        passed_here(&tern.given, &harness).await,
        waits(&first),
        "and so is a harness at its path"
    );
}
