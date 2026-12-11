//! What a shortfall holds the jobs slice to: at a give-up's first two
//! asks no more comes off cache and programs alike than the shortfall
//! read at that look is sized to, less what idle cache gave, and from
//! the third the ask is as it was, with each line it says held word
//! for word.

use super::cache::{MIB, Told, holds, short, telling};
use super::*;
use crate::tests::OwnDir;

/// What a shortfall of 90 MiB is sized to: 180 MiB.
const SIZED: u64 = 180 * MIB;

/// The laptop's zones with a node given up, its Normal zone so many
/// `mebibytes` short of its high watermark.
fn short_by(mebibytes: u64) -> String {
    laptop(96_055 - mebibytes * 256, 1)
}

/// The same, its high watermark under a name this can't read.
fn unread() -> String {
    short_by(90).replace("high     96055", "above    96055")
}

/// A reviver whose give-up 90 MiB short, its 180 MiB met by idle cache,
/// came back at `ended`, a second after it began, the kernel's answers
/// after that one being `answers`; with its folder, and what the kernel
/// is told.
fn came_back(name: &str, ended: Instant, answers: Vec<io::Result<()>>) -> (OwnDir, Reviver, Told) {
    let mut first = vec![Ok(())];
    first.extend(answers);
    let (own, mut reviver, told) = telling(name, first);
    holds(&own.0, 8 * WHOLE);
    assert!(
        reviver.step(
            &short_by(90),
            ended.checked_sub(Duration::from_secs(1)).unwrap()
        ),
        "asked as it began"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), ended),
        "come back: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{SIZED} swappiness=0")],
        "the first give-up is asked what its shortfall is sized to, of idle cache"
    );
    reviver.said.clear();
    (own, reviver, told)
}

#[test]
fn a_give_up_come_straight_back_keeps_its_gibibyte_for_idle_cache() {
    let ended = Instant::now() + Duration::from_secs(1);
    let after = |seconds| ended + Duration::from_secs(seconds);
    let (_own, mut reviver, told) = came_back("held-gibibyte", ended, Vec::new());
    assert!(
        reviver.step(&short_by(90), after(4)),
        "asked as it began again"
    );
    assert_eq!(
        told.lock().unwrap()[1..],
        [format!("{WHOLE} swappiness=0")],
        "a gibibyte of idle cache where 8 GiB reads as idle, and nothing the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming again 4 s after it came back with the jobs slice asked \
             for 180 MiB in all, 90 MiB short of its high marks, so the jobs slice gave back \
             1024 MiB of idle cache to bring it back."
        ],
        "the line names nothing asked of programs where the cache met the whole ask"
    );
}

#[test]
fn idle_cache_that_gave_what_the_shortfall_is_sized_to_leaves_nothing_asked_of_programs() {
    let ended = Instant::now() + Duration::from_secs(1);
    let after = |seconds| ended + Duration::from_secs(seconds);
    let (own, mut reviver, told) = came_back("held-nothing", ended, Vec::new());
    holds(&own.0, 602 * MIB);
    assert!(
        reviver.step(&short_by(90), after(4)),
        "asked as it began again"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), after(5)),
        "come back: no ask"
    );
    assert_eq!(
        told.lock().unwrap()[1..],
        [format!("{} swappiness=0", 602 * MIB)],
        "602 MiB of idle cache is over the 180 MiB the shortfall is sized to, so the 421 MiB \
         left of the gibibyte is not asked off cache and programs alike"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming again 4 s after it came back with the jobs slice asked \
             for 180 MiB in all, 90 MiB short of its high marks, so the jobs slice gave back \
             602 MiB of idle cache to bring it back, and was asked for nothing off cache and \
             programs alike, 180 MiB being what a shortfall of 90 MiB is sized to.",
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the jobs \
             slice was asked once, for 602 MiB in all, 602 MiB of it of idle cache alone, \
             last 1 s before.",
        ],
        "the line says nothing was asked of programs and why, and the ending counts what \
         was asked, not the gibibyte the ask was sized to"
    );
}

#[test]
fn idle_cache_that_gave_less_leaves_the_rest_of_the_shortfall_and_the_third_ask_is_whole() {
    const {
        assert!(
            SPACED.as_secs() == 5,
            "these steps are timed for a 5 s SPACED"
        );
    };
    let ended = Instant::now() + Duration::from_secs(1);
    let after = |seconds| ended + Duration::from_secs(seconds);
    let (own, mut reviver, told) = came_back("held-rest", ended, Vec::new());
    holds(&own.0, 100 * MIB);
    assert!(
        reviver.step(&short_by(90), after(4)),
        "asked as it began again"
    );
    assert!(
        !reviver.step(&short_by(40), after(5)),
        "no rest at the next look: the give-up was sized to the whole gibibyte"
    );
    assert!(
        reviver.step(&short_by(40), after(9)),
        "asked a second time SPACED after the first"
    );
    assert!(
        reviver.step(&short_by(40), after(19)),
        "asked a third time once the doubled wait was out"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), after(20)),
        "come back: no ask"
    );
    assert_eq!(
        told.lock().unwrap()[1..],
        [
            format!("{} swappiness=0", 100 * MIB),
            (80 * MIB).to_string(),
            format!("{} swappiness=0", 100 * MIB),
            format!("{} swappiness=0", 100 * MIB),
            (WHOLE - 100 * MIB).to_string(),
        ],
        "the first ask's plain part is the 80 MiB idle cache left of 180; the second, 40 MiB \
         short by then, has none, 100 MiB of cache being over 80; the third is a gibibyte \
         less its cache, as before"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming again 4 s after it came back with the jobs slice asked \
             for 180 MiB in all, 90 MiB short of its high marks, so the jobs slice gave back \
             100 MiB of idle cache and 80 MiB more off cache and programs alike to bring it \
             back, 180 MiB being what a shortfall of 90 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             180 MiB, so the jobs slice gave back 100 MiB of idle cache to bring it back, and \
             was asked for nothing off cache and programs alike, 80 MiB being what a \
             shortfall of 40 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 10 s after the jobs slice was asked for \
             100 MiB, so the jobs slice gave back 100 MiB of idle cache and 924 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd came back 16 s after giving up, 90 MiB short of its high marks: the jobs \
             slice was asked 3 times, for 1304 MiB in all, 300 MiB of it of idle cache alone, \
             last 1 s before.",
        ],
        "each ask says what it was held to, by the shortfall read at its own look, and the \
         ending sums what was asked: 180, 100 and 1024 MiB"
    );
}

#[test]
fn the_rest_of_a_gibibyte_is_held_to_the_shortfall_at_its_own_look() {
    let (own, mut reviver, told) = telling("held-second", Vec::new());
    holds(&own.0, 40 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&short_by(23), at(0)),
        "asked at once, the least"
    );
    holds(&own.0, 30 * MIB);
    assert!(
        reviver.step(&short_by(10), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(
        !reviver.step(&short_by(10), at(5)),
        "not 4 s after the second ask, though under a gibibyte was asked in all"
    );
    assert!(reviver.step(&short_by(10), at(6)), "asked SPACED after it");
    assert!(!reviver.step(&laptop(461_199, 0), at(7)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 40 * MIB),
            (24 * MIB).to_string(),
            format!("{} swappiness=0", 30 * MIB),
            (34 * MIB).to_string(),
            format!("{} swappiness=0", 30 * MIB),
            (WHOLE - 30 * MIB).to_string(),
        ],
        "the first ask is 64 MiB as before; of the 960 MiB left of a gibibyte the second \
         takes its cache and 34 MiB more, 10 MiB short as the node is by then; the third is \
         whole"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 23 MiB short of its high marks, so the jobs slice \
             gave back 40 MiB of idle cache and 24 MiB more off cache and programs alike to \
             bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             64 MiB, so the jobs slice gave back 30 MiB of idle cache and 34 MiB more off \
             cache and programs alike to bring it back, 64 MiB being what a shortfall of \
             10 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             64 MiB, so the jobs slice gave back 30 MiB of idle cache and 994 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd came back 7 s after giving up, 23 MiB short of its high marks: the jobs \
             slice was asked 3 times, for 1152 MiB in all, 100 MiB of it of idle cache alone, \
             last 1 s before.",
        ],
        "a first ask its shortfall doesn't hold says nothing of it, and the ending sums \
         what was asked: 64, 64 and 1024 MiB"
    );
}

#[test]
fn a_shortfall_that_cannot_be_read_holds_no_ask() {
    let (_own, mut reviver, told) = telling("held-unread", Vec::new());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&short_by(23), at(0)),
        "asked at once, the least"
    );
    assert!(
        reviver.step(&unread(), at(1)),
        "asked for the rest at the next look, which can't read how far short the node is"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert!(
        reviver.step(&unread(), at(3)),
        "a give-up a second after the last came back is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            LEAST.to_string(),
            (WHOLE - LEAST).to_string(),
            WHOLE.to_string()
        ],
        "the rest of the gibibyte whole, and the gibibyte whole for one come straight back, \
         as before the shortfall held either"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             64 MiB, so the jobs slice gave back 960 MiB to bring it back.",
            "kswapd came back 2 s after giving up, 23 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, last 1 s before.",
            "kswapd gave up reclaiming again 1 s after it came back with the jobs slice asked \
             for 1024 MiB in all, how far short of its high marks can't be read, so the jobs \
             slice gave back 1024 MiB to bring it back.",
        ],
        "no line says an ask was held where no shortfall was read to hold it"
    );
}

#[test]
fn with_no_cache_surely_idle_a_give_up_come_back_is_asked_its_shortfall_not_a_gibibyte() {
    let ended = Instant::now() + Duration::from_secs(1);
    let after = |seconds| ended + Duration::from_secs(seconds);
    let (own, mut reviver, told) = came_back("held-little", ended, vec![short()]);
    holds(&own.0, MIB - 4096);
    assert!(
        reviver.step(&short_by(90), after(4)),
        "asked as it began again"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), after(5)),
        "come back: no ask"
    );
    assert_eq!(
        told.lock().unwrap()[1..],
        [SIZED.to_string()],
        "180 MiB off cache and programs alike, where the gibibyte was asked before"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming again 4 s after it came back with the jobs slice \
                 asked for 180 MiB in all, 90 MiB short of its high marks, and under a \
                 mebibyte of the jobs slice's cache reads as surely idle, and the jobs slice \
                 gave back less than 180 MiB off cache and programs alike, 180 MiB being what \
                 a shortfall of 90 MiB is sized to: {error}"
            ),
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 180 MiB in all, last 1 s before."
                .to_owned(),
        ],
        "an ask the slice falls short of says what it was held to before the kernel's word"
    );
}

#[test]
fn idle_cache_that_gave_less_of_a_gibibyte_leaves_programs_asked_their_shortfall() {
    let ended = Instant::now() + Duration::from_secs(1);
    let after = |seconds| ended + Duration::from_secs(seconds);
    let (_own, mut reviver, told) = came_back("held-short", ended, vec![short()]);
    assert!(
        reviver.step(&short_by(90), after(4)),
        "asked as it began again"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), after(5)),
        "come back: no ask"
    );
    assert_eq!(
        told.lock().unwrap()[1..],
        [format!("{WHOLE} swappiness=0"), SIZED.to_string()],
        "a gibibyte asked of idle cache, which gave less, then 180 MiB the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming again 4 s after it came back with the jobs slice asked \
             for 180 MiB in all, 90 MiB short of its high marks, and the jobs slice gave back \
             less than 1024 MiB of idle cache in 0.0 s, so the jobs slice gave back 180 MiB \
             off cache and programs alike to bring it back, 180 MiB being what a shortfall \
             of 90 MiB is sized to.",
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the jobs \
             slice was asked once, for 180 MiB in all, besides 1024 MiB asked of idle cache \
             that gave less, last 1 s before.",
        ],
        "what idle cache gave of a short answer isn't known, so it takes nothing off what \
         the shortfall is sized to, and the gibibyte asked of it is counted besides"
    );
}
