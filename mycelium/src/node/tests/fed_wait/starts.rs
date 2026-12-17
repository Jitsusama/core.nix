//! The wait itself: a start a machine was started again for waits for
//! it to be fed and goes on once it is, and one that tolerates what
//! the machine lacks, or that something else refuses too, waits for
//! no feeding.

use super::*;

// A machine made or started again is handed its tokens from elsewhere,
// minutes after its node links, so its record's first word is that a
// session there would lack them. The start it was started for was
// judged on that word the moment it linked and refused, with the
// machine it had just paid to wake standing empty. It waits for the
// machine to be fed, [`FED_WITHIN`] at most, and says so where it
// wasn't. These tell a start that waited from one that didn't by what
// the log was told and what the refusal says, never by how long it
// took: only the test of the time running out says a time shorter than
// the node's own, so a stall fails none of the rest.
#[tokio::test]
async fn a_start_a_machine_was_started_again_for_waits_for_it_to_be_fed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(
        dialled.is_ok_and(|dialled| dialled.is_some()),
        "once its provider started it, the node's loop is told to dial it"
    );
    osprey_links_lacking(&skiff, &["atoll"]);
    let refused = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("it waits no longer than a machine has to be fed")
        .expect_err("a machine never fed takes no start");
    assert!(
        refused.contains("osprey was started again, but doesn't take the work now")
            && refused.contains("would lack atoll")
            && refused.contains("osprey was given 1s to be handed what it lacks"),
        "the refusal says what the machine lacks still, and how long it was given: {refused}"
    );
    assert!(
        told(
            "osprey linked, its own record saying a session there would lack atoll, so the \
             start it linked for waits 1s at most for it to be handed that"
        ) && told(&format!(
            "osprey {UNFED} within 1s, so the start it linked for is judged on what it \
             says now"
        )),
        "the log is told as the wait begins and as it runs out, since the asker has \
         left by then: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_start_a_machine_was_started_again_for_goes_on_once_it_is_fed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
    osprey_links_lacking(&skiff, &["atoll", "github"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none() && told(WAITS_FOR_BOTH),
        "it waits while the machine lacks: {waited:?}"
    );
    // Fed one of the two, it lacks the other still.
    osprey_links_lacking(&skiff, &["github"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none() && !told(FED),
        "and while it lacks one: {waited:?}"
    );
    osprey_links_lacking(&skiff, &[]);
    // No link reaches osprey here, so the start it is then asked
    // fails; what matters is that it was placed there and asked.
    let asked = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("fed, the start goes on, long before the time a machine is given is up");
    let said = asked.expect_err("no link reaches osprey in this test");
    assert!(
        said.contains(ASKED_OF_OSPREY) && !said.contains("was given"),
        "it was placed on osprey and asked there: {said}"
    );
    assert!(
        told("osprey's own record no longer says a session there would lack atoll and github, ")
            && told("s on, so the start it linked for goes on")
            && !told(UNFED),
        "the log is told what the machine says no longer: {:?}",
        crate::lines::said()
    );
}

// A start that tolerates what the machine lacks needs none of it, so
// it waits for nothing.
#[tokio::test]
async fn a_start_tolerating_what_a_machine_lacks_waits_for_no_feeding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut start = start_of_osprey(true);
    start.work.tolerates.push("lacks-atoll".to_owned());
    let mut placed = std::pin::pin!(skiff.placed((start, at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
    osprey_links_lacking(&skiff, &["atoll"]);
    let asked = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("a start that tolerates the lack is asked, with no wait to be fed");
    let said = asked.expect_err("no link reaches osprey in this test");
    assert!(
        said.contains(ASKED_OF_OSPREY) && !said.contains("was given"),
        "it was placed on osprey and asked there: {said}"
    );
    assert!(
        !told("so the start it linked for waits"),
        "and the log is told of no wait: {:?}",
        crate::lines::said()
    );
}

// The wait asked only whether a lack kept the start off, so a start
// something else refused too waited a quarter of an hour for a refusal
// that was certain, its machine standing paid for, and was then told
// osprey was given that time, as if that were why. No feed mends what
// else refuses it, so it is refused with no wait.
#[tokio::test]
async fn a_start_something_else_refuses_too_waits_for_no_feeding() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    let dialled = tokio::select! {
        reply = &mut placed => panic!("the start waits for osprey to link: {reply:?}"),
        dialled = tokio::time::timeout(PATIENCE, dials.recv()) => dialled,
    };
    assert!(dialled.is_ok_and(|dialled| dialled.is_some()));
    osprey_reads(&skiff, |osprey| {
        links_lacking(osprey, &["atoll"]);
        osprey.declared.as_mut().expect("declared").taints = vec![crate::declared::Taint {
            key: "bare".to_owned(),
            effect: crate::declared::Effect::Never,
            why: "it carries no tools".to_owned(),
        }];
    });
    let refused = tokio::time::timeout(PATIENCE, &mut placed)
        .await
        .expect("no feed mends a taint it declares, so it is refused with no wait")
        .expect_err("a machine that refuses for its own reason takes no start");
    assert!(
        refused.contains("would lack atoll")
            && refused.contains("it carries no tools")
            && !refused.contains("was given"),
        "the refusal says both, and nothing of a time it was never given: {refused}"
    );
    assert!(
        !told("so the start it linked for waits"),
        "and the log is told of no wait: {:?}",
        crate::lines::said()
    );
}
