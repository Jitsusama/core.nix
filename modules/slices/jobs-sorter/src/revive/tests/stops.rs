//! What takes a group under the user's service out of the asking for
//! idle cache, and what holds the asking as a whole: the floors of
//! the user's service and the groups over it, a floor inside a group
//! taken from across an ask of it, a short answer, a refused write
//! and files that can't be read, with each line the reviver says
//! held word for word.

use super::cache::{ASKED, MIB, REST, denied, short};
use super::held::short_by;
use super::wide::{
    Answer, Heard, asking, cache, events, floors, group, loose, meets, plain, service,
};
use super::*;
use crate::tests::{OwnDir, own_dir};
use std::sync::{Arc, Mutex};

/// What the group at `folder` says it holds, in bytes.
fn held(folder: &Path) -> u64 {
    let held = fs::read_to_string(folder.join("memory.current")).unwrap();
    held.trim().parse().unwrap()
}

/// A kernel that meets every ask and takes what a group gives of idle
/// cache off what each of the groups `over` it holds, as the kernel's
/// own counts do.
fn gives(over: Vec<PathBuf>) -> Answer {
    Box::new(move |_, words| {
        if let Some(bytes) = words.strip_suffix(" swappiness=0") {
            let bytes: u64 = bytes.parse().unwrap();
            for group in &over {
                let left = held(group) - bytes;
                fs::write(group.join("memory.current"), format!("{left}\n")).unwrap();
            }
        }
        Ok(())
    })
}

/// A kernel that answers each ask of `agents.slice` with what
/// `answer` makes, and meets every other.
fn of_agents(mut answer: impl FnMut(&Path) -> io::Result<()> + Send + 'static) -> Answer {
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

/// The lines of those two asks where `background.slice` alone gave.
const BACKGROUND_ALONE: [&str; 2] = [
    "kswapd gave up reclaiming, 285 MiB short of its high marks, so background.slice gave \
     back 200 MiB of idle cache above its floors and the jobs slice 370 MiB more off cache \
     and programs alike to bring it back.",
    "kswapd gave up reclaiming and stayed so 1 s after background.slice was asked for \
     200 MiB and the jobs slice for 370 MiB, so background.slice gave back 200 MiB of idle \
     cache above its floors and the jobs slice 253 MiB more off cache and programs alike to \
     bring it back.",
];

/// The kernel's answer to an ask that fails with its error `kernel`.
fn failing(kernel: i32) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(kernel))
}

/// What the kernel is told and what the reviver says at a give-up
/// 285 MiB short, where the user's service holds 300 MiB above its own
/// floor, `agents.slice` 400 MiB of idle cache and `background.slice`
/// 250, and the kernel answers each ask of `agents.slice`, at the
/// folder given, with what `answer` makes.
fn with_300_above(
    name: &str,
    answer: fn(&Path) -> io::Result<()>,
) -> (Vec<(String, String)>, Vec<String>) {
    let own = service(name);
    floors(&own.0, WHOLE, "0", &(WHOLE - 300 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 400 * MIB);
    loose(&own.0.join("background.slice"), 250 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], of_agents(answer));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// What the kernel is told and what the reviver says at a give-up
/// 90 MiB short under the user's service at `service`, where
/// `agents.slice` holds `idle` bytes of idle cache above no floor and
/// the jobs slice counts 100 MiB as idle, all of it under its own
/// floor, so no ask by what it holds above its floors is of it.
fn with_nothing_above(service: &Path, idle: u64) -> (Vec<(String, String)>, Vec<String>) {
    let (reviver, heard, _) = nothing_above(service, idle);
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// The reviver of that give-up after its first ask, with what the
/// kernel is told and when the give-up began.
fn nothing_above(service: &Path, idle: u64) -> (Reviver, Heard, Instant) {
    loose(&service.join("agents.slice"), idle);
    let jobs = service.join("jobs.slice");
    group(&jobs, 100 * MIB, 100 * MIB, 100 * MIB);
    let (mut reviver, heard) = asking(service, &[], meets());
    let began = Instant::now();
    assert!(reviver.step(&short_by(90), began), "asked at once");
    (reviver, heard, began)
}

/// A folder of the test's own with a group in it, `user-7.slice`,
/// that holds a tebibyte above no floor, and the user's service in
/// that, which holds as much above none: the folder, the group and
/// the service.
fn under_a_slice(name: &str) -> (OwnDir, PathBuf, PathBuf) {
    let own = own_dir(&format!("revive-stops-{name}"));
    let over = own.0.join("user-7.slice");
    let service = over.join("user@7.service");
    group(&service, 0, 1 << 40, 0);
    group(&over, 0, 1 << 40, 0);
    (own, over, service)
}

#[test]
fn what_the_users_service_holds_above_its_own_floors_holds_the_sum_of_the_asks() {
    let own = service("service");
    // The user's service holds 250 MiB above its own soft floor.
    floors(&own.0, WHOLE, "0", &(WHOLE - 250 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 200 * MIB);
    loose(&own.0.join("background.slice"), 150 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], gives(vec![own.0.clone()]));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 200 * MIB),
            cache("background.slice", 50 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the second group is asked for the 50 MiB the first left the user's service above \
         its own floor, not the 150 MiB it has: an ask made inside the service doesn't see \
         the service's floor, so the asks are held to it between them"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the asking was \
             held to what the user's service holds above its own floors, so agents.slice \
             gave back 200 MiB and background.slice 50 MiB of idle cache above their floors \
             and the jobs slice 320 MiB more off cache and programs alike to bring it back."
        ],
        "the line says what held the asking"
    );
}

#[test]
fn a_users_service_that_holds_nothing_above_its_own_floors_has_no_group_asked() {
    let own = service("under-its-own");
    // The user's service holds a gibibyte under a soft floor of two.
    floors(&own.0, WHOLE, "0", &(2 * WHOLE).to_string());
    let (heard, said) = with_nothing_above(&own.0, 8 * WHOLE);
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "no group is asked for idle cache above its floors, though one holds 8 GiB of it \
         above its own: all of it is under the floor of the user's service, which an ask \
         made inside the service doesn't see. The jobs slice is asked for the 100 MiB its \
         own memory.stat counts as idle first, as it was before any group was asked, and \
         only for the rest the plain way, which is made inside the service too"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and the asking was \
             held to what the user's service holds above its own floors, which leaves idle \
             cache to be asked of the jobs slice by its own count, so the jobs slice gave \
             back 100 MiB of idle cache and 80 MiB more off cache and programs alike to \
             bring it back."
        ],
        "the line says what held the asking to nothing, and whose cache was asked for instead"
    );
}

#[test]
fn a_group_over_the_users_service_that_holds_nothing_above_its_floors_has_no_group_asked() {
    // The user's service holds a tebibyte above no floor, and the
    // group over it a gibibyte under a hard floor of two.
    let (_own, over, service) = under_a_slice("over-nothing");
    floors(&over, WHOLE, &(2 * WHOLE).to_string(), "0");
    let (heard, said) = with_nothing_above(&service, 8 * WHOLE);
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "no group is asked for idle cache above its floors where a group over the user's \
         service holds nothing above its own, and the jobs slice is asked for its own idle \
         cache first, then for the rest the plain way"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and the asking was \
             held to what user-7.slice, over the user's service, holds above its own floors, \
             which leaves idle cache to be asked of the jobs slice by its own count, so the \
             jobs slice gave back 100 MiB of idle cache and 80 MiB more off cache and \
             programs alike to bring it back."
        ],
        "the line names the group whose floors held the asking to nothing"
    );
}

#[test]
fn floors_over_groups_with_under_a_mebibyte_each_held_no_asking_and_say_nothing() {
    let own = service("under-its-own-little");
    floors(&own.0, WHOLE, "0", &(2 * WHOLE).to_string());
    let (heard, said) = with_nothing_above(&own.0, MIB / 2);
    assert_eq!(
        heard,
        [plain(180 * MIB)],
        "where no group has a mebibyte above its own floors the floors over the groups held \
         nothing, so the jobs slice's own cache is not asked for in the groups' place, as \
         it is not where the user's service holds plenty"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and under a mebibyte \
             of each group's cache reads as surely idle above its floors, so the jobs slice \
             gave back 180 MiB off cache and programs alike to bring it back."
        ],
        "the line says why no group was asked, and nothing of floors that held no ask"
    );
}

#[test]
fn a_group_over_the_users_service_that_holds_less_above_its_floors_holds_the_asks_to_that() {
    // The user's service holds a tebibyte above no floor, and the
    // group over it 100 MiB above a hard one.
    let (_own, over, service) = under_a_slice("over");
    floors(&over, WHOLE, &(WHOLE - 100 * MIB).to_string(), "0");
    loose(&service.join("jobs.slice"), 0);
    loose(&service.join("agents.slice"), 200 * MIB);
    loose(&service.join("background.slice"), 150 * MIB);
    let (mut reviver, heard) = asking(&service, &[], gives(vec![service.clone(), over]));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 100 * MIB), plain(ASKED - 100 * MIB)],
        "the first group is asked for the 100 MiB the group over the user's service holds \
         above its floor, and the second for none, that being spent"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the asking was \
             held to what user-7.slice, over the user's service, holds above its own floors, \
             so agents.slice gave back 100 MiB of idle cache above its floors and the jobs \
             slice 470 MiB more off cache and programs alike to bring it back."
        ],
        "the line names the group whose floors held the asking"
    );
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
fn a_group_out_of_the_asking_takes_nothing_off_what_the_next_may_be_asked() {
    let (heard, said) = with_300_above("spared", |_| short());
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 250 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the group with the most is asked for all the user's service holds above its floor \
         and gives less; the next is asked for all it has, by what the service holds as \
         that ask is made, not by what the first left of a share"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 0.0 s, and the asking was held to what \
             the user's service holds above its own floors, so background.slice gave back \
             250 MiB of idle cache above its floors and the jobs slice 320 MiB more off cache \
             and programs alike to bring it back."
        ],
        "the line says which group gave less, and what held the asking"
    );
}

#[test]
fn what_a_short_answer_took_of_its_ask_comes_off_what_the_next_group_may_be_asked() {
    // The kernel takes 250 MiB of the 300 asked of agents.slice,
    // which the user's service holds that much less for, and
    // answers that it gave less, not saying how much.
    let (heard, said) = with_300_above("short-in-part", |agents| {
        let service = agents.parent().unwrap();
        let left = held(service) - 250 * MIB;
        fs::write(service.join("memory.current"), format!("{left}\n")).unwrap();
        short()
    });
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 50 * MIB),
            plain(ASKED - 50 * MIB),
        ],
        "the next group is asked for the 50 MiB the user's service holds above its floor \
         once the short answer has taken its part, as read anew before that write: not \
         for the 250 MiB it has, which what was read before the first write, less what \
         was counted as given, would still allow"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 0.0 s, and the asking was held to what \
             the user's service holds above its own floors, so background.slice gave back \
             50 MiB of idle cache above its floors and the jobs slice 520 MiB more off cache \
             and programs alike to bring it back."
        ],
        "the line says which group gave less, and what held the asking"
    );
}

#[test]
fn a_hold_on_an_ask_the_kernel_took_none_of_is_not_said_of_the_asks_after_it() {
    let (heard, said) = with_300_above("held-refused", |_| denied());
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 250 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the group with the most is asked for what the user's service holds above its \
         floor and refuses; the next is asked for all it has, which is under that"
    );
    let error = io::Error::from_raw_os_error(13);
    assert_eq!(
        said,
        [
            format!(
                "agents.slice took no ask for 300 MiB of idle cache ({error}), so it is \
                 asked for none until the sorter starts again."
            )
            .as_str(),
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so background.slice \
             gave back 250 MiB of idle cache above its floors and the jobs slice 320 MiB more \
             off cache and programs alike to bring it back.",
        ],
        "the ask's line says nothing held the asking: the one ask that was held was taken \
         by no group, and the one that was made was whole"
    );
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
             60 s, so agents.slice gave back 300 MiB and background.slice 200 MiB of idle \
             cache above their floors and the jobs slice 70 MiB more off cache and programs \
             alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             300 MiB, background.slice for 200 MiB and the jobs slice for 70 MiB, and a floor \
             in agents.slice was taken from 1 s ago and its idle cache is left alone for 60 s \
             from then, so background.slice gave back 200 MiB of idle cache above its floors \
             and the jobs slice 253 MiB more off cache and programs alike to bring it back.",
        ],
        "each line names the group left alone and why, and no other"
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
             cache alone for 60 s, so agents.slice gave back 300 MiB and background.slice \
             200 MiB of idle cache above their floors and the jobs slice 70 MiB more off \
             cache and programs alike to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after agents.slice was asked for \
             300 MiB, background.slice for 200 MiB and the jobs slice for 70 MiB, and whether \
             a floor in agents.slice was taken from couldn't be read 1 s ago and its idle \
             cache is left alone for 60 s from then, so background.slice gave back 200 MiB of \
             idle cache above its floors and the jobs slice 253 MiB more off cache and \
             programs alike to bring it back.",
        ],
        "the group is said once as one that doesn't count its floors taken from, and each \
         ask's line says what is not known, not that a floor was taken from"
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
             was taken from as it gave, which leaves its idle cache alone for 60 s, so \
             background.slice gave back 200 MiB of idle cache above its floors and the jobs \
             slice 370 MiB more off cache and programs alike to bring it back.",
            "kswapd gave up reclaiming again 55 s after it came back with background.slice \
             asked for 200 MiB and the jobs slice for 370 MiB in all, 285 MiB short of its \
             high marks, and agents.slice's idle cache gave less 58 s ago and is left alone \
             for 60 s from then, and a floor in background.slice was taken from 58 s ago and \
             its idle cache is left alone for 60 s from then, and under a mebibyte of each \
             other group's cache reads as surely idle above its floors, so the jobs slice \
             gave back 570 MiB off cache and programs alike to bring it back, 570 MiB being \
             what a shortfall of 285 MiB is sized to.",
        ],
        "the short answer's line says the seconds the kernel took over it, and each \
         group's time alone is said from the look and the time its own write took"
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
        assert_eq!(
            said,
            [
                format!(
                    "agents.slice took no ask for 300 MiB of idle cache ({error}), so it is \
                     asked for none until the sorter starts again."
                )
                .as_str(),
                BACKGROUND_ALONE[0],
                BACKGROUND_ALONE[1],
            ],
            "the kernel's own word is in the one line, said once across the two asks"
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
            said, BACKGROUND_ALONE,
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
    assert_eq!(
        said,
        [
            format!(
                "agents.slice took no ask for 300 MiB of idle cache ({error}), which is said \
                 once: it is asked again at the next ask."
            )
            .as_str(),
            BACKGROUND_ALONE[0],
            BACKGROUND_ALONE[1],
        ],
        "the kernel's own word is in one line across the two asks, which says the group is \
         asked on"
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
            "The idle cache agents.slice holds above its floors can't be read (inner.scope \
             inside it: its memory.low says \"soft\", no count of bytes), so none of it is \
             asked for while that is so, which is said once.",
            "extra.slice doesn't say how often a floor in it is taken from (its memory.events \
             counts no low), so none of its idle cache is asked for while that is so, which \
             is said once.",
        ],
        "each group is named in a line of its own, with why"
    );
    assert_eq!(
        reviver.said.len(),
        4,
        "each is said once, not again at the second ask: {:?}",
        reviver.said
    );
}

#[test]
fn floors_over_the_groups_that_cannot_be_read_hold_the_group_asks_to_nothing_said_once() {
    // A file under the group over the user's service, and what it
    // says in place of a count of bytes, or none where it is gone;
    // then whose floors can't be read for that, and why.
    for (name, file, says, whose, why) in [
        (
            "unread-service",
            "user@7.service/memory.low",
            Some("soft"),
            "the user's service",
            "its memory.low says \"soft\", no count of bytes",
        ),
        (
            "unread-over",
            "memory.min",
            Some("hard"),
            "user-7.slice, over the user's service,",
            "its memory.min says \"hard\", no count of bytes",
        ),
        (
            "uncounted-service",
            "user@7.service/memory.current",
            None,
            "the user's service",
            "it counts no memory of its own",
        ),
    ] {
        let (_own, over, service) = under_a_slice(name);
        match says {
            Some(says) => fs::write(over.join(file), format!("{says}\n")).unwrap(),
            None => fs::remove_file(over.join(file)).unwrap(),
        }
        let (mut reviver, heard, began) = nothing_above(&service, 8 * WHOLE);
        assert!(
            reviver.step(&short_by(90), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        let own = [cache("jobs.slice", 100 * MIB), plain(80 * MIB)];
        assert_eq!(
            *heard.lock().unwrap(),
            [own.clone(), own].concat(),
            "a group was asked for idle cache under floors over it that can't be read \
             ({file}): what the asks may take without reaching under those floors isn't \
             known, so no group is asked, as none is whose own floors can't be read, and \
             the jobs slice is asked for its own idle cache first"
        );
        assert_eq!(
            reviver.said[..2],
            [
                format!(
                    "What {whose} holds above its own floors can't be read ({why}), so no \
                     group under it is asked for idle cache while that is so, which is \
                     said once."
                ),
                format!(
                    "kswapd gave up reclaiming, 90 MiB short of its high marks, and what \
                     {whose} holds above its own floors can't be read, which leaves idle \
                     cache to be asked of the jobs slice by its own count, so the jobs slice \
                     gave back 100 MiB of idle cache and 80 MiB more off cache and programs \
                     alike to bring it back."
                ),
            ],
            "whose floors can't be read is said in a line of its own, and in the ask's"
        );
        assert_eq!(
            reviver.said.len(),
            3,
            "that is said once, not again at the second ask: {:?}",
            reviver.said
        );
    }
}
