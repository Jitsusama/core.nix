//! What stays broken past the end of a round and past a head let
//! go, case by case.

use super::*;

/// The line a head's pass gives where `test` is still broken.
fn unmoved(head: &str, test: &str) -> String {
    format!(
        "{head} isn't green: its round passed without running what is broken and hasn't \
         passed since: {test}"
    )
}

#[test]
fn a_test_that_broke_behind_its_round_before_the_round_ended_stays_broken() {
    // A run behind a round may stall twice while the round still
    // runs: it has a result at the head then, and that result is no
    // pass for the round's end to mend by.
    let passed = Scratch::named("green-broke-before-pass");
    begins(&passed, "h", "vm-long");
    broke(&passed, "h", "vm-long", Broke::Stalled);
    passes(&passed, "h", "vm-long", "vm-a");
    round(&passed, "j", "", "vm-b");
    let failed = Scratch::named("green-broke-before-fail");
    begins(&failed, "h", "vm-long");
    broke(&failed, "h", "vm-long", Broke::Stalled);
    failed_round(&failed, "h", (&[], &[]));
    round(&failed, "j", "", "vm-b");
    let line = unmoved("j", "vm-long (stalled twice at h)");
    for state in [&passed, &failed] {
        let log = said(state);
        assert_eq!(
            (newest(state).as_deref(), log.contains(&line)),
            (None, true),
            "a break behind a round was forgotten as the round ended: {log}"
        );
    }
}

#[test]
fn a_test_unheard_at_two_heads_let_go_is_kept_at_the_later() {
    // h0 and h3 each handed vm-0 and neither heard of it. What h0's
    // run comes to, heard after both are let go, says nothing of
    // h3's, which is the later word.
    let state = Scratch::named("green-unheard-twice");
    for at in 0..12 {
        let behind = if at == 0 || at == 3 { "vm-0" } else { "" };
        round(&state, &format!("h{at}"), behind, "vm-a");
    }
    heard(&state, "h0", "vm-0", Came::Passed);
    round(&state, "h12", "", "vm-b");
    let log = said(&state);
    let line = unmoved("h12", "vm-0 (nothing was heard of it at h3)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (None, true),
        "a pass at the older of two heads let go freed a head of the later's run: {log}"
    );
}

#[test]
fn a_test_unheard_at_a_later_head_stays_there_as_an_older_head_is_let_go() {
    // No builder took vm-0 in h3's round, which is the later word of
    // it: h0, let go after with its own run unheard, takes nothing
    // back to itself, and a pass heard at h0 frees no head.
    let state = Scratch::named("green-unheard-later-stays");
    round(&state, "h0", "vm-0", "vm-a");
    for at in 1..=KEPT {
        let head = format!("h{at}");
        if at == 3 {
            begins(&state, &head, "");
            failed_round(&state, &head, (&[], &names("vm-0")));
        } else {
            round(&state, &head, "", "vm-a");
        }
    }
    heard(&state, "h0", "vm-0", Came::Passed);
    round(&state, "h9", "", "vm-b");
    let log = said(&state);
    let line = unmoved("h9", "vm-0 (nothing was heard of it at h3)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (None, true),
        "a test unheard at a later head was kept at an older one let go after: {log}"
    );
}

#[test]
fn a_later_run_on_the_chain_let_go_unheard_stands_over_an_older_break() {
    // vm-0 failed twice at h0 and h3's round handed it again. h3 is
    // let go with that run unheard, which is then the later word:
    // its pass, heard at last, mends the break.
    let state = Scratch::named("green-unheard-over-break");
    round(&state, "h0", "vm-0", "vm-a");
    broke(&state, "h0", "vm-0", Broke::Failed);
    for at in 1..12 {
        let behind = if at == 3 { "vm-0" } else { "" };
        round(&state, &format!("h{at}"), behind, "vm-a");
    }
    let log = said(&state);
    let line = unmoved("h11", "vm-0 (nothing was heard of it at h3)");
    assert!(
        log.contains(&line),
        "a later run let go unheard left the older break as the last word: {log}"
    );
    heard(&state, "h3", "vm-0", Came::Passed);
    round(&state, "h12", "", "vm-b");
    assert_eq!(
        newest(&state).as_deref(),
        Some("h12"),
        "a pass at the later head mended no break: {}",
        said(&state)
    );
}

#[test]
fn a_run_off_the_chain_let_go_unheard_leaves_an_older_break_standing() {
    // vm-0 failed twice at h0. h3 handed it again in a round that
    // failed and kept its base, so its run judges nothing: let go
    // unheard, it leaves the break as the word kept for the test.
    let state = Scratch::named("green-aside-under-break");
    round(&state, "h0", "vm-0", "vm-a");
    broke(&state, "h0", "vm-0", Broke::Failed);
    for at in 1..12 {
        let head = format!("h{at}");
        if at == 3 {
            begins(&state, &head, "vm-0");
            failed_aside(&state, &head, &[]);
        } else {
            round(&state, &head, "", "vm-a");
        }
    }
    let log = said(&state);
    let line = unmoved("h11", "vm-0 (failed twice at h0)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (None, true),
        "a run that judges nothing took the place of a break: {log}"
    );
}

#[test]
fn a_failure_main_keeps_out_at_a_head_let_go_mends_no_break_under_it() {
    // h3's run of vm-0, unheard as h3 is let go, stands over the
    // break at h0. It then fails where main's newest list keeps the
    // test out: no pass, so h12, whose list isn't asked here, isn't
    // green by it.
    let state = Scratch::named("green-kept-out-let-go");
    round(&state, "h0", "vm-0", "vm-a");
    broke(&state, "h0", "vm-0", Broke::Failed);
    for at in 1..12 {
        let behind = if at == 3 { "vm-0" } else { "" };
        round(&state, &format!("h{at}"), behind, "vm-a");
    }
    heard(&state, "h3", "vm-0", Came::KeptOut);
    round(&state, "h12", "", "vm-b");
    let log = said(&state);
    let line = unmoved("h12", "vm-0 (nothing was heard of it at h3)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (None, true),
        "a failure main keeps out mended a break as a pass does: {log}"
    );
}

#[test]
fn a_failure_main_keeps_out_at_a_head_still_kept_mends_no_break_before_it() {
    // h1 is green by main's list, which names the test it failed;
    // h2 ran nothing of it and its own list isn't asked here.
    let state = Scratch::named("green-kept-out-chain");
    round(&state, "h0", "vm-0", "vm-a");
    broke(&state, "h0", "vm-0", Broke::Failed);
    round(&state, "h1", "vm-0", "vm-a");
    heard(&state, "h1", "vm-0", Came::KeptOut);
    round(&state, "h2", "", "vm-b");
    let log = said(&state);
    let line = unmoved("h2", "vm-0 (failed twice at h0)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (Some("h1"), true),
        "a failure main keeps out mended a break as a pass does: {log}"
    );
}

#[test]
fn a_pass_heard_before_its_round_ends_mends_an_older_break_as_it_ends() {
    let state = Scratch::named("green-pass-before-end");
    round(&state, "h0", "vm-0", "vm-a");
    broke(&state, "h0", "vm-0", Broke::Failed);
    begins(&state, "h1", "vm-0");
    heard(&state, "h1", "vm-0", Came::Passed);
    assert_eq!(newest(&state).as_deref(), None, "{}", said(&state));
    passes(&state, "h1", "vm-0", "vm-a");
    assert_eq!(
        newest(&state).as_deref(),
        Some("h1"),
        "a pass heard before its round ended mended nothing at the end: {}",
        said(&state)
    );
}

#[test]
fn a_hold_that_names_no_head_it_failed_at_is_kept_at_the_merge_it_blames() {
    let state = Scratch::named("green-begun-held-bare");
    state
        .set_hold(&json!({ "test": "vm-t", "bad": "g" }))
        .unwrap();
    begins(&state, "j", "");
    state.clear_hold().unwrap();
    passes(&state, "j", "", "vm-b");
    let log = said(&state);
    let line = unmoved("j", "vm-t (failed twice at g)");
    assert_eq!(
        (newest(&state).as_deref(), log.contains(&line)),
        (None, true),
        "a net begun from nothing forgot a held test whose hold named no failing head: {log}"
    );
}
