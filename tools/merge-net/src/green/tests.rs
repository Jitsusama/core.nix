//! What the net says of a green head, case by case.

use std::fs;

use serde_json::json;

use super::*;
use crate::state::Scratch;

mod aside;
mod kept;

fn names(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

/// What the net has said, as its log keeps it.
fn said(state: &State) -> String {
    fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default()
}

/// A round begins at `head`, handing `behind`.
fn begins(state: &State, head: &str, behind: &str) {
    handed(state, head, &names(behind));
}

/// The round at `head` passes, having run `ran` itself and handed
/// `behind`, where main keeps nothing out.
fn passes(state: &State, head: &str, behind: &str, ran: &str) {
    passed_round(state, head, (&names(behind), &names(ran)), &|_| Vec::new());
}

/// A round at `head` from its start to its pass.
fn round(state: &State, head: &str, behind: &str, ran: &str) {
    begins(state, head, behind);
    passes(state, head, behind, ran);
}

/// The round at `head` failed as a build from before 18 December
/// left it where a folder's gate was unpassed: off the chain, since
/// the next round compared with the base before it and not with
/// this head. No round ends so now, and a file kept from then may
/// hold one.
fn failed_aside(state: &State, head: &str) {
    change(state, |kept| {
        let at = kept.at(head);
        kept.waits[at].dead = true;
        Vec::new()
    });
}

#[test]
fn a_test_that_ends_before_its_round_does_is_counted_when_the_round_passes() {
    // A test is handed as its round begins and runs beside it, so
    // most pass before the round's last test: a wait begun only as
    // the round passed would never hear them.
    let state = Scratch::named("green-heard-first");
    begins(&state, "h", "vm-long vm-longer");
    heard(&state, "h", "vm-long", Came::Passed);
    heard(&state, "h", "vm-longer", Came::Passed);
    assert_eq!(
        (newest(&state).as_deref(), said(&state).contains("green")),
        (None, false),
        "a head was green by the tests behind its round before the round passed"
    );
    passes(&state, "h", "vm-long vm-longer", "vm-a");
    let log = said(&state);
    let line = "h is green: its round passed, and what ran long behind it passed there too: \
                vm-long, vm-longer";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (Some("h"), true),
        "a round that passed after the tests behind it did left its head unsaid: {log}"
    );
}

#[test]
fn a_head_waits_on_every_test_behind_its_round() {
    let state = Scratch::named("green-every-test");
    round(&state, "h", "vm-long vm-longer", "vm-a");
    heard(&state, "h", "vm-longer", Came::Passed);
    assert_eq!(
        (newest(&state).as_deref(), said(&state).contains("is green")),
        (None, false),
        "a head was green with a test still running behind its round"
    );
    heard(&state, "h", "vm-long", Came::Passed);
    assert_eq!(newest(&state).as_deref(), Some("h"), "{}", said(&state));
}

#[test]
fn a_head_with_nothing_behind_it_waits_on_what_runs_behind_a_round_before_it() {
    // A round runs only what its head moved. On 14 December a head
    // whose round ran nothing long would have been said green while
    // vm-desktop-looks, behind the round before it, went on to fail.
    let state = Scratch::named("green-waits-on-before");
    round(&state, "g", "vm-long", "vm-a");
    round(&state, "j", "", "vm-b");
    let log = said(&state);
    let waits = "j isn't said green before these, which its round didn't run and which run \
                 behind rounds before it, end there: vm-long";
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains(waits),
            log.contains("is green")
        ),
        (None, true, false),
        "a head was green while a test its round didn't run still ran at a head before \
         it: {log}"
    );
    heard(&state, "g", "vm-long", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("j is green: its round passed, and nothing ran behind it"),
            log.contains("g is green")
        ),
        (Some("j"), true, false),
        "the newest head wasn't the one said green once the test before it passed: {log}"
    );
}

#[test]
fn a_green_never_moves_back_to_a_head_before_it() {
    let state = Scratch::named("green-never-back");
    round(&state, "g", "vm-long vm-longer", "vm-a");
    round(&state, "j", "vm-long vm-longer", "vm-b");
    heard(&state, "j", "vm-long", Came::Passed);
    heard(&state, "j", "vm-longer", Came::Passed);
    assert_eq!(newest(&state).as_deref(), Some("j"), "{}", said(&state));
    // The older head's runs end late, after the newer head is green.
    heard(&state, "g", "vm-long", Came::Passed);
    heard(&state, "g", "vm-longer", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (newest(&state).as_deref(), log.contains("g is green")),
        (Some("j"), false),
        "a green moved back to an older head: {log}"
    );
}

#[test]
fn a_head_that_ran_a_test_itself_waits_on_no_older_run_of_it() {
    let state = Scratch::named("green-own-run");
    round(&state, "g", "vm-long", "vm-a");
    // The next head's round runs the test itself: it is judged
    // there, whatever it comes to behind the round before.
    round(&state, "j", "", "vm-long");
    assert_eq!(newest(&state).as_deref(), Some("j"), "{}", said(&state));
}

#[test]
fn a_test_that_breaks_behind_a_round_takes_each_later_head_that_didnt_run_it() {
    let state = Scratch::named("green-broke-before");
    round(&state, "g", "vm-long", "vm-a");
    round(&state, "j", "", "vm-b");
    broke(&state, "g", "vm-long", Broke::Failed);
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("g isn't green: vm-long failed there twice"),
            log.contains("j isn't green: vm-long failed twice at g, and its round didn't run it")
        ),
        (None, true, true),
        "a test that failed behind a round left a later head that didn't run it unsaid: {log}"
    );
    // A round that passes after it, without the test, is no greener.
    round(&state, "k", "", "vm-c");
    let log = said(&state);
    let unrun = "k isn't green: its round passed without running what is broken and hasn't \
                 passed since: vm-long (failed twice at g)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(unrun)),
        (None, true),
        "a round that passed without a broken test made its head green: {log}"
    );
    // The test passes at a later head, which mends it.
    round(&state, "m", "vm-long", "vm-d");
    heard(&state, "m", "vm-long", Came::Passed);
    assert_eq!(newest(&state).as_deref(), Some("m"), "{}", said(&state));
    round(&state, "n", "", "vm-e");
    assert_eq!(newest(&state).as_deref(), Some("n"), "{}", said(&state));
}

#[test]
fn a_test_that_breaks_in_a_round_is_said_once_and_kept_past_it() {
    // A stall makes no hold, so nothing else keeps it past its round.
    let state = Scratch::named("green-broke-in-round");
    begins(&state, "h", "");
    broke(&state, "h", "vm-a", Broke::Stalled);
    failed_round(&state, "h", (&[], &[]));
    let log = said(&state);
    assert_eq!(
        (
            log.matches("h isn't green").count(),
            log.contains("h isn't green: vm-a stalled there twice")
        ),
        (1, true),
        "a head that isn't green was said so other than once, with why: {log}"
    );
    round(&state, "j", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-a (stalled twice at h)")
        ),
        (None, true),
        "a test that stalled in a round was forgotten by the next round's pass: {log}"
    );
    // The round that runs it, and passes, forgets it.
    round(&state, "k", "", "vm-a");
    assert_eq!(newest(&state).as_deref(), Some("k"), "{}", said(&state));
}

#[test]
fn a_round_that_fails_leaves_its_head_unsaid_whatever_passes_behind_it() {
    let state = Scratch::named("green-failed-round");
    begins(&state, "h", "vm-long");
    failed_round(&state, "h", (&[], &[]));
    failed_round(&state, "h", (&[], &[]));
    heard(&state, "h", "vm-long", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.matches("h isn't green: its round failed").count()
        ),
        (None, 1),
        "a head whose round failed was green, or said not green other than once: {log}"
    );
}

#[test]
fn a_hold_on_a_test_the_round_didnt_run_keeps_its_head_from_green() {
    let state = Scratch::named("green-held");
    let hold = json!({ "test": "vm-held", "bad": "m", "since": "s", "failed_at": "m" });
    // The file is there before the hold is: a hold made since is read
    // as the round passes.
    begins(&state, "e", "");
    state.set_hold(&hold).unwrap();
    round(&state, "h", "", "vm-a");
    let log = said(&state);
    let unrun = "h isn't green: its round passed without running what is broken and hasn't \
                 passed since: vm-held (a hold stands on it)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(unrun)),
        (None, true),
        "a head was green with a hold on a test its round didn't run: {log}"
    );
    // A round that ran it passed it.
    round(&state, "j", "", "vm-held");
    assert_eq!(newest(&state).as_deref(), Some("j"), "{}", said(&state));
}

#[test]
fn a_test_main_keeps_out_or_drops_is_broken_no_more() {
    let state = Scratch::named("green-gone");
    begins(&state, "g", "");
    broke(&state, "g", "vm-a", Broke::Failed);
    begins(&state, "j", "");
    let gone = |asked: &[String]| {
        asked
            .iter()
            .filter(|test| *test == "vm-a")
            .cloned()
            .collect()
    };
    passed_round(&state, "j", (&[], &names("vm-b")), &gone);
    assert_eq!(newest(&state).as_deref(), Some("j"), "{}", said(&state));
}

#[test]
fn a_pass_at_an_older_head_mends_no_break_at_a_newer_one() {
    let state = Scratch::named("green-old-pass");
    round(&state, "f", "vm-long", "vm-a");
    begins(&state, "g", "vm-long");
    broke(&state, "g", "vm-long", Broke::Failed);
    // The older head's run ends late, and passes: it is green, and
    // the test is broken still.
    heard(&state, "f", "vm-long", Came::Passed);
    assert_eq!(newest(&state).as_deref(), Some("f"), "{}", said(&state));
    round(&state, "k", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-long (failed twice at g)")
        ),
        (Some("f"), true),
        "a pass at an older head mended a test that broke at a newer one: {log}"
    );
}

#[test]
fn a_test_that_passes_in_a_round_that_fails_is_broken_no_more() {
    // A stall makes no hold, so only a head that moves the test runs
    // it again: g mends it, in a round another test fails.
    let state = Scratch::named("green-mended-in-failed");
    begins(&state, "f", "");
    broke(&state, "f", "vm-t", Broke::Stalled);
    begins(&state, "g", "");
    failed_round(&state, "g", (&names("vm-t"), &[]));
    round(&state, "m", "", "vm-b");
    assert_eq!(newest(&state).as_deref(), Some("m"), "{}", said(&state));
}

#[test]
fn a_test_no_builder_took_in_a_round_that_failed_is_kept_as_unheard() {
    // The next round compares with g, so nothing runs vm-b again
    // until a head moves it.
    let state = Scratch::named("green-unsent-in-failed");
    begins(&state, "g", "");
    failed_round(&state, "g", (&[], &names("vm-b")));
    round(&state, "k", "", "vm-a");
    let log = said(&state);
    let line = "k isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-b (nothing was heard of it at g)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a test no builder took in a round that failed was forgotten: {log}"
    );
    round(&state, "m", "", "vm-b");
    assert_eq!(newest(&state).as_deref(), Some("m"), "{}", said(&state));
}

#[test]
fn a_check_that_no_longer_evaluates_keeps_its_head_from_green() {
    let state = Scratch::named("green-unread-check");
    unread(&state, "h", &names("vm-b"));
    round(&state, "h", "", "vm-a");
    round(&state, "k", "", "vm-c");
    let log = said(&state);
    let line = "k isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-b (no longer evaluates at h)";
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("h isn't green: vm-b no longer evaluates there"),
            log.contains(line)
        ),
        (None, true, true),
        "a head where a check no longer evaluates was green, or the next was: {log}"
    );
    // Mended, it is moved, and the round that runs it forgets it.
    round(&state, "m", "", "vm-b");
    assert_eq!(newest(&state).as_deref(), Some("m"), "{}", said(&state));
}

#[test]
fn a_failure_main_keeps_out_is_named_and_not_said_passed() {
    let state = Scratch::named("green-kept-out");
    round(&state, "h", "vm-kept vm-long", "vm-a");
    heard(&state, "h", "vm-kept", Came::KeptOut);
    heard(&state, "h", "vm-long", Came::Passed);
    let log = said(&state);
    let line = "h is green: its round passed, and what ran long behind it passed there too: \
                vm-long; failed there twice, and kept out by main: vm-kept";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (Some("h"), true),
        "a failure main keeps out was said as a pass, or not named: {log}"
    );
    round(&state, "j", "vm-kept", "vm-b");
    heard(&state, "j", "vm-kept", Came::KeptOut);
    let log = said(&state);
    let line = "j is green: its round passed; failed there twice, and kept out by main: vm-kept";
    assert!(log.contains(line), "{log}");
}

#[test]
fn a_round_begun_again_keeps_what_its_head_heard() {
    // A round no builder took a test of is begun again at its head.
    let state = Scratch::named("green-begun-again");
    begins(&state, "h", "vm-long vm-longer");
    heard(&state, "h", "vm-long", Came::Passed);
    round(&state, "h", "vm-long vm-longer vm-longest", "vm-a");
    heard(&state, "h", "vm-longer", Came::Passed);
    assert_eq!(newest(&state).as_deref(), None, "{}", said(&state));
    heard(&state, "h", "vm-longest", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("passed there too: vm-long, vm-longer, vm-longest")
        ),
        (Some("h"), true),
        "a round begun again lost, or asked again, what its head had heard: {log}"
    );
    // And one begun again at the green head says nothing twice.
    round(&state, "h", "", "vm-a");
    let log = said(&state);
    assert_eq!(log.matches("h is green").count(), 1, "{log}");
}

#[test]
fn only_the_newest_heads_are_waited_on() {
    // A run no builder took is never heard of at its head.
    let state = Scratch::named("green-trim");
    for at in 0..KEPT {
        round(&state, &format!("h{at}"), &format!("vm-{at}"), "vm-a");
    }
    let unheard = "of which nothing was heard";
    assert!(!said(&state).contains(unheard), "{}", said(&state));
    round(&state, "h8", "vm-8", "vm-a");
    let log = said(&state);
    let line = "h1 isn't said green: its round didn't run vm-0, of which nothing was heard \
                from behind the round at h0";
    // The newest head's round still ran as h0 was let go, so it is
    // told at its pass, by what is kept as unheard.
    let newest_told = "h8 isn't green: its round passed without running what is broken and \
                       hasn't passed since: vm-0 (nothing was heard of it at h0)";
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains(line),
            log.matches(unheard).count(),
            log.contains(newest_told)
        ),
        (None, true, KEPT - 1, true),
        "a head let go with a test unheard left the heads that waited on it waiting: {log}"
    );
    // Its own test passing makes no such head green.
    heard(&state, "h1", "vm-1", Came::Passed);
    assert_eq!(newest(&state).as_deref(), None, "{}", said(&state));
}

#[test]
fn a_file_that_cant_be_read_is_begun_again_and_said() {
    let state = Scratch::named("green-unread");
    fs::write(path(&state), "{").unwrap();
    begins(&state, "h", "");
    let unread = "green.json can't be read, so what the net kept of its green head is begun \
                  again from the runs it still keeps behind rounds";
    assert!(said(&state).contains(unread), "{}", said(&state));
    passes(&state, "h", "", "vm-a");
    assert_eq!(newest(&state).as_deref(), Some("h"), "{}", said(&state));
    // A part that reads as something else is no head waiting on
    // nothing.
    let kept = json!({ "green": "h", "waits": [{ "head": "j", "round": true }], "broken": [] });
    fs::write(path(&state), kept.to_string()).unwrap();
    heard(&state, "j", "vm-long", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("`behind` is no list of words")
        ),
        (None, true),
        "a wait that didn't read whole was taken for a head that waits on nothing: {log}"
    );
}

#[test]
fn a_file_that_cant_be_written_is_said() {
    let state = Scratch::named("green-unwritten");
    fs::create_dir_all(path(&state)).unwrap();
    round(&state, "h", "", "vm-a");
    let log = said(&state);
    let unwritten = "green.json can't be written, so what the net just said of a head is kept in \
                     memory alone until a write lands";
    assert_eq!(
        (log.contains(unwritten), log.contains("h is green")),
        (true, false),
        "a green that could be kept nowhere was said, or the file's fault wasn't: {log}"
    );
    // Once a write lands the green withheld is said, and said once.
    fs::remove_dir(path(&state)).unwrap();
    begins(&state, "j", "");
    begins(&state, "k", "");
    let log = said(&state);
    assert_eq!(
        (newest(&state).as_deref(), log.matches("h is green").count()),
        (Some("h"), 1),
        "a green withheld for a write wasn't said once the write landed: {log}"
    );
}

#[test]
fn a_head_begun_after_a_head_was_let_go_waits_on_its_test_still() {
    // The test behind h0 is never heard of. Eight heads later h0 is
    // let go, and the head begun after that knows of the test still.
    let state = Scratch::named("green-trim-later");
    round(&state, "h0", "vm-0", "vm-a");
    for at in 1..=KEPT {
        round(&state, &format!("h{at}"), "", "vm-a");
    }
    round(&state, "h9", "", "vm-b");
    let log = said(&state);
    let line = "h9 isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-0 (nothing was heard of it at h0)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a head begun after a head was let go forgot the test still unheard there: {log}"
    );
    // Heard at last, at the head it ran at, it is unheard no more.
    heard(&state, "h0", "vm-0", Came::Passed);
    round(&state, "h10", "", "vm-b");
    assert_eq!(newest(&state).as_deref(), Some("h10"), "{}", said(&state));
}

#[test]
fn a_break_at_a_head_let_go_makes_it_no_newer_head() {
    // g ran both tests itself and is green, which lets f go while
    // its own runs of them go on.
    let state = Scratch::named("green-broke-let-go");
    round(&state, "f", "vm-long vm-other", "vm-a");
    round(&state, "g", "", "vm-long vm-other");
    assert_eq!(newest(&state).as_deref(), Some("g"), "{}", said(&state));
    begins(&state, "j", "vm-long");
    broke(&state, "j", "vm-long", Broke::Failed);
    // f's runs end late: one breaks, which g's own pass outlives,
    // and one passes, which mends nothing that broke at j.
    broke(&state, "f", "vm-other", Broke::Failed);
    heard(&state, "f", "vm-long", Came::Passed);
    round(&state, "k", "", "vm-b");
    let log = said(&state);
    let line = "k isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-long (failed twice at j)\n";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (Some("g"), true),
        "a break at a head let go made it the newest head, or outlived a later pass: {log}"
    );
}

#[test]
fn a_net_that_begins_from_nothing_waits_on_what_still_runs_behind_rounds() {
    // The file is new with this build, or was unreadable; a run the
    // settler keeps from before goes on at its old head.
    for (name, kept) in [
        ("green-begun-absent", None),
        ("green-begun-unread", Some("{")),
    ] {
        let state = Scratch::named(name);
        let job = json!({
            "kind": "trail", "base": "e", "head": "g", "test": "vm-long", "beside": []
        });
        fs::create_dir_all(state.root.join("settling")).unwrap();
        fs::write(state.root.join("settling/vm-long.json"), job.to_string()).unwrap();
        if let Some(kept) = kept {
            fs::write(path(&state), kept).unwrap();
        }
        round(&state, "j", "", "vm-b");
        let log = said(&state);
        let line = "j isn't said green before these, which its round didn't run and which run \
                    behind rounds before it, end there: vm-long";
        assert_eq!(
            (newest(&state).as_deref(), log.contains(line)),
            (None, true),
            "a net begun from nothing said a head green over a run still kept: {log}"
        );
        heard(&state, "g", "vm-long", Came::Passed);
        assert_eq!(newest(&state).as_deref(), Some("j"), "{}", said(&state));
    }
}

#[test]
fn a_test_heard_at_a_later_head_isnt_waited_on_at_an_earlier_one() {
    // The run behind g took j's head as j's round began, and j's
    // round failed by another test: g hears nothing, and the test
    // passed at j all the same.
    let state = Scratch::named("green-heard-later");
    round(&state, "g", "vm-long", "vm-a");
    begins(&state, "j", "vm-long");
    failed_round(&state, "j", (&[], &[]));
    heard(&state, "j", "vm-long", Came::Passed);
    round(&state, "k", "", "vm-b");
    assert_eq!(newest(&state).as_deref(), Some("k"), "{}", said(&state));
}

#[test]
fn a_head_let_go_keeps_no_test_a_later_head_has_judged() {
    // The run behind g took j's head and passed there; every round
    // since failed, so g is let go as the oldest with the test still
    // unheard at its own head.
    let state = Scratch::named("green-trim-judged");
    round(&state, "g", "vm-long", "vm-a");
    begins(&state, "j", "vm-long");
    failed_round(&state, "j", (&[], &[]));
    heard(&state, "j", "vm-long", Came::Passed);
    for at in 0..KEPT {
        begins(&state, &format!("k{at}"), "");
        failed_round(&state, &format!("k{at}"), (&[], &[]));
    }
    round(&state, "m", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (newest(&state).as_deref(), log.contains("nothing was heard")),
        (Some("m"), false),
        "a test a later head judged was kept as unheard at a head let go: {log}"
    );
}

#[test]
fn a_head_an_older_build_left_off_the_chain_mends_and_judges_nothing_for_the_next() {
    // j's round failed with a folder's gate unpassed under a build
    // that kept its base then, so m was compared with g and built
    // g's tests: what passed at j says nothing of m.
    let state = Scratch::named("green-aside-break");
    begins(&state, "g", "");
    broke(&state, "g", "vm-t", Broke::Stalled);
    failed_round(&state, "g", (&[], &[]));
    begins(&state, "j", "vm-t");
    heard(&state, "j", "vm-t", Came::Passed);
    failed_aside(&state, "j");
    round(&state, "m", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-t (stalled twice at g)")
        ),
        (None, true),
        "a pass at a head the next round didn't compare with mended a break: {log}"
    );
    let state = Scratch::named("green-aside-wait");
    round(&state, "g", "vm-long", "vm-a");
    begins(&state, "j", "vm-long");
    heard(&state, "j", "vm-long", Came::Passed);
    failed_aside(&state, "j");
    round(&state, "m", "", "vm-b");
    let log = said(&state);
    let waits = "m isn't said green before these, which its round didn't run and which run \
                 behind rounds before it, end there: vm-long";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(waits)),
        (None, true),
        "a pass at a head the next round didn't compare with judged a test for it: {log}"
    );
}

#[test]
fn a_net_that_begins_from_nothing_keeps_what_a_hold_stands_on() {
    // The hold is read as the round passes, and a run at main's newer
    // head may clear it before then, which tells nothing of this head.
    let state = Scratch::named("green-begun-held");
    let hold = json!({ "test": "vm-t", "bad": "g", "since": "s", "failed_at": "g" });
    state.set_hold(&hold).unwrap();
    begins(&state, "j", "");
    state.clear_hold().unwrap();
    passes(&state, "j", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-t (failed twice at g)")
        ),
        (None, true),
        "a net begun from nothing forgot a held test once its hold was cleared: {log}"
    );
}

#[test]
fn a_break_that_cant_be_written_is_kept_until_a_write_lands() {
    use std::os::unix::fs::PermissionsExt;
    // A full disk, say: the folder takes no new file for one write.
    let state = Scratch::named("green-unwritten-break");
    begins(&state, "g", "");
    let shut = |mode| fs::set_permissions(&state.root, fs::Permissions::from_mode(mode));
    shut(0o555).unwrap();
    broke(&state, "g", "vm-x", Broke::Stalled);
    shut(0o755).unwrap();
    // Where nothing stops the write, as for root, the case holds
    // nothing: it says so and fails.
    assert!(
        said(&state).contains("green.json can't be written"),
        "the write this case shuts out landed, so it holds nothing: {}",
        said(&state)
    );
    failed_round(&state, "g", (&[], &[]));
    round(&state, "j", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-x (stalled twice at g)")
        ),
        (None, true),
        "a break said while the file couldn't be written was lost: {log}"
    );
}

#[test]
fn a_net_that_begins_from_nothing_keeps_a_failure_whose_search_still_runs() {
    // A test that failed twice has no hold until its search settles,
    // and the settler keeps the search from the moment it failed.
    let state = Scratch::named("green-begun-search");
    let job = json!({ "kind": "search", "base": "e", "head": "g", "test": "vm-x" });
    fs::create_dir_all(state.root.join("settling")).unwrap();
    fs::write(state.root.join("settling/vm-x.json"), job.to_string()).unwrap();
    round(&state, "j", "", "vm-b");
    let log = said(&state);
    let line = "j isn't green: its round passed without running what is broken and hasn't \
                passed since: vm-x (failed twice at g)";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(line)),
        (None, true),
        "a net begun from nothing said a head green over a failure still searched: {log}"
    );
}

#[test]
fn a_head_let_go_frees_no_head_before_the_one_that_judged_its_test() {
    // m waits on what g moved. j moves it again and passes it, which
    // says nothing of m: m is between the two, and runs what g runs.
    let state = Scratch::named("green-trim-before-judged");
    round(&state, "g", "vm-long", "vm-a");
    round(&state, "m", "", "vm-b");
    begins(&state, "j", "vm-long");
    failed_round(&state, "j", (&[], &[]));
    heard(&state, "j", "vm-long", Came::Passed);
    for at in 0..KEPT - 2 {
        let behind = if at == 0 { "vm-y" } else { "" };
        begins(&state, &format!("k{at}"), behind);
        failed_round(&state, &format!("k{at}"), (&[], &[]));
    }
    heard(&state, "k0", "vm-y", Came::Passed);
    let log = said(&state);
    let unheard = "m isn't said green: its round didn't run vm-long, of which nothing was \
                   heard from behind the round at g";
    assert_eq!(
        (newest(&state).as_deref(), log.contains(unheard)),
        (None, true),
        "a head before the one that judged a let-go head's test was freed: {log}"
    );
}

#[test]
fn a_break_takes_no_head_past_one_that_still_runs_the_test() {
    // j runs the test behind its own round, so what it comes to
    // there is the word for m, whatever it came to at g.
    let state = Scratch::named("green-broke-before-a-run");
    round(&state, "g", "vm-long", "vm-a");
    round(&state, "j", "vm-long", "vm-b");
    round(&state, "m", "", "vm-c");
    broke(&state, "g", "vm-long", Broke::Failed);
    assert_eq!(newest(&state).as_deref(), None, "{}", said(&state));
    heard(&state, "j", "vm-long", Came::Passed);
    let log = said(&state);
    assert_eq!(
        (newest(&state).as_deref(), log.contains("m isn't green")),
        (Some("m"), false),
        "a break at an older head took a head past one still running the test: {log}"
    );
}

#[test]
fn a_break_at_an_older_head_is_outlived_by_a_later_rounds_pass() {
    let state = Scratch::named("green-broke-older");
    round(&state, "g", "vm-long", "vm-a");
    // j's round runs the test itself, and passes.
    round(&state, "j", "vm-other", "vm-long");
    broke(&state, "g", "vm-long", Broke::Failed);
    heard(&state, "j", "vm-other", Came::Passed);
    round(&state, "k", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("g isn't green: vm-long failed there twice")
        ),
        (Some("k"), true),
        "a break at an older head outlived a later round's pass of the test: {log}"
    );
}

#[test]
fn a_result_heard_before_its_test_is_handed_is_kept() {
    // A round begun again at its head hands a test its first round
    // ran itself; the run answers from the record at once, before
    // the hand names it.
    let state = Scratch::named("green-heard-unhanded");
    begins(&state, "h", "");
    heard(&state, "h", "vm-long", Came::Passed);
    round(&state, "h", "vm-long", "vm-a");
    assert_eq!(newest(&state).as_deref(), Some("h"), "{}", said(&state));
}
