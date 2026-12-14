//! Where a fed run's input came is let go once nothing feeds the
//! run any more, on a link its asker's node dialled: as the run ends
//! and as its asker lets it go.
//!
//! What feeds a run holds the end its asker gives pieces to, and
//! waits there on a piece its asker may never give. A run that ends
//! or is let go while it waits so must end the wait too, or the
//! asker's side stays open on a run nobody feeds and a task is kept
//! for as long as the link stands. Each case gives no piece, so
//! what feeds the run is waiting on one when its run goes.

use super::*;

/// Holds that the link let go of where `feeder`'s pieces came,
/// within the patience every wait here is given. `why` says what
/// should have let it go.
async fn lets_its_input_go(feeder: &mpsc::Sender<Option<Vec<u8>>>, why: &str) {
    let let_go = tokio::time::timeout(PATIENCE, feeder.closed()).await;
    assert!(
        let_go.is_ok(),
        "{why}: wanted where its input came let go, and its asker's end of the pieces still \
         stood open after {PATIENCE:?}"
    );
}

// The far end says how the run ended while this end waits on its
// asker's first piece, the word that one is taken already read.
// Nothing is left to feed, so where the input came is let go.
#[tokio::test]
async fn a_fed_run_that_ends_as_its_askers_piece_is_awaited_lets_its_input_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, feeder, mut said) = fed_run_its_case_feeds(&asks, &mut lines, 3).await;
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    // Skiff's end has read the word by the time these cross.
    let before = heard_to_a_steer(&asks, &mut lines).await;
    assert_eq!(
        pieces_in(&before),
        0,
        "its asker gave no piece, so none crossed for the word: {before:?}"
    );
    let ran = Ran::Exited(0);
    says(&mut far_writing, &[Frame::Ran { ask, ran }]).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, said.recv()).await,
        Ok(Some(Ran::Exited(0))),
        "the run's asker hears how it ended"
    );
    lets_its_input_go(&feeder, "the run ended").await;
}

// The run's asker lets it go while this end waits on its first
// piece: the other end is told to stop it, and where the input came
// is let go though the asker's side of the pieces still stands.
#[tokio::test]
async fn a_fed_run_its_asker_lets_go_as_its_piece_is_awaited_lets_its_input_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, feeder, said) = fed_run_its_case_feeds(&asks, &mut lines, 3).await;
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    // Skiff's end has read the word by the time these cross.
    let before = heard_to_a_steer(&asks, &mut lines).await;
    assert_eq!(
        pieces_in(&before),
        0,
        "its asker gave no piece, so none crossed for the word: {before:?}"
    );
    drop(said);
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Unrun { .. })).await;
    assert_eq!(
        heard.last(),
        Some(&Frame::Unrun { ask }),
        "tern's end is told to stop the run its asker let go"
    );
    lets_its_input_go(&feeder, "its asker let the run go").await;
}
