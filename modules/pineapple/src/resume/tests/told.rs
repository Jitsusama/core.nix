//! What a resume of Joel's that a reader heard answers beside what it
//! ended, the stops it names that it left, and the one line the journal
//! is told of it, so a resume that ended none is seen to have been
//! weighed.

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
fn what_a_resume_of_joels_came_to_is_told_in_one_line_even_where_it_ended_no_stop() {
    const AT: &str = "https://example.slack.com/archives/C1/p2";
    const PULL: &str = "pr:example/shop#12";
    let ends = |ended: &[&str], left: &[&str]| -> io::Result<Ends> {
        Ok(Ends {
            ended: ids(ended),
            left: ids(left),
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
    ];
    let expected = [
        format!("<5>a resume, in shadow, of a, b: {AT}"),
        format!("<5>Joel resumed a: {AT}"),
        format!("<5>a resume, in shadow, of a: {AT}; it left as they were: c, d"),
        format!("<5>Joel resumed a: {AT}; it left as they were: c"),
        format!("<5>a resume, in shadow, ended no stop (all): {AT}; it left as they were: c, d"),
        format!("<5>a resume of Joel's ended no stop ({PULL}): {AT}; it left as they were: c"),
        format!("<5>a resume, in shadow, ended no stop ({PULL}), and none it names stands: {AT}"),
        format!("<5>a resume of Joel's ended no stop (all), and none it names stands: {AT}"),
        "<3>couldn't resume what Joel named: the disk is full".to_owned(),
    ];
    assert_eq!(
        said, expected,
        "the journal is told the stops a resume of Joel's ended as it ever was, beside \
         them those it names that it left, and, where it ended none, that it was \
         weighed: for what, and whether any stop it names stands"
    );
}
