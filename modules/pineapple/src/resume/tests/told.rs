//! What a resume of Joel's that a reader heard answers beside what it
//! ended, the stops it names that it didn't end and what it couldn't
//! read, and the lines the journal is told of it, so a resume that
//! ended none is seen to have been weighed.

use super::*;

/// A stop in shadow reaching `reach`, said at `said` on its platform's
/// clock.
fn said(id: &str, reach: &str, said: &str) -> Value {
    let mut one = stop(id, &[reach]);
    one["said_at"] = json!(said);
    one
}

/// What `ends` ended and left, each in its name's order, whatever
/// order the folder gave them in.
fn sorted(ends: Ends) -> (Vec<String>, Vec<String>) {
    let (mut ended, mut left) = (ends.ended, ends.left);
    ended.sort();
    left.sort();
    (ended, left)
}

/// Each of `ids`, owned.
fn ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn joels_resume_answers_beside_what_it_ended_each_stop_it_names_that_it_left() {
    const PULL: &str = "pr:example/shop#12";
    let mut live = said("live", "everything", "1700000000.000100");
    live["shadow"] = json!(false);
    let records = [
        said("before", "everything", "1700000000.000100"),
        said("after", "everything", "1700000099.000100"),
        stop("untimed", &["everything"]),
        live,
        said("pull-before", PULL, "1700000000.000100"),
        said("pull-after", PULL, "1700000099.000100"),
    ];
    let dir = folder("as-joel-left", &records);
    let resume = 1_700_000_050_000_000;
    let pull = as_joel(&dir, PULL, 1, resume, true).expect("resumes");
    assert_eq!(
        sorted(pull),
        (ids(&["pull-before"]), ids(&["pull-after"])),
        "a resume of one pull request answers the stop on it that it ended and, as \
         left, the one on it said after: no stop its scope doesn't name"
    );
    let all = as_joel(&dir, "all", 1, resume, true).expect("resumes");
    assert_eq!(
        sorted(all),
        (
            ids(&["before"]),
            ids(&["after", "live", "pull-after", "untimed"])
        ),
        "a resume of everything, in shadow, answers as left each stop said after it, \
         kept with no time to weigh, or standing for real, and not one resumed already"
    );
    let again = as_joel(&dir, "all", 1, resume, false).expect("resumes");
    assert_eq!(
        sorted(again),
        (ids(&["live"]), ids(&["after", "pull-after", "untimed"])),
        "and once it may end a live stop, that one is ended and the rest left"
    );
    let none = as_joel(&dir, "quest:QEST-A", 1, resume, false).expect("resumes");
    assert_eq!(
        none,
        Ends::default(),
        "a scope no standing stop reaches ends none and leaves none"
    );
}

#[test]
fn joels_resume_answers_what_of_the_stops_it_couldnt_read_and_claims_none_stands_of_no_such() {
    const AT: &str = "a-link";
    let dir = folder(
        "as-joel-unread",
        &[said("before", "everything", "1.000100")],
    );
    fs::create_dir(dir.join("held\n<3>forged.json")).expect("a folder in a record's place");
    let ends = as_joel(&dir, "quest:QEST-A", 1, 50_000_000, true);
    let unread = "the record held <3>forged: Is a directory (os error 21)";
    assert_eq!(
        ends.as_ref().ok().and_then(|ends| ends.unread.as_deref()),
        Some(unread),
        "a record that is there and can't be read is answered as unread, its name \
         made plain, by a resume whose scope names no stop that was read"
    );
    assert_eq!(
        told(&ends, "quest:QEST-A", true, AT),
        format!(
            "<5>a resume, in shadow, ended no stop (quest:QEST-A): {AT}; it couldn't read \
             {unread}, where a stop it names may stand"
        ),
        "and the journal isn't told none it names stands, which that read can't say"
    );
    let all = as_joel(&dir, "all", 1, 50_000_000, true);
    assert_eq!(
        told(&all, "all", true, AT),
        format!(
            "<5>a resume, in shadow, of before: {AT}; it couldn't read {unread}, where a \
             stop it names may stand"
        ),
        "a resume that ended a stop says what it couldn't read beside it"
    );
    let state = dir.parent().expect("the state folder");
    let file = state.join("no-folder");
    fs::write(&file, "").expect("a file where the stops' folder goes");
    let unlisted = as_joel(&file, "all", 1, 50_000_000, true);
    assert_eq!(
        told(&unlisted, "all", true, AT),
        format!(
            "<5>a resume, in shadow, ended no stop (all): {AT}; it couldn't read their \
             folder: Not a directory (os error 20), where a stop it names may stand"
        ),
        "a folder that can't be listed is said so, and no stop is said not to stand"
    );
}

#[test]
fn a_resume_naming_many_reaches_tells_a_few_that_ended_none_and_counts_the_rest() {
    const AT: &str = "a-link";
    let pull = |number: u64| Target::Pr {
        repo: Some("example/shop".to_owned()),
        number,
    };
    let records = [said("on-eleven", "pr:example/shop#11", "1.000100")];
    let dir = folder("as-joel-many", &records);
    let mut reaches: Vec<Target> = (1..=12).map(pull).collect();
    let lines = told_each(&dir, &reaches, (1, 50_000_000), true, AT);
    let quiet = |number: u64| {
        format!(
            "<5>a resume, in shadow, ended no stop (pr:example/shop#{number}), and none it \
             names stands: {AT}"
        )
    };
    let mut expected: Vec<String> = (1..=8).map(quiet).collect();
    expected.push(format!("<5>a resume, in shadow, of on-eleven: {AT}"));
    expected.push(format!(
        "<5>a resume, in shadow, ended no stop in 3 more of the reaches it names, each \
         weighed and not told one by one: {AT}"
    ));
    assert_eq!(
        lines, expected,
        "of twelve reaches, the first eight that ended no stop are told one by one, \
         the one past them that ended a stop is told all the same, and one last line \
         counts the three more that ended none"
    );
    reaches.truncate(8);
    let eight = told_each(&dir, &reaches, (1, 50_000_000), false, AT);
    let late = said("late", "pr:example/shop#99", "1.000100");
    fs::write(dir.join("late.json"), late.to_string()).expect("a stop kept since");
    reaches.push(Target::Everything);
    let nine = told_each(&dir, &reaches, (1, 50_000_000), false, AT);
    let again = told_each(&dir, &reaches, (1, 50_000_000), false, AT);
    let live = |scope: &str| {
        format!("<5>a resume of Joel's ended no stop ({scope}), and none it names stands: {AT}")
    };
    assert!(
        eight.len() == 8
            && eight[7] == live("pr:example/shop#8")
            && nine[..8] == eight[..]
            && nine[8..] == [format!("<5>Joel resumed late: {AT}")]
            && again[..8] == eight[..]
            && again[8..]
                == [format!(
                    "<5>a resume of Joel's ended no stop in 1 more of the reaches it names, \
                     each weighed and not told one by one: {AT}"
                )]
            && told_each(&dir, &[], (1, 50_000_000), true, AT).is_empty(),
        "eight reaches that ended none are each told and nothing is counted; a ninth, \
         of everything, ends a stop on another pull request and is told; said again, \
         it ends none and is counted and not told, in the words of a resume that may \
         end a live stop; and a resume of no reach tells nothing: {eight:?} {nine:?} \
         {again:?}"
    );
}

#[test]
fn what_a_resume_of_joels_came_to_is_told_in_one_line_even_where_it_ended_no_stop() {
    const AT: &str = "https://example.slack.com/archives/C1/p2";
    const PULL: &str = "pr:example/shop#12";
    let ends = |ended: &[&str], left: &[&str]| -> io::Result<Ends> {
        Ok(Ends {
            ended: ids(ended),
            left: ids(left),
            unread: None,
        })
    };
    let failed = Err(io::Error::other("the disk is full"));
    let said = [
        told(&ends(&["a", "b"], &[]), "all", true, AT),
        told(&ends(&["a"], &[]), "all", false, AT),
        told(&ends(&["a"], &["c", "d"]), "all", true, AT),
        told(&ends(&["a"], &["c"]), "all", false, AT),
        told(&ends(&[], &["c", "d"]), "all", true, AT),
        told(&ends(&[], &["c"]), PULL, false, AT),
        told(&ends(&[], &[]), PULL, true, AT),
        told(&ends(&[], &[]), "all", false, AT),
        told(&failed, "all", true, AT),
        told(&ends(&[], &[]), "branch:o/n@x\u{1b}[2K\ry", true, AT),
    ];
    let expected = [
        format!("<5>a resume, in shadow, of a, b: {AT}"),
        format!("<5>Joel resumed a: {AT}"),
        format!("<5>a resume, in shadow, of a: {AT}; it didn't end: c, d"),
        format!("<5>Joel resumed a: {AT}; it didn't end: c"),
        format!("<5>a resume, in shadow, ended no stop (all): {AT}; it didn't end: c, d"),
        format!("<5>a resume of Joel's ended no stop ({PULL}): {AT}; it didn't end: c"),
        format!("<5>a resume, in shadow, ended no stop ({PULL}), and none it names stands: {AT}"),
        format!("<5>a resume of Joel's ended no stop (all), and none it names stands: {AT}"),
        format!("<3>couldn't resume what Joel named (all): {AT}: the disk is full"),
        format!(
            "<5>a resume, in shadow, ended no stop (branch:o/n@x [2K y), and none it names \
             stands: {AT}"
        ),
    ];
    assert_eq!(
        said, expected,
        "the journal is told the stops a resume of Joel's ended as it ever was, beside \
         them those it names that it didn't end, and, where it ended none, that it \
         was weighed: for what, and whether any stop it names stands; one that failed \
         is named with its scope; and a scope's own words can't break the line"
    );
}
