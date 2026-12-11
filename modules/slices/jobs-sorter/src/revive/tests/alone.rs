//! How long the reviver leaves the jobs slice's idle cache alone after
//! the kernel says it gave less: a minute from the answer, whichever
//! give-up the next ask is of, doubled by each short answer in a row,
//! with each line it says held word for word.

use super::cache::{ASKED, MIB, REST, holds, short, telling};
use super::*;
use crate::tests::own_dir;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// A reviver whose every ask for cache alone the kernel answers short
/// while the flag stands, and meets once it is lowered, on a clock
/// that stands still; and that flag.
fn short_of_cache(name: &str) -> (crate::tests::OwnDir, Reviver, Arc<AtomicBool>) {
    let own = own_dir(&format!("revive-alone-{name}"));
    holds(&own.0, 8 * WHOLE);
    let stands = Arc::new(AtomicBool::new(true));
    let read = Arc::clone(&stands);
    let mut reviver = Reviver::telling(
        &own.0,
        Some(4096),
        Box::new(move |_, words| {
            if words.ends_with("swappiness=0") && read.load(Ordering::SeqCst) {
                short()
            } else {
                Ok(())
            }
        }),
    );
    let stood = Instant::now();
    reviver.slice.clock = Box::new(move || stood);
    (own, reviver, stands)
}

/// Whether a give-up `seconds` after `began`, come and gone in that
/// look, was asked for its idle cache alone first: its first line says
/// what the cache gave, or that it gave less.
fn tried(reviver: &mut Reviver, began: Instant, seconds: u64) -> bool {
    let at = began + Duration::from_secs(seconds);
    let said = reviver.said.len();
    assert!(reviver.step(&laptop(23_044, 1), at), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at), "cleared: no ask");
    !reviver.said[said].contains("is left alone for")
}

#[test]
fn for_a_minute_after_idle_cache_gave_less_an_ask_goes_the_plain_way() {
    let (own, mut reviver, told) = telling("lasts", vec![short()]);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "the plain ask was met and the give-up stands: asked for the rest of a gibibyte"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(200)),
        "a second give-up, long after, is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            REST.to_string(),
            format!("{ASKED} swappiness=0"),
        ],
        "the rest is a gibibyte less the ask counted once, and not for cache first; the \
         next give-up is"
    );
    assert_eq!(
        reviver.said[1..3],
        [
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, and the jobs slice's idle cache gave less 1 s ago and \
             is left alone for 60 s, so the jobs slice \
             gave back 453 MiB off cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, besides 570 MiB asked of idle cache \
             that gave less, last 1 s before.",
        ],
        "the cache that gave less is counted neither in all nor as given"
    );
}

#[test]
fn a_give_up_that_outlasts_the_minute_is_asked_for_its_idle_cache_again() {
    let (own, mut reviver, told) = telling("outlasts", vec![short()]);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6, 16, 36, 76] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert!(
        !reviver.step(&laptop(461_199, 0), at(77)),
        "cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            REST.to_string(),
            WHOLE.to_string(),
            WHOLE.to_string(),
            WHOLE.to_string(),
            format!("{WHOLE} swappiness=0"),
        ],
        "each ask within the minute goes the plain way, and the first past it is for cache"
    );
    assert_eq!(
        reviver.said[4..],
        [
            "kswapd gave up reclaiming and stayed so 20 s after the jobs slice was asked for \
             1024 MiB, and the jobs slice's idle cache gave less 36 s ago and \
             is left alone for 60 s, so the jobs slice \
             gave back 1024 MiB off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 40 s after the jobs slice was asked for \
             1024 MiB, so the jobs slice gave back 1024 MiB of idle cache to bring it back.",
            "kswapd came back 77 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 6 times, for 5120 MiB in all, 1024 MiB of it of idle cache \
             alone, besides 570 MiB asked of idle cache that gave less, last 1 s before.",
        ],
        "the ending says what cache gave and what was asked of it besides"
    );
}

#[test]
fn the_time_a_short_ask_for_cache_took_is_said_and_the_cache_left_alone_from_its_answer() {
    let own = own_dir("revive-cache-took");
    holds(&own.0, 400 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    // The machine's clock, which the kernel's answer to an ask for
    // cache moves on 7.54 s.
    let clock = Arc::new(Mutex::new(began));
    let (moved, read) = (Arc::clone(&clock), Arc::clone(&clock));
    let mut answers = VecDeque::from(vec![short()]);
    let mut reviver = Reviver::telling(
        &own.0,
        Some(4096),
        Box::new(move |_, words| {
            if words.ends_with("swappiness=0") {
                *moved.lock().unwrap() += Duration::from_millis(7_540);
            }
            answers.pop_front().unwrap_or(Ok(()))
        }),
    );
    reviver.slice.clock = Box::new(move || *read.lock().unwrap());
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(8)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(66)),
        "a give-up 58 s after the last is asked of at once"
    );
    assert_eq!(
        [&reviver.said[0], &reviver.said[2]],
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 400 MiB of idle cache in 7.5 s, so the jobs slice gave back \
             570 MiB off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming again 58 s after it came back with the jobs slice asked \
             for 570 MiB in all, 285 MiB short of its high marks, and the jobs slice's idle \
             cache gave less 58 s ago and \
             is left alone for 60 s, so the jobs slice gave back 1024 MiB off cache and \
             programs alike to bring it back.",
        ],
        "the clock is read as the ask for cache is made and again as the kernel answers, \
         and the minute counts from the answer: 66 s after the look is 58 s after it"
    );
}

#[test]
fn the_cache_is_left_alone_for_a_minute_and_no_longer() {
    for (seconds, asked) in [
        (59, WHOLE.to_string()),
        (60, format!("{WHOLE} swappiness=0")),
    ] {
        let (own, mut reviver, told) = telling(&format!("edge-{seconds}"), vec![short()]);
        holds(&own.0, 8 * WHOLE);
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
        assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "a give-up within a minute of the last is asked of at once"
        );
        assert_eq!(
            told.lock().unwrap()[2],
            asked,
            "{seconds} s after its idle cache gave less"
        );
    }
}

#[test]
fn each_short_answer_in_a_row_doubles_how_long_the_cache_is_left_alone() {
    let mut answers: Vec<io::Result<()>> = (0..8).map(|_| Ok(())).collect();
    // The first ask for cache, and the one a minute on.
    answers[0] = short();
    answers[6] = short();
    let (own, mut reviver, told) = telling("doubles", answers);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6, 16, 36, 76, 156, 316] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert!(
        !reviver.step(&laptop(461_199, 0), at(317)),
        "cleared: no ask"
    );
    assert_eq!(
        told.lock().unwrap()[6..],
        [
            format!("{WHOLE} swappiness=0"),
            WHOLE.to_string(),
            WHOLE.to_string(),
            format!("{WHOLE} swappiness=0"),
        ],
        "cache at 76 s, which gave less; the plain way 80 s after that, inside two minutes; \
         cache again 240 s after it"
    );
    assert_eq!(
        reviver.said[5..],
        [
            "kswapd gave up reclaiming and stayed so 40 s after the jobs slice was asked for \
             1024 MiB, and the jobs slice gave back less than 1024 MiB of idle cache in 0.0 s, \
             so the jobs slice gave back 1024 MiB off cache and programs alike to bring it \
             back.",
            "kswapd gave up reclaiming and stayed so 80 s after the jobs slice was asked for \
             1024 MiB, and the jobs slice's idle cache gave less 80 s ago and \
             is left alone for 120 s, so the jobs slice \
             gave back 1024 MiB off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 160 s after the jobs slice was asked for \
             1024 MiB, so the jobs slice gave back 1024 MiB of idle cache to bring it back.",
            "kswapd came back 317 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 8 times, for 7168 MiB in all, 1024 MiB of it of idle cache \
             alone, besides 1594 MiB asked of idle cache that gave less, last 1 s before.",
        ],
        "both short asks are counted besides, and the second is said at its own size"
    );
}

#[test]
fn a_plain_ask_within_the_minute_that_falls_short_says_both() {
    let (own, mut reviver, _) = telling("within-short", vec![short(), Ok(()), short()]);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said[1..],
        [
            format!(
                "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked \
                 for 570 MiB, and the jobs slice's idle cache gave less 1 s ago and \
                 is left alone for 60 s, and the jobs \
                 slice gave back less than 453 MiB off cache and programs alike: {error}"
            ),
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, 1 of them falling short, for 1024 MiB in all, besides \
             570 MiB asked of idle cache that gave less, last 1 s before."
                .to_owned(),
        ]
    );
}

#[test]
fn an_ask_for_cache_the_slice_meets_ends_the_doubling() {
    let mut answers: Vec<io::Result<()>> = (0..6).map(|_| Ok(())).collect();
    // The first give-up's ask for cache, and the third's.
    answers[0] = short();
    answers[3] = short();
    let (own, mut reviver, told) = telling("met", answers);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for (gave_up, came_back) in [(0, 1), (61, 62), (200, 201)] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(gave_up)),
            "asked at once"
        );
        assert!(
            !reviver.step(&laptop(461_199, 0), at(came_back)),
            "cleared: no ask"
        );
    }
    assert!(
        reviver.step(&laptop(23_044, 1), at(290)),
        "a fourth give-up, 90 s after the third's short answer, is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            format!("{ASKED} swappiness=0"),
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            format!("{ASKED} swappiness=0"),
        ],
        "the second give-up's cache was given, so the third's short answer leaves it alone \
         a minute again, not two"
    );
}

#[test]
fn a_row_of_short_answers_doubles_the_time_alone_up_to_a_quarter_of_an_hour() {
    let (_own, mut reviver, stands) = short_of_cache("row");
    let began = Instant::now();
    // Each try comes as the time alone runs out, and each look a
    // second before it finds the cache still left alone: a minute,
    // two, four, eight, then fifteen and not sixteen.
    for (seconds, cache) in [
        (0, true),
        (59, false),
        (60, true),
        (179, false),
        (180, true),
        (419, false),
        (420, true),
        (899, false),
        (900, true),
        (1799, false),
    ] {
        assert_eq!(
            tried(&mut reviver, began, seconds),
            cache,
            "{seconds} s after the first short answer"
        );
    }
    let last = &reviver.said[reviver.said.len() - 2];
    assert!(
        last.contains(
            "the jobs slice's idle cache gave less 899 s ago and is left alone for 900 s"
        ),
        "the line says how long the cache is left alone, not {last:?}"
    );
    stands.store(false, Ordering::SeqCst);
    assert!(
        tried(&mut reviver, began, 1800),
        "a quarter of an hour after the fifth short answer the cache is asked for again"
    );
}

#[test]
fn a_short_answer_long_after_the_last_time_alone_ran_out_begins_a_row_anew() {
    let (_own, mut reviver, _stands) = short_of_cache("anew");
    let began = Instant::now();
    // The first time alone ran out at 60 s; a short answer 301 s after
    // that is no give-up's next ask, so it is left alone a minute, not
    // two.
    for (seconds, cache) in [(0, true), (361, true), (420, false), (421, true)] {
        assert_eq!(
            tried(&mut reviver, began, seconds),
            cache,
            "{seconds} s after the first short answer"
        );
    }
    let (_own, mut reviver, _stands) = short_of_cache("in-a-row");
    for (seconds, cache) in [(0, true), (360, true), (479, false), (480, true)] {
        assert_eq!(
            tried(&mut reviver, began, seconds),
            cache,
            "{seconds} s after the first short answer, the second inside the row"
        );
    }
}
