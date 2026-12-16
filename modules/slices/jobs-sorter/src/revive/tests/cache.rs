//! How the reviver splits an ask of the jobs slice: off its idle cache
//! alone as far as that goes, the plain way for the rest, and the plain
//! way for it all where the cache gave less, can't be read or no such
//! ask is taken, with each line it says held word for word.

use super::*;
use crate::revive::asks::idle;
use crate::tests::{OwnDir, own_dir};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The words told to the kernel, oldest first.
pub(super) type Told = Arc<Mutex<Vec<String>>>;

/// The bytes in a mebibyte.
pub(super) const MIB: u64 = 1 << 20;

/// The bytes asked for where the laptop's Normal zone has 23,044 pages
/// free: twice the 73,011 pages it is short, 570 MiB and a part.
pub(super) const ASKED: u64 = 73_011 * 4096 * 2;

/// What is left of a gibibyte after [`ASKED`]: 453 MiB and a part.
pub(super) const REST: u64 = WHOLE - ASKED;

/// A `memory.stat` that counts `inactive` bytes of inactive cache,
/// `mapped` mapped, `dirty` dirty and `writeback` being written back.
fn stat(inactive: u64, mapped: u64, dirty: u64, writeback: u64) -> String {
    format!(
        "anon 1\nfile 2\nfile_mapped {mapped}\nfile_dirty {dirty}\n\
         file_writeback {writeback}\ninactive_file {inactive}\n"
    )
}

/// Writes a `memory.stat` to `folder` that counts `idle` bytes of
/// inactive cache, none of it mapped, dirty or being written back.
pub(super) fn holds(folder: &Path, idle: u64) {
    fs::write(folder.join("memory.stat"), stat(idle, 0, 0, 0)).unwrap();
}

/// The kernel's answer to an ask it met in part, `EAGAIN`.
pub(super) fn short() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(11))
}

/// Its answer to words it doesn't know, `EINVAL`.
pub(super) fn unknown() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(22))
}

/// Its answer to one who may not ask, `EACCES`.
pub(super) fn denied() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(13))
}

/// A reviver on a kernel of 4 KiB pages asking of a folder of the
/// test's own, whose asks the kernel answers with `answers` in turn
/// and meets once they run out; the folder, and what the kernel is
/// told. Its clock stands still, so an ask for cache takes no time
/// however long the machine running the case stalls.
pub(super) fn telling(name: &str, answers: Vec<io::Result<()>>) -> (OwnDir, Reviver, Told) {
    let own = own_dir(&format!("revive-cache-{name}"));
    let told = Told::default();
    let heard = Arc::clone(&told);
    let reclaim = own.0.join("memory.reclaim");
    let mut answers = VecDeque::from(answers);
    let mut reviver = Reviver::telling(
        &own.0,
        Some(4096),
        Box::new(move |file, words| {
            assert_eq!(file, reclaim, "an ask goes to the slice's memory.reclaim");
            heard.lock().unwrap().push(words.to_owned());
            answers.pop_front().unwrap_or(Ok(()))
        }),
    );
    let stood = Instant::now();
    reviver.slice.clock = Box::new(move || stood);
    (own, reviver, told)
}

#[test]
fn idle_cache_is_the_inactive_less_all_that_is_mapped_dirty_or_being_written_back() {
    assert_eq!(
        idle(&stat(1000, 300, 200, 100), Lists::Generations),
        Ok(400),
        "each of the three comes off the inactive"
    );
    assert_eq!(
        idle(&stat(1000, 0, 0, 0), Lists::Generations),
        Ok(1000),
        "with none of them, all the inactive is idle"
    );
    assert_eq!(
        idle(&stat(500, 300, 200, 100), Lists::Generations),
        Ok(0),
        "more mapped, dirty and written back than is inactive leaves none, not a wrapped count"
    );
    for key in [
        "inactive_file",
        "file_mapped",
        "file_dirty",
        "file_writeback",
    ] {
        let without = stat(1000, 300, 200, 100).replace(key, "other");
        assert_eq!(
            idle(&without, Lists::Generations),
            Err(format!("its memory.stat names no {key}")),
            "a memory.stat with no {key} was read as if it had one"
        );
    }
}

#[test]
fn an_ask_comes_off_idle_cache_alone_where_the_slice_holds_enough() {
    let (own, mut reviver, told) = telling("enough", Vec::new());
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(3)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{ASKED} swappiness=0"),
            format!("{REST} swappiness=0"),
        ],
        "each ask is for cache alone, and no plain ask follows one that was met"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB of idle cache to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 453 MiB of idle cache to bring it back.",
            "kswapd came back 3 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 1024 MiB of it of idle cache \
             alone, last 2 s before.",
        ],
        "what the cache gave is summed over the asks"
    );
}

#[test]
fn what_the_idle_cache_lacks_of_an_ask_is_asked_the_plain_way() {
    let (own, mut reviver, told) = telling("lacks", Vec::new());
    fs::write(
        own.0.join("memory.stat"),
        stat(1000 * MIB, 300 * MIB, 200 * MIB, 100 * MIB),
    )
    .unwrap();
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    holds(&own.0, 300 * MIB);
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 400 * MIB),
            (ASKED - 400 * MIB).to_string(),
            format!("{} swappiness=0", 300 * MIB),
            (REST - 300 * MIB).to_string(),
        ],
        "the idle cache alone as read before each ask, then only what it left of the ask \
         the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 300 MiB of idle cache and 153 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 700 MiB of it of idle cache \
             alone, last 1 s before.",
        ],
        "an ask counts once in all, split or not"
    );
}

#[test]
fn a_slice_with_under_a_mebibyte_of_idle_cache_is_asked_the_plain_way_alone() {
    let (own, mut reviver, told) = telling("none", Vec::new());
    holds(&own.0, MIB - 4096);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(2)),
        "cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [ASKED.to_string()],
        "no ask for cache alone where there is next to none"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and under a mebibyte \
             of the jobs slice's cache reads as surely idle, so the jobs slice gave back 570 \
             MiB off cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, last 2 s before.",
        ],
        "the line says why the ask wasn't for cache first"
    );
}

#[test]
fn a_whole_mebibyte_is_asked_for_whether_of_cache_or_the_plain_way() {
    let (own, mut reviver, told) = telling("mebibyte", Vec::new());
    holds(&own.0, MIB);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    holds(&own.0, REST - MIB);
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{MIB} swappiness=0"),
            (ASKED - MIB).to_string(),
            format!("{} swappiness=0", REST - MIB),
            MIB.to_string(),
        ],
        "a mebibyte of idle cache is asked for alone, and a mebibyte left of an ask is asked \
         the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 1 MiB of idle cache and 569 MiB more off cache and programs alike to \
             bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 452 MiB of idle cache and 1 MiB more off \
             cache and programs alike to bring it back.",
        ]
    );
}

#[test]
fn an_ask_the_idle_cache_covers_to_within_a_mebibyte_is_said_as_met_by_cache_alone() {
    let (own, mut reviver, told) = telling("within", Vec::new());
    holds(&own.0, 570 * MIB - 4096);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(2)),
        "cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{} swappiness=0", 570 * MIB - 4096)],
        "under a mebibyte is not asked for the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB of idle cache to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, 570 MiB of it of idle cache alone, \
             last 2 s before.",
        ],
        "569 MiB and a part of cache, with nothing asked of programs, read as a mebibyte \
         asked of them"
    );
}

#[test]
fn idle_cache_the_kernel_gives_less_of_is_followed_by_the_whole_ask_the_plain_way() {
    let (own, mut reviver, told) = telling("less", vec![short()]);
    holds(&own.0, 400 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(20)),
        "a give-up 19 s after the last is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 400 * MIB),
            ASKED.to_string(),
            ASKED.to_string(),
        ],
        "all 570 MiB the plain way after the cache gave less, not the 170 MiB it left nor \
         the 400 MiB again; and a give-up within the minute is not asked for cache first, \
         nor for more than its shortfall is sized to"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 400 MiB of idle cache in 0.0 s, so the jobs slice gave back \
             570 MiB off cache and programs alike to bring it back.",
            "kswapd came back 1 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, besides 400 MiB asked of idle cache \
             that gave less, last 1 s before.",
            "kswapd gave up reclaiming again 19 s after it came back with the jobs slice asked \
             for 570 MiB in all, 285 MiB short of its high marks, and the jobs slice's idle \
             cache gave less 20 s ago and \
             is left alone for 60 s from then, so the jobs slice gave back 570 MiB off cache and \
             programs alike to bring it back, 570 MiB being what a shortfall of 285 MiB is \
             sized to.",
        ],
        "the ask counts once at its size, and the ending says what was asked besides"
    );
}

#[test]
fn a_slice_short_both_ways_is_asked_for_no_rest_and_waits_as_one_that_fell_short() {
    let (own, mut reviver, told) = telling("both", vec![short(), short()]);
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&zoneinfo(1, 0), at(0)),
        "a give-up with room to spare is asked of at once, for the least"
    );
    assert!(
        !reviver.step(&zoneinfo(1, 0), at(1)),
        "64 MiB of a gibibyte asked, yet no rest: the slice fell short"
    );
    assert!(
        !reviver.step(&zoneinfo(1, 0), at(4)),
        "nor before the spacing is up"
    );
    assert!(
        reviver.step(&zoneinfo(1, 0), at(5)),
        "asked again once the spacing is up"
    );
    assert!(!reviver.step(&zoneinfo(0, 0), at(6)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{LEAST} swappiness=0"),
            LEAST.to_string(),
            LEAST.to_string(),
        ],
        "cache alone, the whole ask the plain way, then after the wait what the shortfall \
         is sized to the plain way, the give-up's second ask as it is"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 0 MiB short of its high marks, and the jobs slice \
                 gave back less than 64 MiB of idle cache in 0.0 s, and the jobs slice gave \
                 back less than 64 MiB off cache and programs alike: {error}"
            ),
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             64 MiB, and the jobs slice's idle cache gave less 5 s ago and \
             is left alone for 60 s from then, so the jobs slice \
             gave back 64 MiB off cache and programs alike to bring it back, 64 MiB being \
             what a shortfall of 0 MiB is sized to."
                .to_owned(),
            "kswapd came back 6 s after giving up, 0 MiB short of its high marks: the jobs \
             slice was asked 2 times, 1 of them falling short, for 128 MiB in all, besides \
             64 MiB asked of idle cache that gave less, last 1 s before."
                .to_owned(),
        ],
        "the second ask says what held it, and the ending sums what was asked: 64 MiB twice"
    );
}

#[test]
fn a_plain_part_the_slice_falls_short_of_is_counted_as_falling_short_beside_what_cache_gave() {
    let (own, mut reviver, told) = telling("part", vec![Ok(()), short()]);
    holds(&own.0, 400 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        !reviver.step(&laptop(23_044, 1), at(1)),
        "the slice fell short of the plain part: no rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert_eq!(
        told.lock().unwrap().len(),
        2,
        "the cache and the plain part, and nothing after"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
                 gave back 400 MiB of idle cache, and less than 170 MiB more off cache and \
                 programs alike: {error}"
            ),
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 570 MiB in all, 400 MiB of it of \
             idle cache alone, last 2 s before."
                .to_owned(),
        ]
    );
}

#[test]
fn a_kernel_that_takes_no_ask_for_cache_alone_is_asked_the_plain_way_from_then_on() {
    let (own, mut reviver, told) = telling("unknown", vec![unknown(), short()]);
    holds(&own.0, 400 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at 0 s");
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared at 2 s");
    assert!(
        reviver.step(&laptop(23_044, 1), at(200)),
        "a second give-up, long after, is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 400 * MIB),
            ASKED.to_string(),
            ASKED.to_string(),
        ],
        "cache alone is tried once, refused, the whole ask made the plain way, and cache \
         never tried again"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and the kernel \
                 takes no ask for cache alone, and the jobs slice gave back less than 570 MiB \
                 off cache and programs alike: {error}"
            ),
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 570 MiB in all, last 2 s before."
                .to_owned(),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the kernel takes \
             no ask for cache alone, so the jobs slice gave back 570 MiB off cache and \
             programs alike to bring it back."
                .to_owned(),
        ],
        "each give-up's own line says why it wasn't asked for cache first"
    );
}

#[test]
fn an_ask_for_cache_refused_for_another_reason_is_made_the_plain_way_and_cache_tried_again() {
    let (own, mut reviver, told) = telling("denied", vec![denied()]);
    holds(&own.0, 400 * MIB);
    let began = Instant::now();
    assert!(
        reviver.step(&laptop(23_044, 1), began),
        "a give-up is asked of at once"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(2)),
        "cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 400 * MIB),
            ASKED.to_string(),
            format!("{} swappiness=0", 400 * MIB),
            (REST - 400 * MIB).to_string(),
        ],
        "the whole ask the plain way, so no give-up goes without what it had before, and \
         cache alone again at the next ask"
    );
    let error = io::Error::from_raw_os_error(13);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs \
                 slice took no ask for 400 MiB of idle cache ({error}), so the jobs slice \
                 gave back 570 MiB off cache and programs alike to bring it back."
            ),
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 400 MiB of idle cache and 53 MiB more off \
             cache and programs alike to bring it back."
                .to_owned(),
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 400 MiB of it of idle cache alone, \
             last 1 s before."
                .to_owned(),
        ],
        "an ask for cache that wasn't taken is counted neither as given nor as asked besides"
    );
}

#[test]
fn idle_cache_that_cannot_be_read_is_said_at_each_ask_and_asked_the_plain_way() {
    let (own, mut reviver, told) = telling("unread", Vec::new());
    let without = |key: &str| stat(8 * WHOLE, 0, 0, 0).replace(key, "other");
    fs::write(own.0.join("memory.stat"), without("file_dirty")).unwrap();
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&zoneinfo(1, 0), at(0)), "asked at once");
    assert!(reviver.step(&zoneinfo(1, 0), at(1)), "asked for the rest");
    holds(&own.0, 8 * WHOLE);
    assert!(reviver.step(&zoneinfo(1, 0), at(6)), "asked after the wait");
    fs::remove_file(own.0.join("memory.stat")).unwrap();
    fs::create_dir(own.0.join("memory.stat")).unwrap();
    assert!(
        reviver.step(&zoneinfo(1, 0), at(16)),
        "asked after twice it"
    );
    assert!(!reviver.step(&zoneinfo(0, 0), at(17)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [
            LEAST.to_string(),
            LEAST.to_string(),
            format!("{WHOLE} swappiness=0"),
            WHOLE.to_string(),
        ],
        "the plain way while it can't be read, the second ask held to what the shortfall \
         is sized to, and cache alone as soon as it can"
    );
    let folder = fs::read_to_string(own.0.join("memory.stat")).unwrap_err();
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 0 MiB short of its high marks, and the idle cache the \
             jobs slice holds can't be read (its memory.stat names no file_dirty), so the \
             jobs slice gave back 64 MiB off cache and programs alike to bring it back."
                .to_owned(),
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             64 MiB, and the idle cache the jobs slice holds can't be read (its memory.stat \
             names no file_dirty), so the jobs slice gave back 64 MiB off cache and programs \
             alike to bring it back, 64 MiB being what a shortfall of 0 MiB is sized to."
                .to_owned(),
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             64 MiB, so the jobs slice gave back 1024 MiB of idle cache to bring it back."
                .to_owned(),
            format!(
                "kswapd gave up reclaiming and stayed so 10 s after the jobs slice was asked \
                 for 1024 MiB, and the idle cache the jobs slice holds can't be read \
                 ({folder}), so the jobs slice gave back 1024 MiB off cache and programs \
                 alike to bring it back."
            ),
            "kswapd came back 17 s after giving up, 0 MiB short of its high marks: the jobs \
             slice was asked 4 times, for 2176 MiB in all, 1024 MiB of it of idle cache \
             alone, last 1 s before."
                .to_owned(),
        ],
        "each ask says why it wasn't for cache first, so a give-up reads whole by itself"
    );
}

#[test]
fn a_floor_under_a_mebibyte_says_how_little_is_surely_idle_whatever_the_slice_holds() {
    let (own, mut reviver, told) = telling("floor", vec![short()]);
    fs::write(
        own.0.join("memory.stat"),
        stat(2 * WHOLE, 2 * WHOLE + WHOLE / 2, 0, 0),
    )
    .unwrap();
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert_eq!(
        *told.lock().unwrap(),
        [ASKED.to_string()],
        "no ask for cache alone where more is mapped than is inactive"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and under a mebibyte \
             of the jobs slice's cache reads as surely idle, and the jobs slice gave back less \
             than 570 MiB off cache and programs alike: {error}"
        )],
        "two gibibytes of inactive cache are not said to be none, and a plain ask that falls \
         short after that lead says both"
    );
}
