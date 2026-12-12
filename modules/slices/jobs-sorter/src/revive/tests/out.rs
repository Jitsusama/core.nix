//! The groups under the user's service that an ask leaves out without
//! weighing them: one that refused a write for good, and one whose
//! floors or whose count of floors taken from can't be read, at the
//! walk or by its own write. What the line of each such ask says of
//! them, so that none reads as if a group not weighed had held too
//! little, with each line the reviver says held word for word.

use super::cache::{ASKED, MIB, REST, denied};
use super::rows::asked_at;
use super::stops::{failing, of_agents};
use super::wide::{Answer, asking, cache, in_turn, loose, meets, plain, service};
use super::*;
use crate::tests::OwnDir;

/// A user's service where `background.slice` holds half a mebibyte
/// of idle cache, so an ask that asks no group says how little the
/// groups it read hold, and the jobs slice counts none.
fn little_beside(name: &str) -> OwnDir {
    let own = service(name);
    loose(&own.0.join("background.slice"), MIB / 2);
    own
}

/// What an ask's line says of how little the groups it read hold,
/// where it left a group out and asked none, from the comma on.
const OTHERS: &str = ", and under a mebibyte of each other group's cache reads as surely idle \
                      above its floors";

/// What an ask's line says of groups whose files can't be read,
/// after their names.
const UNREAD: &str = ", whose idle cache above the floors or count of floors taken from can't \
                      be read";

/// The lines of a give-up's first two asks, a second apart, where no
/// group gives and the jobs slice counts no idle cache, each with
/// what it says first of a group left out, from the comma on.
fn plainly(first: &str, second: &str) -> [String; 2] {
    let little = format!(
        "{OTHERS}, and under a mebibyte of the jobs slice's cache reads as surely idle, so \
         the jobs slice gave back"
    );
    [
        format!(
            "kswapd gave up reclaiming, 285 MiB short of its high marks{first}{little} \
             570 MiB off cache and programs alike to bring it back."
        ),
        format!(
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB{second}{little} 453 MiB off cache and programs alike to bring it back."
        ),
    ]
}

#[test]
fn a_group_out_for_as_long_as_the_sorter_runs_is_named_in_the_line_of_each_ask_after() {
    let own = little_beside("out-refused");
    loose(&own.0.join("agents.slice"), 300 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], of_agents(|_| failing(13)));
    let lines = asked_at(&mut reviver, Instant::now(), &[0, 1]);
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 300 * MIB), plain(ASKED), plain(REST)],
        "the group that refuses for want of leave is asked once and no more"
    );
    let refused = io::Error::from_raw_os_error(13);
    assert_eq!(
        lines,
        plainly(
            &format!(", and agents.slice took no ask for 300 MiB of idle cache ({refused})"),
            ", and no ask is made of agents.slice until the sorter starts again"
        ),
        "the line of the ask after a group refused for good said under a mebibyte of each \
         group's cache reads as surely idle, of a group that holds 300 MiB and was not \
         read: the line said once of it may be weeks back, so each ask's own line names \
         the group left out and says «each other group's» of those it read"
    );
}

#[test]
fn a_group_that_cannot_be_read_at_the_walk_is_named_in_the_line_of_each_ask_that_leaves_it_out() {
    // Whether a second group can't be read, one that doesn't count
    // its floors taken from beside one whose floor is no count of
    // bytes, and what a line calls those left out.
    for (two, named) in [
        (false, "agents.slice"),
        (true, "agents.slice and extra.slice"),
    ] {
        let own = little_beside("out-unread");
        let agents = own.0.join("agents.slice");
        loose(&agents, 300 * MIB);
        fs::write(agents.join("memory.low"), "soft\n").unwrap();
        if two {
            let extra = own.0.join("extra.slice");
            loose(&extra, 300 * MIB);
            fs::write(extra.join("memory.events"), "high 0\nmax 0\n").unwrap();
        }
        let (mut reviver, heard) = asking(&own.0, &[], meets());
        let lines = asked_at(&mut reviver, Instant::now(), &[0, 1]);
        assert_eq!(
            *heard.lock().unwrap(),
            [plain(ASKED), plain(REST)],
            "a group that can't be read is asked for none"
        );
        let lead = format!(", and no ask is made of {named}{UNREAD}");
        assert_eq!(
            lines,
            plainly(&lead, &lead),
            "an ask's line said under a mebibyte of each group's cache reads as surely \
             idle, of {named}, which hold 300 MiB each and were not weighed: each ask's \
             own line names the groups it left out for files that can't be read, at the \
             ask that found them so and at each after, and says «each other group's» of \
             those it read"
        );
        assert_eq!(
            reviver.said.len(),
            3 + usize::from(two),
            "why each can't be read is said once, in a line of its own: {:?}",
            reviver.said
        );
    }
}

#[test]
fn a_group_that_cannot_be_read_by_its_own_write_is_named_in_the_line_of_that_ask() {
    // A file of agents.slice's and what it says by the group's own
    // write: a floor that is no count of bytes, and no count of
    // floors taken from.
    for (file, says) in [
        ("memory.low", "soft\n"),
        ("memory.events", "high 0\nmax 0\n"),
    ] {
        let own = little_beside("out-at-write");
        loose(&own.0.join("agents.slice"), 300 * MIB);
        // The group asked first, which holds the most: it is gone at
        // its write, and the kernel's answer spoils the file.
        loose(&own.0.join("shared.slice"), 400 * MIB);
        let spoils: Answer = Box::new(move |group, _| {
            if group.ends_with("shared.slice") {
                fs::write(group.with_file_name("agents.slice").join(file), says)?;
                failing(2)
            } else {
                Ok(())
            }
        });
        let (mut reviver, heard) = asking(&own.0, &[], spoils);
        let lines = asked_at(&mut reviver, Instant::now(), &[0, 1]);
        assert_eq!(
            *heard.lock().unwrap(),
            [
                cache("shared.slice", 400 * MIB),
                plain(ASKED),
                cache("shared.slice", 400 * MIB),
                plain(REST),
            ],
            "a group whose {file} can't be read by its own write is asked for none"
        );
        let lead = format!(", and no ask is made of agents.slice{UNREAD}");
        assert_eq!(
            lines,
            plainly(&lead, &lead),
            "the line of an ask said under a mebibyte of each group's cache reads as \
             surely idle, of a group weighed at 300 MiB whose {file} couldn't be read by \
             its own write: that ask's line names it, as the line of the ask after does, \
             which finds it so at the walk"
        );
    }
}

#[test]
fn a_jobs_slice_out_as_a_group_for_good_is_said_at_each_ask_to_be_asked_by_its_own_count() {
    let own = little_beside("out-jobs");
    loose(&own.0.join("jobs.slice"), 300 * MIB);
    // The kernel refuses the first ask, the one made of the jobs
    // slice as a group, for want of leave, and meets the rest.
    let (mut reviver, heard) = asking(&own.0, &[], in_turn(vec![denied()]));
    let lines = asked_at(&mut reviver, Instant::now(), &[0, 1]);
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("jobs.slice", 300 * MIB),
            cache("jobs.slice", 300 * MIB),
            plain(ASKED - 300 * MIB),
            cache("jobs.slice", 300 * MIB),
            plain(REST - 300 * MIB),
        ],
        "the jobs slice that refused as a group is asked by its own count at that ask \
         and the next, and as a group no more"
    );
    assert_eq!(
        lines[1],
        format!(
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, and no ask is made of the jobs slice as a group until the sorter \
             starts again, and it is asked by its own count all the same{OTHERS}, so the \
             jobs slice gave back 300 MiB of idle cache and 153 MiB more off cache and \
             programs alike to bring it back."
        ),
        "the line of an ask after the jobs slice refused as a group for good said under \
         a mebibyte of each group's cache reads as surely idle, the jobs slice's 300 MiB \
         among them: it says the jobs slice is left out as a group and, as the line \
         said once does, that it is asked by its own count all the same"
    );
}
