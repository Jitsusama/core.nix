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
        refused(daemons, "notes", &kinds[..1]),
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
fn a_refusal_names_fewer_where_four_would_pass_its_letters() {
    let kinds = names(16, 32);
    let of = "a".repeat(32);
    let asked = ["z".repeat(32)];
    let why = refused(vec![daemon(&of, &kinds)], &of, &asked);
    assert!(
        why.len() <= LETTERS,
        "a refusal of 16 kinds of 32 letters runs {} letters, past {LETTERS}: {why}",
        why.len()
    );
    let named = kinds[..3].join(", ");
    assert!(
        why.ends_with(&format!("it reads of it: {named} and 13 more")),
        "three kinds named where four would pass {LETTERS} letters, and the rest counted: {why}"
    );
}
