//! What a silence's count begins at after a start, and what the
//! journal's line says of it: the daemon's beginning, the last status
//! a hold said, or a pass that worked. Apart from the heartbeat's
//! cases, which run passes and their steps: these ask the count
//! alone.

use super::{FAILING, Lapse};
use std::time::{Duration, Instant};

// After a start the silence is counted from the daemon's beginning
// or, where it held for a newer watch's history, from when the hold
// last said its status: a hold says one each heartbeat for as long as
// it lasts. Counted from the beginning, the first pass after a hold
// of three hours told the journal no status had been said for 180
// minutes, a status having been said half a minute before (round
// 000506, F1, F13). The loop's own use of this is read, not run.
// The words read here are those of a count begun at either, which
// the case after this one holds whole.
#[test]
fn a_start_that_held_counts_its_silence_from_when_the_hold_last_said_its_status() {
    let began = Instant::now();
    let held_until = began + Duration::from_secs(10_800);
    let told = |mut lapse: Lapse, from: Instant, secs: u64| {
        lapse
            .line("logs", from + Duration::from_secs(secs))
            .map(|line| line.contains("in the 11 minutes since the watch"))
    };
    let short = FAILING.as_secs() - 1;
    let after = |held| Lapse::after_start(began, held);
    assert_eq!(
        [
            told(after(Some(held_until)), held_until, short),
            told(after(Some(held_until)), held_until, short + 1),
            told(after(None), began, short),
            told(after(None), began, short + 1),
        ],
        [None, Some(true), None, Some(true)],
        "a start that held didn't count its silence from when the hold last said its \
         status, or one that didn't from the daemon's beginning"
    );
}

// The line says what its count began at. After a start or a hold no
// pass has worked since, for hours or ever, and the line said «no
// pass has worked for 11 minutes» of both: the count is of the status
// last said, the words were of the last pass that worked. A pass
// that wrote and then failed hands on what it was lent, its
// beginning with it (round 000510, F3, F8, F13).
#[test]
fn a_silence_counted_from_a_start_or_a_hold_says_so() {
    let began = Instant::now();
    let held = began + FAILING;
    let said = |mut lapse: Lapse, from: Instant| lapse.line("logs", from + FAILING);
    let line = |why: &str| {
        Some(format!(
            "a pass is at work, its logs step just ended, {why}, so no status is said \
             until one writes it and the watch reads as stopped meanwhile"
        ))
    };
    let mut wrote = Lapse::after_start(began, None);
    wrote.wrote(began + Duration::from_secs(1));
    assert_eq!(
        [
            said(Lapse::after_start(began, None), began),
            said(Lapse::after_start(began, Some(held)), held),
            said(wrote.failed(Lapse::after_start(began, None)), began),
            said(Lapse::since(began), began),
        ],
        [
            line("and none has worked in the 11 minutes since the watch began"),
            line(
                "and none has worked in the 11 minutes since the watch last said it was \
                 on hold for a newer watch's history"
            ),
            line("and none has worked in the 11 minutes since the watch began"),
            line("but no pass has worked for 11 minutes"),
        ],
        "a silence counted from the watch's beginning, or from the last status a \
         hold said, was said as one counted from a pass that worked, or one \
         counted from a pass that worked wasn't"
    );
}
