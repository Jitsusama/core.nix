//! The cases of `cadence landed`: what its text and its JSON say.

use super::*;
use crate::hour::measures::to_see::tests::{MINUTE, TEN, landing, unsaid};

/// Noon of the day those landings are in, in seconds, when each answer
/// is read.
const NOON: i64 = (TEN + 120 * MINUTE) / 1000;

/// The answer over `landed` on a machine that knows `known` of them.
fn knowing<'a>(landed: &'a [Landing], known: &pieces::Known) -> Answer<'a> {
    Answer {
        runs: pieces::rows(landed, known),
        unsaid: to_see::unsaid_by(landed),
        unread: &[],
        seen: &[],
        landed,
        now: NOON,
    }
}

/// The answer over `landed` on a machine that knows nothing of them,
/// where each landing is a piece of its own.
fn answer(landed: &[Landing]) -> Answer<'_> {
    knowing(landed, &pieces::Known::default())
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
        landing(105, "GATE01", "core.nix#3", None),
        landing(110, "OTHER1", "harness#9", Some("A key opens the list")),
    ];
    let lines = [
        "Landed in the last day".to_owned(),
        "4 changes, 2 with something for you to see; at most 2 pieces in a row may give you \
         none"
            .to_owned(),
        String::new(),
        format!("CHANGE{}AGO  BY      FOR YOU", " ".repeat(7)),
        "harness#9   10 m  OTHER1  A key opens the list".to_owned(),
        "core.nix#1   2 h  GATE01  A page shows the rooms".to_owned(),
        String::new(),
        "SESSION  IN A ROW  PIECES".to_owned(),
        format!(
            "GATE01{}2  1 landing 15 min ago (core.nix#3); 1 landing 30 min ago (core.nix#2)",
            " ".repeat(10)
        ),
        String::new(),
    ];
    assert_eq!(
        said(&landed),
        lines.join("\n"),
        "the look didn't say how many landed and gave him something, list those newest \
         first with what each gave and how long ago, or name each run that gave him \
         nothing and no session without one"
    );
    // Where the machine knows the two moved one file, they are one piece.
    let one_place = pieces::Known {
        moved: ["core.nix#3", "core.nix#2"]
            .map(|change| (change.to_owned(), ["x/a.rs".to_owned()].into()))
            .into(),
        ..pieces::Known::default()
    };
    let mut as_one = lines.to_vec();
    as_one[8] = format!(
        "GATE01{}1  2 landings begun 30 min ago (core.nix#3, core.nix#2)",
        " ".repeat(10)
    );
    assert_eq!(
        knowing(&landed, &one_place).said(&Pen::plain(), Room::Unbounded),
        as_one.join("\n"),
        "two landings in a row that moved one file weren't said as one piece, with how \
         many landings it is and when it began"
    );
    // Three more, merged with no word of what they gave him: counted
    // apart, no part of a run, and named under whose they were.
    let mut quiet = landed.to_vec();
    quiet.push(unsaid(106, "GATE01", "core.nix#4"));
    quiet.push(unsaid(107, "OTHER1", "core.nix#5"));
    quiet.push(unsaid(108, "GATE01", "core.nix#6"));
    let mut with_quiet = lines.to_vec();
    "7 changes, 2 with something for you to see, 3 that didn't say; at most 2 pieces in a row \
     may give you none"
        .clone_into(&mut with_quiet[1]);
    with_quiet.extend([
        "SESSION  DIDN'T SAY  CHANGES".to_owned(),
        format!("GATE01{}2  core.nix#6, core.nix#4", " ".repeat(12)),
        format!("OTHER1{}1  core.nix#5", " ".repeat(12)),
        String::new(),
    ]);
    assert_eq!(
        said(&quiet),
        with_quiet.join("\n"),
        "a landing that didn't say what it gave him wasn't counted apart, or was put in \
         a run, or wasn't named under the session it was landed by"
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
    let run = format!(
        "GATE01{}1  1 landing 1 min ago (core.nix#2)",
        " ".repeat(10)
    );
    let lines = [
        "Landed in the last day",
        "1 change, 0 with something for you to see; at most 2 pieces in a row may give you none",
        "",
        "none of them gave you something to see",
        "",
        "SESSION  IN A ROW  PIECES",
        run.as_str(),
        "",
    ];
    assert_eq!(
        said(&one),
        lines.join("\n"),
        "a day whose landings gave him nothing wasn't said as one, or its run not named"
    );
    // A day none of whose landings say isn't one that gave him nothing.
    let quiet = [unsaid(119, "GATE01", "core.nix#2")];
    let named = format!("GATE01{}1  core.nix#2", " ".repeat(12));
    let lines = [
        "Landed in the last day",
        "1 change, 0 with something for you to see, 1 that didn't say; at most 2 pieces in a \
         row may give you none",
        "",
        "none of them said what it gave you",
        "",
        "SESSION  DIDN'T SAY  CHANGES",
        named.as_str(),
        "",
    ];
    assert_eq!(
        said(&quiet),
        lines.join("\n"),
        "a day none of whose landings said what it gave him was said to have given him \
         nothing, or its landings weren't named"
    );
    // Nor is a day where some said nothing and the rest didn't say.
    let mixed = [one[0].clone(), unsaid(118, "GATE01", "core.nix#1")];
    let named = format!("GATE01{}1  core.nix#1", " ".repeat(12));
    let lines = [
        "Landed in the last day",
        "2 changes, 0 with something for you to see, 1 that didn't say; at most 2 pieces in a \
         row may give you none",
        "",
        "none of those that said gave you something to see",
        "",
        "SESSION  IN A ROW  PIECES",
        run.as_str(),
        "",
        "SESSION  DIDN'T SAY  CHANGES",
        named.as_str(),
        "",
    ];
    assert_eq!(
        said(&mixed),
        lines.join("\n"),
        "a day where one landing said nothing and one didn't say was said as one where \
         none gave him anything"
    );
}

#[test]
fn the_look_as_json_names_its_schema_each_landing_and_each_run_of_one_or_more() {
    let landed = [
        landing(0, "GATE01", "core.nix#1", Some("A page")),
        landing(80, "GATE01", "world#7", None),
        landing(90, "GATE01", "core.nix#2", None),
        landing(95, "GATE01", "core.nix#3", None),
        landing(100, "OTHER1", "harness#9", Some("A key")),
        unsaid(110, "OTHER1", "harness#10"),
    ];
    // The machine knows the newest two of the gate's moved one file.
    let known = pieces::Known {
        moved: ["core.nix#2", "core.nix#3"]
            .map(|change| (change.to_owned(), ["x/a.rs".to_owned()].into()))
            .into(),
        ..pieces::Known::default()
    };
    assert_eq!(
        knowing(&landed, &known).json(),
        json!({
            "schema": "cadence.landed/2",
            "at": "2026-12-06T12:00:00Z",
            "since_s": 86_400,
            "in_a_row_at_most": 2,
            "landings": [
                {"change": "core.nix#1", "by": "GATE01", "at": "2026-12-06T10:00:00Z",
                 "gave": "A page", "said": true},
                {"change": "world#7", "by": "GATE01", "at": "2026-12-06T11:20:00Z",
                 "gave": null, "said": true},
                {"change": "core.nix#2", "by": "GATE01", "at": "2026-12-06T11:30:00Z",
                 "gave": null, "said": true},
                {"change": "core.nix#3", "by": "GATE01", "at": "2026-12-06T11:35:00Z",
                 "gave": null, "said": true},
                {"change": "harness#9", "by": "OTHER1", "at": "2026-12-06T11:40:00Z",
                 "gave": "A key", "said": true},
                {"change": "harness#10", "by": "OTHER1", "at": "2026-12-06T11:50:00Z",
                 "gave": null, "said": false},
            ],
            "runs": [{"by": "GATE01", "changes": ["core.nix#3", "core.nix#2", "world#7"],
                "pieces": [
                    {"changes": ["core.nix#3", "core.nix#2"], "newest": "2026-12-06T11:35:00Z",
                     "oldest": "2026-12-06T11:30:00Z"},
                    {"changes": ["world#7"], "newest": "2026-12-06T11:20:00Z",
                     "oldest": "2026-12-06T11:20:00Z"},
                ]}],
            "unsaid": [{"by": "OTHER1", "changes": ["harness#10"]}],
            "unread": [],
            "seen": [],
        }),
        "the JSON form lost its schema, when it was read, a landing or a run, or a field \
         of one, didn't tell a landing that gave him nothing from one that didn't say, \
         gave a run to a session whose newest landing to say gave him something, didn't \
         say a run's pieces newest first with each one's changes and when its newest \
         and oldest landed, or left out each session's that didn't say"
    );
    // What the machine's read couldn't read, and what it read as seen.
    let unread = ["a journal wasn't read".to_owned()];
    let seen = ["core.nix#1 is read as seen".to_owned()];
    let told = Answer {
        unread: &unread,
        seen: &seen,
        ..knowing(&landed, &known)
    };
    let json = told.json();
    assert_eq!(
        (&json["unread"], &json["seen"]),
        (
            &json!(["a journal wasn't read"]),
            &json!(["core.nix#1 is read as seen"])
        ),
        "the JSON form left out a source that didn't read, or a landing read as seen"
    );
    let said = told.said(&Pen::plain(), Room::Unbounded);
    assert!(
        said.ends_with("\n\na journal wasn't read\ncore.nix#1 is read as seen\n"),
        "a person wasn't told, under the rows, what didn't read and what was read as \
         seen: {said}"
    );
}
