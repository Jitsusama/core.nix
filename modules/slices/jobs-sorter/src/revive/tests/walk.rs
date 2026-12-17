//! What the look at the groups under the user's service costs before
//! an ask's first write, and what bounds it: how many groups one
//! ask's walk weighs, what each group may spend of that, what the
//! ask's line says where it stopped and of the time it took, and
//! that every group it reaches is weighed, with each line the
//! reviver says held word for word.

use super::cache::{ASKED, MIB, REST, holds};
use super::stops::{failing, of_agents};
use super::wide::{Answer, asking, bare, cache, loose, meets, plain, service};
use super::*;
use crate::revive::floors::{self as walked, Weighed};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// The most groups one ask's walk weighs, which the trees here are
/// built to.
const WIDEST: usize = 2048;

/// What the first of three groups right under the user's service
/// may spend of that inside it: half of what the look at the three
/// leaves.
const SHARE: usize = (WIDEST - 3) / 2;

/// What the second may, where the first spent all of its own: half
/// of what is left then.
const NEXT: usize = (WIDEST - 3 - SHARE) / 2;

/// Makes `folder` a group with no floor whose own count is `idle`
/// bytes of idle cache, with so many `scopes` inside it that hold
/// none.
pub(super) fn holding(folder: &Path, idle: u64, scopes: usize) {
    loose(folder, idle);
    for scope in 0..scopes {
        loose(&folder.join(format!("run-{scope}.scope")), 0);
    }
}

/// The line said once of the group named `name`, which holds more
/// groups inside it than its share of what one ask's walk weighs.
fn wider(name: &str) -> String {
    format!(
        "The look at the groups under the user's service weighs no more than {WIDEST} at \
         one ask, and inside each group right under it no more than half of what is then \
         left of that: {name} holds more inside it, so at such an ask its idle cache counts \
         as kept by a floor and none of it is asked for, which is said once."
    )
}

/// What an ask's line says where the walk read no further into the
/// groups `named` than what each may spend of it, from the comma on.
fn stopped_in(named: &str) -> String {
    let (their, each) = if named.contains(" and ") {
        ("their", "each")
    } else {
        ("its", "it")
    };
    format!(
        ", and the look at the groups read no further into {named} than {their} share of \
         the {WIDEST} one ask reads, which leaves {each} asked for none above its floors"
    )
}

#[test]
fn no_group_spends_all_one_asks_walk_may_read_and_the_asks_line_names_each_it_stopped_in() {
    // How many groups agents.slice and background.slice hold inside
    // them, and which of the two the walk reads no further into
    // than its share.
    let rows: [(usize, usize, &[&str]); 7] = [
        (SHARE, 0, &[]),
        (SHARE + 1, 0, &["agents.slice"]),
        (WIDEST + 1, 0, &["agents.slice"]),
        (0, SHARE, &[]),
        (SHARE, NEXT, &[]),
        (SHARE, NEXT + 1, &["background.slice"]),
        (SHARE + 1, NEXT + 1, &["agents.slice", "background.slice"]),
    ];
    for (agents, background, cut) in rows {
        let own = service("widest");
        holding(&own.0.join("agents.slice"), 100 * MIB, agents);
        holding(&own.0.join("background.slice"), 300 * MIB, background);
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        let began = Instant::now();
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
        // What each gives where it is read whole, the most first.
        let read = [("background.slice", 300), ("agents.slice", 100)];
        let read = read.iter().filter(|(name, _)| !cut.contains(name));
        let given: u64 = read.clone().map(|(_, gives)| gives).sum();
        let mut wanted: Vec<_> = read.map(|(name, gives)| cache(name, gives * MIB)).collect();
        wanted.push(plain(ASKED - given * MIB));
        assert_eq!(
            *heard.lock().unwrap(),
            wanted,
            "with {agents} groups inside agents.slice and {background} inside \
             background.slice, of {WIDEST} one ask's walk may weigh, the walk stops in \
             {cut:?} and nowhere else: a group right under the user's service is walked \
             inside with half of what is then left, what it leaves unspent staying for \
             those after it, so one group that holds more than the whole bound costs \
             itself its ask and no group after it by name"
        );
        let (lead, gave) = match cut {
            [] => (
                String::new(),
                "background.slice gave back 300 MiB and agents.slice 100 MiB of idle cache \
                 above their floors and the jobs slice 170 MiB more off cache and programs \
                 alike",
            ),
            ["agents.slice"] => (
                stopped_in("agents.slice"),
                "background.slice gave back 300 MiB of idle cache above its floors and the \
                 jobs slice 270 MiB more off cache and programs alike",
            ),
            ["background.slice"] => (
                stopped_in("background.slice"),
                "agents.slice gave back 100 MiB of idle cache above its floors and the jobs \
                 slice 470 MiB more off cache and programs alike",
            ),
            _ => (
                stopped_in("agents.slice and background.slice")
                    + ", and under a mebibyte of each other group's cache reads as surely \
                       idle above its floors, and under a mebibyte of the jobs slice's \
                       cache reads as surely idle",
                "the jobs slice gave back 570 MiB off cache and programs alike",
            ),
        };
        let mut lines: Vec<String> = cut.iter().map(|name| wider(name)).collect();
        lines.push(format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks{lead}, so {gave} to \
             bring it back."
        ));
        assert_eq!(
            reviver.said, lines,
            "each group the walk stopped in is said once, and the ask's own line names \
             them and says «under a mebibyte» of the groups it read alone, never of one \
             it read no further into than its share"
        );
        assert!(
            reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        let last = reviver.said.last().unwrap();
        assert_eq!(
            (
                reviver.said.len(),
                last.contains(", and the look at the groups read no")
            ),
            (lines.len() + 1, !cut.is_empty()),
            "where the walk stopped is said once of each group across two asks, and in \
             the line of each ask it stopped at: {last}"
        );
    }
}

#[test]
fn a_group_that_holds_ten_thousand_folders_costs_the_walk_no_more_looks_than_it_may_spend() {
    let own = service("ten-thousand");
    let wide = own.0.join("agents.slice");
    loose(&wide, 100 * MIB);
    for scope in 0..10_000 {
        let scope = wide.join(format!("run-{scope}.scope"));
        fs::create_dir(&scope).unwrap();
        fs::write(scope.join("memory.current"), "0\n").unwrap();
    }
    // What the walk may still look at as it comes to the group.
    let mut still = 100;
    let weighed = walked::own(&wide, Lists::Generations)
        .and_then(|own| walked::weigh(&wide, own, 0, &mut still));
    assert_eq!(
        (weighed, still),
        (
            Ok(Weighed {
                idle: 100 * MIB,
                past: true,
                ..Weighed::default()
            }),
            0
        ),
        "a walk that may look at 100 groups more looked at each of the 10,000 folders \
         inside one, or weighed one it had no look left for: a folder's listing stops \
         with the count, every folder looked at being one off it, and what the group \
         counts as idle then counts as kept"
    );
    // The same of the folder they are listed in first.
    for (may, groups) in [(1, None), (2, Some(2))] {
        let mut still = may;
        let under = walked::under(&own.0, &mut still).unwrap();
        assert_eq!(
            (under.map(|under| under.len()), still),
            (groups, 0),
            "two folders sit right under the user's service, and a walk that may look at \
             {may} lists them where it may look at both and none where it may not, having \
             looked at {may}"
        );
    }
}

/// What the kernel is told and what the reviver says at a give-up
/// 285 MiB short under the user's service at `service`, on a kernel
/// that meets every ask.
fn asked_once(service: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let (mut reviver, heard) = asking(service, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// What the jobs slice gives where it counts 400 MiB as idle and no
/// group gives any, as an ask's line ends.
const OF_JOBS: &str = "so the jobs slice gave back 400 MiB of idle cache and 170 MiB more off \
                       cache and programs alike to bring it back.";

#[test]
fn a_walk_that_stopped_short_says_neither_that_no_group_may_be_asked_nor_that_each_has_little() {
    // The one group there is to ask holds more inside it than the
    // whole of what one ask's walk may weigh.
    let own = bare("stopped-short");
    holds(&own.0.join("jobs.slice"), 400 * MIB);
    holding(&own.0.join("agents.slice"), 8 * WHOLE, WIDEST);
    let (heard, said) = asked_once(&own.0);
    assert_eq!(
        heard,
        [cache("jobs.slice", 400 * MIB), plain(ASKED - 400 * MIB)],
        "the group the walk read no further into than its share is asked for none, and \
         the jobs slice for its idle cache by its own count before anything plain"
    );
    assert_eq!(
        said,
        [
            wider("agents.slice"),
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks{}, {OF_JOBS}",
                stopped_in("agents.slice")
            ),
        ],
        "of a group the walk didn't read whole, a line said that no group under the \
         user's service may be asked, which is said once and for good, or that each \
         group's cache reads as under a mebibyte: neither was read"
    );
}

#[test]
fn a_walk_that_runs_out_in_a_group_inside_one_asked_counts_all_of_the_one_asked_as_kept() {
    let own = service("stopped-inside");
    let agents = own.0.join("agents.slice");
    loose(&agents, 100 * MIB);
    // The one group inside it holds as many again as agents.slice
    // may spend, which the look at that group itself is one of.
    holding(&agents.join("work.slice"), 0, SHARE);
    loose(&own.0.join("background.slice"), 300 * MIB);
    let (heard, said) = asked_once(&own.0);
    assert_eq!(
        heard,
        [
            cache("background.slice", 300 * MIB),
            plain(ASKED - 300 * MIB)
        ],
        "a group whose share ran out in a group inside it was asked all the same, for \
         what it counts as idle less what the groups read inside it keep: what the one \
         not read to its end keeps isn't known and is in the count of each group over \
         it, so the group asked counts as kept whole, and the group after it is asked"
    );
    assert_eq!(
        said,
        [
            wider("agents.slice"),
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks{}, so \
                 background.slice gave back 300 MiB of idle cache above its floors and the \
                 jobs slice 270 MiB more off cache and programs alike to bring it back.",
                stopped_in("agents.slice")
            ),
        ],
        "the group right under the user's service is the one named, once and in the \
         ask's line, wherever inside it the walk stopped"
    );
}

#[test]
fn more_folders_right_under_the_users_service_than_a_walk_may_weigh_leave_no_group_asked() {
    let own = bare("crowded");
    holds(&own.0.join("jobs.slice"), 400 * MIB);
    // With the jobs slice's folder, one more than a walk looks at.
    for scope in 0..WIDEST {
        fs::create_dir(own.0.join(format!("run-{scope}.scope"))).unwrap();
    }
    loose(&own.0.join("agents.slice"), 8 * WHOLE);
    let (heard, said) = asked_once(&own.0);
    assert_eq!(
        heard,
        [cache("jobs.slice", 400 * MIB), plain(ASKED - 400 * MIB)],
        "where more folders sit right under the user's service than one ask's walk may \
         look at, which of them it would read is the folder's order's to say: no group \
         is asked, and the jobs slice is, by its own count, before anything plain"
    );
    assert_eq!(
        said,
        [
            format!(
                "The look at the groups under the user's service weighs no more than \
                 {WIDEST} at one ask, and more folders than that sit right under it, so at \
                 such an ask no group is asked for idle cache above its floors and the \
                 jobs slice is asked by its own count, which is said once."
            ),
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and more \
                 folders sit right under the user's service than the {WIDEST} one ask's \
                 look reads, which leaves idle cache to be asked of the jobs slice by its \
                 own count, {OF_JOBS}"
            ),
        ],
        "that the walk read no group is said once, and in the line of the ask"
    );
}

#[test]
fn a_group_later_by_name_that_holds_the_most_is_asked_first_whoever_covers_the_ask_before_it() {
    // What each group counts as idle, in MiB, in the order of their
    // names, and which is asked.
    let rows: [(&[u64], &str); 3] = [
        (&[600, 8192], "b.slice"),
        (&[200, 400, 8192], "c.slice"),
        (&[120, 120, 120, 120, 120, 8192], "f.slice"),
    ];
    for (idle, most) in rows {
        let own = service("most-of-all");
        let names = ["a", "b", "c", "d", "e", "f"];
        for (name, idle) in names.iter().zip(idle) {
            loose(&own.0.join(format!("{name}.slice")), idle * MIB);
        }
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        assert!(
            reviver.step(&laptop(23_044, 1), Instant::now()),
            "asked at once"
        );
        assert_eq!(
            *heard.lock().unwrap(),
            [cache(most, ASKED)],
            "the walk stopped at the groups that cover the 570 MiB wanted, first by name, \
             and asked those, with {most} unread though it holds 8 GiB: every group is \
             weighed at each ask and the one with the most is asked first, whichever \
             groups before it by name cover the ask between them"
        );
    }
}

#[test]
fn a_group_that_covers_the_ask_and_gives_none_of_it_has_the_group_after_it_asked_at_that_ask() {
    // The error the kernel answers each ask of agents.slice with, a
    // short answer and files open at once, and whether that leaves
    // the group alone at the ask after.
    for (kernel, alone) in [(11, true), (24, false)] {
        let own = service("covers-and-gives-none");
        // Each covers the ask alone, and agents.slice is first by
        // name where they hold the same.
        loose(&own.0.join("agents.slice"), 8 * WHOLE);
        loose(&own.0.join("background.slice"), 8 * WHOLE);
        let (mut reviver, heard) = asking(&own.0, &[], of_agents(move |_| failing(kernel)));
        let began = Instant::now();
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
        assert!(
            reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        let mut wanted = vec![
            cache("agents.slice", ASKED),
            cache("background.slice", ASKED),
        ];
        if !alone {
            wanted.push(cache("agents.slice", REST));
        }
        wanted.push(cache("background.slice", REST));
        assert_eq!(
            *heard.lock().unwrap(),
            wanted,
            "the group that covers the ask, first by name, gave none of it (error {kernel}), \
             and what it was asked for went to the jobs slice, off its programs, with \
             8 GiB of idle cache unread in the group after it by name: a group that \
             answers short, or whose write fails, is followed by the next at that same \
             ask, and at each ask after"
        );
    }
}

/// Makes a pipe at `path`, and says whether it did.
fn piped(path: &Path) -> bool {
    let made = std::process::Command::new("mkfifo").arg(path).status();
    made.is_ok_and(|made| made.success())
}

/// Makes the `memory.stat` of the group at `folder` a pipe, and
/// starts a thread that answers each read of it with what the file
/// said, having moved `clock` on by `takes` before the first alone.
/// A look at the groups reads that file of each group once and
/// writes nothing, so this is how a case has the look itself take
/// time. Says how many reads were answered, which the case holds
/// at one: a second read is timed by nothing here, and where the
/// pipe answered one read alone it held a second, and the build,
/// for good.
fn slow_to_weigh(folder: &Path, takes: Duration, clock: &Arc<Mutex<Instant>>) -> Arc<AtomicUsize> {
    let stat = folder.join("memory.stat");
    let said = fs::read(&stat).unwrap();
    fs::remove_file(&stat).unwrap();
    assert!(
        piped(&stat),
        "a pipe is made where the group's memory.stat was"
    );
    let clock = Arc::clone(clock);
    let reads = Arc::new(AtomicUsize::new(0));
    let answered = Arc::clone(&reads);
    std::thread::spawn(move || {
        let next = stat.with_extension("next");
        // Opening a pipe to write waits for a read to open it.
        while let Ok(mut pipe) = fs::OpenOptions::new().write(true).open(&stat) {
            if answered.fetch_add(1, Ordering::SeqCst) == 0 {
                *clock.lock().unwrap() += takes;
            }
            // A new pipe takes the file's place before this read is
            // answered, so a read after it waits on one this thread
            // opens next, never on the one it has done with. The
            // case's folder is gone once the case has ended.
            if !piped(&next) || fs::rename(&next, &stat).is_err() {
                return;
            }
            if pipe.write_all(&said).is_err() {
                return;
            }
        }
    });
    reads
}

#[test]
fn an_asks_line_says_how_long_the_look_at_the_groups_and_the_asks_took_where_either_was_slow() {
    // How long the look at the groups, each ask for cache alone and
    // the plain ask take, in milliseconds, what agents.slice holds
    // of idle cache in MiB, and what the line says of the time.
    let rows: [([u64; 3], u64, &str); 5] = [
        ([300, 0, 0], 8192, ", and the look at the groups took 0.3 s"),
        ([0, 500, 0], 8192, ", and the asks took 0.5 s"),
        (
            [300, 1200, 0],
            8192,
            ", and the look at the groups took 0.3 s and the asks 1.2 s",
        ),
        ([100, 100, 0], 8192, ""),
        ([0, 0, 400], 100, ", and the asks took 0.4 s"),
    ];
    for ([look, for_cache, plainly], idle, took) in rows {
        let own = service("slow");
        loose(&own.0.join("agents.slice"), idle * MIB);
        let began = Instant::now();
        // The clock moves by what happens and by nothing else: the
        // look's one read of the group's memory.stat, and the
        // kernel's answer to each write.
        let clock = Arc::new(Mutex::new(began));
        let agents = own.0.join("agents.slice");
        let reads = slow_to_weigh(&agents, Duration::from_millis(look), &clock);
        let (moved, read) = (Arc::clone(&clock), Arc::clone(&clock));
        let slow: Answer = Box::new(move |_, words| {
            let for_cache_alone = words.ends_with("swappiness=0");
            let takes = if for_cache_alone { for_cache } else { plainly };
            *moved.lock().unwrap() += Duration::from_millis(takes);
            Ok(())
        });
        let (mut reviver, _) = asking(&own.0, &[], slow);
        reviver.slice.clock = Box::new(move || *read.lock().unwrap());
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
        assert_eq!(
            reads.load(Ordering::SeqCst),
            1,
            "the look read agents.slice's memory.stat this many times, where this case \
             times one read: the pipe that stands for that file moves the clock at its \
             first read alone, so a look that reads the file again has to be given the \
             time of each read here before these lines hold of it"
        );
        let gave = match idle {
            100 => {
                "agents.slice gave back 100 MiB of idle cache above its floors and the jobs \
                 slice 470 MiB more off cache and programs alike"
            }
            _ => "agents.slice gave back 570 MiB of idle cache above its floors",
        };
        assert_eq!(
            reviver.said,
            [format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks{took}, so {gave} \
                 to bring it back."
            )],
            "the ask's line says how long the look at the groups took before the first \
             write, and how long the writes after it, the plain one among them, each \
             where it was over a tenth of a second and neither where it was not: here \
             the look took {look} ms, the ask for cache {for_cache} and the plain one \
             {plainly}, on a clock that only they move"
        );
    }
}
