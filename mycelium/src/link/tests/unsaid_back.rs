//! What a worker tells the machine that made it of a machine that
//! maker's own links reached, and are said to reach no longer.
//!
//! A worker tells its maker who lives on each machine it links that
//! the maker's own links don't reach, by the maker's word. A maker
//! stops saying a machine back as the worker's link with it drops,
//! and where that machine's node went it holds each of its sessions
//! itself, out of reach, for as long as a stub of one stands. With
//! one machine gone, 29 workers whose link with it came back ahead
//! of home's told home 64 of its sessions each, and home refused
//! 1,757 of them in four seconds as sessions it holds.

use super::*;

/// Whether `frame` says wren's session ended.
fn wren01_ended(frame: &Frame) -> bool {
    matches!(frame, Frame::Ended { session } if session == "wren01")
}

/// How many of `heard` tell of a session living on wren.
fn told_of_wren(heard: &[Frame]) -> usize {
    let on_wren = |frame: &&Frame| said_to_live_on(frame) == Some("wren");
    heard.iter().filter(on_wren).count()
}

/// Skiff's link with tern, which made it, where skiff links wren
/// itself and holds one session of it: tern was told of that
/// session, said its own links reach wren, heard the session ended,
/// and has just said its links reach wren no longer, which skiff
/// has taken.
pub(super) async fn stopped_saying(skiff: &Memory, dir: &std::path::Path) -> SkiffsLink {
    let (end, mut lines, mut writing) = skiff_linking(skiff, (dir, true), HOME).await;
    heard_until(&mut lines, |frame| presence_of(frame, "wren01")).await;
    says(&mut writing, &[tern_linking(&["wren"])]).await;
    heard_until(&mut lines, wren01_ended).await;
    says(&mut writing, &[tern_linking(&[])]).await;
    heard_saying(skiff, &mut writing, "tern-unsaid").await;
    (end, lines, writing)
}

#[tokio::test(start_paused = true)]
async fn a_machine_its_maker_never_said_back_is_told_of_beside_one_it_stopped_saying() {
    // Proves what a maker stopped saying back holds nothing else
    // back: a session come on gull, which skiff links and tern
    // never said its own links reach, is told tern meanwhile.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_wren(&["wren01"]);
    skiff.mark_worker("gull", true);
    (skiff.mark_admitted("gull", now() - 1_000)).expect("gull's link let in");
    let (_end, mut lines, _writing) = stopped_saying(&skiff, &dir.path().join("worker")).await;

    let lane = json!({"session": "gull01", "addresses": [], "groups": []});
    (skiff.put_presence("gull01", "gull", &lane)).expect("gull's session kept");
    let heard = heard_until(&mut lines, |frame| presence_of(frame, "gull01")).await;

    assert_eq!(
        heard.last().and_then(said_to_live_on),
        Some("gull"),
        "tern is told who lives on gull, which it never said its links reach"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_holds_its_word_of_one_its_maker_stopped_saying_back_while_a_stub_stands() {
    // Proves a worker tells its maker nothing of a machine the maker
    // just stopped saying its links reach, for as long as a stub of
    // a session out of reach stands: the maker may hold each of its
    // sessions itself that long, and refuses a worker's word of one.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_wren(&["wren01"]);
    let (_end, mut lines, _writing) = stopped_saying(&skiff, &dir.path().join("worker")).await;

    time_passes(stubs::STANDS.saturating_sub(2 * LOOK_EVERY)).await;
    let heard = said_before(&skiff, &mut lines, "tide01").await;

    assert_eq!(
        told_of_wren(&heard),
        0,
        "tern may hold wren's session itself still, so skiff tells it none: {heard:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_its_maker_says_back_again_while_a_stub_stands_is_never_told_of() {
    // Proves the hold costs nothing where the maker's own link with
    // the machine returns in time: tern says its links reach wren
    // again half the hold on, and skiff has told it nothing of wren
    // then or after.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_wren(&["wren01"]);
    let (_end, mut lines, mut writing) = stopped_saying(&skiff, &dir.path().join("worker")).await;

    time_passes(stubs::STANDS / 2).await;
    says(&mut writing, &[tern_linking(&["wren"])]).await;
    heard_saying(&skiff, &mut writing, "tern-said-back").await;
    time_passes(stubs::STANDS).await;
    let heard = said_before(&skiff, &mut lines, "tide01").await;

    assert_eq!(
        told_of_wren(&heard),
        0,
        "tern hears wren's session from wren itself again, so skiff told it none: {heard:?}"
    );
}
