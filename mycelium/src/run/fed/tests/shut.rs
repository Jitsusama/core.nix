//! A feed its record's count has shut: it holds one piece, the
//! first piece refused the count shuts it, the send after fails,
//! and of the sends that waited behind the refused piece one at
//! most is let in, to be handed to nobody.

use super::*;

/// A feed whose record has the count, at nothing, with one piece
/// let in that waits to be taken.
async fn counted_with_a_piece_waiting() -> (mpsc::Sender<Option<Vec<u8>>>, Pieces, Taken) {
    let (feeder, pieces) = pieces();
    let taken = pieces.taken();
    assert_eq!(taken.ended(), 0, "the record takes the count, at nothing");
    let waits = tokio::time::timeout(PATIENCE, feeder.send(Some(b"abcd".to_vec()))).await;
    assert!(
        matches!(waits, Ok(Ok(()))),
        "wanted the feed to hold one piece until one is refused: {waits:?}"
    );
    (feeder, pieces, taken)
}

// Whoever feeds a run hands on a piece only where the feed can hold
// one, and a feed that took each piece to hand it to nobody would
// have it send its whole input into nothing. So the first piece
// refused the count shuts the feed: the send after it fails, which
// is how a feeder hears that its run takes no more.
#[tokio::test]
async fn a_piece_refused_the_count_shuts_the_feed_so_the_send_after_it_fails() {
    let (feeder, mut pieces) = pieces();
    let taken = pieces.taken();
    assert_eq!(taken.ended(), 0, "the record takes the count, at nothing");
    let waits = feeder.send(Some(b"abcd".to_vec())).await;
    waits.expect("the feed holds one piece until one is refused");
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "the piece that comes once the record has the count is handed to nobody"
    );
    let after = tokio::time::timeout(PATIENCE, feeder.send(Some(b"efgh".to_vec()))).await;
    assert!(
        matches!(after, Ok(Err(_))),
        "wanted the send after a refused piece to fail, the feed shut: {after:?}"
    );
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "and nothing more comes of a feed that is shut"
    );
}

// A feed holds one piece and no more: with one piece let in, a
// send beside it finds the feed full. That bounds what waits in
// the feed alone; what reads a run's input ahead of its feed keeps
// a bound of its own.
#[tokio::test]
async fn a_feed_holds_one_piece_so_a_send_beside_it_finds_it_full() {
    let (feeder, _pieces, _taken) = counted_with_a_piece_waiting().await;
    let beside = feeder.try_send(Some(b"efgh".to_vec()));
    assert!(
        matches!(beside, Err(mpsc::error::TrySendError::Full(_))),
        "wanted the feed full at one piece, a send beside it let in nowhere: {beside:?}"
    );
}

// A feed holds one piece, so more sends may wait behind the piece
// that is refused. On a runtime of one thread, the only kind this
// crate builds and the kind this case runs on, the feed is shut in
// the turn that piece is taken, before a send that waits runs
// again. The case holds what stands whichever send the runtime
// wakes: of two that wait one at most is let in, nothing more is
// handed on, nothing is counted, and a send after them fails.
#[tokio::test]
async fn of_the_sends_that_wait_behind_a_refused_piece_one_at_most_is_let_in() {
    let (feeder, mut pieces, taken) = counted_with_a_piece_waiting().await;
    let begun = Arc::new(AtomicU64::new(0));
    let behind = [b"efgh", b"ijkl"].map(|piece| {
        let (feeder, begun) = (feeder.clone(), begun.clone());
        tokio::spawn(async move {
            begun.fetch_add(1, Ordering::AcqRel);
            feeder.send(Some(piece.to_vec())).await.is_ok()
        })
    });
    // The case's thread is the only one that runs its tasks, so this
    // lets both sends start and find the feed full before a piece is
    // taken.
    tokio::task::yield_now().await;
    assert_eq!(
        begun.load(Ordering::Acquire),
        2,
        "wanted both sends begun before a piece is taken"
    );
    let ended = behind.iter().filter(|sent| sent.is_finished()).count();
    assert_eq!(
        ended, 0,
        "wanted both sends waiting on the full feed before a piece is taken"
    );
    // Each answers without a wait: the refused piece is in the feed,
    // and past it the feed is shut.
    for what in ["the piece refused", "what was let in behind it"] {
        assert_eq!(
            tokio::time::timeout(PATIENCE, pieces.recv()).await,
            Ok(None),
            "wanted {what} handed to nobody"
        );
    }
    let mut let_in = 0;
    for sent in behind {
        let sent = tokio::time::timeout(PATIENCE, sent).await;
        let sent = sent.expect("a send behind a refused piece ends in time");
        let_in += usize::from(sent.expect("the send ran to its end"));
    }
    assert!(
        let_in <= 1,
        "wanted one send at most let in behind the refused piece, and {let_in} were"
    );
    let after = tokio::time::timeout(PATIENCE, feeder.send(Some(b"mnop".to_vec()))).await;
    assert!(
        matches!(after, Ok(Err(_))),
        "wanted a send after them to fail, the feed shut: {after:?}"
    );
    assert_eq!(
        taken.ended(),
        0,
        "wanted no byte of a piece let in behind the refused one counted"
    );
}
