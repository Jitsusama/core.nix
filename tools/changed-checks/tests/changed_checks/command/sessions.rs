//! A machine that holds sessions, whose sessions come and go while a
//! run waits: a run nothing took is sorted by what the machine holds
//! once it ends, and one asked to run here that waited its turn is
//! asked again before it evaluates.

use std::fs;

use super::super::{BASE, StandIn, WORKING, starting, text};

/// nix-offload as the stand-in has it, but for what the machine holds
/// once a run is sent: sessions where a test wrote `sessions-come`, and
/// none where it wrote `sessions-go`, as whoever fills a machine or
/// frees it does while a run waits on it.
const SESSIONS_MOVE: &str = r#"#!/bin/sh
case " $* " in
  *" --changed "*)
    [ -f "$STAND_IN/sessions-come" ] && : > "$STAND_IN/takes-holds-sessions"
    [ -f "$STAND_IN/sessions-go" ] && rm -f "$STAND_IN/takes-holds-sessions" ;;
esac
exec "$STAND_IN/bin/nix-offload-as-ever" "$@"
"#;

#[test]
fn a_run_nothing_took_is_sorted_by_what_the_machine_holds_once_it_ends() {
    // A run waits up to an hour for its turn, or minutes for a builder,
    // on a machine whose sessions come and go: what the machine said
    // before the run was sent told one turned away for sessions that it
    // got no turn, and one no builder took that `--here` runs it.
    let stand_in = StandIn::elsewhere("sessions-move");
    stand_in.checks("base", BASE);
    fs::create_dir_all(stand_in.path("repo")).expect("the repository");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("changed-exit"), "75").expect("written");
    {
        let _starting = starting();
        let as_ever = stand_in.path("bin/nix-offload-as-ever");
        fs::copy(stand_in.path("bin/nix-offload"), as_ever).expect("copied");
        fs::write(stand_in.path("bin/nix-offload"), SESSIONS_MOVE).expect("written");
    }
    // Each row: whether the machine builds for itself, whether sessions
    // come or go as the run is sent, and what the run is then told.
    let rows = [
        (
            true,
            "sessions-come",
            "this machine holds sessions and turned the run away",
        ),
        (
            true,
            "sessions-go",
            "this machine builds for itself and turned the run away",
        ),
        (
            false,
            "sessions-come",
            "the run went nowhere else and this machine holds sessions",
        ),
        (
            false,
            "sessions-go",
            "the run went nowhere else, so nothing was run here",
        ),
    ];
    for (itself, moved, told) in rows {
        for file in ["sessions-come", "sessions-go", "takes-builds-itself"] {
            let _ = fs::remove_file(stand_in.path(file));
        }
        if itself {
            fs::write(stand_in.path("takes-builds-itself"), "").expect("written");
        }
        // The machine says the other before the run is sent.
        let held = stand_in.path("takes-holds-sessions");
        if moved == "sessions-go" {
            fs::write(&held, "").expect("written");
        } else {
            let _ = fs::remove_file(&held);
        }
        fs::write(stand_in.path(moved), "").expect("written");
        let ran = stand_in.run(&["--system", "x86_64-linux"]);
        let said = text(&ran.stderr);
        assert_eq!(ran.status.code(), Some(75), "{itself} {moved}: {said}");
        assert!(
            said.contains(told),
            "builds for itself {itself}, {moved}: the run wasn't told «{told}»: {said}"
        );
        assert_eq!(text(&ran.stdout), "", "{itself} {moved}: evaluated here");
    }
}

#[test]
fn a_run_asked_here_that_waited_its_turn_is_asked_again_before_it_evaluates() {
    // Whoever fills a machine takes its mark away while runs queue on
    // it: one asked `--here` while the machine was kept for runs alone
    // waits as long as the run ahead evaluates, and evaluated beside
    // the sessions laid since.
    let stand_in = StandIn::new("here-waited");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    let lock = stand_in.path("cache/changed-checks/evaluating-here.lock");
    fs::create_dir_all(lock.parent().expect("its folder")).expect("made");
    let held = fs::File::create(&lock).expect("the lock");
    held.lock().expect("held");

    let mut running = stand_in.started(&["--system", "x86_64-linux", "--here"], &[]);
    let mut said = std::io::BufReader::new(running.stderr.take().expect("its stderr"));
    let mut line = String::new();
    while !line.contains("another run evaluates on this machine, so this waits its turn") {
        line.clear();
        let read = std::io::BufRead::read_line(&mut said, &mut line).expect("read");
        assert_ne!(read, 0, "it ended without waiting its turn");
    }
    fs::write(stand_in.path("takes-holds-sessions"), "").expect("written");
    drop(held);

    let ran = running.wait_with_output().expect("it runs");
    let rest = std::io::read_to_string(said).expect("read");
    assert_eq!(ran.status.code(), Some(77), "{rest}");
    assert!(
        rest.contains("this machine holds sessions, so --here evaluates nothing on it"),
        "a run that waited wasn't told why it evaluates nothing: {rest}"
    );
    assert_eq!(
        text(&ran.stdout),
        "",
        "a run that waited was evaluated beside sessions laid as it waited"
    );
}
