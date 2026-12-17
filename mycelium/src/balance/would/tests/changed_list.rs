//! A count of one fewer across changes of the machines weighed: of
//! a machine that holds no session it stands, since each look's own
//! minute says it of that machine whatever was weighed beside it;
//! of one that holds sessions the watch earns its readings again,
//! and a look that says they stay as they are begins either anew.

use super::{Act, Pack, Packs, Verdict, Would, at, fewer, would};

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

// The first count a node made of a run machine ran to 780 of its
// 1,200 seconds and was dropped: home's pack said one fewer of the
// same idle machine at every look, but a machine left or joined
// those weighed three times in seven minutes, so the watch never
// had eight readings of one list, and the count is carried past
// seven such looks and no more. On a realm whose list changes
// every few minutes no machine would ever be stopped.
#[test]
fn a_machine_that_holds_no_session_is_counted_through_each_change_of_those_weighed() {
    let said = watched((0..=30).map(|minute| changing(minute, 0)));
    assert!(
        said[..29].iter().all(Option::is_none),
        "an act is said before twenty minutes of a count: {said:?}"
    );
    assert_eq!(
        said[29],
        Some(would(Act::Stop, Some("skiff"), 9)),
        "twenty minutes after the watch's tenth reading, each look saying one fewer of \
         skiff with no session, it isn't said to stop for the list having changed"
    );
}

// A machine just emptied is stopped twenty minutes after its last
// session left, and no later for the list having changed the minute
// they did: the looks that said one fewer of it while it held them
// are readings of the same machine to go.
#[test]
fn a_machine_emptied_as_the_list_changed_is_counted_from_the_look_its_sessions_left() {
    let held = (0..15).map(|_| beside("wren", 2));
    let emptied = (15..=35).map(|_| beside("kestrel", 0));
    let said = watched(held.chain(emptied));
    assert!(
        said[..35].iter().all(Option::is_none),
        "an act is said before twenty minutes without a session: {said:?}"
    );
    assert_eq!(
        said[35],
        Some(would(Act::Stop, Some("skiff"), 15)),
        "twenty minutes after its sessions left it isn't said to stop from that look"
    );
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

// A look whose own minute says they stay as they are is no reading
// of one fewer, whatever the list: the count begins again with the
// next look that says it.
#[test]
fn a_look_that_says_they_stay_begins_the_count_of_an_idle_machine_again() {
    let stay = |minute| Pack {
        verdict: Some(Verdict::AsIs),
        emptiest: None,
        ..changing(minute, 0)
    };
    let looks = (0..=41).map(|minute| {
        if minute == 20 {
            stay(minute)
        } else {
            changing(minute, 0)
        }
    });
    let said = watched(looks);
    assert!(
        said[..41].iter().all(Option::is_none),
        "the count ran on through a look that said they stay as they are: {said:?}"
    );
    assert_eq!(
        said[41],
        Some(would(Act::Stop, Some("skiff"), 21)),
        "twenty minutes after the look that said one fewer again, it isn't said from it"
    );
}
