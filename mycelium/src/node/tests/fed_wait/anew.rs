//! A machine kept as unfed anew and what watches it, a machine left
//! unfed that links lacking other names, and the asking for a
//! machine stopped as a start waited, stopped after it linked, or up
//! before a start would ask.

use super::*;

// No test kept a machine as unfed anew while what watches it stood,
// which a start that minds another thing than was kept does, so nothing
// asked that the one task takes up what is kept in its place: its
// names, and its hour, not the first's; nor that the task ends as it
// takes the machine out, nor once the node stopped. All held; these pin
// them.
#[tokio::test]
async fn a_machine_kept_as_unfed_anew_is_watched_by_the_task_that_watched_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let before = tasks();
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    watched().await;
    assert_eq!(tasks(), before + 1, "one task watches the machine");
    osprey_is_stopped_again(&skiff);
    let both = ["delta", "github"];
    let refused = start_left_unfed(&skiff, &mut dials, &both, start_minding_no_delta()).await;
    assert!(
        refused.contains("osprey was given 1s to be handed what it lacks"),
        "a start that minds what the machine lacks beside waited its own time: {refused}"
    );
    watched().await;
    let kept = (skiff.lock().unfed.get("osprey")).map(|unfed| unfed.lacks.clone());
    assert_eq!(
        (kept.as_deref(), tasks()),
        (Some(&both.map(str::to_owned)[..]), before + 1),
        "what it lacked then is kept in place of what was, and no second task watches it"
    );
    // Handed GitHub's sign-in: a name of those kept anew is gone.
    osprey_links_lacking(&skiff, &["delta"]);
    until_told(
        "osprey's own record says a session there would lack delta, where it lacked delta \
         and github as the time it was given",
    )
    .await;
    watched().await;
    assert!(
        skiff.lock().unfed.is_empty() && tasks() == before,
        "judged by the names kept anew, the machine is taken out, and the task ends \
         with that: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn a_machine_kept_as_unfed_anew_is_kept_so_past_the_hour_of_the_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let before = tasks();
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    // Kept anew a minute short of the first's hour, so a runner
    // that stalls for less while the clock runs fails nothing.
    let short = Duration::from_secs(60);
    tokio::time::pause();
    tokio::time::advance(UNFED_STANDS.saturating_sub(short)).await;
    tokio::time::resume();
    osprey_is_stopped_again(&skiff);
    let both = ["delta", "github"];
    start_left_unfed(&skiff, &mut dials, &both, start_minding_no_delta()).await;
    tokio::time::pause();
    tokio::time::advance(short * 2).await;
    tokio::time::resume();
    watched().await;
    let refused = refused_as_unfed_still(&skiff, &mut dials, &both).await;
    // A turn for whatever the asking that woke it began, which
    // is no task of the machine's watch and is not counted as one.
    watched().await;
    assert!(
        refused.is_some() && tasks() == before + 1,
        "past the first's hour and short of its own, it is kept as unfed and \
         watched still: {:?}",
        crate::lines::said()
    );
}

#[tokio::test]
async fn what_watches_a_machine_left_unfed_ends_once_the_node_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    let before = tasks();
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    watched().await;
    assert_eq!(tasks(), before + 1, "one task watches the machine");
    skiff
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    skiff.said.machines.send_modify(|moved| *moved += 1);
    watched().await;
    assert!(
        skiff.lock().unfed.is_empty() && tasks() == before,
        "on its first turn once the node stopped it keeps nothing and ends"
    );
}

// A machine kept as unfed is spared its time only where it was handed
// nothing of what it lacked. One that at its next link no longer
// says a name of it is waited for, though it lacks another thing
// beside, and whichever of the start and what watches the machine has
// its turn first: here the start has it. Held; this pins it.
#[tokio::test]
async fn a_machine_left_unfed_that_links_lacking_a_name_less_is_waited_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta", "github"]).await;
    osprey_is_stopped_again(&skiff);
    let (refused, waits) = woken_lacking(&skiff, &mut dials, &["delta", "tool-gateway"]).await;
    assert!(
        refused.is_none() && waits,
        "handed GitHub's sign-in since, its feed works, whatever it lacks beside: \
         {refused:?} {:?}",
        crate::lines::said()
    );
}

// A machine kept as unfed that lacks more at its next link was kept so,
// and rightly, but the start it linked for asked that it lack just the
// same and so waited the quarter of an hour again, for a thing the
// machine was given its time for and never handed. It is judged at
// once, and told which it lacks still.
#[tokio::test]
async fn a_machine_left_unfed_that_links_lacking_more_is_judged_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    skiff.lock().fed_within = Some(Duration::from_secs(1));
    left_unfed(&skiff, &mut dials, &["delta"]).await;
    osprey_is_stopped_again(&skiff);
    let (refused, waits) = woken_lacking(&skiff, &mut dials, &["delta", "github"]).await;
    assert!(
        !waits
            && refused.as_deref().is_some_and(|refused| refused.contains(
                "osprey was given 1s before to be handed what it lacks, and lacks \
                 delta still"
            )),
        "it was given its time for Delta's token and lacks it still: {refused:?} {:?}",
        crate::lines::said()
    );
    assert!(
        told(
            "osprey linked, its own record saying a session there would lack delta and \
             github, delta of it still as when it was given 1s to be handed that, so \
             the start it linked for waits for nothing"
        ),
        "and the log is told which: {:?}",
        crate::lines::said()
    );
}

// A start that saw its machine stopped as it waited took away
// whatever asking stood under the machine's name, to have the next
// start ask anew: also one begun since by another start and not
// yet answered, so a third asked the provider again as it started
// the machine, was refused, and went on to a make. It lets go only
// of the asking it rode, and that once the machine links.
#[tokio::test]
async fn a_start_stopped_as_it_waited_leaves_an_asking_begun_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut placed, &mut dials).await;
    osprey_links_lacking(&skiff, &["delta"]);
    let waited = turn(&mut placed).await;
    assert!(
        waited.is_none(),
        "it waits while the machine lacks: {waited:?}"
    );
    // Another start's asking, begun since and not yet answered.
    let (_answers, going) = watch::channel(None);
    (skiff.lock().starting_again).insert("osprey".to_owned(), going.clone());
    osprey_is_stopped(&skiff);
    let refused = turn(&mut placed)
        .await
        .expect("stopped again, it is waited for no longer")
        .expect_err("a stopped machine takes no start");
    assert!(
        refused.contains("was stopped as it waited to be handed what it lacks"),
        "the wait ended by the stop: {refused}"
    );
    let stands = (skiff.lock().starting_again.get("osprey"))
        .is_some_and(|stands| stands.same_channel(&going));
    assert!(
        stands,
        "the asking begun since stands, for the starts that share it"
    );
}

// And the asking was let go only where a start saw the stop as it
// waited for the machine to be fed. A machine that lacked nothing, took
// its start and was stopped within five minutes kept its asking,
// ended well, so the next start it would take shared that answer
// and waited five minutes for a link nothing brought.
#[tokio::test]
async fn a_machine_stopped_after_it_linked_is_started_again_for_the_next_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    {
        let at = jiff::Timestamp::now().as_millisecond();
        let mut placed =
            std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
        until_dialled(&mut placed, &mut dials).await;
        osprey_links_lacking(&skiff, &[]);
        let said = tokio::time::timeout(PATIENCE, &mut placed)
            .await
            .expect("lacking nothing, the machine takes the start")
            .expect_err("no link reaches osprey in this test");
        assert!(said.contains(ASKED_OF_OSPREY), "it was asked there: {said}");
    }
    // Stopped within the time its asking's answer stood for.
    osprey_is_stopped(&skiff);
    let at = jiff::Timestamp::now().as_millisecond();
    let mut placed =
        std::pin::pin!(skiff.placed((start_of_osprey(true), at), None, Screen::Ground, false));
    until_dialled(&mut placed, &mut dials).await;
    let asked = fs::read_to_string(dir.path().join("asked")).expect("what its provider was asked");
    assert_eq!(
        asked.lines().count(),
        2,
        "its provider is asked to start it once for each start: {asked}"
    );
}

// A start asks for a stopped machine on what was read of it as it
// was placed, then finds who asks and waits out the asking of any
// stopped machine before it in turn. One started meanwhile for
// another start, and linked, has no asking standing once that
// start let go of it, so it was asked for again though it was up.
#[tokio::test]
async fn a_machine_up_by_the_time_a_start_would_ask_is_asked_for_by_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let made = (skiff.book.standing())
        .map(|standing| standing.made)
        .unwrap_or_default()
        .into_iter()
        .find(|made| made.machine == "osprey")
        .expect("the book keeps osprey's make");
    osprey_links_lacking(&skiff, &[]);
    let provider = skiff.providers[0].clone();
    let mut going = skiff.started_again(&made, provider, "unknown".to_owned());
    let answer = {
        let answered = tokio::time::timeout(PATIENCE, going.wait_for(Option::is_some))
            .await
            .expect("it is answered within the test's patience")
            .expect("the answer is read");
        answered.as_ref().map(|(answer, _)| answer.clone())
    };
    watched().await;
    assert_eq!(
        answer,
        Some(Ok(())),
        "the start is told it was started, and goes on to its link"
    );
    assert!(
        !dir.path().join("asked").exists()
            && dials.try_recv().is_err()
            && skiff.lock().starting_again.is_empty(),
        "its provider isn't asked, nothing is dialled, and no asking is kept"
    );
}
