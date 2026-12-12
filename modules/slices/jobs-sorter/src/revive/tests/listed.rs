//! The reviver where the groups under the user's service can't be
//! listed, for good or for a while, or the jobs slice's path names
//! nothing over it: every ask is of the jobs slice then, as it was
//! before any group was asked, with each line the reviver says held
//! word for word.

use super::cache::{ASKED, MIB, REST};
use super::wide::{Heard, cache, group, plain};
use super::*;
use crate::tests::own_dir;
use std::sync::Arc;

/// A reviver on a kernel of 4 KiB pages asking of the jobs slice at
/// `jobs`, and of the groups beside it where there are any, on a
/// clock that stands still, with what the kernel is told, which is
/// of that slice and no other.
fn of_jobs_alone(jobs: &Path) -> (Reviver, Heard) {
    let heard = Heard::default();
    let told = Arc::clone(&heard);
    let reclaim = jobs.join("memory.reclaim");
    let tell: Tell = Box::new(move |file, words| {
        assert_eq!(
            file, reclaim,
            "the one group there is to ask is the jobs slice"
        );
        let heard = ("jobs.slice".to_owned(), words.to_owned());
        told.lock().unwrap().push(heard);
        Ok(())
    });
    let mut reviver = Reviver::telling(jobs, Some(4096), tell).wide();
    let stood = Instant::now();
    reviver.slice.clock = Box::new(move || stood);
    (reviver, heard)
}

/// The lines of a give-up's first two asks, a second apart, where the
/// jobs slice has no memory.stat and is asked the plain way alone.
const PLAINLY: [&str; 2] = [
    "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice gave back \
     570 MiB to bring it back.",
    "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for 570 MiB, \
     so the jobs slice gave back 453 MiB to bring it back.",
];

#[test]
fn groups_that_cannot_be_listed_are_said_once_and_the_jobs_slice_asked_as_before() {
    // A path no folder can have: the kernel refuses its words, which
    // doesn't pass.
    let (mut reviver, heard) = of_jobs_alone(Path::new("no\0such-service/jobs.slice"));
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [plain(ASKED), plain(REST)],
        "each ask is of the jobs slice, the plain way, where its memory.stat can't be read"
    );
    let refused = fs::read_dir("no\0such-service").map(drop).unwrap_err();
    assert_eq!(
        reviver.said[0],
        format!(
            "The groups under the user's service can't be listed ({refused}), so idle cache \
             is asked of the jobs slice alone until the sorter starts again."
        ),
        "a refusal that doesn't pass ends the asking of the groups, and its line says so"
    );
    assert_eq!(
        reviver.said.len(),
        3,
        "that is said once, not again at the second ask: {:?}",
        reviver.said
    );
}

#[test]
fn groups_that_cannot_be_listed_for_a_reason_that_may_pass_are_looked_for_at_the_next_ask() {
    let own = own_dir("revive-wide-later");
    let service = own.0.join("user@7.service");
    let (mut reviver, heard) = of_jobs_alone(&service.join("jobs.slice"));
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    // The service is there by the third ask, with a group to ask:
    // one that counts 300 MiB as idle, all of it above its floor.
    group(&service, 0, 1 << 40, 0);
    let jobs = service.join("jobs.slice");
    group(&jobs, 300 * MIB, 8 * WHOLE, 8 * WHOLE - 300 * MIB);
    assert!(reviver.step(&laptop(23_044, 1), at(6)), "and SPACED after");
    assert_eq!(
        *heard.lock().unwrap(),
        [
            plain(ASKED),
            plain(REST),
            cache("jobs.slice", 300 * MIB),
            plain(WHOLE - 300 * MIB)
        ],
        "a service with no folder is looked for again at each ask, and a group under it \
         asked for the idle cache it holds above its floors once it is there; the jobs \
         slice, having given as a group all its own memory.stat counts as idle, is not \
         asked for that cache again by its own count"
    );
    let gone = io::Error::from_raw_os_error(2);
    assert_eq!(
        reviver.said,
        [
            format!(
                "The groups under the user's service can't be listed ({gone}), so idle cache \
                 is asked of the jobs slice alone while that is so, which is said once."
            )
            .as_str(),
            PLAINLY[0],
            PLAINLY[1],
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             453 MiB, so the jobs slice gave back 300 MiB of idle cache above its floors \
             and 724 MiB more off cache and programs alike to bring it back.",
        ],
        "that the groups can't be listed is said once across the two asks that found it \
         so, in words that end it at no restart; and the jobs slice, asked as a group and \
         then the plain way, is one cgroup under one name in the line"
    );
    assert!(reviver.step(&laptop(23_044, 1), at(16)), "and twice it on");
    let last = reviver.said.last().unwrap();
    assert!(
        last.starts_with(
            "kswapd gave up reclaiming and stayed so 10 s after the jobs slice was asked for \
             1024 MiB, so the jobs slice gave back 300 MiB of idle cache above its floors and "
        ),
        "what the jobs slice was asked as a group and what it was asked the plain way are \
         one sum of one cgroup's, under one name, in the line that looks back: {last}"
    );
}

#[test]
fn a_jobs_slice_with_no_group_over_it_is_asked_as_before() {
    let (mut reviver, heard) = of_jobs_alone(Path::new("jobs.slice"));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [plain(ASKED)],
        "the one ask is of the jobs slice, the plain way, where it has no memory.stat"
    );
    assert_eq!(
        reviver.said,
        PLAINLY[..1],
        "no line speaks of a user's service where the slice's path names nothing over it"
    );
}
