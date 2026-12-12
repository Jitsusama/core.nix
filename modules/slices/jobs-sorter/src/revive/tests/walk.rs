//! What the look at the groups under the user's service costs before
//! an ask's first write, and what bounds it: how many groups one
//! ask's walk reads, where it stops, and what the ask's line says of
//! the time it took, with each line the reviver says held word for
//! word.

use super::cache::{ASKED, MIB};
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
fn the_walk_stops_once_the_groups_weighed_cover_the_ask() {
    // What each group counts as idle, in MiB, in the order of their
    // names, the last of them one whose floors can't be read, and
    // which are asked, in the order asked.
    let rows: [(&[u64], &[&str]); 3] = [
        (&[600, 8192], &["a.slice"]),
        (&[200, 400, 8192], &["b.slice", "a.slice"]),
        (
            &[150, 150, 150, 150, 8192],
            &["a.slice", "b.slice", "c.slice", "d.slice"],
        ),
    ];
    for (idle, asked) in rows {
        let own = service("covered");
        let names = ["a.slice", "b.slice", "c.slice", "d.slice", "e.slice"];
        for (name, idle) in names.iter().zip(idle) {
            loose(&own.0.join(name), idle * MIB);
        }
        let last = own.0.join(names[idle.len() - 1]);
        fs::write(last.join("memory.low"), "soft\n").unwrap();
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        assert!(
            reviver.step(&laptop(23_044, 1), Instant::now()),
            "asked at once"
        );
        assert_eq!(
            reviver.said.len(),
            1,
            "the walk went on to a group past those that cover the ask, and read that its \
             floors can't be read: once the groups weighed so far, in the order of their \
             names, cover the 570 MiB wanted at four groups or fewer, no group after them \
             is read, whatever it holds: {:?}",
            reviver.said
        );
        let heard = heard.lock().unwrap();
        let told: Vec<&str> = heard.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            told, asked,
            "the groups asked are the first by name that cover the ask, the most first \
             among those, and nothing the plain way: {heard:?}"
        );
    }
}

#[test]
fn a_group_past_those_that_cover_the_ask_is_left_though_it_holds_the_most() {
    let own = service("covered-first");
    loose(&own.0.join("agents.slice"), 600 * MIB);
    loose(&own.0.join("background.slice"), 8 * WHOLE);
    let (mut reviver, heard) = asking(&own.0, &[], meets());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", ASKED)],
        "the group that covers the ask, first by name, is asked for it, and the group \
         after it is not weighed, though it holds more: the first that cover the ask are \
         asked, which trades asking the most of all first for a walk that reads fewer \
         groups before the first write"
    );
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
