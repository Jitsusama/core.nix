//! A feed its record's count has shut: it holds one piece, the
//! first piece refused the count shuts it, the send after fails,
//! and the sends that waited behind the refused piece each fail,
//! none of them let in.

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
// the feed alone, as a count of pieces. What a node has read of a
// run's input and the run has yet to take waits ahead of the feed
// as pieces, and is bound apart, in bytes: the line being read to
// a byte past `LINE_MOST`, and the pieces together to what the
// run's ask said its input is, `INPUT_MOST` at the most, each
// named in `src/run/fed.rs`. How many pieces wait is bound by
// those bytes alone, a piece being one byte at the least.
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
// again; and the channel under the feed refuses a send it had
// handed the freed place once the feed is shut. So each of two
// that wait fails, none of them let in, and a send after them
// fails. The take after them is answered that the feed ended, as
// every take is once the record has the count, so it holds that
// the feed stays shut and nothing of the sends; and the count
// stays at nothing, which holds that the refused piece is none of
// it. A runtime of more threads may run a send between the take
// and the shut, so the case holds none of this there and says so.
#[tokio::test]
async fn the_sends_that_wait_behind_a_refused_piece_fail_and_none_is_let_in() {
    assert_eq!(
        tokio::runtime::Handle::current().runtime_flavor(),
        tokio::runtime::RuntimeFlavor::CurrentThread,
        "wanted a runtime of one thread: what this case holds is held of no other"
    );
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
    // and the take after it finds the feed shut. Neither says what
    // became of the sends that wait: the asserts after these do.
    for what in [
        "the refused piece handed to nobody",
        "the take after it answered that the feed ended",
    ] {
        assert_eq!(
            tokio::time::timeout(PATIENCE, pieces.recv()).await,
            Ok(None),
            "wanted {what}"
        );
    }
    for (sent, piece) in behind.into_iter().zip(["efgh", "ijkl"]) {
        let Ok(ended) = tokio::time::timeout(PATIENCE, sent).await else {
            panic!("wanted the send of {piece} ended, and it did not end in {PATIENCE:?}");
        };
        let let_in = match ended {
            Ok(let_in) => let_in,
            Err(gone) => panic!("wanted the send of {piece} answered, and {gone}"),
        };
        assert!(
            !let_in,
            "wanted the send of {piece} that waited behind the refused piece to fail, and \
             the feed let it in"
        );
    }
    assert_eq!(
        tokio::time::timeout(PATIENCE, pieces.recv()).await,
        Ok(None),
        "wanted the take after the sends that waited answered that the feed ended"
    );
    let after = tokio::time::timeout(PATIENCE, feeder.send(Some(b"mnop".to_vec()))).await;
    assert!(
        matches!(after, Ok(Err(_))),
        "wanted a send after them to fail, the feed shut: {after:?}"
    );
    assert_eq!(
        taken.ended(),
        0,
        "wanted no byte counted: a piece refused the count is none of it"
    );
}
