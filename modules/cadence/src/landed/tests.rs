//! The cases of `cadence landed`: what its text and its JSON say.

use super::*;

/// 10:00 UTC on 6 December 2026, in milliseconds, and a minute.
const TEN: i64 = 1_796_551_200_000;
const MINUTE: i64 = 60_000;

/// Noon of that day, in seconds, when each answer is read.
const NOON: i64 = (TEN + 120 * MINUTE) / 1000;

/// A change `by` landed so many `minutes` after ten.
fn landing(minutes: i64, by: &str, change: &str, gave: Option<&str>) -> Landing {
    Landing {
        at: TEN + minutes * MINUTE,
        by: by.to_owned(),
        change: change.to_owned(),
        gave: gave.map(str::to_owned),
    }
}

fn answer(landed: &[Landing]) -> Answer<'_> {
    Answer {
        runs: to_see::runs(landed),
        landed,
        now: NOON,
    }
}

/// The answer read at noon over `landed`, as text for a pipe.
fn said(landed: &[Landing]) -> String {
    answer(landed).said(&Pen::plain(), Room::Unbounded)
}

#[test]
fn the_look_lists_what_gave_him_something_then_each_run_that_gave_him_nothing() {
    let landed = [
        landing(0, "GATE01", "core.nix#1", Some("A page shows the rooms")),
        landing(90, "GATE01", "core.nix#2", None),
        landing(105, "GATE01", "harness#3", None),
        landing(110, "OTHER1", "harness#9", Some("A key opens the list")),
    ];
    let lines = [
        "Landed in the last day".to_owned(),
        "4 changes, 2 with something for you to see; at most 2 in a row may give you none"
            .to_owned(),
        String::new(),
        format!("CHANGE{}AGO  BY      FOR YOU", " ".repeat(7)),
        "harness#9   10 m  OTHER1  A key opens the list".to_owned(),
        "core.nix#1   2 h  GATE01  A page shows the rooms".to_owned(),
        String::new(),
        "SESSION  IN A ROW  CHANGES".to_owned(),
        format!("GATE01{}2  harness#3, core.nix#2", " ".repeat(10)),
        String::new(),
    ];
    assert_eq!(
        said(&landed),
        lines.join("\n"),
        "the look didn't say how many landed and gave him something, list those newest \
         first with what each gave and how long ago, or name each run that gave him \
         nothing and no session without one"
    );
}

#[test]
fn the_look_says_so_where_nothing_landed_or_nothing_gave_him_anything() {
    assert_eq!(
        said(&[]),
        "Landed in the last day\nnothing landed in the last day\n",
        "a day with no landing wasn't said as one"
    );
    let one = [landing(119, "GATE01", "core.nix#2", None)];
    let run = format!("GATE01{}1  core.nix#2", " ".repeat(10));
    let lines = [
        "Landed in the last day",
        "1 change, 0 with something for you to see; at most 2 in a row may give you none",
        "",
        "none of them gave you something to see",
        "",
        "SESSION  IN A ROW  CHANGES",
        run.as_str(),
        "",
    ];
    assert_eq!(
        said(&one),
        lines.join("\n"),
        "a day whose landings gave him nothing wasn't said as one, or its run not named"
    );
}

#[test]
fn the_look_as_json_names_its_schema_each_landing_and_each_run_of_one_or_more() {
    let landed = [
        landing(0, "GATE01", "core.nix#1", Some("A page")),
        landing(90, "GATE01", "core.nix#2", None),
        landing(100, "OTHER1", "harness#9", Some("A key")),
    ];
    assert_eq!(
        answer(&landed).json(),
        json!({
            "schema": "cadence.landed/1",
            "at": "2026-12-06T12:00:00Z",
            "since_s": 86_400,
            "in_a_row_at_most": 2,
            "landings": [
                {"change": "core.nix#1", "by": "GATE01", "at": "2026-12-06T10:00:00Z",
                 "gave": "A page"},
                {"change": "core.nix#2", "by": "GATE01", "at": "2026-12-06T11:30:00Z",
                 "gave": null},
                {"change": "harness#9", "by": "OTHER1", "at": "2026-12-06T11:40:00Z",
                 "gave": "A key"},
            ],
            "runs": [{"by": "GATE01", "changes": ["core.nix#2"]}],
        }),
        "the JSON form lost its schema, when it was read, a landing or a run, or a field \
         of one, or gave a run to a session whose newest landing gave him something"
    );
}
