//! A provider's program is asked to stop a machine it made, by its
//! place and told who asks, and what it says where it refuses is
//! passed on in its own words.

use std::fs;

use super::provider;
use crate::made::stop;

// A provider is asked to stop a machine as it is asked to start one
// again: `PROGRAM stop PLACE`, told who asks, and a stop that ends
// well says nothing more.
#[tokio::test]
async fn a_provider_is_asked_to_stop_a_place_and_told_who_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = dir.path().join("asked");
    let program = provider(
        dir.path(),
        &format!("echo \"$1 $2 $MYCELIUM_ASKER\" >> '{}'", asked.display()),
    );
    stop(&program, "osprey-place", "TERN01")
        .await
        .expect("the provider stopped it");
    assert_eq!(
        fs::read_to_string(&asked).expect("its provider was asked"),
        "stop osprey-place TERN01\n",
        "its provider is asked to stop its place, told who asks"
    );
}

// A provider stops a machine only for whom it serves, so a stop it
// refuses is said with its own words, and one that can't be run is
// said as that: neither reads as a machine stopped.
#[tokio::test]
async fn a_stop_its_provider_refuses_is_said_in_the_providers_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let program = provider(
        dir.path(),
        "echo 'osprey-place is not yours to stop' >&2\nexit 1",
    );
    let refused = stop(&program, "osprey-place", "unknown")
        .await
        .expect_err("the provider refused");
    assert!(
        refused.contains("stop osprey-place ended")
            && refused.contains("osprey-place is not yours to stop"),
        "the refusal says what was asked and the provider's words: {refused}"
    );
    let nowhere = dir.path().join("no-such-program").display().to_string();
    let unrun = stop(&nowhere, "osprey-place", "unknown")
        .await
        .expect_err("no program is there");
    assert!(
        unrun.contains("stop couldn't run"),
        "a program that isn't there is said as one that couldn't run: {unrun}"
    );
}
