//! What an end holds of the sessions a link before left, where the
//! link is made anew while the other end's node is away.

use super::*;

/// Tern's link to skiff made anew, tern a `worker` there or not,
/// the link before having said lane01 and ended with it standing:
/// what holds the new link, and what tern says over, having said
/// its hello and no more.
async fn made_anew_having_said_lane01(
    skiff: &Memory,
    (worker, dir): (bool, &std::path::Path),
) -> (HeldLink, WriteHalf<DuplexStream>) {
    let (end, reading, writing) = linked_having_said(skiff, (worker, dir), &["lane01"]).await;
    drop((reading, writing));
    let _ = end.await;
    let (end, reading, mut tern_writing) = home_over(skiff.clone(), worker, dir);
    says(&mut tern_writing, &[Frame::Hello(realm("tern").hello())]).await;
    ((end, reading), tern_writing)
}

/// A link made anew whose end says its node gone ahead of a Have
/// that names none: the session the link before left stands, out
/// of reach, for as long as the node is gone, and has the minute
/// any session of a node gone has once that node answers.
async fn a_have_behind_an_away_ends_nothing_of_the_link_before(worker: bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_link, mut tern_writing) =
        made_anew_having_said_lane01(&skiff, (worker, dir.path())).await;

    let since = now() - 3_000;
    says(&mut tern_writing, &[away(since, &[]), have_naming_none()]).await;
    minutes_pass(&skiff, &mut tern_writing, 5).await;
    assert!(
        standing(&skiff, "lane01") && skiff.gone().is_empty(),
        "a Have said while the node was gone ended a session the link before left (a \
         worker's link: {worker}): {:?}",
        skiff.gone()
    );
    assert!(
        out_since(&skiff, "lane01").is_some(),
        "the session a node gone can say nothing of reads as in reach (a worker's link: \
         {worker})"
    );

    says(&mut tern_writing, &[Frame::Back { at: now() }]).await;
    let held_from = tokio::time::Instant::now();
    let nearly = HELD.saturating_sub(LOOK_EVERY);
    passes(&skiff, &mut tern_writing, nearly, "sentinel").await;
    assert!(
        standing(&skiff, "lane01"),
        "it was let go inside the minute its node's answer gives it (a worker's link: \
         {worker}): {:?}",
        skiff.gone()
    );
    time_passes(LOOK_EVERY * 3).await;
    until(&skiff, |store| !standing(store, "lane01")).await;
    let took = held_from.elapsed();
    assert!(
        took < HELD + LOOK_EVERY * 4,
        "it is let go at a look after that minute (a worker's link: {worker}): {took:?}"
    );
}

// A node that restarts may have its machine's link made anew in
// the seconds it is gone. The new link's end knows none of that
// node's sessions to name, living or ended, and its Have names
// none: taken as any Have, a home node ends each session the link
// before left a minute on, the node still gone. So the end says
// its node gone first, and a Have that comes while the node is
// gone ends nothing: what it leaves out is held as the going
// holds a session it names.
#[tokio::test(start_paused = true)]
async fn a_have_behind_an_away_ends_nothing_of_the_link_before_at_a_home_node() {
    a_have_behind_an_away_ends_nothing_of_the_link_before(true).await;
}

// Any other end lets go at once of what a Have leaves out, and
// holds it just so where the Have comes while the node is gone.
#[tokio::test(start_paused = true)]
async fn a_have_behind_an_away_ends_nothing_of_the_link_before_at_any_other_end() {
    a_have_behind_an_away_ends_nothing_of_the_link_before(false).await;
}

// An end that says its Have first has its sessions let go by it
// at once at any end but a home node, which nothing said after
// takes back: the going it says next finds none kept to hold. So
// an end whose node is gone as its link opens says so ahead of
// its Have.
#[tokio::test(start_paused = true)]
async fn an_away_behind_a_have_finds_nothing_kept_at_an_end_that_holds_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_link, mut tern_writing) = made_anew_having_said_lane01(&skiff, (false, dir.path())).await;

    says(&mut tern_writing, &[have_naming_none(), away(now(), &[])]).await;
    passes(&skiff, &mut tern_writing, LOOK_EVERY, "sentinel").await;
    assert!(
        !standing(&skiff, "lane01"),
        "a session a Have left out ahead of any word of a node gone stands at an end that \
         holds no end"
    );
}
