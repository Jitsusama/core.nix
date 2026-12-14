//! A fed run whose far end says no word that it takes a piece of
//! its input, on a link that stands: the asking end waits for each
//! word as long as a link may be silent, then stops the run, tells
//! its asker why and tells the far end to let the run go.

use super::*;
use crate::link::SILENT_AFTER;

/// A second short of how long a word that a piece is taken is
/// waited for.
const NEARLY: Duration = SILENT_AFTER.saturating_sub(Duration::from_secs(1));

/// What stops a fed run asked of tern whose end said no word in
/// time that it takes a piece: `stopped` says how far the input
/// had gone, and `piece` which piece the word was for.
fn untaken(stopped: &str, piece: &str) -> Ran {
    Ran::Failed(format!(
        "the run was stopped {stopped}: for 180 seconds tern's end of the link, which stood, \
         said no word that it takes {piece}: {TELLS}"
    ))
}

/// Holds that tern's end is told to let the run asked as `ask` go.
async fn tern_is_told_to_let_go(lines: &mut FarLines, ask: u64) {
    let heard = heard_until(lines, |frame| matches!(frame, Frame::Unrun { .. })).await;
    assert_eq!(
        heard.last(),
        Some(&Frame::Unrun { ask }),
        "tern's end is told to let the run go, so nothing it started runs on unfed"
    );
}

// A link whose far end is gone ends by its own silence. One that
// stands while its far end says no word for a run's input ends
// nothing, so the run and its asker would wait on it for good.
#[tokio::test(start_paused = true)]
async fn what_feeds_a_run_waits_no_longer_for_its_first_word_than_a_link_may_be_silent() {
    let (_feeder, pieces) = fed::pieces();
    let (_turn, turns) = mpsc::channel(1);
    let mut feeds = tokio::spawn(feeding(pieces, turns, |_| true));
    let early = tokio::time::timeout(NEARLY, &mut feeds).await;
    assert!(
        early.is_err(),
        "what feeds a run waits on its first word a second short of 180: {early:?}"
    );
    let ended = tokio::time::timeout(PATIENCE, feeds).await;
    assert!(
        ended.as_ref().is_ok_and(Result::is_ok),
        "what feeds a run ends once no word that a piece is taken came for 180 seconds: \
         {ended:?}"
    );
}

// The wait begins anew at each piece said: the far end has that
// long to write the piece to its node and say it takes the next.
#[tokio::test(start_paused = true)]
async fn what_feeds_a_run_waits_no_longer_for_a_word_after_a_piece_than_a_link_may_be_silent() {
    let (feeder, pieces) = fed::pieces();
    let (turn, turns) = mpsc::channel(1);
    let (says, mut said) = mpsc::unbounded_channel();
    let says = move |feed| says.send(feed).is_ok();
    let mut feeds = tokio::spawn(feeding(pieces, turns, says));
    tokio::time::advance(NEARLY).await;
    turn.send(())
        .await
        .expect("what feeds the run hears a word");
    let given = feeder.send(Some(b"one".to_vec())).await;
    given.expect("what feeds the run takes a piece");
    let went = tokio::time::timeout(PATIENCE, said.recv()).await;
    assert_eq!(
        went,
        Ok(Some(piece(b"one"))),
        "the piece goes for a word that came a second short of 180"
    );
    let early = tokio::time::timeout(NEARLY, &mut feeds).await;
    assert!(
        early.is_err(),
        "what feeds a run waits on the next word a second short of 180 from its piece: \
         {early:?}"
    );
    let ended = tokio::time::timeout(PATIENCE, feeds).await;
    assert!(
        ended.as_ref().is_ok_and(Result::is_ok),
        "what feeds a run ends once no word came for 180 seconds from its piece: {ended:?}"
    );
}

// The asker reads the run's end as what the run did, so it is told
// that none of its input went, which end said nothing and for how
// long, and that the link stood: a run stopped so read nothing.
#[tokio::test(start_paused = true)]
async fn a_fed_run_whose_far_end_never_says_it_takes_a_piece_is_stopped_and_its_asker_told_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, _far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, _feeder, mut said) = fed_run_its_case_feeds(&asks, &mut lines, 3).await;
    let ended = tokio::time::timeout(SILENT_AFTER + PATIENCE, said.recv()).await;
    assert_eq!(
        ended,
        Ok(Some(untaken(
            "before any of its input was sent",
            "a piece of it"
        ))),
        "the run's asker hears, as its end, that tern's end said no word for its input"
    );
    tern_is_told_to_let_go(&mut lines, ask).await;
}

// A run that read a piece may have acted on it, which its asker is
// told: what it asked may be half done.
#[tokio::test(start_paused = true)]
async fn a_fed_run_whose_far_end_takes_a_piece_and_says_no_word_more_is_stopped_and_told_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing) = skiff_asking_tern_as(dir.path(), hello, &asks).await;
    let (ask, feeder, mut said) = fed_run_its_case_feeds(&asks, &mut lines, 6).await;
    says(&mut far_writing, &[Frame::FeedTaken { ask }]).await;
    let given = feeder.send(Some(b"one".to_vec())).await;
    given.expect("the link keeps its asker's piece");
    let crossed = heard_until(&mut lines, |frame| matches!(frame, Frame::Feed { .. })).await;
    let feed = piece(b"one");
    assert_eq!(
        crossed.last(),
        Some(&Frame::Feed { ask, feed }),
        "the first piece crosses for tern's word"
    );
    let ended = tokio::time::timeout(SILENT_AFTER + PATIENCE, said.recv()).await;
    assert_eq!(
        ended,
        Ok(Some(untaken(
            "before its input ended, and may have acted on what it read till then",
            "the next piece of that input"
        ))),
        "the run's asker hears, as its end, that tern's end said no word for the next piece"
    );
    tern_is_told_to_let_go(&mut lines, ask).await;
}

// Each word in time buys its piece however long the words take
// together: a run whose input is long is fed to its end so long as
// no one word is waited on past the time a link may be silent.
#[tokio::test(start_paused = true)]
async fn a_word_that_a_piece_is_taken_come_in_time_begins_the_wait_for_the_next_anew() {
    let (feeder, pieces) = fed::pieces();
    let (turn, turns) = mpsc::channel(1);
    let (says, mut said) = mpsc::unbounded_channel();
    let says = move |feed| says.send(feed).is_ok();
    let feeds = tokio::spawn(feeding(pieces, turns, says));
    for nth in 0..3_u8 {
        tokio::time::advance(NEARLY).await;
        turn.send(())
            .await
            .expect("what feeds the run hears a word");
        let given = feeder.send(Some(vec![nth])).await;
        given.expect("what feeds the run takes a piece");
        let went = tokio::time::timeout(PATIENCE, said.recv()).await;
        assert_eq!(
            went,
            Ok(Some(piece(&[nth]))),
            "piece {nth} goes for a word that came a second short of 180 from the one before, \
             three such waits being 537 seconds together"
        );
    }
    assert!(
        !feeds.is_finished(),
        "what feeds the run waits on its next word still"
    );
}

// The clock is on the far end's word alone. A word once come, what
// feeds a run waits on its asker's piece for as long as the asker
// takes: input comes as its asker has it, and one typed by hand may
// come minutes after the piece before.
#[tokio::test(start_paused = true)]
async fn what_feeds_a_run_waits_on_its_askers_piece_past_the_time_a_link_may_be_silent() {
    let (feeder, pieces) = fed::pieces();
    let (turn, turns) = mpsc::channel(1);
    let (says, mut said) = mpsc::unbounded_channel();
    let says = move |feed| says.send(feed).is_ok();
    let mut feeds = tokio::spawn(feeding(pieces, turns, says));
    turn.send(())
        .await
        .expect("what feeds the run hears a word");
    let early = tokio::time::timeout(SILENT_AFTER * 2, &mut feeds).await;
    assert!(
        early.is_err(),
        "what feeds a run waits on its asker's piece for 360 seconds and more: {early:?}"
    );
    let given = feeder.send(Some(b"one".to_vec())).await;
    given.expect("what feeds the run takes a piece");
    let went = tokio::time::timeout(PATIENCE, said.recv()).await;
    assert_eq!(
        went,
        Ok(Some(piece(b"one"))),
        "the piece goes for a word that came 360 seconds before it"
    );
}
