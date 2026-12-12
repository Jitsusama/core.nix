//! The jobs slice's own idle cache, asked for by its own count after
//! the groups under the user's service wherever bytes are still
//! wanted: an ask is never less for cache first than one made of the
//! jobs slice alone, which asked for all its `memory.stat` counts as
//! idle before anything came off its programs. Each case gives the
//! jobs slice idle cache by its own count, so the two would differ,
//! and holds each line the reviver says word for word.

use super::cache::{ASKED, MIB, denied, holds, short};
use super::held::short_by;
use super::over::gives;
use super::stops::of_agents;
use super::walk::holding;
use super::wide::{
    Answer, asking, cache, events, floors, group, in_turn, loose, meets, plain, service,
};
use super::*;

/// Makes `folder` a group that counts `idle` bytes as idle cache, all
/// of it under its own soft floor: by its own count it holds that
/// much, and above its floors none.
fn kept(folder: &Path, idle: u64) {
    group(folder, idle, idle, idle);
}

/// What the kernel is told and what the reviver says at the first ask
/// of a give-up that `zoneinfo` shows, under the user's service at
/// `service`, where the kernel answers as `answer` says.
fn asked_once(
    service: &Path,
    zoneinfo: &str,
    answer: Answer,
) -> (Vec<(String, String)>, Vec<String>) {
    let (mut reviver, heard) = asking(service, &[], answer);
    assert!(reviver.step(zoneinfo, Instant::now()), "asked at once");
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// The words of an ask's line for floors of the user's service that
/// held the asking of the groups.
const HELD: &str = "and the asking was held to what the user's service holds above its own floors";

#[test]
fn floors_over_the_groups_that_cut_the_asks_part_way_leave_the_rest_to_the_jobs_slices_cache() {
    // What the user's service holds above its soft floor, in MiB.
    for above in [50, 100] {
        let own = service("part-way");
        floors(&own.0, WHOLE, "0", &(WHOLE - above * MIB).to_string());
        loose(&own.0.join("agents.slice"), 8 * WHOLE);
        kept(&own.0.join("jobs.slice"), 3 * WHOLE);
        let (heard, said) = asked_once(&own.0, &laptop(23_044, 1), gives(vec![own.0.clone()]));
        assert_eq!(
            heard,
            [
                cache("agents.slice", above * MIB),
                cache("jobs.slice", ASKED - above * MIB),
            ],
            "where the user's service holds {above} MiB above its floor the one group is \
             asked for that much and the rest of the ask went the plain way, off the jobs \
             slice's programs, beside the 3 GiB its own memory.stat counts as idle: an ask \
             of the jobs slice alone would have had it all of idle cache"
        );
        assert_eq!(
            said,
            [format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, {HELD}, so \
                 agents.slice gave back {above} MiB of idle cache above its floors and the \
                 jobs slice {} MiB of idle cache by its own count to bring it back.",
                570 - above
            )],
            "the line says what the group gave, then what the jobs slice gave of idle cache \
             by its own count, and nothing of programs"
        );
    }
}

#[test]
fn what_the_jobs_slice_gave_as_a_group_comes_off_its_own_count_before_it_is_asked_by_it() {
    // What the jobs slice's memory.stat counts as idle, in MiB, once
    // it has given 100 MiB as a group, where the kernel has taken
    // that or more off the 300 it counted; and what it is then
    // asked for by its own count.
    for (counts, by_its_own) in [(None, 200), (Some(150), 150)] {
        let own = service("as-a-group-first");
        // The user's service holds 100 MiB above its soft floor, and
        // the jobs slice 300 MiB of idle cache above none.
        floors(&own.0, WHOLE, "0", &(WHOLE - 100 * MIB).to_string());
        loose(&own.0.join("jobs.slice"), 300 * MIB);
        let mut gives = gives(vec![own.0.clone()]);
        let recounts: Answer = Box::new(move |jobs, words| {
            gives(jobs, words)?;
            if let Some(counts) = counts.filter(|_| words.starts_with("104857600 ")) {
                holds(jobs, counts * MIB);
            }
            Ok(())
        });
        let (heard, said) = asked_once(&own.0, &laptop(23_044, 1), recounts);
        assert_eq!(
            heard,
            [
                cache("jobs.slice", 100 * MIB),
                cache("jobs.slice", by_its_own * MIB),
                plain(ASKED - (100 + by_its_own) * MIB),
            ],
            "the jobs slice is asked as a group for the 100 MiB the floors over it leave, \
             then by its own count for what that leaves of the 300 it counted as it was \
             weighed, or for what it counts by then where that is the less ({counts:?}), \
             and only then the plain way: the 100 MiB it gave as a group is not asked for \
             twice, no more is asked than its memory.stat counts as idle as the ask is \
             made, and none of its idle cache is passed over for its programs"
        );
        assert_eq!(
            said,
            [format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, {HELD}, so the \
                 jobs slice gave back 100 MiB of idle cache above its floors and \
                 {by_its_own} MiB of idle cache by its own count and {} MiB more off cache \
                 and programs alike to bring it back.",
                470 - by_its_own
            )],
            "the line says each part of what the one cgroup gave, under its one name"
        );
    }
}

#[test]
fn a_group_asked_under_the_hold_that_answers_short_leaves_the_ask_to_the_jobs_slices_cache() {
    let own = service("short-under-hold");
    floors(&own.0, WHOLE, "0", &(WHOLE - 100 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    kept(&own.0.join("jobs.slice"), 3 * WHOLE);
    let (heard, said) = asked_once(&own.0, &laptop(23_044, 1), of_agents(|_| short()));
    assert_eq!(
        heard,
        [cache("agents.slice", 100 * MIB), cache("jobs.slice", ASKED)],
        "the one group asked under the hold answered short, and the whole ask went the \
         plain way beside 3 GiB the jobs slice counts as idle: what a short answer gave \
         isn't known, so the jobs slice's own cache is asked for all of it first"
    );
    assert_eq!(
        said,
        [format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 100 MiB of idle cache in 0.0 s, {HELD}, so the jobs slice gave \
             back 570 MiB of idle cache to bring it back."
        )],
        "the line says which group gave less, what held it, and whose idle cache gave"
    );
}

#[test]
fn groups_with_under_a_mebibyte_each_leave_the_ask_to_the_jobs_slices_own_cache() {
    let own = service("little");
    loose(&own.0.join("agents.slice"), MIB / 2);
    kept(&own.0.join("jobs.slice"), 100 * MIB);
    let (heard, said) = asked_once(&own.0, &short_by(90), meets());
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "where every group has under a mebibyte above its floors the whole ask went off \
         cache and programs alike, beside 100 MiB the jobs slice's own memory.stat counts \
         as idle, which an ask of the jobs slice alone asked for first"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and under a mebibyte \
             of each group's cache reads as surely idle above its floors, so the jobs slice \
             gave back 100 MiB of idle cache and 80 MiB more off cache and programs alike to \
             bring it back."
        ],
        "the line says why no group was asked, then what the jobs slice gave each way"
    );
}

#[test]
fn a_jobs_slice_out_of_the_groups_asking_is_asked_by_its_own_count_all_the_same() {
    let muted = "jobs.slice doesn't say how often a floor in it is taken from (its \
                 memory.events counts no low), so it is not asked as a group above its \
                 floors while that is so, and is asked by its own count all the same, which \
                 is said once.";
    let unread = "The idle cache jobs.slice holds above its floors can't be read (its \
                  memory.low says \"soft\", no count of bytes), so none of it is asked for \
                  while that is so, which is said once.";
    // A file of the jobs slice's and what it says, which leaves it no
    // group to ask, and the line that says so once.
    for (file, says, once) in [
        ("memory.events", "high 0\nmax 0\n", muted),
        ("memory.low", "soft\n", unread),
    ] {
        let own = service("out");
        loose(&own.0.join("agents.slice"), MIB / 2);
        let jobs = own.0.join("jobs.slice");
        loose(&jobs, 400 * MIB);
        fs::write(jobs.join(file), says).unwrap();
        let (heard, said) = asked_once(&own.0, &short_by(90), meets());
        assert_eq!(
            heard,
            [cache("jobs.slice", 180 * MIB)],
            "a jobs slice that is no group to ask, its {file} being what it is, while the \
             group beside it has under a mebibyte, was asked the plain way alone beside \
             400 MiB its own memory.stat counts as idle"
        );
        assert_eq!(
            said,
            [
                once,
                "kswapd gave up reclaiming, 90 MiB short of its high marks, and no ask is \
                 made of the jobs slice as a group, whose idle cache above the floors or \
                 count of floors taken from can't be read, and it is asked by its own count \
                 all the same, and under a mebibyte of each other group's cache reads as \
                 surely idle above its floors, so the jobs slice gave back 180 MiB of idle \
                 cache to bring it back.",
            ],
            "why the jobs slice is no group to ask is said once, in words that don't say \
             none of its idle cache is asked for a line before the line that says it gave \
             180 MiB of it; and the ask's line said under a mebibyte of each group's \
             cache reads as surely idle above its floors, the jobs slice's 400 MiB among \
             them, which was not read as a group: it says the jobs slice is left out as \
             one, that it is asked by its own count all the same, how little each other \
             group holds, and that its idle cache gave"
        );
    }
}

#[test]
fn a_line_said_once_of_the_jobs_slice_as_a_group_says_its_own_count_is_asked_all_the_same() {
    // What every such line ends its reason with.
    let all_the_same = "is asked by its own count all the same";
    // More groups inside the jobs slice than half of what one ask's
    // walk may weigh, which is all one group may spend of it.
    let own = service("jobs-wider");
    holding(&own.0.join("jobs.slice"), 400 * MIB, 1100);
    let (heard, said) = asked_once(&own.0, &short_by(90), meets());
    assert_eq!(
        (heard, said),
        (
            vec![cache("jobs.slice", 180 * MIB)],
            vec![
                format!(
                    "The look at the groups under the user's service weighs no more than \
                     2048 at one ask, and inside each group right under it no more than \
                     half of what is then left of that: jobs.slice holds more inside it, so \
                     at such an ask it is not asked as a group above its floors, and \
                     {all_the_same}, which is said once."
                ),
                "kswapd gave up reclaiming, 90 MiB short of its high marks, and the look at \
                 the groups read no further into the jobs slice than its share of the 2048 \
                 one ask reads, which leaves it asked for none above its floors, so the \
                 jobs slice gave back 180 MiB of idle cache to bring it back."
                    .to_owned(),
            ]
        ),
        "a jobs slice the walk read no further into than its share is said once to have \
         none of its idle cache asked for, and gave 180 MiB of it by its own count at that \
         very ask"
    );
    // Groups inside the jobs slice nine deep, one past what the walk
    // reads, each counting the same 400 MiB under no floor.
    let own = service("jobs-deeper");
    let mut folder = own.0.join("jobs.slice");
    loose(&folder, 400 * MIB);
    for link in 1..=9 {
        folder = folder.join(format!("link-{link}.slice"));
        loose(&folder, 400 * MIB);
    }
    let (heard, said) = asked_once(&own.0, &short_by(90), meets());
    assert_eq!(
        (heard, &said[0]),
        (
            vec![cache("jobs.slice", 180 * MIB)],
            &format!(
                "The groups inside jobs.slice go more than 8 deep, so the idle cache of \
                 those past that counts as kept by a floor: as a group above its floors \
                 jobs.slice is asked for none of it, and {all_the_same}."
            )
        ),
        "a jobs slice whose groups go deeper than the walk is said once to have none of \
         that idle cache asked for, and gave 180 MiB of it by its own count at that ask"
    );
    // The kernel refuses the jobs slice's first ask for want of
    // leave, the one made of it as a group, and meets the rest.
    let own = service("jobs-refused");
    loose(&own.0.join("jobs.slice"), 400 * MIB);
    let (heard, said) = asked_once(&own.0, &short_by(90), in_turn(vec![denied()]));
    let refused = io::Error::from_raw_os_error(13);
    assert_eq!(
        (heard, &said[0]),
        (
            vec![
                cache("jobs.slice", 180 * MIB),
                cache("jobs.slice", 180 * MIB)
            ],
            &format!(
                "jobs.slice took no ask for 180 MiB of idle cache ({refused}), so it is not \
                 asked as a group above its floors until the sorter starts again, and \
                 {all_the_same}."
            )
        ),
        "a jobs slice that refused an ask as a group is said once to be asked for none \
         until the sorter starts again, and is asked through the same file by its own \
         count at that very ask"
    );
}

#[test]
fn a_jobs_slice_left_alone_as_a_group_for_a_floor_in_it_is_asked_by_its_own_count() {
    let own = service("floor-row");
    loose(&own.0.join("agents.slice"), MIB / 2);
    let jobs = own.0.join("jobs.slice");
    loose(&jobs, 400 * MIB);
    // The kernel meets the first ask from under a floor in the jobs
    // slice, and counts that.
    let taken: Answer = Box::new(|group, _| fs::write(group.join("memory.events"), events(1)));
    let (mut reviver, heard) = asking(&own.0, &[], taken);
    let began = Instant::now();
    assert!(reviver.step(&short_by(90), began), "asked at once");
    for seconds in [1, 6] {
        assert!(
            reviver.step(&short_by(90), began + Duration::from_secs(seconds)),
            "still standing {seconds} s in: asked for the rest, and SPACED after"
        );
    }
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("jobs.slice", 180 * MIB),
            cache("jobs.slice", 400 * MIB),
            cache("jobs.slice", 400 * MIB),
            plain(WHOLE - 400 * MIB),
        ],
        "a jobs slice left alone as a group, a floor in it having been taken from, while \
         the group beside it has under a mebibyte, was asked the plain way alone beside \
         400 MiB its own memory.stat counts as idle, or was asked as a group again inside \
         its minute once its own count had met an ask: an ask of the jobs slice alone \
         read no floor, and asked for that cache first, and an ask it meets by its own \
         count ends no row a floor in it began"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and a floor in the \
             jobs slice was taken from as it gave, which leaves it asked for none above its \
             floors for 60 s, so the jobs slice gave back 180 MiB of idle cache to bring it \
             back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             180 MiB, and a floor in the jobs slice was taken from 1 s ago and it is asked \
             for none above its floors for 60 s from then, and under a mebibyte of each \
             other group's cache reads as surely idle above its floors, so the jobs slice \
             gave back 400 MiB of idle cache to bring it back, and was asked for nothing off \
             cache and programs alike, 180 MiB being what a shortfall of 90 MiB is sized to.",
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             400 MiB, and a floor in the jobs slice was taken from 6 s ago and it is asked \
             for none above its floors for 60 s from then, and under a mebibyte of each \
             other group's cache reads as surely idle above its floors, so the jobs slice \
             gave back 400 MiB of idle cache and 624 MiB more off cache and programs alike \
             to bring it back.",
        ],
        "each line says what the jobs slice is left unasked for and for how long, at the \
         ask after its own count met one too, and that its idle cache gave all the same; \
         none says «above its floors» of what it gave as a floor in it was taken from"
    );
}

/// Has the user's service at `service` hold nothing above its own
/// floors, so no group under it may be asked and the jobs slice is
/// asked by its own count, or (`loosely`) a tebibyte above none, so
/// the jobs slice is asked as a group.
fn floored(service: &Path, loosely: bool) {
    let low = if loosely { 0 } else { 2u64 << 40 };
    floors(service, 1 << 40, "0", &low.to_string());
}

#[test]
fn a_short_answer_leaves_the_jobs_slices_cache_alone_whichever_way_it_is_asked_next() {
    // Whether the jobs slice is asked as a group first, and by its own
    // count after the floors over it move, or the other way round;
    // and what the first ask's line and the second's say before what
    // became of its cache.
    let held =
        format!(", {HELD}, which leaves idle cache to be asked of the jobs slice by its own count");
    for (as_a_group_first, began_so, led) in [(true, "", held.as_str()), (false, &held, "")] {
        let own = service("one-clock");
        loose(&own.0.join("jobs.slice"), 8 * WHOLE);
        // The kernel gives less of every ask for cache alone.
        let shortly: Answer = Box::new(|_, words| {
            if words.ends_with("swappiness=0") {
                short()
            } else {
                Ok(())
            }
        });
        let (mut reviver, heard) = asking(&own.0, &[], shortly);
        let began = Instant::now();
        let mut ask = |seconds, as_a_group| {
            floored(&own.0, as_a_group);
            let at = began + Duration::from_secs(seconds);
            assert!(reviver.step(&laptop(23_044, 1), at), "asked {seconds} s in");
            reviver.said.last().unwrap().clone()
        };
        let first = ask(0, as_a_group_first);
        assert_eq!(
            first,
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks{began_so}, and \
                 the jobs slice gave back less than 570 MiB of idle cache in 0.0 s, so the \
                 jobs slice gave back 570 MiB off cache and programs alike to bring it back."
            ),
            "the ask that got the short answer says it once, and nothing of a time alone \
             that began at that very answer (as a group first: {as_a_group_first})"
        );
        // The floors over the jobs slice have moved by each look
        // that follows, until its cache is asked for again.
        let second = ask(1, !as_a_group_first);
        for seconds in [6, 16, 36, 76] {
            ask(seconds, !as_a_group_first);
        }
        let last = ask(156, as_a_group_first);
        assert_eq!(
            *heard.lock().unwrap(),
            [
                cache("jobs.slice", ASKED),
                plain(ASKED),
                plain(WHOLE - ASKED),
                plain(WHOLE),
                plain(WHOLE),
                plain(WHOLE),
                cache("jobs.slice", WHOLE),
                plain(WHOLE),
                plain(WHOLE),
            ],
            "the jobs slice's memory.reclaim was asked for cache alone inside the time its \
             cache is left alone, by the other of the two ways it is asked (as a group \
             first: {as_a_group_first}): a short answer through either leaves it alone \
             for both, a minute after the first and two after the second in the row, \
             since both guard the one file"
        );
        assert_eq!(
            second,
            format!(
                "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked \
                 for 570 MiB{led}, and the jobs slice's idle cache gave less 1 s ago and is \
                 left alone for 60 s from then, so the jobs slice gave back 453 MiB off \
                 cache and programs alike to bring it back."
            ),
            "the line says once why the jobs slice's cache wasn't asked for, whichever way \
             the short answer came (as a group first: {as_a_group_first})"
        );
        assert!(
            last.contains(
                ", and the jobs slice's idle cache gave less 80 s ago and is left alone for \
                 120 s from then, so the jobs slice gave back 1024 MiB off cache and programs"
            ),
            "the second short answer in the row, which came the other way, doubles the time \
             alone (as a group first: {as_a_group_first}): {last}"
        );
    }
}

#[test]
fn idle_cache_from_a_group_and_from_the_jobs_slices_own_count_holds_the_plain_part_between_them() {
    let own = service("held-between");
    floors(&own.0, WHOLE, "0", &(WHOLE - 100 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    kept(&own.0.join("jobs.slice"), 100 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(reviver.step(&short_by(90), at(0)), "asked at once");
    assert!(!reviver.step(&laptop(461_199, 0), at(1)), "cleared: no ask");
    assert!(
        reviver.step(&short_by(90), at(4)),
        "a give-up 3 s after the last came back is asked of at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 100 * MIB),
            cache("jobs.slice", 80 * MIB),
            cache("agents.slice", 100 * MIB),
            cache("jobs.slice", 100 * MIB),
        ],
        "the gibibyte of a give-up come straight back is asked of idle cache, the group's \
         above its floors and then the jobs slice's by its own count, and nothing comes \
         off programs once the two have given what the shortfall is sized to"
    );
    assert_eq!(
        reviver.said[2],
        format!(
            "kswapd gave up reclaiming again 3 s after it came back with agents.slice asked \
             for 100 MiB and the jobs slice for 80 MiB in all, 90 MiB short of its high \
             marks, {HELD}, so agents.slice gave back 100 MiB of idle cache above its floors \
             and the jobs slice 100 MiB of idle cache by its own count to bring it back, \
             and the jobs slice was asked for nothing off cache and programs alike, 180 MiB \
             being what a shortfall of 90 MiB is sized to."
        ),
        "the line says what each gave of idle cache, and who was asked for nothing more"
    );
}
