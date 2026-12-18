//! What a carry says of each session it started as it first sees
//! it where it went.
//!
//! A move is over for its session once that session is seen, parked
//! or running, on the machine it went to, and the carry's answer
//! step is what sees it. So that step says each first sighting in a
//! line of its own that bears `sighting`: the session, whether it
//! read parked or running, and the time the presence listed there
//! says it was written at. That time is the session's program's
//! word, on the clock of the machine it landed on; the carry makes
//! none of its own and puts nothing in its place, so a presence that
//! says no time, or none that reads as one, is sighted with none. A
//! session first read parked that reads running before the step
//! ends is said once more, as running.

use super::*;

/// Each sighting `lines` bear, in the order they were said.
fn sightings(lines: &[Value]) -> Vec<&Value> {
    (lines.iter())
        .filter_map(|line| line.get("sighting"))
        .collect()
}

/// The lines of `lines` that bear a sighting.
fn bearing(lines: &[Value]) -> Vec<&Value> {
    (lines.iter())
        .filter(|line| line.get("sighting").is_some())
        .collect()
}

/// The realm in which the presence of each session named, by id,
/// says once started on tern that it was written at the time beside
/// it.
fn written(at: &[(&str, Value)]) -> Realm {
    Realm {
        written_at: (at.iter())
            .map(|(id, at)| ((*id).to_owned(), at.clone()))
            .collect(),
        ..realm()
    }
}

#[test]
fn each_session_started_is_said_as_first_seen_with_the_time_its_presence_says() {
    let mut realm = Realm {
        parked_there: ["s-naps02"].map(str::to_owned).into(),
        ..written(&[
            ("s-busy01", json!("2026-11-07T21:00:05Z")),
            ("s-naps02", json!("2026-11-07T21:00:06.25Z")),
            ("s-gone", json!("2026-11-07T22:00:07+01:00")),
        ])
    };
    let (done, lines) = carried(&mut realm, "tern");
    done.expect("carried");
    assert_eq!(
        sightings(&lines),
        [
            &json!({"session": "s-busy01", "as": "running",
                    "presence_at": "2026-11-07T21:00:05Z"}),
            &json!({"session": "s-naps02", "as": "parked",
                    "presence_at": "2026-11-07T21:00:06.25Z"}),
            &json!({"session": "s-gone", "as": "running",
                    "presence_at": "2026-11-07T22:00:07+01:00"}),
        ],
        "each said once, as it read, with its presence's own time as it stands: {lines:?}"
    );
    let bearing = bearing(&lines);
    for line in &bearing {
        assert_eq!(
            (&line["step"], &line["state"], line.get("ms")),
            (&json!("answer"), &json!("doing"), None),
            "each in a line of the answer step as it goes on: {line}"
        );
    }
    assert_eq!(
        bearing[1]["said"],
        "NAPS02 read parked on tern, by a presence its program there says it wrote at \
         2026-11-07T21:00:06.25Z",
        "which says whose word the time is: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "2 sessions running on tern, 1 parked there",
        "and the step ends as it did: {lines:?}"
    );
}

#[test]
fn a_presence_that_says_no_time_it_was_written_at_is_sighted_with_none() {
    // One says nothing of when, one a word that is no time, and one
    // a count of seconds.
    let mut realm = written(&[
        ("s-naps02", json!("yesterday")),
        ("s-gone", json!(1_796_677_207)),
    ]);
    let (done, lines) = carried(&mut realm, "tern");
    done.expect("carried");
    assert_eq!(
        sightings(&lines),
        [
            &json!({"session": "s-busy01", "as": "running"}),
            &json!({"session": "s-naps02", "as": "running"}),
            &json!({"session": "s-gone", "as": "running"}),
        ],
        "each sighted, with no time put where its presence says none: {lines:?}"
    );
    assert_eq!(
        bearing(&lines)[0]["said"],
        "BUSY01 read running on tern, by a presence that says no time it was written at",
        "and its line says so: {lines:?}"
    );
}

// BUSY01 is out of reach on the wait's first look and runs on its
// second, so the wait goes on a look past the one that read NAPS02
// parked, by which NAPS02 runs.
#[test]
fn a_session_first_seen_parked_is_said_once_more_as_it_is_seen_to_run() {
    let mut realm = Realm {
        parked_until: [("s-naps02".to_owned(), 2)].into(),
        flapping: [("s-busy01".to_owned(), 1)].into(),
        ..written(&[("s-naps02", json!("2026-11-07T21:00:06Z"))])
    };
    let (done, lines) = carried(&mut realm, "tern");
    done.expect("carried");
    assert_eq!(
        sightings(&lines),
        [
            &json!({"session": "s-naps02", "as": "parked",
                    "presence_at": "2026-11-07T21:00:06Z"}),
            &json!({"session": "s-gone", "as": "running"}),
            &json!({"session": "s-busy01", "as": "running"}),
            &json!({"session": "s-naps02", "as": "running",
                    "presence_at": "2026-11-07T21:00:06Z"}),
        ],
        "NAPS02 said as parked and then as running, and no other twice: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "3 sessions running on tern",
        "and the step counts it as running: {lines:?}"
    );
}
