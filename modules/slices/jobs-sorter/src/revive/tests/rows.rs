//! The rows a group keeps while its idle cache is left alone, and the
//! two the jobs slice keeps: one for its short answers, whichever
//! way it was asked, as a group under the user's service or by its
//! own count, and one for a floor in it taken from, which leaves it
//! unasked as a group alone. What begins each, what doubles it and
//! what ends it, with each line the reviver says of them held word
//! for word.

use super::cache::{ASKED, MIB, REST, short};
use super::wide::{Answer, asking, cache, events, floors, loose, plain, service};
use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A user's service that holds 100 MiB above its own floor, so the
/// jobs slice, the one group under it, is asked for that much as a
/// group, and counts 8 GiB as idle above no floor of its own, so by
/// its own count it is asked for all that is still wanted.
fn held_to_100(name: &str) -> crate::tests::OwnDir {
    let own = service(name);
    floors(&own.0, WHOLE, "0", &(WHOLE - 100 * MIB).to_string());
    loose(&own.0.join("jobs.slice"), 8 * WHOLE);
    own
}

/// A kernel that answers each ask for cache alone, counted from one,
/// with what `answer` makes of the group's folder, of whether the
/// ask is the 100 MiB one made of the group above its floors, and
/// of that count; and meets every plain ask.
fn of_cache(
    mut answer: impl FnMut(&Path, bool, usize) -> io::Result<()> + Send + 'static,
) -> Answer {
    let mut asks = 0;
    Box::new(
        move |group, words| match words.strip_suffix(" swappiness=0") {
            Some(bytes) => {
                asks += 1;
                answer(group, bytes == (100 * MIB).to_string(), asks)
            }
            None => Ok(()),
        },
    )
}

/// Asks `reviver` at each of `seconds` after `began`, of a give-up
/// 285 MiB short that stands throughout, and says each line it said
/// last as it was asked.
pub(super) fn asked_at(reviver: &mut Reviver, began: Instant, seconds: &[u64]) -> Vec<String> {
    let asked = seconds.iter().map(|seconds| {
        let at = began + Duration::from_secs(*seconds);
        assert!(reviver.step(&laptop(23_044, 1), at), "asked {seconds} s in");
        reviver.said.last().unwrap().clone()
    });
    asked.collect()
}

#[test]
fn a_floor_in_the_jobs_slice_taken_from_lengthens_no_time_its_own_count_is_left_alone() {
    let own = held_to_100("floor-then-short");
    // The kernel meets each ask of the jobs slice as a group from
    // under a floor in it, and counts that; by its own count it
    // meets the first ask and the fourth, and answers the second
    // short.
    let mut low = 0;
    let answer = of_cache(move |jobs, as_a_group, asks| {
        if as_a_group {
            low += 1;
            fs::write(jobs.join("memory.events"), events(low))
        } else if asks == 3 {
            short()
        } else {
            Ok(())
        }
    });
    let (mut reviver, heard) = asking(&own.0, &[], answer);
    let lines = asked_at(&mut reviver, Instant::now(), &[0, 1, 6, 16, 36, 76]);
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("jobs.slice", 100 * MIB),
            cache("jobs.slice", ASKED - 100 * MIB),
            cache("jobs.slice", REST),
            plain(REST),
            plain(WHOLE),
            plain(WHOLE),
            plain(WHOLE),
            cache("jobs.slice", 100 * MIB),
            cache("jobs.slice", WHOLE - 100 * MIB),
        ],
        "a floor in the jobs slice taken from as it gave as a group, which leaves it \
         unasked as a group for a minute, doubled the time its cache was left alone by \
         its own count after one short answer, a second later: the short answer is the \
         first of its row, a minute as it was before any group was asked, so the ask \
         75 s after it is for cache again, both ways"
    );
    assert!(
        lines[2].contains(
            ", and the jobs slice's idle cache gave less 5 s ago and is left alone for 60 s \
             from then, so the jobs slice gave back 1024 MiB off cache and programs alike"
        ),
        "the first short answer by the jobs slice's own count leaves its cache alone for \
         a minute, whatever a floor in it began as a group: {}",
        lines[2]
    );
}

#[test]
fn an_ask_the_jobs_slice_meets_as_a_group_ends_no_row_of_its_short_answers() {
    // Whether the kernel meets each ask of the jobs slice as a group
    // from under a floor in it, and counts that.
    for from_under_a_floor in [false, true] {
        met_as_a_group_and_short_by_its_own_count(from_under_a_floor);
    }
}

/// Holds the case above where the kernel meets each ask of the jobs
/// slice as a group, `from_under_a_floor` in it or not, and answers
/// each by its own count short but the third.
fn met_as_a_group_and_short_by_its_own_count(from_under_a_floor: bool) {
    let own = held_to_100("group-met-own-short");
    let (mut own_count, mut low) = (0, 0);
    let answer = of_cache(move |jobs, as_a_group, _| {
        own_count += usize::from(!as_a_group);
        if as_a_group && from_under_a_floor {
            low += 1;
            fs::write(jobs.join("memory.events"), events(low))
        } else if as_a_group || own_count == 3 {
            Ok(())
        } else {
            short()
        }
    });
    let (mut reviver, heard) = asking(&own.0, &[], answer);
    let began = Instant::now();
    let lines = asked_at(&mut reviver, began, &[0, 1, 6, 16, 36, 76, 156, 316, 616]);
    // What the kernel hears at an ask of a gibibyte that asks the
    // jobs slice for its cache, both ways, and what is left the
    // plain way where its own count answered short.
    let both = [
        cache("jobs.slice", 100 * MIB),
        cache("jobs.slice", WHOLE - 100 * MIB),
    ];
    let rest = plain(WHOLE - 100 * MIB);
    assert_eq!(
        heard.lock().unwrap()[3..],
        [
            vec![plain(REST), plain(WHOLE), plain(WHOLE), plain(WHOLE)],
            both.to_vec(),
            vec![rest.clone(), plain(WHOLE)],
            both.to_vec(),
            both.to_vec(),
            vec![rest],
        ]
        .concat(),
        "the jobs slice's cache was asked for by its own count 80 s after its second \
         short answer in a row, which leaves it alone for two minutes: the ask it met as \
         a group before each had ended the row, so each short answer was the first of \
         one, a minute, and every ask of a give-up that lasts waited on the kernel for \
         the same answer. Only an ask it meets by its own count ends that row: it is \
         asked again at 316 s, meets that, and is asked at 616 s (met as a group from \
         under a floor: {from_under_a_floor})"
    );
    assert!(
        lines[6].contains(
            ", and the jobs slice's idle cache gave less 80 s ago and is left alone for \
             120 s from then, so the jobs slice gave back 1024 MiB off cache and programs"
        ),
        "the second short answer by its own count doubles the time alone, whatever the \
         jobs slice met as a group between the two: {}",
        lines[6]
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(617)),
        "cleared: no ask"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), began + Duration::from_secs(620)),
        "the same trouble, come back 3 s on, is asked of at once"
    );
    let last = reviver.said.last().unwrap();
    assert!(
        last.contains(
            ", and the jobs slice's idle cache gave less 4 s ago and is left alone for 60 s \
             from then, "
        ),
        "a short answer after an ask the jobs slice met by its own count was taken for \
         the third of the old row, four minutes alone: such an ask ends the row, so the \
         next short answer is the first of a new one, a minute: {last}"
    );
}

#[test]
fn an_ask_the_jobs_slice_meets_as_a_group_that_leaves_its_own_count_nothing_ends_its_short_row() {
    // What the jobs slice counts as idle above no floor, in MiB,
    // under a user's service with no floor, so as a group it is
    // asked for all that is wanted or all it counts; and the look,
    // in seconds, at which its second short answer comes, the
    // first being at 0 s and each ask for cache between them met.
    for (idle, second) in [(8192, 156), (8192, 616), (300, 156)] {
        let own = service("group-met-all");
        loose(&own.0.join("jobs.slice"), idle * MIB);
        let shortly = Arc::new(AtomicBool::new(true));
        let answers = Arc::clone(&shortly);
        let answer = of_cache(move |_, _, _| {
            if answers.load(Ordering::Relaxed) {
                short()
            } else {
                Ok(())
            }
        });
        let (mut reviver, heard) = asking(&own.0, &[], answer);
        let began = Instant::now();
        let looks = [0, 1, 6, 16, 36, 76, 156, 316, 616];
        for seconds in looks.into_iter().take_while(|at| *at <= second) {
            shortly.store(seconds == 0 || seconds == second, Ordering::Relaxed);
            asked_at(&mut reviver, began, &[seconds]);
        }
        shortly.store(false, Ordering::Relaxed);
        assert!(
            !reviver.step(&laptop(461_199, 0), began + Duration::from_secs(second + 1)),
            "cleared: no ask"
        );
        // The same trouble, come back 3 s on and asked as its
        // spacing doubles, the last time 79 s after that answer.
        let after = [4, 9, 19, 39, 79].map(|seconds| second + seconds);
        let lines = asked_at(&mut reviver, began, &after);
        assert!(
            lines[0].contains(
                ", and the jobs slice's idle cache gave less 4 s ago and is left alone for 60 s \
                 from then, so the jobs slice gave back 570 MiB off cache and programs alike"
            ),
            "the jobs slice's short answer {second} s in was taken for the second of the \
             row its first began, at 0 s, though it met every ask between as a group with \
             nothing left to ask by its own count ({idle} MiB idle): such an ask is what \
             an ask met was before any group was asked, and ends the row, so this short \
             answer is the first of one, a minute: {}",
            lines[0]
        );
        let gives = (idle * MIB).min(WHOLE);
        let mut wanted = vec![plain(ASKED), plain(ASKED), plain(WHOLE), plain(WHOLE)];
        wanted.push(cache("jobs.slice", gives));
        wanted.extend((gives < WHOLE).then(|| plain(WHOLE - gives)));
        let heard = heard.lock().unwrap();
        assert_eq!(
            heard[heard.len() - wanted.len()..],
            wanted,
            "79 s after that short answer the jobs slice's cache was left alone still, and \
             the ask went the plain way, off its programs: a row that no ask met as a \
             group ends doubles across any number of them, where an ask of the jobs slice \
             alone began each short answer after a met ask at a minute ({idle} MiB idle, \
             short again {second} s in)"
        );
    }
}

#[test]
fn a_groups_short_answer_after_a_floor_in_it_was_taken_from_is_the_first_of_its_row() {
    let own = service("floor-then-short-group");
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    // The kernel meets the group's first ask from under a floor in
    // it, and counts that, and answers each after it short.
    let answer = of_cache(|agents, _, asks| {
        if asks == 1 {
            fs::write(agents.join("memory.events"), events(1))
        } else {
            short()
        }
    });
    let (mut reviver, heard) = asking(&own.0, &[], answer);
    let lines = asked_at(&mut reviver, Instant::now(), &[0, 1, 6, 16, 36, 76, 156]);
    assert_eq!(
        heard.lock().unwrap()[1..],
        [
            vec![plain(REST), plain(WHOLE), plain(WHOLE), plain(WHOLE)],
            vec![cache("agents.slice", WHOLE), plain(WHOLE)],
            vec![cache("agents.slice", WHOLE), plain(WHOLE)],
        ]
        .concat(),
        "a group's first short answer, 76 s after a floor in it was taken from as it \
         met an ask, left its cache alone for two minutes, the floor's minute doubled, \
         so it was not asked 80 s on: a floor taken from says nothing of how often a \
         group's answers fall short, and a short answer doubles only a short answer's \
         row"
    );
    assert!(
        lines[6].contains(
            ", and agents.slice gave back less than 1024 MiB of idle cache in 0.0 s, and \
             under a mebibyte of the jobs slice's cache reads as surely idle, so the jobs "
        ),
        "the group is asked again once the minute its first short answer began is out: {}",
        lines[6]
    );
}

#[test]
fn a_floor_taken_from_doubles_a_groups_time_alone_whatever_began_the_row_up_to_the_longest() {
    // Whether the group's first ask is answered short, or met from
    // under a floor in it as each ask of it after is.
    for short_first in [false, true] {
        let own = service("floors-in-a-row");
        loose(&own.0.join("agents.slice"), 8 * WHOLE);
        // The kernel counts a floor taken from at each ask of the
        // group it meets.
        let mut low = 0;
        let answer = of_cache(move |agents, _, asks| {
            if short_first && asks == 1 {
                return short();
            }
            low += 1;
            fs::write(agents.join("memory.events"), events(low))
        });
        let (mut reviver, heard) = asking(&own.0, &[], answer);
        let looks = [0, 1, 6, 16, 36, 76, 156, 316, 616, 916, 1216];
        let lines = asked_at(&mut reviver, Instant::now(), &looks);
        let of_group = cache("agents.slice", WHOLE);
        let mut wanted = vec![cache("agents.slice", ASKED)];
        wanted.extend(short_first.then(|| plain(ASKED)));
        wanted.extend([plain(REST), plain(WHOLE), plain(WHOLE), plain(WHOLE)]);
        wanted.extend([of_group.clone(), plain(WHOLE), of_group.clone()]);
        wanted.extend([of_group.clone(), plain(WHOLE), of_group]);
        assert_eq!(
            *heard.lock().unwrap(),
            wanted,
            "a group whose asks are met from under a floor in it, the first at 0 s (or \
             answered short: {short_first}) and the next at 76 s, was asked again at \
             156 s, a minute on: each in a row doubles its time alone, whatever began \
             the row before, so it is asked at 76 s, at 316 s, at 616 s and at 1216 s, \
             after one, two, four and eight minutes alone, and at no look between"
        );
        let alone = |line: &String, seconds| {
            line.contains(&format!(
                ", and a floor in agents.slice was taken from as it gave, which leaves its \
                 idle cache alone for {seconds} s, so agents.slice gave back 1024 MiB of \
                 idle cache to bring it back."
            ))
        };
        assert!(
            alone(&lines[5], 120),
            "the line of the second in a row says two minutes alone: {}",
            lines[5]
        );
        assert!(
            lines[6].contains(
                ", and a floor in agents.slice was taken from 80 s ago and its idle cache \
                 is left alone for 120 s from then, and under a mebibyte of"
            ),
            "the line of the look 80 s on says the group is left alone still: {}",
            lines[6]
        );
        assert!(
            alone(&lines[10], ALONE.as_secs()),
            "the fifth in a row, after one, two, four and eight minutes, leaves the \
             group alone for the longest a group is left, fourteen minutes, not \
             sixteen: {}",
            lines[10]
        );
    }
}

#[test]
fn a_short_answer_of_the_jobs_slice_as_a_group_across_a_floor_taken_from_is_said_once_after() {
    let own = service("short-across-a-floor");
    loose(&own.0.join("jobs.slice"), 8 * WHOLE);
    // The kernel answers the ask of the jobs slice as a group
    // short, having taken from under a floor in it, which it
    // counts.
    let answer = of_cache(|jobs, _, _| {
        fs::write(jobs.join("memory.events"), events(1))?;
        short()
    });
    let (mut reviver, heard) = asking(&own.0, &[], answer);
    let lines = asked_at(&mut reviver, Instant::now(), &[0, 1]);
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("jobs.slice", ASKED), plain(ASKED), plain(REST)],
        "the jobs slice's cache was asked for, as a group or by its own count, a second \
         after it answered short as a group: that leaves it alone both ways for a \
         minute, whatever its count of floors taken from said across the answer"
    );
    assert_eq!(
        lines,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the jobs slice \
             gave back less than 570 MiB of idle cache in 0.0 s, a floor in it taken from, \
             so the jobs slice gave back 570 MiB off cache and programs alike to bring it \
             back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, and the jobs slice's idle cache gave less 1 s ago and is left alone \
             for 60 s from then, so the jobs slice gave back 453 MiB off cache and programs \
             alike to bring it back.",
        ],
        "the ask after the jobs slice's short answer as a group, across which a floor in \
         it was taken from, said two things of the one row: that a floor in it was taken \
         from and it is asked for none above its floors, and that its idle cache gave \
         less and is left alone. A short answer leaves its cache alone both ways, which \
         the line says once, in the words its own count has for it"
    );
}
