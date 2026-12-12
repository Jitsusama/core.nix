//! What a group under the user's service is asked for of its idle
//! cache: no more than it holds above its own floors and those of the
//! groups inside it, the group with the most first, and none of a
//! group the sorter is told never to ask, with each line the reviver
//! says held word for word.

use super::cache::{ASKED, MIB};
use super::held::short_by;
use super::over::{under_a_slice, with_nothing_above};
use super::wide::{asking, cache, floors, group, loose, made, meets, plain, service};
use super::*;
use crate::revive::floors::{Unread, failed};

/// How many groups deep under a group asked the walk goes, which the
/// chains of the last case are built to.
const DEEPEST: usize = 8;

/// The line of a give-up 90 MiB short that finds no group with a
/// mebibyte to ask for, nor the jobs slice by its own count.
const LITTLE: &str = "kswapd gave up reclaiming, 90 MiB short of its high marks, and under a \
                      mebibyte of each group's cache reads as surely idle above its floors, \
                      and under a mebibyte of the jobs slice's cache reads as surely idle, so \
                      the jobs slice gave back 180 MiB off cache and programs alike to bring \
                      it back.";

#[test]
fn a_group_that_holds_nothing_above_its_own_floors_is_asked_for_none() {
    let all = (8 * WHOLE).to_string();
    for (name, held, min, low) in [
        ("a soft floor of all it holds", 8 * WHOLE, "0", all.as_str()),
        ("a hard floor of all it holds", 8 * WHOLE, all.as_str(), "0"),
        ("a soft floor of max", 8 * WHOLE, "0", "max"),
        ("a hard floor of max", 8 * WHOLE, "max", "0"),
        ("less held than its floor", WHOLE, "0", all.as_str()),
    ] {
        let own = service("under");
        let agents = own.0.join("agents.slice");
        // Its own memory.stat counts 8 GiB as idle all the same.
        loose(&agents, 8 * WHOLE);
        floors(&agents, held, min, low);
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        assert!(reviver.step(&short_by(90), Instant::now()), "asked at once");
        assert_eq!(
            *heard.lock().unwrap(),
            [plain(180 * MIB)],
            "a group with {name} is asked for none of its idle cache, which an ask of it \
             would take from under that floor, and the jobs slice, which counts none as \
             idle, is asked the plain way alone"
        );
        assert_eq!(
            reviver.said,
            [LITTLE],
            "the line says no group had a mebibyte above its floors, of a group with \
             {name}, nor the jobs slice by its own count"
        );
    }
}

#[test]
fn idle_cache_that_is_all_under_a_floor_inside_a_group_gives_no_ask_of_it() {
    let own = service("inside");
    let agents = own.0.join("agents.slice");
    // The group keeps no floor of its own and holds 2 GiB. All the
    // 400 MiB it counts as idle is one unit's, under that unit's
    // soft floor.
    group(&agents, 400 * MIB, 2 * WHOLE, 0);
    group(&agents.join("kept.scope"), 400 * MIB, 400 * MIB, 400 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(reviver.step(&short_by(90), Instant::now()), "asked at once");
    assert_eq!(
        *heard.lock().unwrap(),
        [plain(180 * MIB)],
        "the group is asked for none of the 400 MiB it counts as idle: a floor inside it \
         keeps it all, and an ask of the group would take it once nothing else was left"
    );
    assert_eq!(
        reviver.said,
        [LITTLE],
        "the line says no group had a mebibyte above its floors"
    );
}

#[test]
fn a_group_is_asked_for_no_more_than_it_holds_above_its_floors_and_one_under_them_for_none() {
    let own = service("above");
    // 300 MiB idle, and 200 MiB held above the floor.
    group(
        &own.0.join("agents.slice"),
        300 * MIB,
        1000 * MIB,
        800 * MIB,
    );
    // 500 MiB idle, all of it under a hard floor.
    let background = own.0.join("background.slice");
    loose(&background, 500 * MIB);
    floors(&background, 500 * MIB, &(600 * MIB).to_string(), "0");
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 200 * MIB), plain(ASKED - 200 * MIB)],
        "the group above its floor is asked for the 200 MiB it holds above it, not the \
         300 MiB its memory.stat counts as idle, and the group under its floor for none"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so agents.slice gave \
             back 200 MiB of idle cache above its floors and the jobs slice 370 MiB more off \
             cache and programs alike to bring it back."
        ],
        "the line names the one group that gave"
    );
}

#[test]
fn a_hard_and_a_soft_floor_together_keep_the_greater_of_a_group_and_of_the_users_service() {
    // Each holds 1000 MiB over the two floors, so 500 MiB above the
    // greater, whichever that is: a sum would leave 200, and either
    // floor taken alone 700 in one of the two.
    for (name, min, low) in [("soft-over-hard", 300, 500), ("hard-over-soft", 500, 300)] {
        let (min, low) = ((min * MIB).to_string(), (low * MIB).to_string());
        for (whose, of_service) in [("a group", false), ("the user's service", true)] {
            let own = service(name);
            let agents = own.0.join("agents.slice");
            loose(&agents, 600 * MIB);
            let floored = if of_service { &own.0 } else { &agents };
            floors(floored, 1000 * MIB, &min, &low);
            let (mut reviver, heard) = asking(&own.0, &[], meets());
            assert!(
                reviver.step(&laptop(23_044, 1), Instant::now()),
                "asked at once"
            );
            assert_eq!(
                *heard.lock().unwrap(),
                [cache("agents.slice", 500 * MIB), plain(ASKED - 500 * MIB)],
                "where {whose} holds 1000 MiB over a hard floor of {min} bytes and a soft \
                 one of {low}, the group that counts 600 MiB as idle is asked for the \
                 500 MiB held above the greater of the two: the floors are not summed, \
                 and neither stands in for the other"
            );
        }
    }
}

#[test]
fn cache_a_floor_inside_a_group_keeps_is_left_out_of_what_the_group_is_asked_for() {
    let own = service("nested");
    let agents = own.0.join("agents.slice");
    // Its own count takes in every group's inside it: 400, 150 and
    // 300 MiB, and 150 MiB that units since ended left.
    group(&agents, 1000 * MIB, 4 * WHOLE, 0);
    // A unit whose floor keeps all its cache.
    group(&agents.join("kept.scope"), 400 * MIB, 400 * MIB, 400 * MIB);
    // A unit with no floor.
    loose(&agents.join("loose.scope"), 150 * MIB);
    // A slice with no floor, 250 MiB of whose 300 a unit inside it
    // keeps under a hard floor, which the slice backs none of.
    let work = agents.join("work.slice");
    loose(&work, 300 * MIB);
    let deep = work.join("deep.scope");
    loose(&deep, 250 * MIB);
    floors(&deep, 250 * MIB, &(250 * MIB).to_string(), "0");
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 350 * MIB), plain(ASKED - 350 * MIB)],
        "of the 1000 MiB the group counts as idle, the 400 MiB a unit's floor keeps and \
         the 250 MiB a floor two groups down keeps are asked for none of. Each floor \
         inside counts at its face value on purpose, that one too, though the slice over \
         it backs none of it and the kernel may keep less of it than it says: the figure \
         may ask too little there, and never for what a floor keeps"
    );
}

#[test]
fn cache_ended_work_left_in_a_groups_count_is_asked_for() {
    let own = service("ended");
    let background = own.0.join("background.slice");
    // 500 MiB idle by its own count, 200 MiB of it in the two units
    // that still run and 300 MiB left by units since ended.
    loose(&background, 500 * MIB);
    loose(&background.join("live.service"), 100 * MIB);
    group(
        &background.join("kept.service"),
        100 * MIB,
        100 * MIB,
        100 * MIB,
    );
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("background.slice", 400 * MIB),
            plain(ASKED - 400 * MIB)
        ],
        "the group is asked for its own count less the 100 MiB a floor inside it keeps, \
         so for the 300 MiB ended units left under no floor too, not for the 100 MiB its \
         live units could give between them"
    );
}

#[test]
fn the_group_with_the_most_above_its_floors_is_asked_first() {
    let own = service("order");
    loose(&own.0.join("agents.slice"), 100 * MIB);
    loose(&own.0.join("background.slice"), 300 * MIB);
    loose(&own.0.join("jobs.slice"), 200 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("background.slice", 300 * MIB),
            cache("jobs.slice", 200 * MIB),
            cache("agents.slice", ASKED - 500 * MIB),
        ],
        "the groups are asked in order of what each holds above its floors, the most \
         first, each for what is still wanted or all it has, the jobs slice in its turn \
         among them, and nothing the plain way once the ask is met"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so background.slice \
             gave back 300 MiB, the jobs slice 200 MiB and agents.slice 70 MiB of idle cache \
             above their floors to bring it back."
        ],
        "the line names each group and what was asked of it, in the order asked, and the \
         jobs slice by the one name every line has for it"
    );
}

#[test]
fn the_order_is_by_what_each_holds_above_its_own_floors_not_by_what_it_counts_as_idle() {
    let own = service("order-above");
    // 500 MiB idle, 100 MiB of it held above the floor.
    group(
        &own.0.join("agents.slice"),
        500 * MIB,
        1000 * MIB,
        900 * MIB,
    );
    loose(&own.0.join("background.slice"), 300 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("background.slice", 300 * MIB),
            cache("agents.slice", 100 * MIB),
            plain(ASKED - 400 * MIB),
        ],
        "the group that counts the most as idle was asked first, though it holds the less \
         above its own floor: a group's figure is what it may give, which its own floors \
         cap as it is weighed, and the groups are asked in the order of their figures"
    );
}

/// What the kernel is told and what the reviver says at a give-up
/// 285 MiB short, where `app.slice` holds 8 GiB of idle cache,
/// `session.slice` 2 GiB and `agents.slice` 100 MiB, each above no
/// floor, of a reviver that `make` tells never to ask the first two.
fn never_asking(
    name: &str,
    make: fn(Reviver, &[String]) -> Reviver,
) -> (Vec<(String, String)>, Vec<String>) {
    let own = service(name);
    loose(&own.0.join("app.slice"), 8 * WHOLE);
    loose(&own.0.join("session.slice"), 2 * WHOLE);
    loose(&own.0.join("agents.slice"), 100 * MIB);
    let never = ["app.slice".to_owned(), "session.slice".to_owned()];
    let (mut reviver, heard) = made(&own.0, meets(), |reviver| make(reviver, &never));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

#[test]
fn a_group_never_asked_is_asked_for_none_though_it_holds_the_most() {
    let (heard, said) = never_asking("never", |reviver, never| reviver.wide().never(never));
    assert_eq!(
        heard,
        [cache("agents.slice", 100 * MIB), plain(ASKED - 100 * MIB)],
        "the two groups the sorter is told never to ask hold 10 GiB of idle cache above \
         no floor between them and are asked for none of it"
    );
    assert_eq!(
        said,
        [
            "No idle cache is asked of app.slice or session.slice when kswapd gives up: the \
             sorter is told never to ask them, and their share is left to the kernel's own \
             reclaim.",
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so agents.slice gave \
             back 100 MiB of idle cache above its floors and the jobs slice 470 MiB more off \
             cache and programs alike to bring it back.",
        ],
        "the groups never asked are named once, as the reviver starts"
    );
}

#[test]
fn the_groups_never_asked_are_left_unasked_whichever_of_never_and_wide_is_said_first() {
    let wide_first = never_asking("wide-first", |reviver, never| reviver.wide().never(never));
    let never_first = never_asking("never-first", |reviver, never| reviver.never(never).wide());
    assert_eq!(
        never_first, wide_first,
        "a reviver told which groups never to ask before it was told to ask the groups \
         asked other groups, or said other lines, than one told the other way round: the \
         names were dropped, or the line that names them said of nothing"
    );
    // Told the names and never to ask the groups, it leaves none
    // unasked by them.
    let never_alone = never_asking("never-alone", Reviver::never);
    assert_eq!(
        never_alone.1,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and under a mebibyte \
             of the jobs slice's cache reads as surely idle, so the jobs slice gave back \
             570 MiB off cache and programs alike to bring it back.",
        ],
        "a reviver that asks no group beside the jobs slice said it never asks the two \
         named, where the names took no effect: it asks no group whatever it is told"
    );
}

#[test]
fn no_more_groups_are_asked_at_one_ask_than_may_be() {
    let own = service("at-once");
    for name in ["a", "b", "c", "d", "e"] {
        loose(&own.0.join(format!("{name}.slice")), 100 * MIB);
    }
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("a.slice", 100 * MIB),
            cache("b.slice", 100 * MIB),
            cache("c.slice", 100 * MIB),
            cache("d.slice", 100 * MIB),
            plain(ASKED - 400 * MIB),
        ],
        "four groups are asked, by name where they hold the same, and the fifth is left \
         though 170 MiB is still wanted: the plain part and the next look wait on each ask"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and no more than 4 \
             groups are asked at one ask, so a.slice gave back 100 MiB, b.slice 100 MiB, \
             c.slice 100 MiB and d.slice 100 MiB of idle cache above their floors and the \
             jobs slice 170 MiB more off cache and programs alike to bring it back."
        ],
        "the line says why the asking for cache ended short of the ask"
    );
}

#[test]
fn groups_past_the_deepest_walked_count_as_kept_and_that_is_said_once() {
    // A chain of groups, one inside the other, each holding the same
    // 500 MiB of idle cache under no floor.
    let chain = |service: &Path, links: usize| {
        let mut folder = service.join("agents.slice");
        loose(&folder, 500 * MIB);
        for link in 1..=links {
            folder = folder.join(format!("link-{link}.slice"));
            loose(&folder, 500 * MIB);
        }
    };
    let own = service("deepest");
    chain(&own.0, DEEPEST);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(reviver.step(&short_by(90), Instant::now()), "asked at once");
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 180 * MIB)],
        "a group whose groups go {DEEPEST} deep is walked to the last and asked"
    );
    let own = service("deeper");
    chain(&own.0, DEEPEST + 1);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    assert!(reviver.step(&short_by(90), began), "asked at once");
    assert!(
        reviver.step(&short_by(90), began + Duration::from_secs(1)),
        "still standing at the next look: asked for the rest"
    );
    assert_eq!(
        heard.lock().unwrap()[0],
        plain(180 * MIB),
        "a group that still holds groups {DEEPEST} deep is walked no further, and what it \
         counts as idle is asked for none of"
    );
    assert_eq!(
        reviver.said[..2],
        [
            "The groups inside agents.slice go more than 8 deep, so the idle cache of those \
             past that counts as kept by a floor and none of it is asked for.",
            LITTLE,
        ],
        "what the walk left out is said before the ask that found it"
    );
    assert_eq!(
        reviver.said.len(),
        3,
        "and once, not again at the second ask: {:?}",
        reviver.said
    );
}

#[test]
fn a_read_that_answers_no_such_device_is_of_a_group_gone() {
    let own = service("removed");
    let read =
        |file: &str, kernel: i32| failed(&own.0, file, &io::Error::from_raw_os_error(kernel));
    for file in ["memory.current", "memory.stat", "memory.events"] {
        assert_eq!(
            read(file, 19),
            Unread::Gone,
            "a {file} that answers a read with no such device was taken for a fault of a \
             group still there, which costs the group over it an ask and its one line"
        );
    }
    assert_eq!(
        read("memory.current", 2),
        Unread::Gone,
        "a group with no memory.current is gone"
    );
    let missing = io::Error::from_raw_os_error(2);
    assert_eq!(
        read("memory.stat", 2),
        Unread::Why(format!("its memory.stat can't be read: {missing}")),
        "a group that still counts its memory and has no memory.stat is not gone"
    );
    let fault = io::Error::from_raw_os_error(5);
    assert_eq!(
        read("memory.stat", 5),
        Unread::Why(format!("its memory.stat can't be read: {fault}")),
        "a read that fails any other way is a fault to say, of a group still there"
    );
}

/// Makes the `memory.current` of the group at `folder` a link to
/// itself: the file is there, and no look at it or read of it ends.
fn unlookable(folder: &Path) {
    let current = folder.join("memory.current");
    fs::remove_file(&current).unwrap();
    std::os::unix::fs::symlink("memory.current", current).unwrap();
}

#[test]
fn a_group_whose_memory_cannot_be_looked_at_is_not_taken_for_one_gone() {
    let looped = io::Error::from_raw_os_error(40);
    // A group inside the one asked, which keeps 100 MiB of the
    // 300 MiB that one counts as idle under a floor of its own.
    let own = service("unlooked-inside");
    let agents = own.0.join("agents.slice");
    loose(&agents, 300 * MIB);
    group(&agents.join("inner.scope"), 100 * MIB, 100 * MIB, 100 * MIB);
    unlookable(&agents.join("inner.scope"));
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(reviver.step(&short_by(90), Instant::now()), "asked at once");
    assert_eq!(
        (heard.lock().unwrap().clone(), reviver.said.swap_remove(0)),
        (
            vec![plain(180 * MIB)],
            format!(
                "The idle cache agents.slice holds above its floors can't be read \
                 (inner.scope inside it: its memory.current can't be read: {looped}), so \
                 none of it is asked for while that is so, which is said once."
            )
        ),
        "a group inside the one asked whose memory.current is there and couldn't be \
         looked at was taken for one gone, so the floor it keeps was no part of what the \
         group over it keeps, and that group was asked for cache a floor inside it holds: \
         only a memory.current that is not there says a group is gone"
    );
    // A group over the user's service.
    let (_own, over, service) = under_a_slice("unlooked-over");
    unlookable(&over);
    let (heard, mut said) = with_nothing_above(&service, 8 * WHOLE);
    assert_eq!(
        (heard, said.swap_remove(0)),
        (
            vec![cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
            format!(
                "What user-7.slice, over the user's service, holds above its own floors \
                 can't be read (its memory.current can't be read: {looped}), so no group \
                 under it is asked for idle cache while that is so, which is said once."
            )
        ),
        "a group over the user's service whose memory.current couldn't be looked at was \
         taken for the top of the kernel's tree, so its floors held no ask and nothing \
         said so: its floors are unread, which holds the asks of the groups to nothing"
    );
    // A file gone from a group that can't be said to be.
    let missing = io::Error::from_raw_os_error(2);
    assert_eq!(
        failed(&over, "memory.min", &missing),
        Unread::Why(format!("its memory.min can't be read: {missing}")),
        "a group with no memory.min whose memory.current couldn't be looked at was taken \
         for one gone, which is passed over without a word"
    );
}
