//! The tests of what a way's drawn wait may be (RETRIES.md): no less
//! than half of the whole, so a machine that stays down is dialled
//! at most a third oftener for the drawing, and a stretch drawn
//! after a drop is cut short for the window that asks its turn at
//! that machine. Time stands still in each but for what the test
//! waits on.

use std::sync::atomic::Ordering;

use super::one_budget::{Fails, Reached, WREN, keeping};
use super::*;
use crate::link::refused::Bringing;

// Each wait was drawn from two seconds up to its whole, so a way at
// its longest wait, a minute, was dialled every 31 seconds as a
// mean: about twice as often as its waits said, at a machine that
// stayed down.
#[tokio::test(start_paused = true)]
async fn a_way_that_fails_draws_no_wait_from_under_half_of_it() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(
        1,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 0.0),
    );
    tokio::time::sleep(Duration::from_secs(130)).await;
    let dialled: Vec<u64> = (node.dialled(began).iter())
        .map(|(_, at)| at.as_secs())
        .collect();
    assert_eq!(
        dialled,
        [0, 2, 4, 8, 16, 32, 62, 92, 122],
        "the least a node draws of waits of 2, 4, 8, 16, 32 and 60 seconds is 2, 2, 4, \
         8, 16 and 30: half of each, or the two seconds every wait keeps"
    );
}

// A link that dropped was dialled again after a stretch drawn up to
// 13.2 seconds where a node keeps 55 ways, and a window that asked
// its turn at that machine meanwhile, for the first time in ten
// minutes, waited the stretch out: an ask cut a wait short only
// where the whole wait was past two seconds, and the wait after a
// drop is two.
#[tokio::test(start_paused = true)]
async fn a_window_asking_in_a_stretch_drawn_after_a_drop_has_its_link_dialled_two_seconds_on() {
    let bringing = Bringing::drawing(|| 1.0);
    let mut node = keeping(0, Fails::Dialling(Duration::ZERO), bringing.clone());
    let wren = Reached::at("wren", &node.tells);
    node.keep(wren.clone());
    for number in 0..54 {
        let reached = Reached::at(&format!("rook-{number:02}"), &node.tells);
        node.keep(reached);
    }
    tokio::time::timeout(PATIENCE, async {
        while node.store.admitted_at("wren").is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(90)).await;
    wren.drops();
    let dropped = tokio::time::Instant::now();
    node.dialled(dropped);
    tokio::time::sleep(Duration::from_secs(1)).await;
    bringing.budget().watch("wren");
    tokio::time::sleep(Duration::from_secs(20)).await;
    let again = (node.dialled(dropped).into_iter())
        .find(|(machine, _)| *machine == WREN)
        .map(|(_, at)| at);
    assert_eq!(
        again,
        Some(Duration::from_secs(2)),
        "wren is dialled again the two seconds every wait keeps after its link \
         dropped, and not at the 13.2 its node drew"
    );
}

// Where a node keeps many ways, the most a wait is drawn up to is
// no less than two seconds and a window, a fifth of a second for
// each way and one more, so that all who dial a machine reach it
// five a second together. The change that drew every wait from
// half of it laid that window on the half, so a node of 55 ways
// drew a wait of eight seconds up to 15.2 and one of sixteen up to
// 19.2, past the whole of each, which no page said (council 000001
// of 9 December 2026: F21).
#[tokio::test(start_paused = true)]
async fn a_node_of_many_ways_lays_its_window_on_two_seconds_and_not_on_half_the_wait() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(
        0,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 1.0),
    );
    let wren = Reached::at("wren", &node.tells);
    wren.up.store(false, Ordering::Relaxed);
    node.keep(wren);
    for number in 0..54 {
        let reached = Reached::at(&format!("rook-{number:02}"), &node.tells);
        node.keep(reached);
    }
    tokio::time::sleep(Duration::from_secs(110)).await;
    let at: Vec<Duration> = (node.dialled(began).into_iter())
        .filter(|(machine, _)| *machine == WREN)
        .map(|(_, at)| at)
        .collect();
    let waited: Vec<u128> = (at.windows(2))
        .map(|pair| pair[1].saturating_sub(pair[0]).as_millis())
        .collect();
    // The first two waits are left out: the other 54 ways are still
    // being dialled for the first time through them, two a second,
    // and wren waits its turn behind those.
    assert_eq!(
        waited.get(2..4),
        Some(&[13_200, 16_000][..]),
        "nothing reaches wren, and the most its node draws of a wait of 8 seconds is \
         the 13.2 its window makes of two, and of 16 the whole: {waited:?}"
    );
}
