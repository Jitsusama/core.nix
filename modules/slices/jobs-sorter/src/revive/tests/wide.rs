//! The reviver asking the group that holds the jobs slice, the user's
//! service, for idle cache, and the jobs slice alone for what comes
//! off programs: which group is told what, what the service's refusals
//! leave, and each line it says held word for word.

use super::cache::{ASKED, MIB, REST, denied, holds, short, unknown};
use super::*;
use crate::tests::{OwnDir, own_dir};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Which group the kernel was told through, the user's `service` or
/// its `jobs` slice, and the words, oldest first.
type Heard = Arc<Mutex<Vec<(&'static str, String)>>>;

/// An ask of the user's service for `bytes` of idle cache alone.
fn cache(bytes: u64) -> (&'static str, String) {
    ("service", format!("{bytes} swappiness=0"))
}

/// An ask of the jobs slice for `bytes` of its own idle cache alone.
fn own_cache(bytes: u64) -> (&'static str, String) {
    ("jobs", format!("{bytes} swappiness=0"))
}

/// An ask of the jobs slice for `bytes` the plain way.
fn plain(bytes: u64) -> (&'static str, String) {
    ("jobs", bytes.to_string())
}

/// The folder standing for the jobs slice in `service`, the folder
/// standing for the user's service.
fn jobs(service: &OwnDir) -> PathBuf {
    service.0.join("jobs.slice")
}

/// A reviver on a kernel of 4 KiB pages asking of a jobs slice inside
/// a folder of the test's own, which stands for the user's service,
/// and of that folder for idle cache. The kernel answers its asks with
/// `answers` in turn and meets them once those run out, on a clock
/// that stands still. With the folder, and what the kernel is told.
fn wide(name: &str, answers: Vec<io::Result<()>>) -> (OwnDir, Reviver, Heard) {
    let own = own_dir(&format!("revive-wide-{name}"));
    fs::create_dir(jobs(&own)).unwrap();
    let heard = Heard::default();
    let told = Arc::clone(&heard);
    let service = own.0.join("memory.reclaim");
    let slice = jobs(&own).join("memory.reclaim");
    let mut answers = VecDeque::from(answers);
    let mut reviver = Reviver::telling(
        &jobs(&own),
        Some(4096),
        Box::new(move |file, words| {
            let group = if file == service {
                "service"
            } else {
                assert_eq!(
                    file, slice,
                    "an ask goes to the user's service or to its jobs slice"
                );
                "jobs"
            };
            told.lock().unwrap().push((group, words.to_owned()));
            answers.pop_front().unwrap_or(Ok(()))
        }),
    )
    .wide();
    let stood = Instant::now();
    reviver.slice.clock = Box::new(move || stood);
    (own, reviver, heard)
}

/// The line that says, once, that the user's service is asked no
/// more, after `why`.
fn no_more(why: &str) -> String {
    format!("{why}, so idle cache is asked of the jobs slice alone until the sorter starts again.")
}

#[test]
fn idle_cache_is_asked_of_the_users_service_by_what_it_holds_and_the_rest_of_the_jobs_slice() {
    let (own, mut reviver, heard) = wide("asked", Vec::new());
    // The jobs slice's own figure is the larger, as it never is in a
    // kernel, so the ask shows whose figure sized it.
    holds(&own.0, 400 * MIB);
    holds(&jobs(&own), 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    holds(&own.0, 8 * WHOLE);
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(3)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(4)),
        "a give-up a second after the last came back is asked of at once"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(9)),
        "and again SPACED after"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache(400 * MIB),
            plain(ASKED - 400 * MIB),
            cache(REST),
            cache(WHOLE),
            cache(WHOLE),
        ],
        "the ask for cache alone goes to the user's service, sized by the 400 MiB its own \
         memory.stat counts as idle and not the jobs slice's 8 GiB; only what that leaves \
         of the ask goes to the jobs slice, the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the user's service \
             gave back 400 MiB of idle cache and the jobs slice 170 MiB more off cache and \
             programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the user's service was asked \
             for 400 MiB and the jobs slice for 170 MiB, so the user's service gave back \
             453 MiB of idle cache to bring it back.",
            "kswapd came back 3 s after giving up, 285 MiB short of its high marks: the user's \
             service was asked for idle cache and the jobs slice for the rest 2 times, for \
             1024 MiB in all, 853 MiB of it of idle cache alone, last 2 s before.",
            "kswapd gave up reclaiming again 1 s after it came back with the user's service \
             asked for 853 MiB and the jobs slice for 170 MiB in all, 285 MiB short of its \
             high marks, so the user's service gave back 1024 MiB of idle cache to bring it \
             back.",
            "kswapd gave up reclaiming and stayed so 5 s after the user's service was asked \
             for 1024 MiB, so the user's service gave back 1024 MiB of idle cache to bring \
             it back.",
        ],
        "each line says which group gave what"
    );
}

#[test]
fn what_comes_off_programs_is_asked_of_the_jobs_slice_alone_held_or_whole() {
    let (own, mut reviver, heard) = wide("programs", Vec::new());
    holds(&own.0, 100 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    // 90 MiB short at each look.
    let short = laptop(96_055 - 90 * 256, 1);
    for seconds in [0, 1, 6] {
        assert!(
            reviver.step(&short, at(seconds)),
            "asked {seconds} s in: at once, for the rest, and SPACED after"
        );
    }
    assert!(!reviver.step(&laptop(461_199, 0), at(7)), "cleared: no ask");
    let heard = heard.lock().unwrap();
    for (group, words) in heard.iter() {
        assert_eq!(
            *group == "service",
            words.ends_with("swappiness=0"),
            "the user's service is asked for cache alone, never the plain way, which takes \
             programs too: {group} was told {words:?}"
        );
    }
    assert_eq!(
        *heard,
        [
            cache(100 * MIB),
            plain(80 * MIB),
            cache(100 * MIB),
            plain(80 * MIB),
            cache(100 * MIB),
            plain(WHOLE - 100 * MIB),
        ],
        "the first two asks take off the jobs slice what idle cache left of the 180 MiB \
         the shortfall is sized to, and the third what it left of a gibibyte"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd gave up reclaiming and stayed so 1 s after the user's service was asked \
             for 100 MiB and the jobs slice for 80 MiB, so the user's service gave back \
             100 MiB of idle cache and the jobs slice 80 MiB more off cache and programs \
             alike to bring it back, 180 MiB being what a shortfall of 90 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 5 s after the user's service was asked \
             for 100 MiB and the jobs slice for 80 MiB, so the user's service gave back \
             100 MiB of idle cache and the jobs slice 924 MiB more off cache and programs \
             alike to bring it back.",
            "kswapd came back 7 s after giving up, 90 MiB short of its high marks: the user's \
             service was asked for idle cache and the jobs slice for the rest 3 times, for \
             1384 MiB in all, 300 MiB of it of idle cache alone, last 1 s before.",
        ],
        "the second ask says what held it, the third is held by nothing, and the ending \
         sums what was asked: 180, 180 and 1024 MiB"
    );
}

#[test]
fn where_the_services_cache_covers_the_shortfall_nothing_is_asked_of_the_jobs_slice() {
    let (own, mut reviver, heard) = wide("covers", Vec::new());
    holds(&own.0, 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    let short = laptop(96_055 - 90 * 256, 1);
    assert!(reviver.step(&short, at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    holds(&own.0, 602 * MIB);
    assert!(
        reviver.step(&short, at(5)),
        "a give-up 4 s after the last came back is asked of at once"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(6)), "cleared: no ask");
    assert_eq!(
        *heard.lock().unwrap(),
        [cache(180 * MIB), cache(602 * MIB)],
        "the 421 MiB that 602 MiB of idle cache leaves of a gibibyte is asked of no one"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the user's \
             service was asked for idle cache once, for 180 MiB in all, 180 MiB of it of \
             idle cache alone, last 1 s before.",
            "kswapd gave up reclaiming again 4 s after it came back with the user's service \
             asked for 180 MiB in all, 90 MiB short of its high marks, so the user's service \
             gave back 602 MiB of idle cache to bring it back, and the jobs slice was asked \
             for nothing off cache and programs alike, 180 MiB being what a shortfall of \
             90 MiB is sized to.",
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the user's \
             service was asked for idle cache once, for 602 MiB in all, 602 MiB of it of \
             idle cache alone, last 1 s before.",
        ],
        "a give-up the jobs slice was asked nothing in names the user's service alone"
    );
}

#[test]
fn a_short_answer_from_the_users_service_leaves_its_cache_alone_as_the_jobs_slices_was() {
    let mut answers: Vec<io::Result<()>> = (0..8).map(|_| Ok(())).collect();
    // The first ask for cache, and the one a minute on.
    answers[0] = short();
    answers[6] = short();
    let (own, mut reviver, heard) = wide("short", answers);
    holds(&own.0, 8 * WHOLE);
    holds(&jobs(&own), 8 * WHOLE);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6, 16, 36, 76, 156, 316] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache(ASKED),
            plain(ASKED),
            plain(REST),
            plain(WHOLE),
            plain(WHOLE),
            plain(WHOLE),
            cache(WHOLE),
            plain(WHOLE),
            plain(WHOLE),
            cache(WHOLE),
        ],
        "after the service's short answer every ask goes to the jobs slice the plain way, \
         never for the slice's own idle cache, for a minute; after a second in the row, for \
         two"
    );
    assert_eq!(
        reviver.said[..2],
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the user's \
             service gave back less than 570 MiB of idle cache in 0.0 s, so the jobs slice \
             gave back 570 MiB off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, and the idle cache of the user's service gave less 1 s ago and is left \
             alone for 60 s from then, so the jobs slice gave back 453 MiB off cache and \
             programs alike to bring it back.",
        ],
        "the lines name the group whose cache gave less"
    );
    assert!(
        reviver.said[6].contains(
            "the idle cache of the user's service gave less 80 s ago and is left alone for \
             120 s from then"
        ),
        "the second short answer in the row doubles the time alone, not {:?}",
        reviver.said[6]
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), at(317)),
        "cleared: no ask"
    );
    assert_eq!(
        reviver.said.last().map(String::as_str),
        Some(
            "kswapd came back 317 s after giving up, 285 MiB short of its high marks: the \
             user's service was asked for idle cache and the jobs slice for the rest 8 times, \
             for 7168 MiB in all, 1024 MiB of it of idle cache alone, besides 1594 MiB asked \
             of idle cache that gave less, last 1 s before."
        ),
        "both short asks are counted besides what was asked in all"
    );
}

#[test]
fn a_users_service_with_little_surely_idle_leaves_the_jobs_slices_own_cache_unasked() {
    let (own, mut reviver, heard) = wide("little", Vec::new());
    holds(&own.0, MIB - 4096);
    holds(&jobs(&own), 8 * WHOLE);
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [plain(ASKED)],
        "no ask for cache alone, of either group, where under a mebibyte of the service's \
         reads as idle: little idle is no refusal"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and under a mebibyte \
             of the cache the user's service holds reads as surely idle, so the jobs slice \
             gave back 570 MiB off cache and programs alike to bring it back."
        ],
        "the line says whose cache reads as little, and who gave"
    );
}

#[test]
fn a_users_service_with_no_memory_stat_is_said_once_and_the_jobs_slice_asked_as_before() {
    let (own, mut reviver, heard) = wide("no-stat", Vec::new());
    holds(&jobs(&own), 400 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    let refusals = |said: &[String]| {
        said.iter()
            .filter(|line| line.starts_with("The user's service"))
            .count()
    };
    assert_eq!(
        refusals(&reviver.said),
        1,
        "the refusal is said once, not again at the second ask, which finds no memory.stat \
         either: {:?}",
        reviver.said
    );
    // A memory.stat that comes later changes nothing: the service is
    // asked no more while this sorter runs.
    holds(&own.0, 8 * WHOLE);
    assert!(
        reviver.step(&laptop(23_044, 1), at(200)),
        "a second give-up, long after, is asked of at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            own_cache(400 * MIB),
            plain(ASKED - 400 * MIB),
            own_cache(400 * MIB),
            plain(REST - 400 * MIB),
            own_cache(400 * MIB),
            plain(ASKED - 400 * MIB),
        ],
        "every ask goes to the jobs slice, for its own idle cache first, as it did before \
         the user's service was asked"
    );
    assert_eq!(
        reviver.said,
        [
            no_more("The user's service has no memory.stat").as_str(),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 400 MiB of idle cache and 53 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 800 MiB of it of idle cache alone, \
             last 1 s before.",
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
        ],
        "the refusal is in a line of its own before the ask it met, and each line after \
         reads as it did before"
    );
}

#[test]
fn a_users_service_that_refuses_the_write_or_the_words_is_said_once_and_asked_no_more() {
    // No leave to write, words the kernel doesn't know, and no
    // memory.reclaim to write to.
    let gone = Err(io::Error::from_raw_os_error(2));
    for (name, refusal, kernel) in [
        ("denied", denied(), 13),
        ("unknown", unknown(), 22),
        ("gone", gone, 2),
    ] {
        let (own, mut reviver, heard) = wide(name, vec![refusal]);
        holds(&own.0, 8 * WHOLE);
        holds(&jobs(&own), 400 * MIB);
        let began = Instant::now();
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
        assert!(
            reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        assert_eq!(
            *heard.lock().unwrap(),
            [
                cache(ASKED),
                own_cache(400 * MIB),
                plain(ASKED - 400 * MIB),
                own_cache(400 * MIB),
                plain(REST - 400 * MIB),
            ],
            "the service is asked once, and the jobs slice's own cache at that ask and after"
        );
        let error = io::Error::from_raw_os_error(kernel);
        assert_eq!(
            reviver.said,
            [
                no_more(&format!(
                    "The user's service took no ask for 570 MiB of idle cache ({error})"
                ))
                .as_str(),
                "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
                 gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
                 to bring it back.",
                "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
                 570 MiB, so the jobs slice gave back 400 MiB of idle cache and 53 MiB more off \
                 cache and programs alike to bring it back.",
            ],
            "the kernel's own word is in the one line, and the ask it met lost nothing"
        );
    }
}

#[test]
fn a_kernel_that_takes_no_ask_for_cache_alone_says_so_of_the_service_then_of_itself() {
    let (own, mut reviver, heard) = wide("no-such-ask", vec![unknown(), unknown()]);
    holds(&own.0, 8 * WHOLE);
    holds(&jobs(&own), 400 * MIB);
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache(ASKED), own_cache(400 * MIB), plain(ASKED)],
        "the same words are refused of the jobs slice, and the ask made the plain way"
    );
    let error = io::Error::from_raw_os_error(22);
    assert_eq!(
        reviver.said,
        [
            no_more(&format!(
                "The user's service took no ask for 570 MiB of idle cache ({error})"
            ))
            .as_str(),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the kernel takes \
             no ask for cache alone, so the jobs slice gave back 570 MiB off cache and \
             programs alike to bring it back.",
        ],
        "the service's refusal is said in its line, and the kernel's in the ask's"
    );
}

#[test]
fn a_service_that_refuses_after_giving_is_told_apart_in_the_give_ups_ending() {
    let (own, mut reviver, heard) = wide("mid", Vec::new());
    holds(&own.0, 400 * MIB);
    holds(&jobs(&own), 300 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    let stat = fs::read_to_string(own.0.join("memory.stat")).unwrap();
    fs::write(
        own.0.join("memory.stat"),
        stat.replace("file_dirty", "other"),
    )
    .unwrap();
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache(400 * MIB),
            plain(ASKED - 400 * MIB),
            own_cache(300 * MIB),
            plain(REST - 300 * MIB),
        ],
        "the service's idle cache at the first ask, and the jobs slice's own at the second, \
         which finds the service's figures unreadable"
    );
    assert_eq!(
        reviver.said[1..],
        [
            no_more(
                "The idle cache the user's service holds can't be read (its memory.stat names \
                 no file_dirty)"
            )
            .as_str(),
            "kswapd gave up reclaiming and stayed so 1 s after the user's service was asked \
             for 400 MiB and the jobs slice for 170 MiB, so the jobs slice gave back 300 MiB \
             of idle cache and 153 MiB more off cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the user's \
             service was asked for idle cache and the jobs slice for the rest 2 times, for \
             1024 MiB in all, 700 MiB of it of idle cache alone, 300 MiB of that the jobs \
             slice's own, last 1 s before.",
        ],
        "the ending says how much of the idle cache the jobs slice gave, so the rest reads \
         as the user's service's"
    );
}

#[test]
fn the_reviver_the_sorter_runs_writes_each_groups_own_file() {
    let own = own_dir("revive-wide-watching");
    fs::create_dir(jobs(&own)).unwrap();
    holds(&own.0, 400 * MIB);
    let mut reviver = watching(&jobs(&own));
    // 156,534 pages short is past a gibibyte's sizing whatever the
    // builder's pages are, so the ask is the gibibyte on any.
    assert!(
        reviver.step(&zoneinfo(1, 1), Instant::now()),
        "asked at once"
    );
    let written = |folder: &Path| {
        fs::read_to_string(folder.join("memory.reclaim"))
            .unwrap_or_else(|error| format!("no memory.reclaim written in {folder:?}: {error}"))
    };
    assert_eq!(
        written(&own.0),
        format!("{} swappiness=0", 400 * MIB),
        "the group over the jobs slice is asked for the idle cache its memory.stat counts"
    );
    assert_eq!(
        written(&jobs(&own)),
        (WHOLE - 400 * MIB).to_string(),
        "and the jobs slice the plain way for what that left of the gibibyte"
    );
}

#[test]
fn a_jobs_slice_with_no_group_over_it_is_asked_as_before() {
    let heard = Heard::default();
    let told = Arc::clone(&heard);
    let mut reviver = Reviver::telling(
        Path::new("jobs.slice"),
        Some(4096),
        Box::new(move |file, words| {
            assert_eq!(
                file,
                Path::new("jobs.slice/memory.reclaim"),
                "the one group there is to ask is the jobs slice"
            );
            told.lock().unwrap().push(("jobs", words.to_owned()));
            Ok(())
        }),
    )
    .wide();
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
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back."
        ],
        "no line speaks of a user's service where the slice's path names nothing over it"
    );
}
