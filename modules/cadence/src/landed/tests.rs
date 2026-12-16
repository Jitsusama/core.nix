//! The cases of `cadence landed`: what its text and its JSON say.

use super::*;
use crate::hour::measures::to_see::tests::{MINUTE, TEN, landing, unsaid};

/// Noon of the day those landings are in, in seconds, when each answer
/// is read.
const NOON: i64 = (TEN + 120 * MINUTE) / 1000;

/// A machine's read of `landed` that knows `known` of them, each source
/// having read: what `known::read` gives of such a machine.
fn knowing(landed: &[Landing], known: pieces::Known) -> Read {
    Read {
        seen: pieces::ended_seen(landed, &known),
        known,
        ..Read::default()
    }
}

/// The answer read at noon over `landed`, as text for a pipe, on a
/// machine whose `read` this is.
fn told(landed: &[Landing], read: &Read) -> String {
    Answer::of(landed, read, NOON).said(&Pen::plain(), Room::Unbounded)
}

/// The same on a machine that knows nothing of them, where each
/// landing is a piece of its own.
fn said(landed: &[Landing]) -> String {
    told(landed, &Read::default())
}

/// What the answer says last where it lists a run or a landing read
/// as seen, word for word and not by the answer's own constant, so
/// each case that ends with it holds its words: it says the look was
/// opened and never by whom.
const APART: &str = "every session is read alike here; on the card one with work named \
    for it is counted apart, by its landings, whatever look was opened";

/// `lines` and then the last block of an answer that lists a run: that
/// every session is read alike, and the line that ends the answer.
fn alike<S: AsRef<str>>(lines: &[S]) -> String {
    let lines = lines.iter().map(AsRef::as_ref);
    let all: Vec<&str> = lines.chain([APART, ""]).collect();
    all.join("\n")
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
        alike(&lines),
        "the look didn't say how many landed and gave him something, list those newest \
         first with what each gave and how long ago, or name each run that gave him \
         nothing and no session without one, or say under a run that every session is \
         read alike"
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
        told(&landed, &knowing(&landed, one_place)),
        alike(&as_one),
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
        alike(&with_quiet),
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
        alike(&lines),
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
         nothing, or its landings weren't named, or a day with no run and no landing \
         read as seen said how the card reads named work"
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
        alike(&lines),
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
        Answer::of(&landed, &knowing(&landed, known), NOON).json(),
        json!({
            "schema": "cadence.landed/4",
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
            "passed_over": [],
            "seen": [],
            "named_work_read": false,
        }),
        "the JSON form lost its schema, when it was read, a landing or a run, or a field \
         of one, didn't tell a landing that gave him nothing from one that didn't say, \
         gave a run to a session whose newest landing to say gave him something, didn't \
         say a run's pieces newest first with each one's changes and when its newest \
         and oldest landed, left out each session's that didn't say, or didn't say that \
         it read no named work"
    );
}

/// What a machine knows where the gate's newest landing of two quiet
/// ones, to one file, reached it at eleven and the gate's look `a` is
/// dated as opened five minutes on; and the other session's one quiet
/// landing
/// hasn't reached it.
fn seeing() -> ([Landing; 3], pieces::Known) {
    let landed = [
        landing(30, "GATE01", "core.nix#1", None),
        landing(40, "GATE01", "core.nix#2", None),
        landing(50, "OTHER1", "core.nix#3", None),
    ];
    let eleven = TEN / 1000 + 3600;
    let known = pieces::Known {
        moved: ["core.nix#1", "core.nix#2"]
            .map(|change| (change.to_owned(), ["x/a.rs".to_owned()].into()))
            .into(),
        reached: [("core.nix#2".to_owned(), eleven)].into(),
        opened: vec![pieces::Opened {
            by: "GATE01".to_owned(),
            at: eleven + 300,
            look: "a".to_owned(),
            state: "opened".to_owned(),
            field: "resolvedAt",
        }],
    };
    (landed, known)
}

#[test]
fn a_run_a_look_ended_is_in_no_row_and_its_landing_is_said_under_them() {
    let (landed, known) = seeing();
    let mut read = knowing(&landed, known);
    let lines = [
        "Landed in the last day",
        "3 changes, 0 with something for you to see; at most 2 pieces in a row may give you \
         none",
        "",
        "none of them gave you something to see",
        "",
        "SESSION  IN A ROW  PIECES",
        "OTHER1          1  1 landing 70 min ago (core.nix#3)",
        "",
        "core.nix#2 by GATE01 is read as seen, so that session's run is counted from \
         after it: it reached this machine 1 h ago and the look named a was marked as \
         opened in the launcher 5 m after",
    ];
    assert_eq!(
        told(&landed, &read),
        alike(&lines),
        "a session whose newest quiet landing he has seen still had a row, or the \
         landing that ended its run wasn't said under the rows, to him, with how long \
         ago it reached this machine, the look marked opened in the launcher and how long \
         after, and that the card reads named work apart"
    );
    let json = Answer::of(&landed, &read, NOON).json();
    assert_eq!(
        (
            &json["runs"][0]["by"],
            json["runs"][1].is_null(),
            &json["seen"]
        ),
        (
            &json!("OTHER1"),
            true,
            &json!([{"change": "core.nix#2", "by": "GATE01",
                "reached": "2026-12-06T11:00:00Z", "look": "a", "state": "opened",
                "opened": "2026-12-06T11:05:00Z", "opened_from": "resolvedAt",
                "in_launcher": true}])
        ),
        "the JSON form gave a run to a session whose newest quiet landing he has seen, \
         or didn't give that landing as a record of facts: its change, whose it was, \
         when it reached this machine, the look and its state, when it was opened, by \
         which field, and that the time is the launcher's"
    );
    // The other session's reached him too, with a look opened after:
    // no run is left, and both are said.
    read.known
        .reached
        .insert("core.nix#3".to_owned(), NOON - 60);
    read.known.opened.push(pieces::Opened {
        by: "OTHER1".to_owned(),
        at: NOON - 30,
        ..read.known.opened[0].clone()
    });
    let read = knowing(&landed, read.known);
    let none_left = told(&landed, &read);
    assert!(
        !none_left.contains("IN A ROW")
            && none_left.contains("\n\nnone of them gave you something to see\n\ncore.nix#")
            && none_left.contains("core.nix#3 by OTHER1 is read as seen")
            && none_left.contains(
                "1 m ago and the look named a was marked as opened in the launcher 30 s after"
            )
            && none_left.ends_with(&format!("after\n{APART}\n")),
        "a day whose every run a look ended drew a table of none, didn't say each \
         landing that ended one, or didn't say after them how the card reads named \
         work: {none_left}"
    );
}

#[test]
fn the_look_behind_a_seen_landing_is_said_short_and_as_its_file_dates_it() {
    let (landed, known) = seeing();
    let seen = |read: &Read| Answer::of(&landed, read, NOON).json()["seen"][0].clone();
    // A look whose time is a session's clock's isn't said as opened
    // in the launcher. One read by the stamp of its opening is said
    // as stamped, standing opened or answered; one that only shows,
    // resolved as seen, holds no such stamp and is said by the
    // resolving its time is.
    let stamped = "was stamped as opened 5 m after, by a session's clock, which can run late";
    let resolved = "was resolved as seen 5 m after by a session, a time that follows its \
        opening and can run late";
    for (state, field, dated) in [
        ("opened", "openedAt", stamped),
        ("resolved", "openedAt", stamped),
        ("resolved", "resolvedAt", resolved),
    ] {
        let mut clocked = knowing(&landed, known.clone());
        clocked.seen[0].look.state = state.to_owned();
        clocked.seen[0].look.field = field;
        let said = told(&landed, &clocked);
        assert!(
            said.contains(&format!("1 h ago and the look named a {dated}\n"))
                && seen(&clocked)["in_launcher"] == json!(false),
            "a look {state} and read by its {field} wasn't said to him as its file \
             dates it, or was given to a script as dated by the launcher: {said}"
        );
    }
    // A look's id is any session's to write: a person is told it as
    // one short word, and a script is given it whole.
    let long = format!("b\n{}", "c".repeat(80));
    let mut forged = knowing(&landed, known);
    forged.seen[0].look.look.clone_from(&long);
    assert!(
        told(&landed, &forged).contains(&format!("the look named b?{}... was", "c".repeat(62)))
            && seen(&forged)["look"] == json!(long),
        "a look's id wasn't said to him as one short word, marked where it was cut, or \
         a script wasn't given it whole"
    );
}

#[test]
fn a_session_that_landed_after_one_he_saw_has_a_row_and_its_seen_landing_said() {
    let (landed, known) = seeing();
    // The gate lands once more, elsewhere, after the one he has seen.
    let mut after = landed.to_vec();
    after.push(landing(55, "GATE01", "core.nix#4", None));
    let read = knowing(&after, known);
    let said = told(&after, &read);
    assert!(
        said.contains("\nGATE01          1  1 landing 65 min ago (core.nix#4)\n")
            && said.contains("\nOTHER1          1  1 landing 70 min ago (core.nix#3)\n")
            && said.contains(
                "\ncore.nix#2 by GATE01 is read as seen, so that session's run is counted \
                 from after it: "
            )
            && !said.contains("ends"),
        "a session that landed again after a landing he has seen lost its row, or the \
         landing its run is counted from wasn't said, or was said to have ended a run \
         the row above it shows: {said}"
    );
    let json = Answer::of(&after, &read, NOON).json();
    assert_eq!(
        (
            &json["runs"][0]["changes"],
            &json["seen"][0]["change"],
            &json["seen"][0]["by"]
        ),
        (
            &json!(["core.nix#4"]),
            &json!("core.nix#2"),
            &json!("GATE01")
        ),
        "the JSON form didn't give such a session both its run and the landing it is \
         counted from"
    );
}

#[test]
fn what_the_machine_didnt_read_is_said_above_the_rows_it_changes_the_reading_of() {
    let (landed, known) = seeing();
    let mut read = knowing(&landed, known);
    read.unread = vec!["a journal wasn't read:\nits\u{1b} own\twords".to_owned()];
    let said = told(&landed, &read);
    assert!(
        said.starts_with(
            "Landed in the last day\n3 changes, 0 with something for you to see; at most 2 \
             pieces in a row may give you none\n\na journal wasn't read: its own words\n\nnone \
             of them"
        ),
        "what didn't read wasn't said above the rows, as one line with no escape of a \
         terminal's, whatever the words of another program it holds: {said}"
    );
    assert_eq!(
        Answer::of(&landed, &read, NOON).json()["unread"],
        json!(["a journal wasn't read:\nits\u{1b} own\twords"]),
        "the JSON form left out a source that didn't read, or didn't give its words whole"
    );
    // Looks that read and were passed over are said after it, the
    // first named short, and given to a script as records, apart from
    // what didn't read.
    let passed = |look: &str, opener: Value| Passed {
        look: look.to_owned(),
        by: "GATE01".to_owned(),
        opener,
    };
    read.looks = "/looks".into();
    read.passed = vec![
        passed("b\nb", json!("a press")),
        passed("c", json!("a press")),
        passed("d", json!({"kind": "press"})),
    ];
    let said = told(&landed, &read);
    assert!(
        said.contains(
            "its own words\nlooks at /looks that name an opener this cadence doesn't know, \
             and so see no landing: 3, their files giving 2 openers: the name a?press, \
             given by 2 of the looks, the first of those the look b?b of GATE01; a record \
             and no name, given by 1 of the looks, the look d of GATE01. An opener the \
             harness's source writes is cadence's to learn, and a file that gives any \
             other names the session to ask whether it wrote it. For each look it passes \
             over when it is run, cadence landed --format json gives the id, the session \
             and the opener as the file holds them\n\nnone of"
        ),
        "the looks passed over weren't said above the rows, after what didn't read, \
         with how many, each opener their files give, the most given first, with \
         how many give it and the first of those by its id and its session, each \
         as one short word, what to do of them and where each look is given: {said}"
    );
    let json = Answer::of(&landed, &read, NOON).json();
    assert_eq!(
        (
            &json["passed_over"],
            json["unread"].as_array().map(Vec::len)
        ),
        (
            &json!([{"look": "b\nb", "by": "GATE01", "opener": "a press"},
                {"look": "c", "by": "GATE01", "opener": "a press"},
                {"look": "d", "by": "GATE01", "opener": {"kind": "press"}}]),
            Some(1)
        ),
        "the JSON form didn't give each look passed over as a record, whole, with \
         what its file holds as the opener though that is no name, or said them \
         among the sources that didn't read"
    );
    read.passed.clear();
    // In a room of forty cells each entry wraps at whole words, its
    // further lines hung, so the next entry is told from it.
    read.unread = vec!["a journal wasn't read, so no landing is read as seen".to_owned()];
    let narrow = Answer::of(&landed, &read, NOON).said(&Pen::plain(), Room::Cells(40));
    let under = narrow.rsplit("\n\n").next().unwrap_or_default();
    assert!(
        under.lines().all(|line| line.chars().count() <= 40)
            && under.starts_with(
                "core.nix#2 by GATE01 is read as seen, so\n  that session's run is counted from\n"
            )
            && under.contains(
                "\n  opened in the launcher 5 m after\n\
                 every session is read alike here; on the\n  card "
            )
            && narrow.contains("\n\na journal wasn't read, so no landing is\n  read as seen\n\n"),
        "a line under or above the rows ran past the room, wasn't wrapped at whole \
         words, or its further lines weren't hung so the next entry is told from it: \
         {narrow}"
    );
}
