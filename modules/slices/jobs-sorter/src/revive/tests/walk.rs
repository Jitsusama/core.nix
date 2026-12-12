//! What the look at the groups under the user's service costs before
//! an ask's first write, and what bounds it: how many groups one
//! ask's walk reads, where it stops, and what the ask's line says of
//! the time it took, with each line the reviver says held word for
//! word.

use super::cache::{ASKED, MIB, REST};
use super::stops::{failing, of_agents};
use super::wide::{asking, cache, loose, meets, plain, service};
use super::*;

/// The most groups one ask's walk reads, which the trees here are
/// built to.
const WIDEST: usize = 512;

/// Makes `folder` a group with no floor whose own count is `idle`
/// bytes of idle cache, with so many `scopes` inside it that hold
/// none.
fn holding(folder: &Path, idle: u64, scopes: usize) {
    loose(folder, idle);
    for scope in 0..scopes {
        loose(&folder.join(format!("run-{scope}.scope")), 0);
    }
}

#[test]
fn a_walk_reads_no_more_groups_than_its_bound_and_counts_what_is_past_it_as_kept() {
    // How many groups agents.slice holds inside it, the group the
    // walk stops at, and what is asked of agents.slice, in MiB.
    for (scopes, stopped, asked) in [
        (WIDEST - 1, "background.slice", Some(100)),
        (WIDEST, "agents.slice", None),
    ] {
        let own = service("widest");
        holding(&own.0.join("agents.slice"), 100 * MIB, scopes);
        loose(&own.0.join("background.slice"), 300 * MIB);
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        let began = Instant::now();
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
        let mut wanted: Vec<_> = asked
            .map(|asked| cache("agents.slice", asked * MIB))
            .into_iter()
            .collect();
        wanted.push(plain(ASKED - asked.unwrap_or(0) * MIB));
        assert_eq!(
            *heard.lock().unwrap(),
            wanted,
            "one ask's walk read more than {WIDEST} groups, or asked for cache it didn't \
             reach: with {scopes} groups inside agents.slice the walk stops at {stopped}, \
             and that group and each after it by name is asked for none, what the walk \
             left unread counting as kept by a floor"
        );
        assert!(
            reviver.step(&laptop(23_044, 1), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        let stops: Vec<&String> = reviver
            .said
            .iter()
            .filter(|line| line.starts_with("The look at the groups"))
            .collect();
        assert_eq!(
            stops,
            [&format!(
                "The look at the groups under the user's service reads no more than \
                 {WIDEST} at one ask and stopped at {stopped}, so the idle cache of \
                 {stopped} and of each group after it by name counts as kept by a floor at \
                 such an ask and none of it is asked for, which is said once."
            )],
            "where the walk stopped is said once across two asks, naming the group"
        );
    }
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

#[test]
fn an_asks_line_says_how_long_the_look_at_the_groups_and_the_asks_took_where_either_was_slow() {
    // The clock is read as an ask begins, as the look at the groups
    // ends, before and after each ask for cache alone, and as the
    // last write is answered. What it says at each of those reads,
    // in milliseconds from the first, what agents.slice holds of
    // idle cache in MiB, and what the line says of the time.
    let rows: [([u64; 5], u64, &str); 5] = [
        (
            [0, 300, 300, 300, 300],
            8192,
            ", and the look at the groups took 0.3 s",
        ),
        ([0, 0, 0, 500, 500], 8192, ", and the asks took 0.5 s"),
        (
            [0, 300, 300, 1500, 1500],
            8192,
            ", and the look at the groups took 0.3 s and the asks 1.2 s",
        ),
        ([0, 100, 100, 200, 200], 8192, ""),
        ([0, 0, 0, 0, 400], 100, ", and the asks took 0.4 s"),
    ];
    for (reads, idle, took) in rows {
        let own = service("slow");
        loose(&own.0.join("agents.slice"), idle * MIB);
        let (mut reviver, _) = asking(&own.0, &[], meets());
        let began = Instant::now();
        let mut reads = reads.into_iter();
        reviver.slice.clock = Box::new(move || {
            let read = reads.next().expect("the clock is read five times an ask");
            began + Duration::from_millis(read)
        });
        assert!(reviver.step(&laptop(23_044, 1), began), "asked at once");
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
             write, and how long the writes after it, each where it was over a tenth of a \
             second and neither where it was not, so a slow walk is seen in the journal"
        );
    }
}
