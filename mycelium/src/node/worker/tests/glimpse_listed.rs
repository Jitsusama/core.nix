//! What a refusal of a glimpse lists of what its node was given: the
//! first four daemons or kinds, fewer where four would take it past
//! 240 letters, and how many more there are past those.

use std::path::PathBuf;

use crate::node::glimpse::{Daemon, Glimpses};

/// The most letters a refusal that lists names runs to.
const LETTERS: usize = 240;

/// A daemon named `name` that reads `kinds`, at a socket no case reads.
fn daemon(name: &str, kinds: &[String]) -> Daemon {
    Daemon {
        name: name.to_owned(),
        kinds: kinds.to_vec(),
        socket: PathBuf::from("/nowhere"),
    }
}

/// Why skiff's node, given `daemons`, refuses a glimpse of `of` for
/// `kinds`.
fn refused(daemons: Vec<Daemon>, of: &str, kinds: &[String]) -> String {
    match Glimpses::new(daemons).daemon("skiff", of, kinds) {
        Ok(daemon) => panic!("{of} was given, as {}", daemon.name),
        Err((_, why)) => why,
    }
}

/// `count` names, each `long` letters and told apart by its end.
fn names(count: usize, long: usize) -> Vec<String> {
    (1..=count)
        .map(|at| format!("{}{at:02}", "k".repeat(long - 2)))
        .collect()
}

#[test]
fn a_refusal_names_the_first_four_given_and_how_many_more() {
    let kinds = names(16, 3);
    let daemons = ["a", "b", "c", "d", "e", "f"]
        .map(|name| daemon(name, &kinds))
        .into();
    assert_eq!(
        refused(daemons, "notes", &["k01".to_owned()]),
        "skiff's node was given no daemon named notes to glimpse; it was given: a, b, c, d and 2 \
         more",
        "four daemons named, and the two past them counted"
    );
    let asked = ["k99".to_owned()];
    assert_eq!(
        refused(vec![daemon("a", &kinds)], "a", &asked),
        "skiff's node reads no k99 of its daemon a; it reads of it: k01, k02, k03, k04 and 12 more",
        "four kinds named, and the twelve past them counted"
    );
}

#[test]
fn a_refusal_names_all_four_given_and_counts_none() {
    let kinds = names(1, 3);
    let daemons = ["a", "b", "c", "d"].map(|name| daemon(name, &kinds)).into();
    assert_eq!(
        refused(daemons, "notes", &kinds),
        "skiff's node was given no daemon named notes to glimpse; it was given: a, b, c, d",
        "the four daemons named, with none past them to count"
    );
}

#[test]
fn a_refusal_names_fewer_daemons_where_four_would_pass_its_letters() {
    let kinds = names(1, 3);
    let given = names(16, 32);
    let daemons = given.iter().map(|name| daemon(name, &kinds)).collect();
    let of = "z".repeat(32);
    let why = refused(daemons, &of, &kinds);
    assert!(
        why.len() <= LETTERS,
        "a refusal of 16 daemons of 32 letters runs {} letters, past {LETTERS}: {why}",
        why.len()
    );
    let k = "k".repeat(30);
    assert!(
        why.ends_with(&format!("it was given: {k}01, {k}02, {k}03 and 13 more")),
        "three daemons named where four would pass {LETTERS} letters, and the rest counted: {why}"
    );
}

#[test]
fn a_refusal_names_fewer_kinds_where_four_would_pass_its_letters() {
    let kinds = names(16, 32);
    let of = "a".repeat(32);
    let asked = ["z".repeat(32)];
    let why = refused(vec![daemon(&of, &kinds)], &of, &asked);
    assert!(
        why.len() <= LETTERS,
        "a refusal of 16 kinds of 32 letters runs {} letters, past {LETTERS}: {why}",
        why.len()
    );
    let k = "k".repeat(30);
    assert!(
        why.ends_with(&format!("it reads of it: {k}01, {k}02, {k}03 and 13 more")),
        "three kinds named where four would pass {LETTERS} letters, and the rest counted: {why}"
    );
}

// A daemon's name of 28 letters brings four names of 32 to exactly
// 240 letters, so the most a refusal runs to is reached and not passed.
#[test]
fn a_refusal_of_exactly_its_letters_names_all_four() {
    let kinds = names(1, 3);
    let given = names(16, 32);
    let daemons = given.iter().map(|name| daemon(name, &kinds)).collect();
    let of = "z".repeat(28);
    let why = refused(daemons, &of, &kinds);
    assert_eq!(
        why.len(),
        LETTERS,
        "a refusal of four names of 32 letters runs to its letters: {why}"
    );
    let k = "k".repeat(30);
    assert!(
        why.ends_with(&format!(
            "it was given: {k}01, {k}02, {k}03, {k}04 and 12 more"
        )),
        "four daemons named at exactly {LETTERS} letters, and the rest counted: {why}"
    );
}

// The longest refusal a node can say opens with a machine of 64
// letters, a daemon and a kind asked of 32, which leaves space for one
// kind of 32 and the count past it.
#[test]
fn the_longest_refusal_a_node_says_names_one_kind_and_counts_the_rest() {
    let kinds = names(16, 32);
    let machine = "m".repeat(64);
    let of = "a".repeat(32);
    let asked = ["z".repeat(32)];
    let why = match Glimpses::new(vec![daemon(&of, &kinds)]).daemon(&machine, &of, &asked) {
        Ok(daemon) => panic!("{} was asked a kind it isn't read of", daemon.name),
        Err((_, why)) => why,
    };
    let k = "k".repeat(30);
    assert_eq!(
        why,
        format!(
            "{machine}'s node reads no {} of its daemon {of}; it reads of it: {k}01 and 15 more",
            asked[0]
        ),
        "one kind named after the longest opening, and the fifteen past it counted"
    );
    assert!(
        why.len() <= LETTERS,
        "the longest refusal runs {} letters, past {LETTERS}",
        why.len()
    );
}
