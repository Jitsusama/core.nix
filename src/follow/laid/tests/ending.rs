//! Tests of how a program a run starts is ended: asked to end and
//! then killed with all it started where it runs past its time, and
//! what it printed and said where it ends by itself.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::super::{ended, why};

/// Whether nothing writes to `beat` any more: its size holds over
/// four tenths of a second, within half a minute.
fn stilled(beat: &Path) -> bool {
    let size = || fs::metadata(beat).map_or(0, |beat| beat.len());
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let was = size();
        std::thread::sleep(Duration::from_millis(400));
        if size() == was {
            return true;
        }
        if Instant::now() > until {
            return false;
        }
    }
}

// Council 000054: the test of this passed with the program left in its
// starter's group, since it asked only whether a group of its name was
// there; and a kill alone lets git take down none of its locks.
#[test]
fn a_program_that_doesnt_end_in_its_time_is_asked_to_then_killed_with_what_it_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = |name: &str| dir.path().join(name);
    // What it starts writes a beat for at most a minute, so a test
    // that fails leaves nothing running long.
    let beats = |beat: &Path| {
        format!(
            "(i=0; while [ $i -lt 1200 ]; do echo x >> {}; sleep 0.05; i=$((i+1)); done) & wait",
            beat.display()
        )
    };
    let runs = |script: String| {
        let mut program = Command::new("sh");
        program.args(["-c", &script]);
        let began = Instant::now();
        let said = ended(program, Duration::from_secs(3)).expect_err("it never ends");
        assert!(said.contains("didn't end within"), "{said}");
        assert!(
            began.elapsed() < Duration::from_secs(60),
            "it isn't waited out"
        );
    };
    let (told, heeding) = (at("told"), at("heeding"));
    runs(format!(
        "trap 'echo told > {}; exit 0' TERM; {}",
        told.display(),
        beats(&heeding)
    ));
    assert!(
        fs::metadata(&heeding).is_ok_and(|beat| beat.len() > 0),
        "what it started ran"
    );
    assert!(told.exists(), "it is asked to end, and so may tidy");
    assert!(stilled(&heeding), "and what it started ends with it");
    let deaf = at("deaf");
    runs(format!("trap '' TERM; {}", beats(&deaf)));
    assert!(
        fs::metadata(&deaf).is_ok_and(|beat| beat.len() > 0),
        "what it started ran"
    );
    assert!(
        stilled(&deaf),
        "one that doesn't heed is killed with what it started"
    );
}

#[test]
fn a_program_that_ends_says_how_and_what_it_printed() {
    let mut says = Command::new("sh");
    says.args(["-c", "echo out; echo why >&2; exit 3"]);
    let said = ended(says, Duration::from_secs(30)).expect("it ends");
    assert_eq!(
        (said.status.code(), said.stdout, said.stderr),
        (Some(3), b"out\n".to_vec(), b"why\n".to_vec()),
        "one that ends badly says how, with all it printed and said"
    );
    let mut prints = Command::new("sh");
    prints.args(["-c", "echo out"]);
    let said = ended(prints, Duration::from_secs(30)).expect("it ends");
    assert!(said.status.success() && said.stdout == b"out\n");
    // What git says of why is its cause, not the advice after it.
    let mut advises = Command::new("sh");
    let said =
        "echo 'warning: w' >&2; echo 'fatal: the cause' >&2; echo >&2; echo 'and advice.' >&2";
    advises.args(["-c", &format!("{said}; exit 128")]);
    let said = ended(advises, Duration::from_secs(30)).expect("it ends");
    assert_eq!(why(&said), "fatal: the cause");
    // Council 000055: what git runs to reach a remote says the cause
    // on the line before git's own, which said only that it failed.
    let mut reaches = Command::new("sh");
    let said = "echo 'warning: w' >&2; echo 'No key for the host.' >&2; \
                echo 'fatal: the remote is unread' >&2; echo 'and advice.' >&2";
    reaches.args(["-c", &format!("{said}; exit 128")]);
    let said = ended(reaches, Duration::from_secs(30)).expect("it ends");
    assert_eq!(
        why(&said),
        "No key for the host. fatal: the remote is unread"
    );
    let mut plain = Command::new("sh");
    plain.args(["-c", "echo 'first' >&2; echo 'last' >&2; echo >&2; exit 1"]);
    let said = ended(plain, Duration::from_secs(30)).expect("it ends");
    assert_eq!(why(&said), "last", "else its last words");
}
