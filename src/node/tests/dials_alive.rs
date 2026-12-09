//! The test of how many dials a node has out at once that have said
//! no hello (RETRIES.md): each is a program alive on the machine,
//! whether or not it still holds a turn. The change after head 2 of
//! 9 December 2026 had a silent dial give its turn on after three
//! seconds, and bounded those out at once by nothing but the pace
//! of starts. Time stands still but for what the test waits on.

use std::collections::BTreeSet;

use super::one_budget::{Fails, keeping};
use super::*;
use crate::link::refused::Bringing;

// The owner seat's ruling of 9 December 2026: a dial that gave its
// turn on is still a program alive, 62 MiB each where it is a
// tunnel's, and with every dial silent sixty were out at once on
// the machine a person works at. The node counts those begun and
// neither heard nor ended, and starts none past 32: the 27 that
// hung that day and four in flight fit, so no way that answers
// waits behind those that hang.
#[tokio::test(start_paused = true)]
async fn no_more_dials_are_out_unheard_at_once_than_the_node_may_have_alive() {
    let began = tokio::time::Instant::now();
    let hangs = Fails::Dialling(Duration::from_secs(240));
    let mut node = keeping(40, hangs, Bringing::default());
    tokio::time::sleep(Duration::from_secs(60)).await;
    let mut out: BTreeSet<usize> = BTreeSet::new();
    out.extend(node.dialled(began).iter().map(|(room, _)| *room));
    assert_eq!(
        out.len(),
        32,
        "each way hangs four minutes, so a minute on 32 dials are out, none of them \
         heard or ended, and the other eight wait: {out:?}"
    );
    tokio::time::sleep(Duration::from_secs(170)).await;
    assert!(
        node.dialled(began).is_empty(),
        "and none starts while all 32 hang, three minutes fifty in"
    );
    // The first four started inside two seconds and end four minutes
    // on; each end lets one that waited start.
    tokio::time::sleep(Duration::from_secs(40)).await;
    out.extend(node.dialled(began).iter().map(|(room, _)| *room));
    assert_eq!(
        out.len(),
        40,
        "as the dials that hung end, each of the eight that waited is dialled: {out:?}"
    );
}
