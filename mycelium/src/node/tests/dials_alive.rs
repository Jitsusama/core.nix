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

/// A way in that hangs four minutes at each dial and has named no
/// machine: one numbered `number`, which keeps the name its machine
/// says once a link says one where `keeps`, as a provider's program
/// and a line of a file do, and never where not, as a destination
/// the node was started with. Each dial tells `dialled` which and
/// when.
struct Unnamed {
    number: usize,
    keeps: bool,
    dialled: mpsc::UnboundedSender<(usize, tokio::time::Instant)>,
}

impl Dial for Unnamed {
    fn describe(&self) -> String {
        format!("a way numbered {}", self.number)
    }

    fn lasting(&self) -> Option<String> {
        self.keeps.then(|| format!("reach place-{}", self.number))
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let _ = self
            .dialled
            .send((self.number, tokio::time::Instant::now()));
        async {
            tokio::time::sleep(Duration::from_secs(240)).await;
            Err(io::Error::new(
                io::ErrorKind::NetworkUnreachable,
                "no network reaches it",
            ))
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        words.to_vec()
    }
}

/// How many of forty ways that have named no machine, each hanging
/// four minutes, a node has dialled a minute after it began, where
/// each keeps the name its machine says or doesn't, as `keeps`
/// says.
async fn out_a_minute_on(keeps: bool) -> usize {
    out_after(keeps, Duration::from_secs(60)).await
}

/// How many of those forty ways a node has dialled `on` after it
/// began.
async fn out_after(keeps: bool, on: Duration) -> usize {
    let began = tokio::time::Instant::now();
    let mut node = keeping(0, Fails::Unheard, Bringing::default());
    for number in 0..40 {
        let dialled = node.tells.clone();
        node.keep(Unnamed {
            number,
            keeps,
            dialled,
        });
    }
    tokio::time::sleep(on).await;
    let out: BTreeSet<usize> = (node.dialled(began).iter())
        .map(|(machine, _)| *machine)
        .collect();
    out.len()
}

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
    out.extend(node.dialled(began).iter().map(|(machine, _)| *machine));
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
    // on; each end lets one that waited start, and not the way that
    // ended, since turns are given in the order they were asked
    // and that way asks again only two seconds on.
    tokio::time::sleep(Duration::from_secs(40)).await;
    out.extend(node.dialled(began).iter().map(|(machine, _)| *machine));
    assert_eq!(
        out.len(),
        40,
        "as the dials that hung end, each of the eight that waited is dialled: {out:?}"
    );
}

// A way names no machine until a link over it first says hello, a
// provider's program and a line of a file alike, so on a node just
// started none does. (The way the node dials a machine it made by
// is named from its book, and is no part of this; a `--via` or a
// vias line to that machine is.) A dial of a way that
// names none was counted thirty seconds and no
// longer, as one whose link can't be seen to stand: with the path
// dead as the node started, the 32 turned over each half minute
// and every program was out inside a minute, which the count was
// made to end (council 000001 of 9 December 2026: F2, F13, F19).
#[tokio::test(start_paused = true)]
async fn a_dial_that_has_named_no_machine_yet_is_counted_until_it_ends() {
    assert_eq!(
        out_a_minute_on(true).await,
        32,
        "each way keeps the name its machine will say and hangs four minutes, so a \
         minute on 32 are out and the other eight wait"
    );
}

// A way that keeps no name, as a destination the node was started
// with, can't be seen to stand, so its dial is counted for what an
// end that answers at once is given: were it counted until it
// ended, each of its links that stands would hold one of the 32
// for as long as it stood.
#[tokio::test(start_paused = true)]
async fn a_dial_of_a_way_that_keeps_no_name_is_counted_thirty_seconds() {
    assert_eq!(
        out_after(false, Duration::from_secs(28)).await,
        32,
        "four go each three seconds, so 32 are out inside twenty-four, and the other \
         eight wait while the first is still counted, two seconds short of its thirty"
    );
    assert_eq!(
        out_a_minute_on(false).await,
        40,
        "and from thirty seconds the first are counted no longer, so all forty are \
         dialled inside the minute"
    );
}

// A dial of a way that keeps a name is counted five minutes and
// no longer, whenever its link gives it up: at five where the way
// was heard over in this run, at fifteen where it was not, its
// program living the ten between uncounted (RETRIES.md). Counted
// on, one whose program outlived its link would hold one of the 32
// for good.
#[tokio::test(start_paused = true)]
async fn a_named_dial_that_hangs_is_counted_five_minutes_and_no_longer() {
    let began = tokio::time::Instant::now();
    let hangs = Fails::Dialling(Duration::from_secs(400));
    let mut node = keeping(40, hangs, Bringing::default());
    tokio::time::sleep(Duration::from_secs(295)).await;
    let mut out: BTreeSet<usize> = BTreeSet::new();
    out.extend(node.dialled(began).iter().map(|(machine, _)| *machine));
    assert_eq!(
        out.len(),
        32,
        "each way hangs past six minutes, so 32 are out and none more, five short \
         of five minutes in: {out:?}"
    );
    tokio::time::sleep(Duration::from_secs(25)).await;
    out.extend(node.dialled(began).iter().map(|(machine, _)| *machine));
    assert_eq!(
        out.len(),
        40,
        "five minutes after each of the first began it is counted no longer, though \
         it hangs still, and the eight that waited are dialled: {out:?}"
    );
}
