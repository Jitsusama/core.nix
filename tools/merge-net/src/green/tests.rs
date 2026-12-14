//! What the net says of a green head, case by case.

use super::*;
use crate::state::Scratch;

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
    passed_round(state, head, (&names(behind), &names(ran)), &|_| false);
}

/// A round at `head` from its start to its pass.
fn round(state: &State, head: &str, behind: &str, ran: &str) {
    begins(state, head, behind);
    passes(state, head, behind, ran);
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
    failed_round(&state, "h");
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
    failed_round(&state, "h");
    failed_round(&state, "h");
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
    passed_round(&state, "j", (&[], &names("vm-b")), &|test| test == "vm-a");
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
fn a_break_at_mains_newest_head_counts_unless_the_round_ran_the_test() {
    let state = Scratch::named("green-newest-broke");
    begins(&state, "h", "");
    // The quick look at main's newest head, past the round's.
    broke(&state, "n", "vm-a", Broke::Failed);
    passes(&state, "h", "", "vm-a");
    assert_eq!(newest(&state).as_deref(), Some("h"), "{}", said(&state));
    round(&state, "k", "", "vm-b");
    let log = said(&state);
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains("vm-a (failed twice at n)")
        ),
        (Some("h"), true),
        "a round's pass at an older head mended a break at main's newest: {log}"
    );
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
    assert_eq!(
        (
            newest(&state).as_deref(),
            log.contains(line),
            log.matches(unheard).count()
        ),
        (None, true, KEPT),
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
                  again from nothing";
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
    let unwritten = "green.json can't be written, so what the net just said of a head is kept \
                     nowhere";
    assert!(log.contains(unwritten), "{log}");
}
