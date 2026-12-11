//! How the reviver asks the jobs slice: for its cache alone first, the
//! plain way only where that fell short or the kernel takes no such
//! ask, with each line it says held word for word.

use super::*;
use std::sync::{Arc, Mutex};

/// The words told to the kernel, oldest first.
type Told = Arc<Mutex<Vec<String>>>;

/// A reviver on a kernel of 4 KiB pages whose every ask for cache
/// alone is answered by `cache` and every plain ask by `plain`, and
/// what it tells the kernel.
fn telling(cache: fn() -> io::Result<()>, plain: fn() -> io::Result<()>) -> (Reviver, Told) {
    let told = Told::default();
    let heard = Arc::clone(&told);
    let reviver = Reviver::telling(
        Path::new("/jobs"),
        Some(4096),
        Box::new(move |reclaim, words| {
            assert_eq!(
                reclaim,
                Path::new("/jobs/memory.reclaim"),
                "an ask goes to the slice's memory.reclaim"
            );
            heard.lock().unwrap().push(words.to_owned());
            if words.ends_with(" swappiness=0") {
                cache()
            } else {
                plain()
            }
        }),
    );
    (reviver, told)
}

/// The kernel's answer to an ask it met in part.
fn short() -> io::Result<()> {
    Err(io::ErrorKind::WouldBlock.into())
}

/// Its answer to words it doesn't know.
fn unknown() -> io::Result<()> {
    Err(io::ErrorKind::InvalidInput.into())
}

/// Its answer to one who may not ask.
fn denied() -> io::Result<()> {
    Err(io::ErrorKind::PermissionDenied.into())
}

/// The bytes asked for where the laptop's Normal zone has 23,044 pages
/// free: twice the 73,011 pages it is short, 570 MiB.
const ASKED: u64 = 73_011 * 4096 * 2;

#[test]
fn an_ask_is_for_the_slices_cache_alone() {
    let (mut reviver, told) = telling(|| Ok(()), || Ok(()));
    let began = Instant::now();
    assert!(
        reviver.step(&laptop(23_044, 1), began),
        "a give-up is asked of at once"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(2)),
        "the give-up cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0")],
        "one ask, for cache alone, and no plain ask after it was met"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB of cache to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, last 2 s before.",
        ]
    );
}

#[test]
fn a_slice_short_of_cache_is_asked_again_the_plain_way() {
    let (mut reviver, told) = telling(short, || Ok(()));
    let began = Instant::now();
    assert!(
        reviver.step(&laptop(23_044, 1), began),
        "a give-up is asked of at once"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(3)),
        "the give-up cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0"), ASKED.to_string()],
        "cache alone first, then the same the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             had less than 570 MiB of cache to give, so the jobs slice gave back 570 MiB of \
             its programs too to bring it back.",
            "kswapd came back 3 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 1140 MiB in all, 570 MiB of it of its programs too, \
             last 3 s before.",
        ]
    );
}

#[test]
fn a_plain_ask_that_was_met_counts_towards_the_rest_of_the_whole() {
    let (mut reviver, told) = telling(short, || Ok(()));
    let began = Instant::now();
    assert!(
        reviver.step(&zoneinfo(1, 0), began),
        "a give-up with room to spare is asked of at once, for the least"
    );
    assert!(
        reviver.step(&zoneinfo(1, 0), began + Duration::from_secs(1)),
        "still standing at the next look, both asks met: asked for the rest"
    );
    let rest = WHOLE - 2 * LEAST;
    assert_eq!(
        *told.lock().unwrap(),
        [
            format!("{LEAST} swappiness=0"),
            LEAST.to_string(),
            format!("{rest} swappiness=0"),
            rest.to_string(),
        ],
        "the rest is what both asks left of a gibibyte, cache alone first again"
    );
}

#[test]
fn a_slice_short_both_ways_is_said_to_have_fallen_short() {
    let (mut reviver, told) = telling(short, short);
    let began = Instant::now();
    assert!(
        reviver.step(&laptop(23_044, 1), began),
        "a give-up is asked of at once"
    );
    assert!(
        !reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "a slice that fell short is asked for no rest at the next look"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(4)),
        "the give-up cleared: no ask"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0"), ASKED.to_string()],
        "cache alone, then the plain way, and nothing after both fell short"
    );
    let error = io::Error::from(io::ErrorKind::WouldBlock);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs \
                 slice had less than 570 MiB of cache to give, and the jobs slice gave back \
                 less than 570 MiB of its programs too: {error}"
            ),
            "kswapd came back 4 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 1140 MiB in all, 570 MiB of it of \
             its programs too, last 4 s before."
                .to_owned(),
        ]
    );
}

#[test]
fn a_kernel_that_takes_no_ask_for_cache_alone_is_asked_the_plain_way_from_then_on() {
    let (mut reviver, told) = telling(unknown, || Ok(()));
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
    assert_eq!(
        reviver.said,
        [
            "The kernel takes no ask for cache alone, so each time kswapd gives up the jobs \
             slice is asked for its programs' memory too.",
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked once, for 570 MiB in all, 570 MiB of it of its programs too, \
             last 2 s before.",
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back.",
        ]
    );
}

#[test]
fn an_ask_refused_for_another_reason_is_not_made_again_the_plain_way() {
    let (mut reviver, told) = telling(denied, || Ok(()));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "a give-up is asked of at once"
    );
    assert_eq!(
        *told.lock().unwrap(),
        [format!("{ASKED} swappiness=0")],
        "what refused the ask for cache would refuse the plain one too"
    );
    let error = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(
        reviver.said,
        [format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 570 MiB: {error}"
        )]
    );
}
