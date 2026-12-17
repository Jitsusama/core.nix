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
