//! A head no later one is compared with, as a build from before
//! 18 December left one whose round a folder's gate refused, and a
//! break kept in memory alone, case by case.

use super::*;

#[test]
fn what_is_broken_and_unwritten_is_asked_of_a_builder_all_the_same() {
    use std::os::unix::fs::PermissionsExt;
    let state = Scratch::named("green-unwritten-asked");
    begins(&state, "g", "");
    let shut = |mode| fs::set_permissions(&state.root, fs::Permissions::from_mode(mode));
    shut(0o555).unwrap();
    broke(&state, "g", "vm-x", Broke::Stalled);
    shut(0o755).unwrap();
    let asked = std::cell::RefCell::new(Vec::new());
    let gone = |tests: &[String]| {
        asked.borrow_mut().extend_from_slice(tests);
        Vec::new()
    };
    passed_round(&state, "j", (&[], &names("vm-b")), &gone);
    assert_eq!(
        *asked.borrow(),
        names("vm-x"),
        "a break kept in memory alone wasn't asked of a builder as the round passed"
    );
}

#[test]
fn a_break_reaches_past_a_head_off_the_chain_that_ran_its_test() {
    // j's round failed and kept its base, so m is compared with the
    // line a is on and not with j: vm-t passing at j judges nothing
    // for m, whose round didn't run it.
    let state = Scratch::named("green-break-past-aside");
    round(&state, "a", "vm-t", "vm-a");
    begins(&state, "j", "vm-t");
    failed_aside(&state, "j");
    round(&state, "m", "", "vm-b");
    broke(&state, "a", "vm-t", Broke::Failed);
    heard(&state, "j", "vm-t", Came::Passed);
    let log = said(&state);
    let line = "m isn't green: vm-t failed twice at a, and its round didn't run it";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a break stopped at a head no later one is compared with: {log}"
    );
}

#[test]
fn a_head_let_go_takes_those_past_a_head_off_the_chain_that_ran_its_test() {
    // h1 ran vm-0 too, in a round that failed and kept its base, so
    // it frees no later head of what h0 left unheard.
    let state = Scratch::named("green-trim-past-aside");
    round(&state, "h0", "vm-0", "vm-a");
    begins(&state, "h1", "vm-0");
    failed_aside(&state, "h1");
    for at in 2..=KEPT {
        round(&state, &format!("h{at}"), "", "vm-a");
    }
    heard(&state, "h1", "vm-0", Came::Passed);
    let log = said(&state);
    let line = "h2 isn't said green: its round didn't run vm-0, of which nothing was heard \
                from behind the round at h0";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a head let go freed the heads past one no later head is compared with: {log}"
    );
}

#[test]
fn a_pass_heard_at_a_head_let_go_that_kept_its_base_mends_nothing() {
    // h0's round failed and kept its base, so no later head is
    // compared with it: its test, heard of only after h0 is let go,
    // is judged for none of them.
    let state = Scratch::named("green-aside-let-go");
    begins(&state, "h0", "vm-0");
    failed_aside(&state, "h0");
    for at in 1..=KEPT {
        round(&state, &format!("h{at}"), "", "vm-a");
    }
    heard(&state, "h0", "vm-0", Came::Passed);
    round(&state, "h9", "", "vm-b");
    let log = said(&state);
    let line = "h9 isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-0 (nothing was heard of it at h0)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a pass at a head no later one is compared with freed a later head: {log}"
    );
}
