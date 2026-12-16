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
