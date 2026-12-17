//! A count of one fewer across changes of the machines weighed: of
//! a machine that holds no session it stands, since each look's own
//! minute says it of that machine whatever was weighed beside it;
//! of one that holds sessions the watch earns its readings again,
//! and a look that says they stay as they are begins either anew.

use super::{Pack, Packs, Would, at, fewer};

/// A look whose own minute says one fewer of skiff, which holds
/// `sessions`, weighed beside osprey, tern and `other`, as a
/// follower hands it to its watch: holding nothing yet.
fn beside(other: &str, sessions: usize) -> Pack {
    let mut weighed = vec!["osprey".to_owned(), "skiff".to_owned(), "tern".to_owned()];
    weighed.push(other.to_owned());
    weighed.sort();
    Pack {
        weighed,
        held: None,
        ..fewer("skiff", sessions)
    }
}

/// The look at `minute` of a realm whose machines weighed change
/// every third minute: skiff, which holds `sessions`, beside a
/// machine named for the stretch the minute falls in.
fn changing(minute: i64, sessions: usize) -> Pack {
    beside(&format!("wren-{}", minute / 3), sessions)
}

/// What a watch says it would do after each of `looks`, a minute
/// apart from noon, holding of each what its own readings give.
fn watched(looks: impl IntoIterator<Item = Pack>) -> Vec<Option<Would>> {
    let mut packs = Packs::default();
    (looks.into_iter().zip(0_i64..))
        .map(|(mut pack, minute)| {
            packs.hold(Some(&mut pack), &at(minute));
            pack.would
        })
        .collect()
}

// What moves sessions is held to more: one fewer of a machine that
// holds some is said of the machines its sessions would land on, so
// a list that keeps changing has its watch earn eight readings of
// each, and nothing is said to empty on twenty minutes of that.
#[test]
fn a_machine_that_holds_sessions_is_not_counted_through_a_list_that_keeps_changing() {
    let said = watched((0..=40).map(|minute| changing(minute, 2)));
    assert!(
        said.iter().all(Option::is_none),
        "a machine holding sessions is said to empty on readings of other lists: {said:?}"
    );
}
