use std::time::Duration;

use super::Compared;
use crate::building::Unbuilt;
use crate::runs::Run;

/// A build of two checks turned away after an hour.
fn turned_away() -> Unbuilt {
    Unbuilt::Unbegun {
        checks: 2,
        waited: Duration::from_secs(3600),
    }
}

#[test]
fn a_build_that_never_began_is_asked_again_where_every_check_evaluates() {
    let mut run = Run::new("abc", "x86_64-linux");
    let compared = Compared::by(Err(turned_away()), true, &mut run);
    assert!(
        matches!(compared, Ok(Compared::Unbegun(_))),
        "a build that never began, every check evaluating, wasn't asked again"
    );
    assert_eq!(run.line()["unbegun"]["checks"], 2);
}

// A gate builds the ordinary checks beside the evaluation of the VM
// tests, so a check can stop evaluating after a build began. Asked
// again, it still wouldn't evaluate, and each asking would wait out
// whatever turned the build away.
#[test]
fn a_check_that_no_longer_evaluates_is_broken_though_a_build_never_began() {
    let mut run = Run::new("abc", "x86_64-linux");
    let compared = Compared::by(Err(turned_away()), false, &mut run);
    assert!(
        matches!(compared, Ok(Compared::Broken)),
        "a check that no longer evaluates wasn't broken"
    );
    let said = compared
        .ok()
        .and_then(|compared| compared.ended().err())
        .map(|why| why.to_string())
        .unwrap_or_default();
    assert!(
        said.contains("a check the change touched no longer evaluates"),
        "{said}"
    );
    // The wait is still logged as no build's.
    assert_eq!(run.line()["unbegun"]["checks"], 2);
    assert_eq!(run.line()["built"], serde_json::Value::Null);
}

#[test]
fn a_build_that_broke_is_said_as_it_broke() {
    let mut run = Run::new("abc", "x86_64-linux");
    let broke = Unbuilt::from("running nix: no such file".to_owned());
    let compared = Compared::by(Err(broke), false, &mut run);
    assert_eq!(compared.err(), Some("running nix: no such file".to_owned()));
}
