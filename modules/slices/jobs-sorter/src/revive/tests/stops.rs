//! What takes a group under the user's service out of the asking for
//! idle cache: a floor inside it taken from across an ask of it, a
//! short answer, its holding fallen to its own floor, a write refused
//! or failed, a group gone and files that can't be read, with each
//! line the reviver says held word for word. What holds the asking
//! as a whole is in `over.rs` beside this.

use super::cache::{ASKED, MIB, REST, short};
use super::rows::asked_at;
use super::wide::{Answer, asking, cache, events, floors, group, loose, meets, plain, service};
use super::*;
use crate::tests::OwnDir;
use std::sync::{Arc, Mutex};

/// A kernel that answers each ask of `agents.slice` with what
/// `answer` makes, and meets every other.
pub(super) fn of_agents(
    mut answer: impl FnMut(&Path) -> io::Result<()> + Send + 'static,
) -> Answer {
    Box::new(move |group, _| {
        if group.ends_with("agents.slice") {
            answer(group)
        } else {
            Ok(())
        }
    })
}

/// What the kernel is told and what the reviver says at the first two
/// asks, a second apart, of a give-up 285 MiB short, where
/// `agents.slice` holds 300 MiB of idle cache and `background.slice`
/// 200 above no floor, and the kernel answers each ask as `answer`
/// says.
fn asked_twice(name: &str, answer: Answer) -> (Vec<(String, String)>, Vec<String>) {
    let own = service(name);
    loose(&own.0.join("agents.slice"), 300 * MIB);
    loose(&own.0.join("background.slice"), 200 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], answer);
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// What the kernel hears over those two asks where `agents.slice` is
/// asked at the first alone, which it gives so many mebibytes of
/// idle cache at, and `background.slice` at both.
fn agents_once(gave: u64) -> [(String, String); 5] {
    [
        cache("agents.slice", 300 * MIB),
        cache("background.slice", 200 * MIB),
        plain(ASKED - (200 + gave) * MIB),
        cache("background.slice", 200 * MIB),
        plain(REST - 200 * MIB),
    ]
}

/// What the kernel hears over them where `agents.slice` is asked at
/// both and gives nothing, and `background.slice` gives at both.
fn agents_twice() -> [(String, String); 6] {
    [
        cache("agents.slice", 300 * MIB),
        cache("background.slice", 200 * MIB),
        plain(ASKED - 200 * MIB),
        cache("agents.slice", 300 * MIB),
        cache("background.slice", 200 * MIB),
        plain(REST - 200 * MIB),
    ]
}

/// The lines of those two asks where `background.slice` alone gave,
/// each with what it says first of `agents.slice`, from the comma on,
/// where it says anything.
fn background_alone(first: &str, second: &str) -> [String; 2] {
    [
        format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks{first}, so \
             background.slice gave back 200 MiB of idle cache above its floors and the jobs \
             slice 370 MiB more off cache and programs alike to bring it back."
        ),
        format!(
            "kswapd gave up reclaiming and stayed so 1 s after background.slice was asked \
             for 200 MiB and the jobs slice for 370 MiB{second}, so background.slice gave \
             back 200 MiB of idle cache above its floors and the jobs slice 253 MiB more off \
             cache and programs alike to bring it back."
        ),
    ]
}

/// What an ask's line says of `agents.slice` where its write for
/// 300 MiB failed at that ask with `error`, from the comma on.
fn took_no_ask(error: &io::Error) -> String {
    format!(", and agents.slice took no ask for 300 MiB of idle cache ({error})")
}

/// The kernel's answer to an ask that fails with its error `kernel`.
pub(super) fn failing(kernel: i32) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(kernel))
}

#[test]
fn a_group_whose_holding_fell_toward_its_floor_after_the_weighing_is_asked_by_what_is_left() {
    // What agents.slice holds as the kernel answers the ask before
    // its own, over a soft floor of 700 MiB, and what it is asked.
    for (name, held, asked) in [("fell-to", 700, None), ("fell-toward", 800, Some(100))] {
        let own = service(name);
        // Weighed, it holds 300 MiB of idle cache, all above its floor.
        let agents = own.0.join("agents.slice");
        group(&agents, 300 * MIB, 1000 * MIB, 700 * MIB);
        loose(&own.0.join("background.slice"), 400 * MIB);
        let falls: Answer = Box::new(move |group, _| {
            if group.ends_with("background.slice") {
                floors(&agents, held * MIB, "0", &(700 * MIB).to_string());
            }
            Ok(())
        });
        let (mut reviver, heard) = asking(&own.0, &[], falls);
        assert!(
            reviver.step(&laptop(23_044, 1), Instant::now()),
            "asked at once"
        );
        let mut wanted = vec![cache("background.slice", 400 * MIB)];
        wanted.extend(asked.map(|asked| cache("agents.slice", asked * MIB)));
        wanted.push(plain(ASKED - (400 + asked.unwrap_or(0)) * MIB));
        assert_eq!(
            *heard.lock().unwrap(),
            wanted,
            "a group that held {held} MiB over a floor of 700 MiB as its own ask was made \
             was asked by the 300 MiB it held above that floor when it was weighed, an \
             ask before: an ask of it doesn't see its own floor"
        );
    }
}

#[test]
fn a_floor_taken_from_across_a_groups_ask_takes_that_group_alone_out_and_names_it() {
    // The kernel meets the ask of agents.slice from under a floor
    // inside it, and counts that.
    let taken = of_agents(|group| fs::write(group.join("memory.events"), events(1)));
    let (heard, said) = asked_twice("floor", taken);
    assert_eq!(
        heard,
        agents_once(300),
        "the group whose count of floors taken from rose across its ask is asked no more, \
         and the group whose count stood is asked at that ask and the next"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and a floor in \
             agents.slice was taken from as it gave, which leaves its idle cache alone for \
             60 s, so agents.slice gave back 300 MiB of idle cache and background.slice \
             200 MiB of idle cache above its floors and the jobs slice 70 MiB more off cache \
             and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             300 MiB, background.slice for 200 MiB and the jobs slice for 70 MiB, and a floor \
             in agents.slice was taken from 1 s ago and its idle cache is left alone for 60 s \
             from then, so background.slice gave back 200 MiB of idle cache above its floors \
             and the jobs slice 253 MiB more off cache and programs alike to bring it back.",
        ],
        "each line names the group left alone and why, and no other, and says «above its \
         floors» of the group whose count stood alone: the one thing read of the other is \
         that some of what it gave came from under a floor"
    );
    // The same of the group asked second, which the line names last.
    let taken: Answer = Box::new(|group, _| {
        let low = u64::from(group.ends_with("background.slice"));
        fs::write(group.join("memory.events"), events(low))
    });
    let (_, said) = asked_twice("floor-last", taken);
    assert_eq!(
        said[0],
        "kswapd gave up reclaiming, 285 MiB short of its high marks, and a floor in \
         background.slice was taken from as it gave, which leaves its idle cache alone for \
         60 s, so agents.slice gave back 300 MiB of idle cache above its floors and \
         background.slice 200 MiB of idle cache and the jobs slice 70 MiB more off cache \
         and programs alike to bring it back.",
        "a line said a floor in a group was taken from as it gave and, in the same \
         sentence, that the group gave idle cache above its floors"
    );
}

#[test]
fn a_count_of_floors_taken_from_that_cannot_be_read_after_an_ask_counts_as_risen() {
    // The group's memory.events counts no low as the kernel answers
    // its ask, so whether that took from under a floor in it can't be
    // said, and counts one again by the next ask of any group.
    let unread: Answer = Box::new(|group, _| {
        let events_of_agents = group.with_file_name("agents.slice/memory.events");
        if group.ends_with("agents.slice") {
            fs::write(events_of_agents, "high 0\nmax 0\n")
        } else {
            fs::write(events_of_agents, events(0))
        }
    });
    let (heard, said) = asked_twice("unread-after", unread);
    assert_eq!(
        heard,
        agents_once(300),
        "a group whose count of floors taken from can't be read after its ask is left \
         alone as one whose count rose: the one test of the floors inside it didn't pass"
    );
    assert_eq!(
        said,
        [
            "agents.slice doesn't say how often a floor in it is taken from (its memory.events \
             counts no low), so none of its idle cache is asked for while that is so, which \
             is said once.",
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and whether a floor \
             in agents.slice was taken from as it gave can't be read, which leaves its idle \
             cache alone for 60 s, so agents.slice gave back 300 MiB of idle cache and \
             background.slice 200 MiB of idle cache above its floors and the jobs slice \
             70 MiB more off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             300 MiB, background.slice for 200 MiB and the jobs slice for 70 MiB, and whether \
             a floor in agents.slice was taken from couldn't be read 1 s ago and its idle \
             cache is left alone for 60 s from then, so background.slice gave back 200 MiB of \
             idle cache above its floors and the jobs slice 253 MiB more off cache and \
             programs alike to bring it back.",
        ],
        "the group is said once as one that doesn't count its floors taken from, and each \
         ask's line says what is not known: not that a floor was taken from, nor that what \
         the group gave was above its floors"
    );
}

#[test]
fn a_short_answer_across_which_a_floor_was_taken_from_says_both_and_keeps_which_in_its_row() {
    // What the group's memory.events says as the kernel answers short,
    // what the ask's line adds of it, and what the next ask's says.
    for (name, events, adds, after) in [
        (
            "short-floor",
            events(1),
            ", a floor in it taken from",
            "a floor in agents.slice was taken from 1 s ago",
        ),
        (
            "short-unread",
            "high 0\nmax 0\n".to_owned(),
            ", whether from under a floor in it unread",
            "whether a floor in agents.slice was taken from couldn't be read 1 s ago",
        ),
    ] {
        let both = of_agents(move |group| {
            fs::write(group.join("memory.events"), &events)?;
            short()
        });
        let (heard, said) = asked_twice(name, both);
        assert_eq!(
            heard,
            agents_once(0),
            "the group that answered short is asked no more, and counted as giving nothing"
        );
        assert_eq!(
            said[said.len() - 2..],
            [
                format!(
                    "kswapd gave up reclaiming, 285 MiB short of its high marks, and \
                     agents.slice gave back less than 300 MiB of idle cache in 0.0 s{adds}, so \
                     background.slice gave back 200 MiB of idle cache above its floors and \
                     the jobs slice 370 MiB more off cache and programs alike to bring it back."
                ),
                format!(
                    "kswapd gave up reclaiming and stayed so 1 s after background.slice was \
                     asked for 200 MiB and the jobs slice for 370 MiB, and {after} and its idle \
                     cache is left alone for 60 s from then, so background.slice gave back \
                     200 MiB of idle cache above its floors and the jobs slice 253 MiB more off \
                     cache and programs alike to bring it back."
                ),
            ],
            "the short answer's line says what the group's count of floors taken from said \
             across it, and the row keeps that for the asks after: a short answer alone \
             would read «gave less 1 s ago»"
        );
    }
}

#[test]
fn a_groups_time_alone_counts_from_its_answer_which_its_line_says_the_seconds_of() {
    let own = service("took");
    loose(&own.0.join("agents.slice"), 300 * MIB);
    loose(&own.0.join("background.slice"), 200 * MIB);
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    // The machine's clock, which the kernel's answer to each ask for
    // cache moves on 7.54 s: agents.slice answers short, and
    // background.slice from under a floor in it.
    let clock = Arc::new(Mutex::new(began));
    let (moved, read) = (Arc::clone(&clock), Arc::clone(&clock));
    let slow: Answer = Box::new(move |group, words| {
        if !words.ends_with("swappiness=0") {
            return Ok(());
        }
        *moved.lock().unwrap() += Duration::from_millis(7_540);
        if group.ends_with("agents.slice") {
            short()
        } else {
            fs::write(group.join("memory.events"), events(1))
        }
    });
    let (mut reviver, heard) = asking(&own.0, &[], slow);
    reviver.slice.clock = Box::new(move || *read.lock().unwrap());
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(
        !reviver.step(&laptop(461_199, 0), at(11)),
        "cleared: no ask"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(66)),
        "a give-up 55 s after the last is asked of at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 200 * MIB),
            plain(ASKED - 200 * MIB),
            plain(ASKED),
        ],
        "a group was asked again 66 s after the look that asked it, which is 58 s after \
         the kernel answered: its minute alone counts from the answer, so a slow answer \
         takes nothing off the time it buys"
    );
    // Each row begins at the look and that group's own write's
    // 7.54 s. The write before it is not counted, so the second
    // group's begins 7.54 s before its answer came.
    assert_eq!(
        [&reviver.said[0], &reviver.said[2]],
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 7.5 s, and a floor in background.slice \
             was taken from as it gave, which leaves its idle cache alone for 60 s, and the \
             asks took 15.1 s, so background.slice gave back 200 MiB of idle cache and the \
             jobs slice 370 MiB more off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming again 55 s after it came back with background.slice \
             asked for 200 MiB and the jobs slice for 370 MiB in all, 285 MiB short of its \
             high marks, and agents.slice's idle cache gave less 58 s ago and is left alone \
             for 60 s from then, and a floor in background.slice was taken from 58 s ago and \
             its idle cache is left alone for 60 s from then, and under a mebibyte of each \
             other group's cache reads as surely idle above its floors, and under a mebibyte \
             of the jobs slice's cache reads as surely idle, so the jobs slice gave back \
             570 MiB off cache and programs alike to bring it back, 570 MiB being what a \
             shortfall of 285 MiB is sized to.",
        ],
        "the short answer's line says the seconds the kernel took over it and over both \
         asks between them, and each group's time alone is said from the look and the \
         time its own write took"
    );
}

#[test]
fn a_group_gone_as_the_kernel_answers_its_ask_kept_no_floor_and_is_left_no_row() {
    let (heard, said) = asked_twice("gone-after", of_agents(|group| fs::remove_dir_all(group)));
    assert_eq!(
        heard,
        agents_once(300),
        "the group that ended across its ask is asked once, there being none at the next"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so agents.slice gave \
             back 300 MiB and background.slice 200 MiB of idle cache above their floors and \
             the jobs slice 70 MiB more off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             300 MiB, background.slice for 200 MiB and the jobs slice for 70 MiB, so \
             background.slice gave back 200 MiB of idle cache above its floors and the jobs \
             slice 253 MiB more off cache and programs alike to bring it back.",
        ],
        "a group with no memory.current left keeps no floor, so its count that can't be \
         read is no floor taken from: nothing is said of it, once or in an ask's line"
    );
}

#[test]
fn a_short_answer_from_one_group_takes_that_group_alone_out() {
    let own = service("eagain");
    loose(&own.0.join("agents.slice"), 300 * MIB);
    loose(&own.0.join("background.slice"), 200 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], of_agents(|_| short()));
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&laptop(23_044, 1), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    assert!(
        reviver.step(&laptop(23_044, 1), at(5)),
        "a give-up 4 s after the last came back is asked of at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 200 * MIB),
            plain(ASKED - 200 * MIB),
            cache("background.slice", 200 * MIB),
            plain(ASKED - 200 * MIB),
        ],
        "what the short answer gave isn't known, so the next group is asked as if it gave \
         nothing; the same trouble come back finds the first left alone and asks the next"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 0.0 s, so background.slice gave back \
             200 MiB of idle cache above its floors and the jobs slice 370 MiB more off cache \
             and programs alike to bring it back.",
            "kswapd came back 1 s after giving up, 285 MiB short of its high marks: the groups \
             under the user's service were asked for idle cache and the jobs slice for the \
             rest once, for 570 MiB in all, 200 MiB of it of idle cache alone, besides \
             300 MiB asked of idle cache that gave less, last 1 s before.",
            "kswapd gave up reclaiming again 4 s after it came back with background.slice \
             asked for 200 MiB and the jobs slice for 370 MiB in all, 285 MiB short of its \
             high marks, and agents.slice's idle cache gave less 5 s ago and is left alone \
             for 60 s from then, so background.slice gave back 200 MiB of idle cache above \
             its floors and the jobs slice 370 MiB more off cache and programs alike to bring \
             it back, 570 MiB being what a shortfall of 285 MiB is sized to.",
        ],
        "the short ask is counted besides, and each line names the group that gave less"
    );
}

#[test]
fn a_group_that_refuses_the_write_is_said_once_and_asked_no_more() {
    // No leave to write, and words the kernel doesn't know.
    for (name, kernel) in [("denied", 13), ("unknown", 22)] {
        let (heard, said) = asked_twice(name, of_agents(move |_| failing(kernel)));
        assert_eq!(
            heard,
            agents_once(0),
            "the group that refuses is asked once, and the group beside it at that ask and \
             after"
        );
        let error = io::Error::from_raw_os_error(kernel);
        let out = ", and no ask is made of agents.slice until the sorter starts again";
        let [first, second] = background_alone(&took_no_ask(&error), out);
        assert_eq!(
            said,
            [
                format!(
                    "agents.slice took no ask for 300 MiB of idle cache ({error}), so it is \
                     asked for none until the sorter starts again."
                ),
                first,
                second,
            ],
            "the kernel's own word is in the one line, said once across the two asks, and \
             in the line of the ask it failed at; the line of the ask after says the \
             group is left out, and until when"
        );
    }
}

#[test]
fn a_group_gone_at_its_write_is_passed_over_without_a_word_and_looked_at_again() {
    // No memory.reclaim to write to, and the «no such device» of a
    // file whose cgroup was removed since it was opened.
    for (name, kernel) in [("gone", 2), ("removed", 19)] {
        let (heard, said) = asked_twice(name, of_agents(move |_| failing(kernel)));
        assert_eq!(
            heard,
            agents_twice(),
            "a group that answers error {kernel} at its write ended since it was weighed, \
             and one of its name may run again: it is asked at the next ask too, not put \
             out for as long as the sorter runs"
        );
        assert_eq!(
            said,
            background_alone("", ""),
            "nothing is said of a group that ended between being weighed and being asked, \
             as work does all the time"
        );
    }
}

#[test]
fn a_write_that_fails_another_way_is_said_once_and_the_group_asked_again() {
    // Too many files open, which may pass.
    let (heard, said) = asked_twice("passing", of_agents(|_| failing(24)));
    assert_eq!(
        heard,
        agents_twice(),
        "a failure that may pass is that ask's alone: the group is asked at the next"
    );
    let error = io::Error::from_raw_os_error(24);
    let once = format!(
        "agents.slice took no ask for 300 MiB of idle cache ({error}), which is said once: \
         it is asked again at the next ask."
    );
    let [first, second] = background_alone(&took_no_ask(&error), &took_no_ask(&error));
    assert_eq!(
        said,
        [once.clone(), first, second],
        "the kernel's own word is in one line across the two asks, which says the group is \
         asked on, and in the line of each ask it failed at"
    );
    // The same where the group beside it has under a mebibyte.
    let own = service("passing-alone");
    loose(&own.0.join("agents.slice"), 300 * MIB);
    loose(&own.0.join("background.slice"), MIB / 2);
    let (mut reviver, heard) = asking(&own.0, &[], of_agents(|_| failing(24)));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 300 * MIB), plain(ASKED)],
        "the group that holds 300 MiB is asked, and the whole ask goes the plain way"
    );
    assert_eq!(
        reviver.said,
        [
            once,
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks{}, and under a \
                 mebibyte of each other group's cache reads as surely idle above its floors, \
                 and under a mebibyte of the jobs slice's cache reads as surely idle, so the \
                 jobs slice gave back 570 MiB off cache and programs alike to bring it back.",
                took_no_ask(&error)
            ),
        ],
        "the line said each group had under a mebibyte of a group that held 300 MiB and \
         whose write failed at that ask: it says the failure, and little of the others"
    );
}

#[test]
fn a_group_whose_files_cannot_be_read_is_said_once_and_asked_for_none() {
    let own = service("unread");
    // A unit inside this one says a floor that is no count of bytes.
    let agents = own.0.join("agents.slice");
    loose(&agents, 300 * MIB);
    loose(&agents.join("inner.scope"), 100 * MIB);
    fs::write(agents.join("inner.scope/memory.low"), "soft\n").unwrap();
    // This one doesn't count how often a floor in it is taken from.
    let extra = own.0.join("extra.slice");
    loose(&extra, 300 * MIB);
    fs::write(extra.join("memory.events"), "high 0\nmax 0\n").unwrap();
    loose(&own.0.join("background.slice"), 200 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("background.slice", 200 * MIB),
            plain(ASKED - 200 * MIB),
            cache("background.slice", 200 * MIB),
            plain(REST - 200 * MIB),
        ],
        "neither group is asked, though each counts more idle cache than the one that is"
    );
    assert_eq!(
        reviver.said[..2],
        [
            "extra.slice doesn't say how often a floor in it is taken from (its memory.events \
             counts no low), so none of its idle cache is asked for while that is so, which \
             is said once.",
            "The idle cache agents.slice holds above its floors can't be read (inner.scope \
             inside it: its memory.low says \"soft\", no count of bytes), so none of it is \
             asked for while that is so, which is said once.",
        ],
        "each group is named in a line of its own, with why: the one found so by its own \
         files first, which are read of every group before any is walked inside"
    );
    assert_eq!(
        reviver.said[2],
        "kswapd gave up reclaiming, 285 MiB short of its high marks, and no ask is made of \
         agents.slice and extra.slice, whose idle cache above the floors or count of floors \
         taken from can't be read, so background.slice gave back 200 MiB of idle cache \
         above its floors and the jobs slice 370 MiB more off cache and programs alike to \
         bring it back.",
        "the ask's own line names both groups it left out, in the order of their names, \
         whichever was found so first and wherever in it"
    );
    assert_eq!(
        reviver.said.len(),
        4,
        "each is said once, not again at the second ask: {:?}",
        reviver.said
    );
}

/// A user's service where `background.slice` holds 400 MiB of idle
/// cache, `agents.slice` 300 and the jobs slice 100 by its own count,
/// all under its floor.
fn between(name: &str) -> OwnDir {
    let own = service(name);
    loose(&own.0.join("agents.slice"), 300 * MIB);
    loose(&own.0.join("background.slice"), 400 * MIB);
    group(&own.0.join("jobs.slice"), 100 * MIB, 100 * MIB, 100 * MIB);
    own
}

/// A kernel that answers the ask of `background.slice` with what
/// `answer` makes of the folder of `agents.slice`, and meets every
/// other.
fn spoiling(mut answer: impl FnMut(&Path) -> io::Result<()> + Send + 'static) -> Answer {
    Box::new(move |group, _| {
        if group.ends_with("background.slice") {
            answer(&group.with_file_name("agents.slice"))
        } else {
            Ok(())
        }
    })
}

/// What the kernel is told and what the reviver says over two asks,
/// a second apart, of a give-up 285 MiB short under such a `service`,
/// where the kernel answers the ask of `background.slice`, made
/// first, with what `answer` makes of the folder of `agents.slice`,
/// weighed by then and not yet asked.
fn spoiled_between(
    service: &Path,
    answer: impl FnMut(&Path) -> io::Result<()> + Send + 'static,
) -> (Vec<(String, String)>, Vec<String>) {
    let (mut reviver, heard) = asking(service, &[], spoiling(answer));
    let began = Instant::now();
    assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
    let heard = heard.lock().unwrap().clone();
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    (heard, reviver.said)
}

#[test]
fn a_group_that_cannot_be_read_by_its_own_write_is_asked_for_none_and_said_once() {
    let unread = "The idle cache agents.slice holds above its floors can't be read (its \
                  memory.low says \"soft\", no count of bytes), so none of it is asked for \
                  while that is so, which is said once.";
    let mute = "agents.slice doesn't say how often a floor in it is taken from (its \
                memory.events counts no low), so none of its idle cache is asked for while \
                that is so, which is said once.";
    // A file of agents.slice's, what it says by the group's own
    // write, or none where it is gone by then, and the line said
    // once of that, where one is.
    for (file, says, once) in [
        ("memory.low", Some("soft\n"), Some(unread)),
        ("memory.events", Some("high 0\nmax 0\n"), Some(mute)),
        ("memory.current", None, None),
    ] {
        let own = between("spoiled");
        let (heard, said) = spoiled_between(&own.0, move |agents| match says {
            Some(says) => fs::write(agents.join(file), says),
            None => fs::remove_file(agents.join(file)),
        });
        assert_eq!(
            heard,
            [
                cache("background.slice", 400 * MIB),
                cache("jobs.slice", 100 * MIB),
                plain(ASKED - 500 * MIB),
            ],
            "a group weighed at 300 MiB whose {file} can't be read by the time of its own \
             write was asked all the same, for a figure nothing read then stands behind: \
             it is asked for none, and the ask goes on to the jobs slice's own cache"
        );
        let of_agents = said.iter().map(String::as_str);
        let of_agents = of_agents.filter(|line| line.contains("agents.slice"));
        let (in_asks, once_said): (Vec<_>, Vec<_>) =
            of_agents.partition(|line| line.starts_with("kswapd"));
        assert_eq!(
            (once_said, in_asks.len()),
            (once.into_iter().collect(), 2 * once.iter().len()),
            "a group whose {file} can't be read by its own write is said once across two \
             asks, as one found so at the walk is, and named in the line of each of the \
             two as left out; one gone by then is said in neither"
        );
    }
}

#[test]
fn that_no_group_may_be_asked_is_said_only_where_what_keeps_each_group_from_the_asking_lasts() {
    // What keeps each of the two groups from the asking, and how
    // often the line is said: before the first ask's own line, and
    // over two asks.
    let rows = [
        ("each write fails in a way that may pass", [0, 0]),
        ("the one there is is gone at its write", [0, 0]),
        ("one is gone at its write, one unread by its own", [0, 0]),
        (
            "one refuses for good, one is unread by its own write",
            [0, 0],
        ),
        ("one refuses for good; one counts none by its write", [0, 1]),
        ("each counts no floors taken from", [1, 1]),
        (
            "one refuses for good; one is unread, then counts none",
            [0, 1],
        ),
        ("each counts none, and the jobs slice is a group", [0, 0]),
    ];
    for (row, (kept_by, said_so)) in rows.into_iter().enumerate() {
        let own = between("all-out");
        let [agents, background, jobs] =
            ["agents.slice", "background.slice", "jobs.slice"].map(|name| own.0.join(name));
        // The jobs slice is no group but in the last row, where it
        // holds nothing above its floors and may be asked once it
        // does.
        if row < 7 {
            fs::remove_file(jobs.join("memory.current")).unwrap();
        }
        let mute = |group: &Path| fs::write(group.join("memory.events"), "high 0\nmax 0\n");
        // The group asked first fails its write with the kernel's
        // error, its answer having spoiled a file of the other's.
        let spoils = |file: &'static str, says: &'static str, kernel| {
            spoiling(move |agents| {
                fs::write(agents.join(file), says)?;
                failing(kernel)
            })
        };
        let answer: Answer = match row {
            0 => Box::new(|group, _| {
                if group.ends_with("jobs.slice") {
                    Ok(())
                } else {
                    failing(24)
                }
            }),
            1 => {
                fs::remove_dir_all(&agents).unwrap();
                spoiling(|_| failing(2))
            }
            2 => spoils("memory.low", "soft\n", 2),
            3 => spoils("memory.low", "soft\n", 13),
            4 => spoils("memory.events", "high 0\nmax 0\n", 13),
            // The group that can't be read at the first ask reads
            // by the second, and counts no floors taken from.
            6 => {
                fs::write(background.join("memory.low"), "soft\n").unwrap();
                of_agents(move |_| {
                    floors(&background, 400 * MIB, "0", "0");
                    mute(&background)?;
                    failing(13)
                })
            }
            _ => {
                mute(&agents).unwrap();
                mute(&background).unwrap();
                meets()
            }
        };
        let (mut reviver, _) = asking(&own.0, &[], answer);
        asked_at(&mut reviver, Instant::now(), &[0, 1]);
        let said = reviver.said;
        let none = |line: &&String| line.starts_with("No group under the user's service may be");
        let at_the_first = said.iter().take_while(|line| !line.starts_with("kswapd"));
        assert_eq!(
            [
                at_the_first.filter(none).count(),
                said.iter().filter(none).count(),
            ],
            said_so,
            "that no group may be asked is said once and for as long as the sorter runs, \
             so only where what keeps each group there is from the asking lasts as long: \
             it is never asked, refused a write for good, or counts no floors taken from. \
             A group gone at its write, one that can't be read and one whose write \
             failed in a way that may pass are asked again, so the line is not said of \
             them, nor where a group beside them may still be asked. Here \
             {kept_by}: {said:?}"
        );
    }
}
