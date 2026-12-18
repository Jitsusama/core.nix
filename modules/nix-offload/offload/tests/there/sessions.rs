//! A machine that holds sessions (`src/changed/sessions.rs`): no
//! changed-checks run is evaluated on it, whatever the run asks, until
//! a mark its file names is there. One that builds for itself turns
//! the run away; one that sends its runs away says where a run no
//! builder took goes.
//!
//! On 18 December two sessions' runs evaluated at once on a machine
//! holding 74 sessions, each saying only that the machine builds for
//! itself, and the machine read a load of 99.5.

use super::{Changed, GATE_KEPT, NO_SECOND, WAITS_HERE, four_held_here};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// What the machine's file tells a run it turns away.
const SAYS: &str = "push the head and lay it by the run road";

/// What a run turned away says, whole.
const TURNED_AWAY: &str = "nix-offload: this machine holds sessions, so no changed-checks run is \
                           evaluated on it: push the head and lay it by the run road\n";

/// A run as it's asked: its words, and what its caller sets for it.
type Asked<'a> = (&'a [&'a str], &'a [(&'a str, &'a str)]);

/// A run that only names what it would build, as `merge-net needs` asks.
const NAMES: [&str; 3] = ["--name-only", "--system", "x86_64-linux"];

#[test]
fn a_machine_that_holds_sessions_evaluates_no_changed_run_and_says_where_it_goes() {
    let changed = Changed::new();
    // It builds for itself, and every turn is held, so a run that waits
    // for one would wait: none is asked for a turn at all.
    let (held, config) = four_held_here(&changed);
    let mark = changed.folder.path().join("holds-none");
    let other = changed.folder.path().join("lent-to-build");
    let file = serde_json::json!({ "unless": [other, mark], "says": SAYS });
    fs::write(config.join("holds-sessions"), file.to_string()).unwrap();
    let given = changed.bin.join("here-was-given");

    // A gate, a run that only names, and one kept to this machine, which
    // would wait an hour for a turn: none waits and none is evaluated.
    let asked: [Asked<'_>; 3] = [
        (&GATE_KEPT, &[]),
        (&NAMES, &[]),
        (&GATE_KEPT, &[WAITS_HERE]),
    ];
    for (arguments, settings) in asked {
        let began = test_pace::Timed::start();
        let (ran, sent) = changed.ran(&[], arguments, Path::new(NO_SECOND), settings);
        assert!(
            began.within(Duration::from_secs(5)),
            "a run of {arguments:?} with {settings:?} waited on a machine that holds sessions, \
             and {}: {ran:?}",
            began.said(Duration::from_secs(5))
        );
        assert_eq!(ran.status.code(), Some(75), "{arguments:?}: {ran:?}");
        assert!(
            !given.exists(),
            "a run of {arguments:?} with {settings:?} was evaluated beside the sessions"
        );
        assert_eq!(sent, None, "{arguments:?} was sent to a builder: {ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            said.contains(TURNED_AWAY),
            "{arguments:?} wasn't told the machine, why and where the run goes: {ran:?}"
        );
        // Neither what a run evaluated here is told, nor what one that
        // found no builder is.
        for untrue in [
            "so changed-checks runs here",
            "no builder or evaluator answered",
        ] {
            assert!(
                !said.contains(untrue),
                "{arguments:?} was told «{untrue}», which isn't so: {ran:?}"
            );
        }
    }
    assert!(
        changed.kept_at(&changed.head).is_empty(),
        "a run turned away was kept as passed"
    );

    // With its mark laid the machine holds none, and the run is its own,
    // on a turn let go.
    drop(held);
    fs::write(&mark, "").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        given.exists(),
        "with the mark laid, the run wasn't run here"
    );
    assert!(
        !String::from_utf8_lossy(&ran.stderr).contains("holds sessions"),
        "a machine whose mark is laid said it holds sessions: {ran:?}"
    );
}

#[test]
fn a_run_that_waited_for_a_turn_is_asked_again_before_it_evaluates() {
    // Whoever fills a machine takes its mark away while runs queue on
    // it: one that came while the machine was kept for runs alone, and
    // got its turn after, would evaluate beside the sessions laid since.
    let changed = Changed::new();
    let (mut held, config) = four_held_here(&changed);
    let mark = changed.folder.path().join("holds-none");
    fs::write(&mark, "").unwrap();
    let file = serde_json::json!({ "unless": [mark], "says": SAYS });
    fs::write(config.join("holds-sessions"), file.to_string()).unwrap();
    let given = changed.bin.join("here-was-given");
    let waited = std::thread::scope(|scope| {
        let waiting =
            scope.spawn(|| changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[WAITS_HERE]));
        // Nothing read from here says a run waits while it does, only
        // that it hasn't ended in the seconds one turned away takes;
        // its own words, read once it ends, say that it did.
        std::thread::sleep(Duration::from_secs(3));
        assert!(
            !waiting.is_finished(),
            "with its mark laid and every turn held, the run didn't wait"
        );
        fs::remove_file(&mark).unwrap();
        held.pop();
        waiting.join().unwrap().0
    });
    assert_eq!(waited.status.code(), Some(75), "{waited:?}");
    assert!(
        !given.exists(),
        "a run that waited was evaluated beside sessions laid as it waited"
    );
    let said = String::from_utf8_lossy(&waited.stderr);
    assert!(
        said.contains(TURNED_AWAY),
        "a run turned away after its wait wasn't told where it goes: {waited:?}"
    );
    // On a machine slow to start it, the run would meet the mark gone
    // as it first asks, and end the same way having waited for nothing.
    assert!(
        said.contains("and this one is kept to it, so this waits its turn"),
        "the run was turned away before it waited, so nothing asked it again: {waited:?}"
    );
}

#[test]
fn a_machine_that_sends_its_runs_away_says_where_one_no_builder_took_goes() {
    // `changed-checks --here` is refused on a machine that holds
    // sessions, telling the run that nix-offload says where it goes. One
    // that builds nothing for itself said only that no builder answered
    // and that changed-checks runs it here, which it doesn't.
    let changed = Changed::new();
    fs::remove_file(changed.offload.join("store")).unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    let file = serde_json::json!({ "says": SAYS });
    fs::write(config.join("holds-sessions"), file.to_string()).unwrap();
    let (ran, sent) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert_eq!(sent, None, "it was sent to a builder: {ran:?}");
    let said = String::from_utf8_lossy(&ran.stderr);
    let unanswered = "nix-offload: no builder or evaluator answered, and this machine holds \
                      sessions, so no changed-checks run is evaluated on it: push the head and \
                      lay it by the run road\n";
    assert!(
        said.contains(unanswered),
        "a run no builder took wasn't told where the machine's runs go: {ran:?}"
    );
    assert!(
        !said.contains("so changed-checks runs here"),
        "a run was told changed-checks runs it beside the sessions: {ran:?}"
    );
    assert!(
        !changed.bin.join("here-was-given").exists(),
        "a run no builder took was evaluated beside the sessions"
    );
}

#[test]
fn a_pass_kept_for_the_commit_is_said_again_on_a_machine_that_holds_sessions() {
    // A pass earned where the run was taken is laid here for the merge
    // check to read: saying it again evaluates nothing.
    let changed = Changed::new();
    let (held, config) = four_held_here(&changed);
    drop(held);
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    let given = changed.bin.join("here-was-given");
    fs::remove_file(&given).unwrap();

    fs::write(config.join("holds-sessions"), "{}").unwrap();
    let (ran, _) = changed.run(&GATE_KEPT);
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(!given.exists(), "a pass said again was evaluated anew");
}
