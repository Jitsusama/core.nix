//! The reviver asking the groups under the user's service for idle
//! cache, and the jobs slice alone for what comes off programs: which
//! group is told what, what is left where no group may be asked, and
//! each line it says held word for word. What a group's figure is
//! made of is in `floors.rs` beside this, and what takes a group out
//! of the asking in `stops.rs`.

use super::cache::{ASKED, MIB, REST, holds, short, unknown};
use super::held::short_by;
use super::*;
use crate::tests::{OwnDir, own_dir};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Which group the kernel was told through, by its folder's name, and
/// the words, oldest first.
pub(super) type Heard = Arc<Mutex<Vec<(String, String)>>>;

/// What the kernel answers an ask made of the group at a folder in
/// these words.
pub(super) type Answer = Box<dyn FnMut(&Path, &str) -> io::Result<()> + Send>;

/// An ask of the group named `group` for `bytes` of idle cache alone.
pub(super) fn cache(group: &str, bytes: u64) -> (String, String) {
    (group.to_owned(), format!("{bytes} swappiness=0"))
}

/// An ask of the jobs slice for `bytes` the plain way.
pub(super) fn plain(bytes: u64) -> (String, String) {
    ("jobs.slice".to_owned(), bytes.to_string())
}

/// What a `memory.events` says of a group whose soft floor has been
/// taken from `low` times.
pub(super) fn events(low: u64) -> String {
    format!("low {low}\nhigh 0\nmax 0\noom 0\noom_kill 0\noom_group_kill 0\n")
}

/// Writes what the group at `folder` holds, `held`, and its floors as
/// the kernel says them, the hard `min` and the soft `low`.
pub(super) fn floors(folder: &Path, held: u64, min: &str, low: &str) {
    fs::write(folder.join("memory.current"), format!("{held}\n")).unwrap();
    fs::write(folder.join("memory.min"), format!("{min}\n")).unwrap();
    fs::write(folder.join("memory.low"), format!("{low}\n")).unwrap();
}

/// Makes `folder` a group that counts its own memory: one that holds
/// `held` bytes, `idle` of them idle cache, over a soft floor of `low`,
/// and whose floor has never been taken from.
pub(super) fn group(folder: &Path, idle: u64, held: u64, low: u64) {
    fs::create_dir_all(folder).unwrap();
    holds(folder, idle);
    floors(folder, held, "0", &low.to_string());
    fs::write(folder.join("memory.events"), events(0)).unwrap();
}

/// Makes `folder` a group with no floor that holds `idle` bytes of
/// idle cache and nothing else.
pub(super) fn loose(folder: &Path, idle: u64) {
    group(folder, idle, idle, 0);
}

/// A folder of the test's own standing for the user's service, which
/// holds a tebibyte over no floor, with a folder for the jobs slice
/// in it that counts no memory of its own.
fn bare(name: &str) -> OwnDir {
    let own = own_dir(&format!("revive-wide-{name}"));
    group(&own.0, 0, 1 << 40, 0);
    fs::create_dir(own.0.join("jobs.slice")).unwrap();
    own
}

/// The same, its jobs slice a group that holds no idle cache.
pub(super) fn service(name: &str) -> OwnDir {
    let own = bare(name);
    loose(&own.0.join("jobs.slice"), 0);
    own
}

/// A kernel that meets every ask.
pub(super) fn meets() -> Answer {
    Box::new(|_, _| Ok(()))
}

/// A kernel that answers its asks with `answers` in turn, whichever
/// group each is of, and meets them once those run out.
fn in_turn(answers: Vec<io::Result<()>>) -> Answer {
    let mut answers = VecDeque::from(answers);
    Box::new(move |_, _| answers.pop_front().unwrap_or(Ok(())))
}

/// A reviver on a kernel of 4 KiB pages asking of the jobs slice in
/// the folder `service`, and of the groups beside it for idle cache,
/// but those named `never`. The kernel answers each ask as `answer`
/// says, on a clock that stands still. With what the kernel is told.
pub(super) fn asking(service: &Path, never: &[&str], answer: Answer) -> (Reviver, Heard) {
    let never: Vec<String> = never.iter().map(|&group| group.to_owned()).collect();
    made(service, answer, |reviver| reviver.wide().never(&never))
}

/// The same, told which groups to ask as `make` tells it.
pub(super) fn made(
    service: &Path,
    mut answer: Answer,
    make: impl FnOnce(Reviver) -> Reviver,
) -> (Reviver, Heard) {
    let heard = Heard::default();
    let told = Arc::clone(&heard);
    let under = service.to_path_buf();
    let reviver = Reviver::telling(
        &service.join("jobs.slice"),
        Some(4096),
        Box::new(move |file, words| {
            let group = file.parent().unwrap();
            assert_eq!(
                (file.file_name(), group.parent()),
                (Some("memory.reclaim".as_ref()), Some(under.as_path())),
                "an ask goes to the memory.reclaim of a group right under the user's service"
            );
            let name = group.file_name().unwrap().to_string_lossy().into_owned();
            told.lock().unwrap().push((name, words.to_owned()));
            answer(group, words)
        }),
    );
    let mut reviver = make(reviver);
    let stood = Instant::now();
    reviver.slice.clock = Box::new(move || stood);
    (reviver, heard)
}

/// The line that says, once, that no group may be asked.
const NONE: &str = "No group under the user's service may be asked for idle cache above its \
                    floors, so it is asked of the jobs slice, by what its own memory.stat counts \
                    as idle.";

#[test]
fn idle_cache_is_asked_of_a_group_by_what_it_holds_above_its_floors_and_the_rest_of_jobs() {
    let own = service("asked");
    let agents = own.0.join("agents.slice");
    loose(&agents, 400 * MIB);
    // The jobs slice's own count is the larger, and all under its
    // floor, so the ask shows whose figure sized it.
    group(&own.0.join("jobs.slice"), 8 * WHOLE, 8 * WHOLE, 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    loose(&agents, 8 * WHOLE);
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
            cache("agents.slice", 400 * MIB),
            plain(ASKED - 400 * MIB),
            cache("agents.slice", REST),
            cache("agents.slice", WHOLE),
            cache("agents.slice", WHOLE),
        ],
        "the ask for cache alone goes to the group beside the jobs slice, sized by the \
         400 MiB it holds above its floors and not the 8 GiB the jobs slice's memory.stat \
         counts under its own; only what that leaves of the ask goes to the jobs slice, the \
         plain way"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so agents.slice gave \
             back 400 MiB of idle cache above its floors and the jobs slice 170 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             400 MiB and the jobs slice for 170 MiB, so agents.slice gave back 453 MiB of \
             idle cache above its floors to bring it back.",
            "kswapd came back 3 s after giving up, 285 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache and the jobs slice for the \
             rest 2 times, for 1024 MiB in all, 853 MiB of it of idle cache alone, last 2 s \
             before.",
            "kswapd gave up reclaiming again 1 s after it came back with agents.slice asked \
             for 853 MiB and the jobs slice for 170 MiB in all, 285 MiB short of its high \
             marks, so agents.slice gave back 1024 MiB of idle cache above its floors to bring \
             it back.",
            "kswapd gave up reclaiming and stayed so 5 s after agents.slice was asked for \
             1024 MiB, so agents.slice gave back 1024 MiB of idle cache above its floors to \
             bring it back.",
        ],
        "each line says which group gave what"
    );
}

#[test]
fn what_comes_off_programs_is_asked_of_the_jobs_slice_alone_held_or_whole() {
    let own = service("programs");
    loose(&own.0.join("agents.slice"), 100 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6] {
        assert!(
            reviver.step(&short_by(90), at(seconds)),
            "asked {seconds} s in: at once, for the rest, and SPACED after"
        );
    }
    assert!(!reviver.step(&laptop(461_199, 0), at(7)), "cleared: no ask");
    let heard = heard.lock().unwrap();
    for (group, words) in heard.iter() {
        assert_eq!(
            group != "jobs.slice",
            words.ends_with("swappiness=0"),
            "a group beside the jobs slice is asked for cache alone, never the plain way, \
             which takes programs too: {group} was told {words:?}"
        );
    }
    assert_eq!(
        *heard,
        [
            cache("agents.slice", 100 * MIB),
            plain(80 * MIB),
            cache("agents.slice", 100 * MIB),
            plain(80 * MIB),
            cache("agents.slice", 100 * MIB),
            plain(WHOLE - 100 * MIB),
        ],
        "the first two asks take off the jobs slice what idle cache left of the 180 MiB \
         the shortfall is sized to, and the third what it left of a gibibyte"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             100 MiB and the jobs slice for 80 MiB, so agents.slice gave back 100 MiB of idle \
             cache above its floors and the jobs slice 80 MiB more off cache and programs \
             alike to bring it back, 180 MiB being what a shortfall of 90 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 5 s after agents.slice was asked for \
             100 MiB and the jobs slice for 80 MiB, so agents.slice gave back 100 MiB of idle \
             cache above its floors and the jobs slice 924 MiB more off cache and programs \
             alike to bring it back.",
            "kswapd came back 7 s after giving up, 90 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache and the jobs slice for the \
             rest 3 times, for 1384 MiB in all, 300 MiB of it of idle cache alone, last 1 s \
             before.",
        ],
        "the second ask says what held it, the third is held by nothing, and the ending \
         sums what was asked: 180, 180 and 1024 MiB"
    );
}

#[test]
fn a_plain_part_the_jobs_slice_falls_short_of_is_said_beside_what_a_group_gave() {
    let own = service("plain-short");
    loose(&own.0.join("agents.slice"), 100 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], in_turn(vec![Ok(()), short()]));
    let began = Instant::now();
    assert!(reviver.step(&short_by(90), began), "asked at once");
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(1)),
        "cleared: no ask"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 100 * MIB), plain(80 * MIB)],
        "the group's idle cache, then what that left of the ask off the jobs slice"
    );
    let error = io::Error::from_raw_os_error(11);
    assert_eq!(
        reviver.said,
        [
            format!(
                "kswapd gave up reclaiming, 90 MiB short of its high marks, so agents.slice \
                 gave back 100 MiB of idle cache above its floors, and the jobs slice less \
                 than 80 MiB more off cache and programs alike: {error}"
            )
            .as_str(),
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache and the jobs slice for the \
             rest once, which fell short, for 180 MiB in all, 100 MiB of it of idle cache \
             alone, last 1 s before.",
        ],
        "the line names the group that gave and the jobs slice that fell short, and the \
         ending counts the ask as one that fell short"
    );
}

#[test]
fn where_the_groups_cache_covers_the_shortfall_nothing_is_asked_of_the_jobs_slice() {
    let own = service("covers");
    let agents = own.0.join("agents.slice");
    loose(&agents, 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&short_by(90), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    loose(&agents, 602 * MIB);
    assert!(
        reviver.step(&short_by(90), at(5)),
        "a give-up 4 s after the last came back is asked of at once"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(6)), "cleared: no ask");
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 180 * MIB),
            cache("agents.slice", 602 * MIB)
        ],
        "the 421 MiB that 602 MiB of idle cache leaves of a gibibyte is asked of no one"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache once, for 180 MiB in all, \
             180 MiB of it of idle cache alone, last 1 s before.",
            "kswapd gave up reclaiming again 4 s after it came back with agents.slice asked \
             for 180 MiB in all, 90 MiB short of its high marks, so agents.slice gave back \
             602 MiB of idle cache above its floors to bring it back, and the jobs slice was \
             asked for nothing off cache and programs alike, 180 MiB being what a shortfall \
             of 90 MiB is sized to.",
            "kswapd came back 1 s after giving up, 90 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache once, for 602 MiB in all, \
             602 MiB of it of idle cache alone, last 1 s before.",
        ],
        "a give-up the jobs slice was asked nothing in names the groups alone"
    );
}

/// A reviver whose give-up 285 MiB short has been asked of 0, 1, 6,
/// 16, 36 and 76 s in, as the spacing doubles, where `agents.slice`
/// holds 8 GiB of idle cache and the kernel answers short its first
/// ask and its seventh, the asks for cache at 0 s and at 76 s, and
/// each of `later` counted from the eighth. So the group is in the
/// second of a row from 76 s, left alone for two minutes. With the
/// folder, what the kernel is told, and the moment so many seconds
/// in.
fn short_twice(name: &str, later: &[usize]) -> (OwnDir, Reviver, Heard, impl Fn(u64) -> Instant) {
    let mut answers: Vec<io::Result<()>> = (0..8 + later.len()).map(|_| Ok(())).collect();
    for at in [0, 6].into_iter().chain(later.iter().map(|at| 8 + at)) {
        answers[at] = short();
    }
    let own = service(name);
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &[], in_turn(answers));
    let began = Instant::now();
    let at = move |seconds| began + Duration::from_secs(seconds);
    for seconds in [0, 1, 6, 16, 36, 76] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    (own, reviver, heard, at)
}

/// The lines of a give-up's first two asks, a second apart, where
/// `agents.slice` answers the first short and is the one group with
/// a mebibyte.
const SHORT_THEN_ALONE: [&str; 2] = [
    "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave back \
     less than 570 MiB of idle cache in 0.0 s, so the jobs slice gave back 570 MiB off cache \
     and programs alike to bring it back.",
    "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for 570 MiB, \
     and agents.slice's idle cache gave less 1 s ago and is left alone for 60 s from then, \
     and under a mebibyte of each other group's cache reads as surely idle above its floors, \
     so the jobs slice gave back 453 MiB off cache and programs alike to bring it back.",
];

#[test]
fn a_short_answer_from_a_group_leaves_its_cache_alone_as_the_jobs_slices_own_was() {
    let (_own, mut reviver, heard, at) = short_twice("short", &[]);
    for seconds in [156, 316] {
        assert!(
            reviver.step(&laptop(23_044, 1), at(seconds)),
            "asked {seconds} s in, as the spacing doubles"
        );
    }
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", ASKED),
            plain(ASKED),
            plain(REST),
            plain(WHOLE),
            plain(WHOLE),
            plain(WHOLE),
            cache("agents.slice", WHOLE),
            plain(WHOLE),
            plain(WHOLE),
            cache("agents.slice", WHOLE),
        ],
        "after the group's short answer every ask goes to the jobs slice the plain way for \
         a minute; after a second in the row, for two"
    );
    assert_eq!(
        reviver.said[..2],
        SHORT_THEN_ALONE,
        "the lines name the group whose cache gave less, and say why no other was asked"
    );
    assert!(
        reviver.said[6].contains(
            "agents.slice's idle cache gave less 80 s ago and is left alone for 120 s from then"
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
             groups under the user's service were asked for idle cache and the jobs slice for \
             the rest 8 times, for 7168 MiB in all, 1024 MiB of it of idle cache alone, \
             besides 1594 MiB asked of idle cache that gave less, last 1 s before."
        ),
        "both short asks are counted besides what was asked in all"
    );
}

#[test]
fn other_trouble_ends_a_groups_row_and_asks_it_for_its_cache_first() {
    // The first ask of the trouble that follows is answered short too.
    let (_own, mut reviver, heard, at) = short_twice("row-ended", &[0]);
    assert!(
        !reviver.step(&laptop(461_199, 0), at(77)),
        "cleared: no ask"
    );
    // A minute and a second after the last came back, with 58 s left
    // of the two minutes the group was left alone for.
    assert!(
        reviver.step(&laptop(23_044, 1), at(138)),
        "a give-up that begins a minute after the last ended is asked of at once"
    );
    // The look after asks for the rest where the plain part was met,
    // which what the kernel heard shows.
    reviver.step(&laptop(23_044, 1), at(139));
    assert_eq!(
        heard.lock().unwrap()[8..],
        [cache("agents.slice", ASKED), plain(ASKED), plain(REST)],
        "other trouble met a group 62 s into two minutes alone and left it alone still: \
         a give-up that begins a minute or more after the last ended ends every group's \
         row, and is asked for its cache first"
    );
    assert_eq!(
        reviver.said[reviver.said.len() - 2..],
        SHORT_THEN_ALONE,
        "a short answer to other trouble's first ask is the first of a row, which leaves \
         the group alone for a minute, not the four the third of the old row would"
    );
}

#[test]
fn with_no_group_to_ask_the_jobs_slices_own_cache_is_asked_as_before_and_that_said_once() {
    let own = bare("none");
    let jobs = own.0.join("jobs.slice");
    holds(&jobs, 400 * MIB);
    // The one group there is holds the most, and is never asked.
    loose(&own.0.join("app.slice"), 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &["app.slice"], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "still standing at the next look: asked for the rest"
    );
    assert!(!reviver.step(&laptop(461_199, 0), at(2)), "cleared: no ask");
    assert_eq!(
        reviver.said[1..],
        [
            NONE,
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 400 MiB of idle cache and 53 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 2 times, for 1024 MiB in all, 800 MiB of it of idle cache alone, \
             last 1 s before.",
        ],
        "that no group may be asked is said once, before the ask that found it so and not \
         again at the second, and each line after reads as it did before any group was asked"
    );
    // A group that may be asked, come later, is.
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    assert!(
        reviver.step(&laptop(23_044, 1), at(200)),
        "a second give-up, long after, is asked of at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("jobs.slice", 400 * MIB),
            plain(ASKED - 400 * MIB),
            cache("jobs.slice", 400 * MIB),
            plain(REST - 400 * MIB),
            cache("agents.slice", ASKED),
        ],
        "while no group may be asked every ask goes to the jobs slice, for its own idle \
         cache first, as it did before any group was asked; the groups are looked at again \
         at each ask"
    );
}

#[test]
fn the_jobs_slices_own_ask_is_sized_by_its_own_count_whatever_its_floors() {
    let own = service("own");
    let jobs = own.0.join("jobs.slice");
    // All it holds is under its floor, and it doesn't count how
    // often that is taken from, so it is no group to ask.
    group(&jobs, 400 * MIB, 400 * MIB, 400 * MIB);
    fs::remove_file(jobs.join("memory.events")).unwrap();
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("jobs.slice", 400 * MIB), plain(ASKED - 400 * MIB)],
        "where no group may be asked the jobs slice is asked for what its own memory.stat \
         counts as idle, as it was before any floor was read"
    );
    let gone = io::Error::from_raw_os_error(2);
    assert_eq!(
        reviver.said,
        [
            format!(
                "jobs.slice doesn't say how often a floor in it is taken from (its \
                 memory.events can't be read: {gone}), so none of its idle cache is asked \
                 for while that is so, which is said once."
            )
            .as_str(),
            NONE,
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 400 MiB of idle cache and 170 MiB more off cache and programs alike \
             to bring it back.",
        ],
        "why the one group isn't asked is said, then that none may be, then the ask as it \
         was"
    );
}

#[test]
fn a_kernel_that_takes_no_ask_for_cache_alone_says_so_of_the_group_then_of_itself() {
    let own = bare("no-such-ask");
    holds(&own.0.join("jobs.slice"), 400 * MIB);
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &[], in_turn(vec![unknown(), unknown()]));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", ASKED),
            cache("jobs.slice", 400 * MIB),
            plain(ASKED)
        ],
        "the same words are refused of the jobs slice, and the ask made the plain way"
    );
    let error = io::Error::from_raw_os_error(22);
    assert_eq!(
        reviver.said,
        [
            format!(
                "agents.slice took no ask for 570 MiB of idle cache ({error}), so it is asked \
                 for none until the sorter starts again."
            )
            .as_str(),
            NONE,
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the kernel takes \
             no ask for cache alone, so the jobs slice gave back 570 MiB off cache and \
             programs alike to bring it back.",
        ],
        "the group's refusal is said in its line, and the kernel's in the ask's"
    );
}

#[test]
fn a_group_that_cannot_be_asked_after_giving_is_told_apart_in_the_give_ups_ending() {
    let own = bare("mid");
    let agents = own.0.join("agents.slice");
    loose(&agents, 400 * MIB);
    holds(&own.0.join("jobs.slice"), 300 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    let stat = fs::read_to_string(agents.join("memory.stat")).unwrap();
    fs::write(
        agents.join("memory.stat"),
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
            cache("agents.slice", 400 * MIB),
            plain(ASKED - 400 * MIB),
            cache("jobs.slice", 300 * MIB),
            plain(REST - 300 * MIB),
        ],
        "the group's idle cache at the first ask, and the jobs slice's own at the second, \
         which finds the group's figures unreadable"
    );
    assert_eq!(
        reviver.said[1..],
        [
            "The idle cache agents.slice holds above its floors can't be read (its \
             memory.stat names no file_dirty), so none of it is asked for while that is so, \
             which is said once.",
            NONE,
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             400 MiB and the jobs slice for 170 MiB, so the jobs slice gave back 300 MiB of \
             idle cache and 153 MiB more off cache and programs alike to bring it back.",
            "kswapd came back 2 s after giving up, 285 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache and the jobs slice for the \
             rest 2 times, for 1024 MiB in all, 700 MiB of it of idle cache alone, 300 MiB of \
             that the jobs slice's own, last 1 s before.",
        ],
        "the ending says how much of the idle cache the jobs slice gave of its own, so the \
         rest reads as the groups'"
    );
}

#[test]
fn the_reviver_the_sorter_runs_writes_each_groups_own_file() {
    let own = service("watching");
    let jobs = own.0.join("jobs.slice");
    let agents = own.0.join("agents.slice");
    let app = own.0.join("app.slice");
    loose(&agents, 400 * MIB);
    loose(&app, 8 * WHOLE);
    let mut reviver = watching(&jobs, &["app.slice".to_owned()]);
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
        written(&agents),
        format!("{} swappiness=0", 400 * MIB),
        "the group beside the jobs slice is asked for the idle cache it holds above its \
         floors"
    );
    assert_eq!(
        written(&jobs),
        (WHOLE - 400 * MIB).to_string(),
        "and the jobs slice the plain way for what that left of the gibibyte"
    );
    assert!(
        !app.join("memory.reclaim").exists(),
        "the group the sorter is told never to ask was asked: {:?}",
        written(&app)
    );
}

/// A reviver on a kernel of 4 KiB pages asking of the jobs slice at
/// `jobs`, and of the groups beside it where there are any, with
/// what the kernel is told, which is of that slice and no other.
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
    (Reviver::telling(jobs, Some(4096), tell).wide(), heard)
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
    // one that counts 8 GiB as idle and holds 300 MiB above its floor.
    group(&service, 0, 1 << 40, 0);
    let jobs = service.join("jobs.slice");
    group(&jobs, 8 * WHOLE, 8 * WHOLE, 8 * WHOLE - 300 * MIB);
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
         asked for the idle cache it holds above its floors once it is there, not for the \
         gibibyte of what its own memory.stat counts"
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
             453 MiB, so jobs.slice gave back 300 MiB of idle cache above its floors and \
             the jobs slice 724 MiB more off cache and programs alike to bring it back.",
        ],
        "that the groups can't be listed is said once across the two asks that found it \
         so, in words that end it at no restart"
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
