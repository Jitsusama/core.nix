use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::time::Duration;

use terminal_kit::Exit;

use super::{Unbuilt, ended, unbegun};
use crate::runs::Run;

/// A process that ended with `code`, as `wait` gives it.
fn ending(code: i32) -> ExitStatus {
    ExitStatus::from_raw(code << 8)
}

#[test]
fn a_build_ended_as_try_again_never_began() {
    let waited = Duration::from_secs(3600);
    assert_eq!(
        ended(ending(75), 85, waited),
        Err(Unbuilt::Unbegun { checks: 85, waited })
    );
}

#[test]
fn a_build_nix_ended_passed_or_failed() {
    let waited = Duration::from_secs(9);
    assert_eq!(ended(ending(0), 2, waited), Ok(true));
    // Nix's own ends of a build that didn't pass, and a signal's.
    for code in [1, 100, 101, 102, 104] {
        assert_eq!(ended(ending(code), 2, waited), Ok(false), "{code}");
    }
    assert_eq!(ended(ExitStatus::from_raw(9), 2, waited), Ok(false));
}

#[test]
fn a_build_that_never_began_ends_the_run_to_be_asked_again() {
    let failure = unbegun(85, Duration::from_secs(3600));
    // Never 75, which a run's sender reads as a run nowhere took.
    assert_eq!(failure.code(), Exit::Unavailable.code());
    assert_eq!(failure.code(), 69);
    let said = failure.to_string();
    assert!(
        said.contains("the build of 85 checks never began in 3600 s"),
        "{said}"
    );
    assert!(!said.contains("failed,"), "it says a check failed: {said}");
    let one = unbegun(1, Duration::from_secs(5)).to_string();
    assert!(
        one.contains("the build of the one check never began"),
        "{one}"
    );
}

#[test]
fn only_a_build_that_never_began_is_noted_as_one() {
    let mut run = Run::new("abc", "x86_64-linux");
    let broke = Unbuilt::from("running nix: no such file".to_owned());
    assert_eq!(
        broke.noted(&mut run).map_err(|why| why.clone()).err(),
        Some("running nix: no such file".to_owned())
    );
    assert_eq!(run.line()["unbegun"], serde_json::Value::Null);
    let waited = Duration::from_secs(3600);
    let noted = Unbuilt::Unbegun { checks: 85, waited }.noted(&mut run);
    assert!(noted.is_ok(), "a build that never began broke the run");
    assert_eq!(run.line()["unbegun"]["checks"], 85);
}
