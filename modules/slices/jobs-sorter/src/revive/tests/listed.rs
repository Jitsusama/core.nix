//! The reviver where the groups under the user's service can't be
//! listed, for good or for a while, or the jobs slice's path names
//! nothing over it: every ask is of the jobs slice then, as it was
//! before any group was asked, with each line the reviver says held
//! word for word.

use super::cache::{ASKED, MIB, REST, holds};
use super::wide::{Heard, asking, cache, group, loose, made, meets, plain, service};
use super::*;
use crate::tests::own_dir;
use std::os::unix::fs::PermissionsExt;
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

/// The lines of a give-up's first two asks, a second apart, where no
/// group is asked and the jobs slice counts 400 MiB as idle.
const OWN_ALONE: [&str; 2] = [
    "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice gave back \
     400 MiB of idle cache and 170 MiB more off cache and programs alike to bring it back.",
    "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for 570 MiB, \
     so the jobs slice gave back 400 MiB of idle cache and 53 MiB more off cache and \
     programs alike to bring it back.",
];

/// Puts a folder's mode back, as this is dropped, to one its owner
/// may list it and remove it under: a case that panics while its
/// folder may only be entered would leave one nothing here removes.
struct Listable<'a>(&'a Path);

impl Drop for Listable<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o755));
    }
}

#[test]
fn the_jobs_slices_own_cache_is_asked_first_where_the_groups_cannot_be_listed() {
    // Whether the groups can't be listed for good, the user's service
    // being a folder that may be entered and not read, or for a
    // while, the reviver looking for them under a folder that isn't
    // there, which is handed to it: no real folder holds a jobs
    // slice that reads and can't itself be listed for such a reason.
    for for_good in [true, false] {
        let own = service("unlisted-own");
        holds(&own.0.join("jobs.slice"), 400 * MIB);
        loose(&own.0.join("agents.slice"), 8 * WHOLE);
        // Dropped before the folder is, which is removed then and
        // wants to be read for it.
        let _listable = Listable(&own.0);
        let (mut reviver, heard) = if for_good {
            fs::set_permissions(&own.0, fs::Permissions::from_mode(0o111)).unwrap();
            // A process that may override a folder's mode, root's
            // among them, lists it all the same, and then nothing
            // here stands for a service that can't be listed for
            // want of leave. Said past what the tests keep of a
            // case that passes.
            if fs::read_dir(&own.0).is_ok() {
                let _ = writeln!(
                    io::stderr(),
                    "the_jobs_slices_own_cache_is_asked_first_where_the_groups_cannot_be_listed: \
                     this process lists a folder of mode 0o111, so the row of groups that \
                     can't be listed for good is not run"
                );
                continue;
            }
            asking(&own.0, &[], meets())
        } else {
            let missing = Some(own.0.join("no-such-service"));
            made(&own.0, meets(), |mut reviver| {
                reviver.slice.under(missing);
                reviver
            })
        };
        let began = Instant::now();
        let asked = [0, 1]
            .map(|seconds| reviver.step(&laptop(23_044, 1), began + Duration::from_secs(seconds)));
        assert_eq!(asked, [true, true], "asked at once, then for the rest");
        let own_first = [
            cache("jobs.slice", 400 * MIB),
            plain(ASKED - 400 * MIB),
            cache("jobs.slice", 400 * MIB),
            plain(REST - 400 * MIB),
        ];
        assert_eq!(
            *heard.lock().unwrap(),
            own_first,
            "at an ask where the groups can't be listed (for good: {for_good}) the whole \
             ask went off cache and programs alike beside 400 MiB the jobs slice's own \
             memory.stat counts as idle, which an ask of the jobs slice alone asked for \
             first, and the line said once promises"
        );
        let (kernel, until) = if for_good {
            (13, "until the sorter starts again")
        } else {
            (2, "while that is so, which is said once")
        };
        let once = format!(
            "The groups under the user's service can't be listed ({}), so idle cache is \
             asked of the jobs slice alone {until}.",
            io::Error::from_raw_os_error(kernel)
        );
        assert_eq!(
            reviver.said,
            [once.as_str(), OWN_ALONE[0], OWN_ALONE[1]],
            "that the groups can't be listed is said once across two asks, and each \
             ask's line says what the jobs slice gave of idle cache by its own count"
        );
    }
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
