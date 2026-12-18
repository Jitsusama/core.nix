//! When health's run ends: once a follower has ended and it has run long
//! enough, never while its followers are only quiet, on a start that
//! fails, and on a stop in the day's replay; how often it ticks on a
//! busy journal; and how long its end waits on its followers'.

use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use super::*;
use crate::follow::run::STOP_HEARD_WITHIN;
use crate::signals::{WRITES_WITHIN, ended_within};
use crate::source::tests::marks_of;

#[test]
fn an_end_stuck_past_its_kill_holds_health_by_its_own_bound() {
    // As a follower stuck on a stalled disk outlives its kill when health
    // ends by a fault, so health still exits and says why. On a thread of
    // its own, so an end that holds for good fails here. Its bound is a
    // second past the one health's own end waits by, so an end held by
    // that bound in place of its own returns too soon: a loaded builder
    // only ever makes it later, where a bound under health's own, read
    // against it on the wall, failed once at 5 s on a builder at load 41.
    // How long past its bound an end may hold health is held where
    // health's own followers won't end (`source/tests/followers.rs`).
    let within = WRITES_WITHIN + Duration::from_secs(1);
    let (ended, waited) = mpsc::channel();
    // Where a builder starts no thread for the end, it's called by the
    // one that asked, unbounded, as `ended_within` says: the end returns
    // then, and the case says so in place of holding to its guard.
    let (unstarted, asked_itself) = mpsc::channel();
    thread::spawn(move || {
        let since = Instant::now();
        let asked = thread::current().id();
        let returned = ended_within(
            move || {
                if thread::current().id() == asked {
                    let _ = unstarted.send(());
                    return;
                }
                loop {
                    thread::park();
                }
            },
            within,
        );
        let _ = ended.send((returned, since.elapsed()));
    });
    // Only a guard against a hang, so minutes long: it costs a passing
    // run nothing, and half a minute was passed once, on a builder with a
    // set of twenty-seven runs beside it, which failed another writer's
    // change here. How long the end held health is the thread's own
    // measure.
    let guard = within + Duration::from_secs(300);
    let took = waited.recv_timeout(guard);
    assert!(
        asked_itself.try_recv().is_err(),
        "this builder started no thread for the end, so nothing bounded it: {took:?}"
    );
    assert!(
        took.is_ok(),
        "an end that never returns still held health {guard:?} on, its bound {within:?}"
    );
    assert!(
        took.as_ref().is_ok_and(|(returned, _)| !returned),
        "an end that never returns was said to have returned: {took:?}"
    );
    assert!(
        took.as_ref().is_ok_and(|(_, took)| *took >= within),
        "an end bound by {within:?} held health only {took:?}, as if by health's own \
         {WRITES_WITHIN:?}"
    );
    let said = format!("hadn't returned {within:?} on");
    crate::source::tests::assert_marked(
        "a follower left running",
        // Its own bound names its line among the others' heard, whole from
        // the word before it, so no longer bound's line ends as it does.
        &[&said],
        1,
        crate::source::ERROR,
    );
}

#[test]
fn an_end_in_time_is_waited_for_and_unsaid() {
    // As each follower ends on its kill in milliseconds. Its bound of 5s is
    // this test's alone, naming its line among the others heard, whole
    // from the word before it: a bound of 3.5s ends in the same letters.
    let (ended, waited) = mpsc::channel();
    assert!(
        ended_within(
            move || {
                // A follower's kill taking its few milliseconds to land.
                thread::sleep(Duration::from_millis(20));
                let _ = ended.send(());
            },
            Duration::from_secs(5),
        ) && waited.try_recv().is_ok(),
        "an end that returned in time wasn't waited for"
    );
    assert!(
        marks_of(&["hadn't returned 5s on"]).is_empty(),
        "an end that returned in time was said to have left a follower running"
    );
}

#[test]
fn a_follower_that_ends_ends_health_once_it_has_run_long_enough() {
    // The end comes first and every look finds a minute gone, so health
    // has run long enough a few lines later, within a loop of two looks.
    // Until then it still takes what the other followers say.
    let (unread, ran, _) = Ran {
        ends: 1,
        after: 30,
        step: Duration::from_mins(1),
        ..Ran::default()
    }
    .ran();
    assert!(
        unread < 30,
        "health stopped taking the other followers' lines once one had ended"
    );
    assert!(
        ran >= SETTLED && ran <= SETTLED + Duration::from_mins(2),
        "health ran {ran:?} after a follower ended, so it forgot it had"
    );
}

#[test]
fn a_follower_that_ends_after_health_has_run_long_enough_ends_it_at_once() {
    // As a journalctl dying hours in: 30 lines at two looks a line, each
    // a minute on, so the end is read 61 minutes in, and health ends
    // within a few looks of it.
    let (unread, ran, _) = Ran {
        before: 30,
        ends: 1,
        held_for: SETTLED * 11,
        step: Duration::from_mins(1),
        ..Ran::default()
    }
    .ran();
    assert!(
        unread == 0 && ran <= Duration::from_mins(61 + 3),
        "health ran {ran:?}, leaving {unread} unread, after a follower ended an hour in"
    );
}

#[test]
fn health_ends_once_it_has_run_long_enough_while_its_other_followers_are_quiet() {
    // As on a journal, one follower ends and the rest hold their senders
    // and say nothing. Every look finds a half minute gone, so health
    // never waits on the quiet ones in real time, and a loop of two looks
    // can carry it a minute past. It still looks at the lid every loop.
    let (_, ran, looks) = Ran {
        ends: 1,
        held_for: SETTLED * 11,
        step: EVERY,
        ..Ran::default()
    }
    .ran();
    assert!(
        ran >= SETTLED && ran <= SETTLED + EVERY * 2 && looks >= 9,
        "health ran {ran:?}, looking {looks} times, after a follower ended while the others \
         were quiet"
    );
}

#[test]
fn quiet_followers_never_end_health() {
    // Every follower holds its sender and says nothing for half an hour,
    // health hearing only that nothing came, then they all go.
    let (_, ran, _) = Ran {
        held_for: SETTLED * 3,
        step: EVERY,
        ..Ran::default()
    }
    .ran();
    assert!(
        ran >= SETTLED * 3,
        "health ended {ran:?} in, while its followers were only quiet"
    );
}

#[test]
fn health_runs_on_while_no_follower_ends() {
    let (unread, _, _) = Ran {
        before: 30,
        step: Duration::from_mins(1),
        ..Ran::default()
    }
    .ran();
    assert_eq!(
        unread, 0,
        "health ended past ten minutes though no follower had"
    );
}

#[test]
fn health_ends_no_sooner_than_it_has_run_long_enough_however_its_followers_end() {
    // Each with no time gone as lines are read, and every sender gone
    // once they are: no follower ending, as when the replay's thread lets
    // go of its senders having sent no end; one ending; and two, as when
    // the replay can't start. The last wait is cut short to end health on
    // time, though the oversleeping waits leave it off the half minute,
    // and health still looks about every half minute as it waits, 19
    // times as the waits fall.
    for ends in [0, 1, 2] {
        let (unread, ran, looks) = Ran {
            ends,
            after: 3,
            ..Ran::default()
        }
        .ran();
        assert!(
            unread == 0 && ran >= SETTLED && ran <= SETTLED + OVERSLEPT && looks >= 18,
            "health ran {ran:?}, leaving {unread} unread and looking {looks} times as it waited, \
             after {ends} followers ended at its start"
        );
    }
}

#[test]
fn a_stop_before_the_first_tick_writes_no_day() {
    // A line a second, as the day's replay sends them, and a stop at the
    // clock's tenth look, four lines in and well within the half minute,
    // whose day so far would be written over any whole one a last run
    // kept on disk.
    let Outcome {
        result,
        unread,
        today,
        ..
    } = Ran {
        before: 30,
        step: Duration::from_secs(1),
        stops: 10,
        ..Ran::default()
    }
    .outcome();
    assert!(
        result.is_ok() && unread > 0 && today.is_none(),
        "a stop in the replay ended the run with {unread} unread, writing a day: {}",
        today.is_some()
    );
}

#[test]
fn a_stop_cuts_short_a_wait_for_a_line_from_a_sender_it_leaves() {
    // As the day's replay holds its senders past a stop while its merge
    // sends nothing, so only the run's own looks for a stop end it, in
    // real time, well within the half minute it would wait for a line.
    let into = tempfile::tempdir().expect("a folder");
    let mut follower = Follower::new("2026-11-12", into.path(), TimeZone::UTC);
    let (send, read) = mpsc::channel();
    let start = Instant::now();
    let result = run(
        &mut follower,
        &read,
        || (Instant::now(), wall(start.elapsed().as_secs())),
        |_| {},
        Looked::default,
        || start.elapsed() >= Duration::from_millis(100),
        || false,
        &|_| {},
        &|_| {},
    );
    let took = start.elapsed();
    drop(send);
    assert!(
        result.is_ok() && took < STOP_HEARD_WITHIN * 2,
        "a stop waited {took:?} for a line from a sender it left: {result:?}"
    );
}

#[test]
fn a_stop_before_the_first_tick_still_writes_the_days_it_holds() {
    // A day held from before, as one a full disk kept from the disk, and
    // today's first line taken, so only the held day is written.
    let into = tempfile::tempdir().expect("a folder");
    let mut follower = Follower::new("2026-11-12", into.path(), TimeZone::UTC);
    follower.take(&line(0)).expect("taken");
    follower.held.push(Day::new("2026-11-11"));
    let (send, read) = mpsc::channel();
    drop(send);
    let result = run(
        &mut follower,
        &read,
        || (Instant::now(), 0),
        |_| {},
        Looked::default,
        || true,
        || false,
        &|_| {},
        &|_| {},
    );
    let (held, today) = (
        written(into.path(), "2026-11-11").is_some(),
        written(into.path(), "2026-11-12").is_some(),
    );
    assert!(
        result.is_ok() && held && !today,
        "a stop before the first tick wrote the held day {held} and today {today}: {result:?}"
    );
}

#[test]
fn a_stop_writes_what_was_heard_since_the_last_tick() {
    // Forty lines at once and a look at the clock a second, two to each
    // line taken, so the half minute's ticks write at the 31st and 61st
    // looks, and the stop at the 70th comes four lines after the last.
    let Outcome {
        result,
        unread,
        today,
        ..
    } = Ran {
        before: 40,
        step: Duration::from_secs(1),
        stops: 70,
        ..Ran::default()
    }
    .outcome();
    let lines = today.map(|day| day.things["people"].lines);
    assert!(
        result.is_ok() && unread == 6 && lines == Some(34),
        "a stop didn't write the lines heard since the last tick: {unread} unread, {lines:?} \
         written"
    );
}

#[test]
fn a_stop_hears_out_followers_held_asleep_before_it_writes_the_day() {
    // The same forty lines and stop, but of followers held asleep between
    // beats, whose lines since the last beat are said only as the stop
    // ends them: the six unread by the stop are in the day it writes.
    let Outcome {
        result,
        unread,
        today,
        ..
    } = Ran {
        before: 40,
        step: Duration::from_secs(1),
        stops: 70,
        heard_out: true,
        ..Ran::default()
    }
    .outcome();
    let lines = today.map(|day| day.things["people"].lines);
    assert!(
        result.is_ok() && unread == 0 && lines == Some(40),
        "a stop didn't write what its followers said as it ended them: {unread} unread, \
         {lines:?} written"
    );
}

#[test]
fn a_stop_before_the_first_tick_hears_no_follower_out() {
    // The day's replay may be under way, so nothing is the day's to
    // write, and the followers aren't waited for.
    let into = tempfile::tempdir().expect("a folder");
    let mut follower = Follower::new("2026-11-12", into.path(), TimeZone::UTC);
    let (send, read) = mpsc::channel();
    send.send(Some(line(0))).expect("a line sent");
    let asked = Cell::new(false);
    let result = run(
        &mut follower,
        &read,
        || (Instant::now(), 0),
        |_| {},
        Looked::default,
        || true,
        || {
            asked.set(true);
            true
        },
        &|_| {},
        &|_| {},
    );
    assert!(
        result.is_ok()
            && !asked.get()
            && read.try_iter().count() == 1
            && written(into.path(), "2026-11-12").is_none(),
        "a stop before the first tick waited for its followers, or took or wrote their lines: \
         {result:?}"
    );
}

#[test]
fn a_start_that_fails_is_said_at_once_and_taken_as_an_end() {
    // On a Mac, log stream may start and log show then fail, so a follower
    // still holds its sender: only the end sent here ends health.
    let (lines, read) = mpsc::channel();
    let said = RefCell::new(Vec::new());
    let say = |words: &str| said.borrow_mut().push(words.to_owned());
    let ended = ended_by(Err(io::Error::other("log show: no room")), &lines, say);
    let heard: Vec<_> = read.try_iter().collect();
    assert!(
        heard == [None]
            && ended.to_string() == "its followers couldn't start: log show: no room"
            && said
                .borrow()
                .iter()
                .any(|words| words.contains("log show: no room")
                    && words.contains("starts again with every follower")),
        "a failed start wasn't said with what follows, taken as an end, or named in the exit: \
         {heard:?}, {ended}, {said:?}"
    );
    let ended = ended_by(Ok(()), &lines, say);
    assert!(
        read.try_iter().next().is_none()
            && ended.to_string() == "a follower ended, or the day's replay failed",
        "a start that worked sent an end, or ended health saying otherwise: {ended}"
    );
}

#[test]
fn a_busy_journal_still_ticks_every_half_minute() {
    let into = tempfile::tempdir().expect("a folder");
    let mut follower = Follower::new("2026-11-12", into.path(), TimeZone::UTC);
    let (lines, read) = mpsc::channel();
    for second in 0..9 {
        lines
            .send(Some(warning(NOON + second)))
            .expect("a line sent");
    }
    lines.send(None).expect("its end sent");
    drop(lines);
    // Each look at the clock finds ten seconds gone, so the lines come
    // far faster than the half minute a quiet journal would wait.
    let start = Instant::now();
    let mut asked = 0;
    let now = || {
        asked += 1;
        (
            start + Duration::from_secs(10 * asked),
            NOON + wall(10 * asked),
        )
    };
    // Only the looks taken as the lines are read count, not those taken
    // as health waits out its start once its follower has ended.
    let waiting = Cell::new(false);
    let mut looks = 0;
    run(
        &mut follower,
        &read,
        now,
        |_| waiting.set(true),
        || {
            if !waiting.get() {
                looks += 1;
            }
            Looked::default()
        },
        || false,
        || false,
        &|_| {},
        &|_| {},
    )
    .expect("the run");
    assert!(
        looks >= 3,
        "looked {looks} times over ten lines a hundred seconds apart"
    );
}
