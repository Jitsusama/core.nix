//! How long the reviver leaves the jobs slice's idle cache alone after
//! the kernel says it gave less: a minute from the answer, doubled by
//! each short answer in a row, for as long as the trouble is the same,
//! with each line it says held word for word.

use super::cache::{ASKED, MIB, REST, holds, short, telling};
use super::*;
use crate::tests::own_dir;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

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
             is left alone for 60 s from then, so the jobs slice \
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
             is left alone for 60 s from then, so the jobs slice \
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
             is left alone for 60 s from then, so the jobs slice gave back 570 MiB off cache and \
             programs alike to bring it back, 570 MiB being what a shortfall of 285 MiB is \
             sized to.",
        ],
        "the clock is read as the ask for cache is made and again as the kernel answers, \
         and the minute counts from the answer: 66 s after the look is 58 s after it"
    );
}

#[test]
fn the_cache_is_left_alone_for_a_minute_and_no_longer() {
    for (seconds, asked) in [
        (59, ASKED.to_string()),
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
             is left alone for 120 s from then, so the jobs slice \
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
                 is left alone for 60 s from then, and the jobs \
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
fn an_ask_for_cache_the_slice_meets_ends_the_row() {
    let mut answers: Vec<io::Result<()>> = (0..10).map(|_| Ok(())).collect();
    // The first ask for cache, and the third: the second, 76 s in, is
    // met.
    answers[0] = short();
    answers[7] = short();
    let (own, mut reviver, told) = telling("met", answers);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6, 16, 36, 76, 156] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert!(
        !reviver.step(&laptop(461_199, 0), at(157)),
        "cleared: no ask"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(216)),
        "come back 59 s on, a minute after the third ask for cache gave less: asked at once"
    );
    assert_eq!(
        told.lock().unwrap()[6..],
        [
            format!("{WHOLE} swappiness=0"),
            format!("{WHOLE} swappiness=0"),
            WHOLE.to_string(),
            format!("{WHOLE} swappiness=0"),
        ],
        "the second ask for cache was met, so the third's short answer leaves the cache \
         alone a minute again, not two"
    );
}

/// A reviver whose every ask for cache alone the kernel answers
/// short, on a clock that stands still, after a give-up of 77 s whose
/// asks for cache at its start and 76 s in leave the cache alone two
/// minutes from the second.
fn left_two_minutes(name: &str, began: Instant) -> (crate::tests::OwnDir, Reviver) {
    let own = own_dir(&format!("revive-alone-{name}"));
    holds(&own.0, 8 * WHOLE);
    let mut reviver = Reviver::telling(
        &own.0,
        Some(4096),
        Box::new(|_, words| {
            if words.ends_with("swappiness=0") {
                short()
            } else {
                Ok(())
            }
        }),
    );
    reviver.slice.clock = Box::new(move || began);
    for seconds in [0, 1, 6, 16, 36, 76] {
        assert!(
            reviver.step(&laptop(23_044, 1), began + Duration::from_secs(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(77)),
        "cleared: no ask"
    );
    (own, reviver)
}

#[test]
fn a_give_up_come_back_within_a_minute_is_the_same_trouble_and_goes_on_with_the_row() {
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    let (_own, mut reviver) = left_two_minutes("come-back", began);
    let said = reviver.said.len();
    // Come back 59 s after the last ended, it is asked 60 s, 65 s,
    // 75 s and 95 s after the cache gave less, each inside the two
    // minutes; 135 s after, for its cache, which gives less again.
    for seconds in [136, 141, 151, 171, 211, 291] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    let asks = &reviver.said[said..];
    assert!(
        asks[0].contains(
            "kswapd gave up reclaiming again 59 s after it came back with the jobs slice asked \
             for 5120 MiB in all, 285 MiB short of its high marks, and the jobs slice's idle \
             cache gave less 60 s ago and is left alone for 120 s from then, so"
        ),
        "its first ask is left to the plain way, not {:?}",
        asks[0]
    );
    assert!(
        asks[4].contains("gave back less than 1024 MiB of idle cache in 0.0 s"),
        "the first ask past the two minutes is for cache, not {:?}",
        asks[4]
    );
    assert!(
        asks[5].contains("gave less 80 s ago and is left alone for 240 s from then"),
        "its short answer is the third of the row, not {:?}",
        asks[5]
    );
}

#[test]
fn a_give_up_a_minute_after_the_last_ended_is_asked_for_its_cache_first_and_begins_a_row() {
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    let (_own, mut reviver) = left_two_minutes("other", began);
    let said = reviver.said.len();
    // 61 s after the cache gave less, with two minutes to leave it
    // alone, and 60 s after the give-up that was asked ended.
    assert!(reviver.step(&laptop(23_044, 1), at(137)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(138)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        reviver.said[said..],
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 570 MiB of idle cache in 0.0 s, so the jobs slice gave back \
             570 MiB off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, and the jobs slice's idle cache gave less 1 s ago and is left alone for \
             60 s from then, so the jobs slice gave back 453 MiB off cache and programs alike \
             to bring it back.",
        ],
        "other trouble is asked for its cache as every give-up was, and its short answer \
         leaves the cache alone a minute, not four"
    );
}

/// Each line a give-up that lasts is asked with over twenty-three
/// asks, every ask for cache answered short after a second and a half
/// of the machine's clock. Each ask comes at the first look past its
/// wait, which a look every second puts a part of a second late:
/// 0.4 s here, so three asks at the longest wait are 901.2 s apart,
/// and four 1201.6 s. At the ask numbered `little`, counted from
/// nought, and at no other, under a mebibyte of the slice's cache
/// reads as surely idle.
fn lasting(name: &str, little: Option<usize>) -> Vec<String> {
    let own = own_dir(&format!("revive-alone-{name}"));
    let began = Instant::now();
    let clock = Arc::new(Mutex::new(began));
    let (moved, read) = (Arc::clone(&clock), Arc::clone(&clock));
    let mut reviver = Reviver::telling(
        &own.0,
        Some(4096),
        Box::new(move |_, words| {
            if words.ends_with("swappiness=0") {
                *moved.lock().unwrap() += Duration::from_millis(1_500);
                short()
            } else {
                Ok(())
            }
        }),
    );
    reviver.slice.clock = Box::new(move || *read.lock().unwrap());
    let waits = [0, 1_000, 5_400, 10_400, 20_400, 40_400, 80_400, 160_400];
    let mut at = began;
    let mut asks = Vec::new();
    for (ask, wait) in waits.into_iter().chain([300_400; 15]).enumerate() {
        at += Duration::from_millis(wait);
        holds(
            &own.0,
            if little == Some(ask) {
                MIB - 4096
            } else {
                8 * WHOLE
            },
        );
        let said = reviver.said.len();
        assert!(
            reviver.step(&laptop(23_044, 1), at),
            "asked as its wait ran out"
        );
        asks.push(reviver.said[said].clone());
    }
    asks
}

#[test]
fn a_give_up_that_lasts_tries_its_cache_at_every_third_ask_and_never_begins_a_row_anew() {
    let asks = lasting("lasts", None);
    let tried: Vec<bool> = asks
        .iter()
        .map(|line| !line.contains("is left alone for"))
        .collect();
    // The asks at 0 s, 77.6 s, 318.4 s, 618.8 s and 1219.6 s are for
    // cache as a minute, two, four and eight run out; from there the
    // cache is left alone fourteen minutes at a time.
    let mut held = vec![
        true, false, false, false, false, true, false, true, true, false, true,
    ];
    held.extend([false, false, true].repeat(4));
    assert_eq!(
        tried, held,
        "which asks were for cache first, each answered short"
    );
    for line in &asks[11..] {
        assert!(
            !line.contains("is left alone for") || line.contains("is left alone for 840 s from"),
            "once the time alone is at its longest it stays there, not {line:?}"
        );
    }
    for (ask, alone) in [(1, 60), (6, 120), (9, 480)] {
        assert!(
            asks[ask].contains(&format!("is left alone for {alone} s from then")),
            "each short answer doubles the time alone, not {:?}",
            asks[ask]
        );
    }
    assert!(
        asks[12].contains("gave less 599 s ago and is left alone for 840 s from then"),
        "the second ask after a short answer at the longest says so, not {:?}",
        asks[12]
    );
}

#[test]
fn an_ask_that_makes_none_for_cache_as_the_time_alone_runs_out_keeps_the_row() {
    // The thirteenth ask after the first finds the fourteen minutes
    // run out and under a mebibyte surely idle, so it goes the plain
    // way with no ask for cache; the one after is for cache, 1200.1 s
    // after the last short answer, and is answered short.
    let asks = lasting("little", Some(13));
    assert!(
        asks[13].contains("under a mebibyte of the jobs slice's cache reads as surely idle"),
        "no ask for cache was made, not {:?}",
        asks[13]
    );
    assert!(
        asks[14].contains("gave back less than 1024 MiB of idle cache in 1.5 s"),
        "the next ask was for cache and answered short, not {:?}",
        asks[14]
    );
    for line in &asks[15..17] {
        assert!(
            line.contains("is left alone for 840 s from then"),
            "that short answer is the next of the give-up's row, not the first of one: {line:?}"
        );
    }
    assert!(
        asks[17].contains("gave back less than 1024 MiB of idle cache in 1.5 s"),
        "and the third ask after it is for cache again, not {:?}",
        asks[17]
    );
}
