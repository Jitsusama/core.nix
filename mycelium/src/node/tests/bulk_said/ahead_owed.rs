//! The tests of what a carry owes before any session is told, where
//! it takes a pass ahead of each first: nothing where it never said
//! so, each session once every one was judged, and nothing again
//! once they were taken, so a carry is judged a last time and made.

use crate::node::weighed::Owing;

#[test]
fn a_carry_that_takes_no_pass_first_owes_none_and_is_made_at_its_judging() {
    let mut first = Owing::default();

    assert_eq!(
        first.owes_ahead(["s-harbour"]),
        Ok(()),
        "a carry that never said it takes a pass first is refused for one"
    );
    assert_eq!(
        first.ahead_owed(),
        None,
        "a pass is owed that no carry asked"
    );
}

#[test]
fn a_carry_that_takes_a_pass_first_owes_one_of_each_session_judged_and_only_once() {
    let mut first = Owing::ahead_first();

    assert!(
        first.owes_ahead(["s-harbour", "s-moorage"]).is_err(),
        "a carry that takes a pass first goes on to tell its sessions with none taken"
    );
    assert_eq!(
        first.ahead_owed(),
        Some(vec!["s-harbour".to_owned(), "s-moorage".to_owned()]),
        "a pass is owed of other sessions than those judged, or in another order"
    );
    assert_eq!(first.ahead_owed(), None, "the same passes are owed twice");
    assert_eq!(
        first.owes_ahead(["s-harbour", "s-moorage"]),
        Ok(()),
        "a carry whose passes were taken is refused for them again, so it is never made"
    );
}

#[test]
fn a_carry_refused_before_its_sessions_were_all_judged_owes_no_pass_yet() {
    let mut first = Owing::ahead_first();

    assert_eq!(
        first.ahead_owed(),
        None,
        "a pass is owed of a carry no judging found it may make"
    );
    assert!(
        first.owes_ahead(["s-harbour"]).is_err(),
        "a carry asked what it owes before any judging takes no pass first after it"
    );
}
