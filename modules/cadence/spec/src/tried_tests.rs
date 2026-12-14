//! When a read that stopped is tried again.

use super::tests::read_well;
use super::*;

// A read that stopped is tried again half a minute on, once: its
// headline says the place can't be read, and something passing, as a
// lock held, would leave it saying so for the whole five minutes its
// rows stand. A second in a row waits the five minutes out, as each
// after it does, so a cadence that stays broken isn't run back to back;
// a read that makes something starts the count again. Each wait is the
// same by the loop's own asking.
#[test]
fn a_read_that_stopped_is_tried_again_once_before_its_rows_would_stand() {
    let fresh = Duration::from_mins(5);
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let stopped = Took {
        moved: true,
        stopped: true,
    };
    let mut stood = Stood::default();
    let mut step = |seconds: u64, came: Took| {
        let did = looked(&mut stood, (true, at(seconds)), fresh, |_| came).0;
        (did, wait_of(&stood, (true, at(seconds)), fresh))
    };
    let waits = |seconds: u64| Some(Duration::from_secs(seconds));
    assert_eq!(
        [
            step(0, stopped),
            step(29, stopped),
            step(30, stopped),
            step(60, stopped),
            step(329, stopped),
            step(330, stopped),
            step(630, read_well(true)),
            step(930, stopped),
            step(960, read_well(true)),
            step(1259, stopped),
        ],
        [
            (Look::Read, waits(30)),
            (Look::Leave, waits(1)),
            (Look::Read, waits(300)),
            (Look::Leave, waits(270)),
            (Look::Leave, waits(1)),
            (Look::Read, waits(300)),
            (Look::Read, waits(300)),
            (Look::Read, waits(30)),
            (Look::Read, waits(300)),
            (Look::Leave, waits(1)),
        ],
        "a read that stopped wasn't tried again half a minute on and once, or one that \
         made something didn't start the count again"
    );
}

// A place whose rows stand under half a minute is tried again no later
// than they'd stand, and nobody watching a place whose read stopped has
// its headline said stale as soon as the try would have come.
#[test]
fn a_try_again_comes_no_later_than_the_rows_would_stand() {
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let stopped = Took {
        moved: true,
        stopped: true,
    };
    let brief = Duration::from_secs(10);
    let mut quick = Stood::default();
    looked(&mut quick, (true, at(0)), brief, |_| stopped);
    let mut left = Stood::default();
    looked(&mut left, (true, at(0)), Duration::from_mins(5), |_| {
        stopped
    });
    let unwatched = [29, 30].map(|seconds| {
        look(
            false,
            age(left.made, at(seconds)),
            left.stands(Duration::from_mins(5)),
        )
    });
    assert_eq!(
        (wait_of(&quick, (true, at(0)), brief), unwatched),
        (Some(brief), [Look::Leave, Look::Unread]),
        "a try again waited past the rows' own standing, or a stopped read nobody \
         watches wasn't said stale when its try would have come"
    );
}
