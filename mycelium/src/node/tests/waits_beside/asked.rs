//! A start asked while another waits for a machine to be fed: one
//! that tolerates the lack is asked there at once, one that a need
//! keeps off too is refused at once, one that the lack alone keeps
//! off waits beside, and one asked once the start the machine linked
//! for was answered or dropped, or a reopening, waits beside none.

use super::*;

// No test asked anything of a start that comes while another waits for
// a machine to be fed. One that tolerates the lack is placed there at
// once, and one that something else keeps off the machine too is
// refused with no wait, since no feed mends that. Both held; these pin
// them.
#[tokio::test]
async fn a_start_tolerating_the_lack_is_asked_at_once_beside_a_machine_in_its_wait() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let second = skiff.placed((start_minding_no_atoll(), at), None, Screen::Ground, false);
    let asked = tokio::time::timeout(PATIENCE, second)
        .await
        .expect("a start that tolerates the lack waits for no feed")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY) && !asked.contains("was given"),
        "it was placed on osprey and asked there: {asked}"
    );
}

#[tokio::test]
async fn a_start_a_need_keeps_off_too_is_refused_at_once_beside_a_machine_in_its_wait() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let mut needing = start_of_osprey(true);
    needing.work.needs.push(Need::Tool("gcloud".to_owned()));
    let second = skiff.placed((needing, at), None, Screen::Ground, false);
    let refused = tokio::time::timeout(PATIENCE, second)
        .await
        .expect("no feed hands a machine a tool, so it is refused with no wait")
        .expect_err("a machine that lacks its tool takes no start");
    assert!(
        refused.contains("gcloud") && !refused.contains("was given"),
        "the refusal says the tool, and nothing of a time it never waited: {refused}"
    );
}

// Only the start a machine was made or woken for waited for it to be
// fed. Another asked meanwhile that the lack alone kept off the machine
// was judged at once and, where it may cost, went on to a make: each
// such start to a machine of its own, beside a machine minutes from
// being fed. It waits beside the start the machine linked for.
#[tokio::test]
async fn a_start_a_lack_alone_keeps_off_a_machine_in_its_wait_waits_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let mut second =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_beside(&mut second).await;
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut second)
        .await
        .expect("osprey fed, the start waits no longer")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY) && !asked.contains("was given"),
        "fed, it was placed on osprey and asked there: {asked}"
    );
    // How the wait ended, which the answer alone doesn't tell: a
    // start that left its wait another way may land on osprey too.
    assert!(
        (crate::lines::said().iter())
            .any(|line| line.ends_with("that waited beside the one it linked for is placed")),
        "the log is told its wait ended as the machine was fed: {:?}",
        crate::lines::said()
    );
}

// Nothing held when a machine's time is said no longer, nor that a
// reopening waits beside nothing. A start asked once the start the
// machine linked for was answered, or was dropped, waits beside none,
// though the machine lacks the same; and a reopening, which goes
// nowhere but the machine it names, is refused at once. All three held;
// these pin them.
#[tokio::test]
async fn a_start_asked_once_the_start_a_machine_linked_for_was_answered_waits_beside_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    osprey_links_lacking(&skiff, &[]);
    let asked = tokio::time::timeout(PATIENCE, &mut first)
        .await
        .expect("osprey fed, the start waits no longer")
        .expect_err("no link reaches osprey in this test");
    assert!(
        asked.contains(ASKED_OF_OSPREY),
        "fed, it was asked there: {asked}"
    );
    osprey_links_lacking(&skiff, &["atoll"]);
    let second = skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false);
    let refused = tokio::time::timeout(PATIENCE, second)
        .await
        .expect("no start waits for osprey to be fed, so it waits beside none")
        .expect_err("a machine that lacks what the start minds takes no start");
    assert!(
        refused.contains("would lack atoll") && !told(WAITS_BESIDE),
        "it is judged as the machine stands, with no wait: {refused}"
    );
}

#[tokio::test]
async fn a_start_asked_once_the_start_a_machine_linked_for_was_dropped_waits_beside_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        Box::pin(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first.as_mut(), &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first.as_mut()).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    drop(first);
    let second = skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false);
    let refused = tokio::time::timeout(PATIENCE, second)
        .await
        .expect("no start waits for osprey to be fed, so it waits beside none")
        .expect_err("a machine that lacks what the start minds takes no start");
    assert!(
        refused.contains("would lack atoll") && !told(WAITS_BESIDE),
        "it is judged as the machine stands, with no wait: {refused}"
    );
}

#[tokio::test]
async fn a_reopening_waits_beside_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut first =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut first, &mut dials).await;
    osprey_links_lacking(&skiff, &["atoll"]);
    assert!(
        turn(&mut first).await.is_none(),
        "the start osprey linked for waits for it to be fed"
    );
    let reopening = skiff.placed((start_of_osprey(true), at), None, Screen::Ground, true);
    let refused = tokio::time::timeout(PATIENCE, reopening)
        .await
        .expect("a reopening waits for no feed")
        .expect_err("a machine that lacks what the reopening minds takes no reopening");
    assert!(
        refused.contains("would lack atoll") && !told(WAITS_BESIDE),
        "it is refused as the machine stands, with no wait: {refused}"
    );
}
