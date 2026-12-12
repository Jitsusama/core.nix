//! The tests of the address a sprout's answer says: the one a session
//! of its start was present as when the node proved it, off the watch
//! that proves it, and none where two sessions say they are of it.
//!
//! The person, 10 December 2026: "i don't like how the mycelium
//! sprout command does not give me any output that helps me feed
//! things into the portal if i want to open up a buffer on it". The
//! portal opens a cell by its address. The node had it as it proved
//! the session present and answered without it, so the command had
//! only the words that join the hold.

use super::*;

#[tokio::test]
async fn a_sprout_answers_the_address_its_session_is_present_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let sprouting = skiff.sprouted_within(sprout_on_skiff(dir.path()), PATIENCE);
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    // A session of another program is present first, and is not the
    // one answered: it says a process no hold here runs.
    present_running(&skiff, ("s-other", "OTHER1"), std::process::id());
    present_running(&skiff, ("s-tea", "TEA001"), program);

    let sprouted = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once present");

    let said = serde_json::to_value(&sprouted).expect("an answer said");
    assert_eq!(said["Ok"]["Started"]["held"], json!(held), "{said}");
    assert_eq!(
        said["Ok"]["Started"]["address"],
        json!("TEA001"),
        "the address its own session is present as: {said}"
    );
}

// A session's hold is laid from its own presence's words, the process
// it says runs it. A second presence that says the held program's
// process is listed in the hold too, and the first the watch showed
// was answered as the start's own: the person was told to open
// whichever said so first. Which is the start's can't be told from
// what each says, so neither is answered.
#[tokio::test]
async fn a_sprout_whose_hold_two_sessions_say_they_run_in_answers_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let sprouting = skiff.sprouted_within(sprout_on_skiff(dir.path()), PATIENCE);
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    // Both say the held program's process before the proof looks again.
    present_running(&skiff, ("s-other", "OTHER1"), program);
    present_running(&skiff, ("s-tea", "TEA001"), program);

    let sprouted = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once present");

    let said = serde_json::to_value(&sprouted).expect("an answer said");
    assert_eq!(said["Ok"]["Started"]["held"], json!(held), "{said}");
    assert_eq!(
        said["Ok"]["Started"].get("address"),
        None,
        "two say they are its session, so neither is named: {said}"
    );
}

// A start relayed to another machine is answered by that machine's
// node, which may say an address of its own. The proof says the one
// its own watch showed, over whatever the start's answer came with.
#[tokio::test]
async fn a_proof_says_its_own_watchs_address_over_one_the_start_came_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), "5e55");
    let_go.0.extend([holder, program]);
    present_running(&skiff, ("s-tea", "TEA001"), program);
    let came = Started {
        machine: skiff.machine.clone(),
        held: "5e55".to_owned(),
        folder: dir.path().to_owned(),
        attach: Vec::new(),
        address: Some("FARFAR".to_owned()),
    };

    let proved = tokio::time::timeout(PATIENCE, skiff.proved(came, PATIENCE))
        .await
        .expect("it answers once present");

    let Ok(Response::Started(started)) = proved else {
        panic!("a session of it is present: {proved:?}");
    };
    assert_eq!(started.address.as_deref(), Some("TEA001"));
}
