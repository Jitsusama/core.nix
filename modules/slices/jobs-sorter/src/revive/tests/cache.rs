//! How the reviver splits an ask of the jobs slice: off its idle cache
//! alone as far as that goes, the plain way for the rest, and the plain
//! way for it all where the cache gave less or no such ask is taken,
//! with each line it says held word for word.

use super::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The words told to the kernel, oldest first.
type Told = Arc<Mutex<Vec<String>>>;

/// The bytes in a mebibyte.
const MIB: u64 = 1 << 20;

/// The bytes asked for where the laptop's Normal zone has 23,044 pages
/// free: twice the 73,011 pages it is short, 570 MiB.
const ASKED: u64 = 73_011 * 4096 * 2;

/// Writes a `memory.stat` to `folder` that says the slice holds `file`
/// bytes of file pages, `mapped` of them mapped, and `inactive` bytes
/// of inactive cache.
fn holds(folder: &Path, file: u64, mapped: u64, inactive: u64) {
    fs::write(
        folder.join("memory.stat"),
        format!("anon 1\nfile {file}\nfile_mapped {mapped}\ninactive_file {inactive}\n"),
    )
    .unwrap();
}

/// Writes one that says the slice holds `idle` bytes of idle cache.
fn idle(folder: &Path, idle: u64) {
    holds(folder, idle, 0, idle);
}

/// The kernel's answer to an ask it met in part, `EAGAIN`.
fn short() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(11))
}

/// Its answer to words it doesn't know, `EINVAL`.
fn unknown() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(22))
}

/// Its answer to one who may not ask, `EACCES`.
fn denied() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(13))
}

/// A reviver on a kernel of 4 KiB pages asking of a folder of the
/// test's own, whose asks the kernel answers with `answers` in turn
/// and meets once they run out; the folder, and what the kernel is
/// told.
fn telling(name: &str, answers: Vec<io::Result<()>>) -> (Reviver, PathBuf, Told) {
    let folder = folder(&format!("cache-{name}"));
    let told = Told::default();
    let heard = Arc::clone(&told);
    let reclaim = folder.join("memory.reclaim");
    let mut answers = VecDeque::from(answers);
    let reviver = Reviver::telling(
        &folder,
        Some(4096),
        Box::new(move |file, words| {
            assert_eq!(file, reclaim, "an ask goes to the slice's memory.reclaim");
            heard.lock().unwrap().push(words.to_owned());
            answers.pop_front().unwrap_or(Ok(()))
        }),
    );
    (reviver, folder, told)
}

#[test]
fn an_ask_comes_off_idle_cache_alone_where_the_slice_holds_enough() {
    let (mut reviver, folder, told) = telling("enough", Vec::new());
    idle(&folder, 8 * WHOLE);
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
            format!("{} swappiness=0", WHOLE - ASKED),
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
    let (mut reviver, folder, told) = telling("lacks", Vec::new());
    idle(&folder, 400 * MIB);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(2)),
        "cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 400 * MIB),
            (ASKED - 400 * MIB).to_string(),
        ],
        "the idle cache alone, then only what it left of the ask the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, 400 MiB of it of idle cache alone, \
             last 2 s before.",
        ],
        "the ask counts once in all, split or not"
    );
}

#[test]
fn the_cache_asked_for_alone_is_no_more_than_nothing_maps_nor_than_is_inactive() {
    let (mut reviver, folder, told) = telling("unmapped", Vec::new());
    holds(&folder, 1000 * MIB, 900 * MIB, 500 * MIB);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    holds(&folder, 1000 * MIB, 0, 200 * MIB);
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{} swappiness=0", 100 * MIB),
            (ASKED - 100 * MIB).to_string(),
            format!("{} swappiness=0", 200 * MIB),
            (WHOLE - ASKED - 200 * MIB).to_string(),
        ],
        "100 MiB nothing maps of 500 MiB inactive, then 200 MiB inactive of 1000 MiB unmapped, \
         read again before each ask"
    );
}

#[test]
fn a_slice_with_under_a_mebibyte_of_idle_cache_is_asked_the_plain_way_alone() {
    let (mut reviver, folder, told) = telling("none", Vec::new());
    idle(&folder, MIB - 4096);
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
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, last 2 s before.",
        ]
    );
}

#[test]
fn an_ask_the_idle_cache_covers_to_within_a_mebibyte_has_no_plain_part() {
    let (mut reviver, folder, told) = telling("within", Vec::new());
    idle(&folder, ASKED - 4096);
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{} swappiness=0", ASKED - 4096)],
        "a page is not asked for the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice gave \
          back 570 MiB of idle cache to bring it back."
        ]
    );
}

#[test]
fn idle_cache_the_kernel_gives_less_of_is_followed_by_the_whole_ask_the_plain_way() {
    let (mut reviver, folder, told) = telling("less", vec![short()]);
    idle(&folder, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "the plain ask was met and the give-up stands: asked for the rest of a gibibyte"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(20)),
        "a give-up 18 s after the last is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            format!("{} swappiness=0", WHOLE - ASKED),
            format!("{WHOLE} swappiness=0"),
        ],
        "the whole ask the plain way after the cache fell short, then the rest of a gibibyte \
         less the ask counted once, for cache alone again"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 570 MiB of idle cache, so it gave back 570 MiB off cache and \
             programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 453 MiB of idle cache to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 453 MiB of it of idle cache alone, \
             last 1 s before.",
            "kswapd gave up reclaiming again 18 s after it came back with the jobs slice asked \
             for 1024 MiB in all, 285 MiB short of its high marks, so the jobs slice gave back \
             1024 MiB of idle cache to bring it back.",
        ],
        "an ask made both ways counts once, so the lines read as they do for one made one way"
    );
}

#[test]
fn a_sized_ask_made_both_ways_that_did_not_hold_is_named_at_its_size_when_it_comes_again() {
    let (mut reviver, folder, _) = telling("held", vec![short()]);
    idle(&folder, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    assert!(reviver.step(&laptop(23_044, 1), at(20)), "asked at once");
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd came back 1 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, last 1 s before.",
            "kswapd gave up reclaiming again 19 s after it came back with the jobs slice asked \
             for 570 MiB in all, 285 MiB short of its high marks, so the jobs slice gave back \
             1024 MiB of idle cache to bring it back.",
        ],
        "570 MiB, not twice it: the line that says a sized ask didn't hold"
    );
}

#[test]
fn a_slice_short_both_ways_is_asked_for_no_rest_and_waits_as_one_that_fell_short() {
    let (mut reviver, folder, told) = telling("both", vec![short(), short()]);
    idle(&folder, 8 * WHOLE);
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
            format!("{WHOLE} swappiness=0"),
        ],
        "cache alone, the whole ask the plain way, then a gibibyte of cache after the wait"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 0 MiB short of its high marks, and the jobs slice \
                 gave back less than 64 MiB of idle cache, and less than 64 MiB off cache and \
                 programs alike: {error}"
            ),
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             64 MiB, so the jobs slice gave back 1024 MiB of idle cache to bring it back."
                .to_owned(),
            "kswapd came back 6 s after giving up, 0 MiB short of its high marks: the jobs \
             slice was asked 2 times, 1 of them falling short, for 1088 MiB in all, 1024 MiB \
             of it of idle cache alone, last 1 s before."
                .to_owned(),
        ]
    );
}

#[test]
fn a_plain_part_the_slice_falls_short_of_is_counted_as_falling_short_beside_what_cache_gave() {
    let (mut reviver, folder, told) = telling("part", vec![Ok(()), short()]);
    idle(&folder, 400 * MIB);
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
fn a_slice_whose_idle_cache_runs_out_is_asked_the_plain_way_for_the_rest() {
    let (mut reviver, folder, told) = telling("out", Vec::new());
    idle(&folder, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    idle(&folder, 0);
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0"), (WHOLE - ASKED).to_string()],
        "cache while there is some, the plain way once there is none"
    );
    assert_eq!(
        reviver.said[2],
        "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
         slice was asked 2 times, for 1024 MiB in all, 570 MiB of it of idle cache alone, \
         last 1 s before.",
        "what the cache gave is a part of the whole, not all of it"
    );
}

#[test]
fn a_kernel_that_takes_no_ask_for_cache_alone_is_asked_the_plain_way_from_then_on() {
    let (mut reviver, folder, told) = telling("unknown", vec![unknown(), short()]);
    idle(&folder, 8 * WHOLE);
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
            format!("{ASKED} swappiness=0"),
            ASKED.to_string(),
            ASKED.to_string(),
        ],
        "cache alone is tried once, refused, and never again"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            "The kernel takes no ask for cache alone, so each time kswapd gives up the jobs \
             slice is asked the plain way, which takes its programs' memory too."
                .to_owned(),
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs \
                 slice gave back less than 570 MiB: {error}"
            ),
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 570 MiB in all, last 2 s before."
                .to_owned(),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back."
                .to_owned(),
        ],
        "said once, and a plain ask the slice falls short of is counted so"
    );
}

#[test]
fn an_ask_for_cache_refused_for_another_reason_is_still_made_the_plain_way() {
    let (mut reviver, folder, told) = telling("denied", vec![denied()]);
    idle(&folder, 8 * WHOLE);
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "a give-up is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0"), ASKED.to_string()],
        "no give-up goes without the plain ask it had before"
    );
    let error = io::Error::from_raw_os_error(13);
    assert_eq!(
        reviver.said,
        [
            format!(
                "The jobs slice took no ask for 570 MiB of idle cache, so it is asked the \
                 plain way: {error}"
            ),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back."
                .to_owned(),
        ]
    );
}

#[test]
fn idle_cache_that_cannot_be_read_is_said_once_for_each_reason_and_asked_the_plain_way() {
    let (mut reviver, folder, told) = telling("unread", Vec::new());
    fs::write(folder.join("memory.stat"), "file 1\nfile_mapped 0\n").unwrap();
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&zoneinfo(1, 0), at(0)), "asked at once");
    assert!(reviver.step(&zoneinfo(1, 0), at(1)), "asked for the rest");
    fs::write(
        folder.join("memory.stat"),
        "inactive_file 1\nfile_mapped 0\n",
    )
    .unwrap();
    assert!(reviver.step(&zoneinfo(1, 0), at(6)), "asked after the wait");
    assert_eq!(
        *told.lock().unwrap(),
        [
            LEAST.to_string(),
            (WHOLE - LEAST).to_string(),
            WHOLE.to_string()
        ],
        "each ask the plain way"
    );
    assert_eq!(
        reviver
            .said
            .iter()
            .filter(|line| line.starts_with("How much idle cache"))
            .collect::<Vec<_>>(),
        [
            "How much idle cache the jobs slice holds can't be read, so it is asked the plain \
             way, which takes its programs' memory too: its memory.stat names no inactive_file",
            "How much idle cache the jobs slice holds can't be read, so it is asked the plain \
             way, which takes its programs' memory too: its memory.stat names no file",
        ],
        "once for the first reason over two asks, and again when the reason changes"
    );
}
