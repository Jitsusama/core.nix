//! A machine said started to a node that runs: each way to it waits
//! the least from that word, as a way a links file named while the
//! node ran does, and one waiting out a drawn wait is told. Time
//! stands still but for what a case moves.

use super::*;
use crate::lines::said_holding;

/// The least every wait keeps, as a node hands it.
const LEAST: Duration = Duration::from_secs(2);

/// What a way would wait undrawn, and the wait after that one.
const WAITS: (Duration, Duration) = (Duration::from_secs(8), Duration::from_secs(16));

/// What a way that waits the least waits, and the wait after it.
const AT_THE_LEAST: (Duration, Duration) = (LEAST, WAITS.0);

// A machine was said started to a home that ran, whose way to it had
// failed for hours and waited ten minutes between dials. The one dial
// made at the word fell before the machine's sshd listened, the waits
// after it doubled across the second it did, and the home listed the
// machine ready 252 seconds after it was asked for.
#[tokio::test(start_paused = true)]
async fn a_way_whose_machine_is_said_started_waits_the_least_for_a_minute_from_the_word() {
    let budget = Budget::default();
    let mut way = budget.way(1);
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        WAITS,
        "a way its file's first read named waits its whole wait before a start is said"
    );

    budget.started("wren");

    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "wren was said started, so its way waits the least and its whole wait after"
    );
    tokio::time::advance(NAMED_FOR.saturating_sub(Duration::from_secs(1))).await;
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "a second short of a minute after the word the way waits the least still"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        WAITS,
        "a minute after the word the way waits as any way does"
    );
}

// A start said of one machine is no word of another: a way to a
// machine that stays down keeps its doubled waits.
#[tokio::test(start_paused = true)]
async fn a_start_said_of_one_machine_leaves_a_way_to_another_its_whole_wait() {
    let budget = Budget::default();
    let (mut wren, mut gull) = (budget.way(1), budget.way(1));

    budget.started("wren");

    assert_eq!(
        gull.drawn("gull", LEAST, WAITS),
        WAITS,
        "nothing said gull started, so its way waits its whole wait"
    );
    assert_eq!(
        wren.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "and wren's way, said started, waits the least"
    );
}

// The least wait is for a machine whose sshd isn't up yet. Once a
// link to it stands it is up, and a drop after that is any drop; a
// machine stopped and said started again is one just started again.
#[tokio::test(start_paused = true)]
async fn a_link_that_stands_ends_the_least_wait_until_the_machine_is_said_started_again() {
    let budget = Budget::default();
    let mut way = budget.way(1);
    budget.started("wren");
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "wren was said started, so its way waits the least"
    );

    let mut flight = budget.turn("wren", || ()).await;
    flight.stands();
    drop(flight);

    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        WAITS,
        "a link to wren stood since the word, so its way waits as any way does"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    budget.started("wren");
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "wren was said started again after its link stood, so its way waits the least again"
    );
}

// A machine a links file names as it is made may be said started
// most of a minute later, with its sshd still to come: the minute is
// counted from the later word.
#[tokio::test(start_paused = true)]
async fn a_way_in_its_named_minute_waits_the_least_a_minute_from_a_start_said_in_it() {
    let budget = Budget::default();
    let mut way = budget.way(2);
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "a way a file's second read named waits the least from when it is kept"
    );
    tokio::time::advance(Duration::from_secs(50)).await;

    budget.started("wren");

    tokio::time::advance(Duration::from_secs(30)).await;
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        AT_THE_LEAST,
        "thirty seconds after wren was said started its way waits the least, though it \
         was named eighty seconds ago"
    );
    tokio::time::advance(Duration::from_secs(30)).await;
    assert_eq!(
        way.drawn("wren", LEAST, WAITS),
        WAITS,
        "a minute after the word the way waits as any way does"
    );
}

// Each way that waits the least is dialled every two seconds, and
// as many as may do so already take the two starts a second a node
// makes in all: a machine said started beside them takes its turn as
// any way does, and the log says so once.
#[tokio::test(start_paused = true)]
async fn a_machine_said_started_beside_as_many_as_may_wait_the_least_waits_as_any_does() {
    let budget = Budget::default();
    let mut named = Vec::new();
    for number in 0..NAMED_MOST {
        let (mut way, machine) = (budget.way(2), format!("gull-{number}"));
        assert_eq!(
            way.drawn(&machine, LEAST, WAITS),
            AT_THE_LEAST,
            "{machine}, named as its node runs, waits the least"
        );
        named.push(way);
    }
    let mut way = budget.way(1);

    budget.started("wren");

    for look in ["first", "second"] {
        assert_eq!(
            way.drawn("wren", LEAST, WAITS),
            WAITS,
            "at its {look} wait wren's way waits as any does: {NAMED_MOST} wait the least"
        );
    }
    assert_eq!(
        said_holding("wren was said started"),
        [
            "wren was said started, but 4 ways are dialled again 2 s after each dial that \
             fails already, so it waits as any way does"
        ],
        "the log says once that wren, said started, waits as any way does"
    );
}

// Two ways may reach one machine, and each waits again and again
// in the minute: the log says the machine's least wait as it begins
// and at no dial after.
#[tokio::test(start_paused = true)]
async fn the_log_says_once_that_a_machine_said_started_is_dialled_at_the_least() {
    let budget = Budget::default();
    let mut ways = [budget.way(1), budget.way(1)];

    budget.started("wren");

    for way in [0, 1, 0] {
        assert_eq!(
            ways[way].drawn("wren", LEAST, WAITS),
            AT_THE_LEAST,
            "each way to wren waits the least at each wait in the minute"
        );
    }
    assert_eq!(
        said_holding("wren was said started"),
        [
            "wren was said started, so until its link stands or 60 s have passed it is \
             dialled again 2 s after each dial that fails, and no wait longer than that \
             is drawn"
        ],
        "the log says wren's least wait once, as it begins"
    );
}

// A way that failed for hours waits ten minutes between dials. An
// ask at a window has one dialled early once in ten minutes and no
// oftener, and a machine said started inside those ten minutes
// would wait them out: the word tells the way whatever was hurried.
#[tokio::test(start_paused = true)]
async fn a_start_said_tells_a_way_waiting_out_its_wait_though_one_was_dialled_early_before() {
    let budget = Budget::default();
    let mut asks = budget.watches();
    budget.watch("wren");
    budget.hurried("wren");
    let hurried = budget.watched("wren");
    asks.mark_unchanged();
    budget.watch("wren");
    assert!(
        !asks.has_changed().expect("the budget stands"),
        "an ask after a way was dialled early tells no way"
    );

    budget.started("wren");

    assert!(
        asks.has_changed().expect("the budget stands"),
        "a start said of wren told no way that waits, though it may be dialled early"
    );
    assert_ne!(
        budget.watched("wren"),
        hurried,
        "wren's way reads the ask it was dialled early for, so it would wait on"
    );
}
