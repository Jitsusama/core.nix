//! The test of what a dial that says nothing may cost the rest of a
//! node's dials (RETRIES.md): it holds its turn three seconds and
//! no longer, while its link goes on waiting for its hello. Head 2
//! of 9 December 2026 held such a turn thirty seconds. Time stands
//! still but for what the test waits on.

use super::one_budget::{ANOTHER, Fails, keeping};
use super::*;
use crate::link::refused::Bringing;

// K205V7's finding (7b875f91), 9 December 2026: a home's path moved
// and its 56 links failed inside nine seconds. 29 were up again 39
// seconds after the first failed; the other 27 hung four minutes
// each on a path that was gone, saying nothing. No dial took a turn
// then. Under a budget of four in flight, each of the 27 holding its
// turn thirty seconds, the 29 would have come up minutes later.
#[tokio::test(start_paused = true)]
async fn ways_that_hang_hold_a_turn_three_seconds_and_those_that_answer_are_up_as_soon() {
    let began = tokio::time::Instant::now();
    let hangs = Fails::Dialling(Duration::from_secs(240));
    let mut node = keeping(27, hangs, Bringing::default());
    for number in 27..56 {
        node.keep_reached(&format!("rook-{number:02}"));
    }
    tokio::time::sleep(Duration::from_secs(60)).await;
    let dialled = node.dialled(began);
    let up: Vec<Duration> = (dialled.iter())
        .filter(|(machine, _)| *machine == ANOTHER)
        .map(|(_, at)| *at)
        .collect();
    assert_eq!(
        up.len(),
        29,
        "each of the 29 ways that answer is dialled once in the minute and stands, \
         though the 27 asked their turns first and hang four minutes each: {dialled:?}"
    );
    assert!(
        up.iter().max() <= Some(&Duration::from_secs(39)),
        "and the last of them inside the 39 seconds they took that day: {up:?}"
    );
    let hung = dialled
        .iter()
        .filter(|(machine, _)| *machine != ANOTHER)
        .count();
    assert_eq!(
        hung, 27,
        "while each way that hangs was dialled once and is waited on still: {dialled:?}"
    );
}
