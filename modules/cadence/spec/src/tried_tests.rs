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
        let now = (true, at(seconds));
        let did = looked(&mut stood, now, fresh, |_| came, || at(seconds)).0;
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
    looked(&mut quick, (true, at(0)), brief, |_| stopped, || at(0));
    let mut left = Stood::default();
    let fresh = Duration::from_mins(5);
    looked(&mut left, (true, at(0)), fresh, |_| stopped, || at(0));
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

// The try again is timed from when the read stopped, not from when it
// began: Spec's read has a minute to its deadline, twice the half
// minute, so a try timed from the read's start came the moment the
// stop did, two hung reads back to back. A read that made its rows is
// timed from its start as it was, since they say what was read then.
#[test]
fn a_try_again_is_timed_from_when_the_read_stopped() {
    let fresh = Duration::from_mins(5);
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let stopped = Took {
        moved: true,
        stopped: true,
    };
    let mut hung = Stood::default();
    looked(&mut hung, (true, at(0)), fresh, |_| stopped, || at(60));
    let mut well = Stood::default();
    let made = |_: &mut Kept| read_well(true);
    looked(&mut well, (true, at(0)), fresh, made, || at(60));
    let waits = |stood: &Stood, seconds: u64| wait_of(stood, (true, at(seconds)), fresh);
    let tried = [89, 90].map(|seconds| {
        let since = age(hung.made, at(seconds));
        look(true, since, hung.stands(fresh))
    });
    assert_eq!(
        (
            [waits(&hung, 60), waits(&hung, 89), waits(&well, 60)],
            tried
        ),
        (
            [30, 1, 240].map(|seconds| Some(Duration::from_secs(seconds))),
            [Look::Leave, Look::Read]
        ),
        "a read that stopped a minute after it began wasn't tried again half a minute \
         after it stopped, or one that made its rows wasn't timed from its start"
    );
}

// A stop from before a place went unwatched and its rows stale is no
// part of the reads a later watch brings: the first of those that
// stops is tried again, where counted with the old one it waited the
// five minutes out and the place said it can't be read for all of
// them. A watch back within the five minutes brings the one try the
// old stop was owed and no more, so opening and shutting the launcher
// doesn't run a cadence that stays broken back to back.
#[test]
fn a_stop_from_before_nobody_watched_is_not_counted_with_a_later_one() {
    let fresh = Duration::from_mins(5);
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let stopped = Took {
        moved: true,
        stopped: true,
    };
    let walked = |steps: [(bool, u64); 4]| {
        let mut stood = Stood::default();
        steps.map(|(watched, seconds)| {
            let now = (watched, at(seconds));
            let did = looked(&mut stood, now, fresh, |_| stopped, || at(seconds)).0;
            (did, wait_of(&stood, now, fresh))
        })
    };
    let waits = |seconds: u64| Some(Duration::from_secs(seconds));
    assert_eq!(
        [
            walked([(true, 0), (false, 30), (true, 7200), (true, 7230)]),
            walked([(true, 0), (false, 30), (true, 31), (true, 331)]),
        ],
        [
            [
                (Look::Read, waits(30)),
                (Look::Unread, None),
                (Look::Read, waits(30)),
                (Look::Read, waits(300)),
            ],
            [
                (Look::Read, waits(30)),
                (Look::Unread, None),
                (Look::Read, waits(300)),
                (Look::Read, waits(300)),
            ],
        ],
        "a stop from before nobody watched was counted with one hours later, so that one \
         wasn't tried again; or a watch back inside the five minutes was given more \
         than the one try"
    );
}
