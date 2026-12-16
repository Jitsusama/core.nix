//! `mycelium vita` keeping its count, as its own process: a follower
//! keeps each count a line of its day and the latest whole, with what
//! it cost to count and what the node served before it; the count kept
//! is said as the node serves it; and a day of the lines kept is
//! counted in turn, with no cell to keep that count.

use std::io::{BufRead as _, BufReader};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use serde_json::{Value, json};

mod socket_home;
mod vita_asked;
mod vita_node;

use socket_home::home;
use vita_asked::asked as vita;
use vita_node::{Held, stand_in};

/// What `mycelium vita` and `words` did, and what it printed.
fn ran(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let ran = vita(home, socket, words).output().expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// Where a follower keeps its counts under `home`.
fn kept_in(home: &Path) -> PathBuf {
    home.join("mycelium/vita")
}

/// A realm of two cells on one machine, and the count a node serves as
/// kept where it serves one.
fn realm(serves: Option<Value>) -> Held {
    let cell = |name: &str, standing: &str| {
        json!({
            "key": format!("cell:{name}"), "kind": "cell", "type": "session", "name": name,
            "id": format!("id-{name}"), "standing": standing, "machine": "kestrel",
        })
    };
    let mut held = json!({
        "cell": [cell("HARBOR", "moving"), cell("JETTYS", "quiet")],
        "session": [{"key": "session:id-HARBOR", "kind": "session"},
                    {"key": "session:id-JETTYS", "kind": "session"}],
        "machine": [{"key": "machine:kestrel", "kind": "machine", "name": "kestrel",
                     "here": true}],
        "woven": [], "end": [], "unanswered": [], "receptor": [], "tie": [], "waiting": [],
        "landing": [],
    });
    if let Some(serves) = serves {
        held["vita"] = serves;
    }
    held.as_object().expect("an object").clone()
}

/// The latest count a follower of the node at `socket` kept under
/// `home`, and the lines of its day, once it has kept one; the follower
/// is stopped then. It prints each count once it is kept, so its first
/// line is waited for and no time is held against a busy machine.
fn followed(home: &Path, socket: &Path) -> (Value, Vec<Value>) {
    let mut follower = vita(home, socket, &["--follow", "-o", "json"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let latest = kept_in(home).join("now.json");
    let mut printed = String::new();
    BufReader::new(follower.stdout.take().expect("what it prints"))
        .read_line(&mut printed)
        .expect("its first count");
    assert!(
        printed.ends_with('\n'),
        "a follower prints its first count whole: {printed}"
    );
    follower.kill().expect("the follower is stopped");
    follower.wait().expect("the follower ends");
    let now: Value =
        serde_json::from_slice(&std::fs::read(latest).expect("the latest")).expect("a count");
    let day = now["at"].as_str().expect("when it was read")[..10].to_owned();
    let lines = std::fs::read_to_string(kept_in(home).join(format!("{day}.jsonl")))
        .expect("the file of the day it was read, by the clock every machine shares");
    let lines = lines
        .lines()
        .map(|line| serde_json::from_str(line).expect("a count a line"))
        .collect();
    (now, lines)
}

#[test]
fn a_follower_keeps_each_count_a_line_of_its_day_and_the_latest_whole() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(None));
    let (now, lines) = followed(home.path(), &socket);
    assert_eq!(now["schema"], "mycelium.vita/1", "the latest is a count");
    assert_eq!(now["cells"]["alive"], 2, "of the node's own records");
    assert_eq!(
        lines,
        std::slice::from_ref(&now),
        "and the day's line is the same count"
    );
    assert!(
        now["followed"]["took_ms"].is_u64(),
        "which says how long it took to count: {now}"
    );
}

/// A realm whose cell HARBOR the node judges stuck and whose cell
/// JETTYS has stood out of reach ten minutes.
fn ill() -> Held {
    let mut held = realm(None);
    held["session"][0]["stuck"] = json!({"why": "gone", "since": 1, "by": "node"});
    let since = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    held["cell"][1]["standing"] = "unreachable".into();
    held["cell"][1]["unreachable_since"] = since.to_string().into();
    held
}

/// Lays `count` under `home` as the latest a follower kept there.
fn kept_before(home: &Path, count: &Value) {
    std::fs::create_dir_all(kept_in(home)).expect("the folder a follower keeps in");
    std::fs::write(kept_in(home).join("now.json"), count.to_string()).expect("the latest");
}

// A surface that reads the count kept holds no memory of its own, and
// a wrong that is gone at the next count is no cause for alarm: a
// reader that failed one round, a link that dropped and came back. So
// the keeper says how many kept minutes running each wrong has stood.
#[test]
fn each_wrong_kept_says_how_many_kept_minutes_running_it_has_stood() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, ill());
    kept_before(
        home.path(),
        &json!({
            "schema": "mycelium.vita/1", "realm": "work", "at": "2026-12-16T19:00:06Z",
            "well": false, "wrong": [{"what": "stuck", "n": 2, "minutes": 3}],
        }),
    );
    let (now, lines) = followed(home.path(), &socket);
    assert_eq!(
        now["wrong"],
        json!([
            {"what": "stuck", "n": 1, "minutes": 4},
            {"what": "out_of_reach", "n": 1, "minutes": 1},
        ]),
        "what stood at the count before has stood a minute more, however many of \
         them there are now, and what is new has stood one: {now}"
    );
    assert_eq!(lines.last(), Some(&now), "and the day's line says the same");
}

// A minute the node gave no count says nothing of what is wrong, so it
// neither adds to how long a wrong has stood nor ends it: the count
// after it goes on from the last that had numbers.
#[test]
fn a_minute_with_no_count_neither_adds_to_what_stood_nor_ends_it() {
    let (home, socket) = home();
    kept_before(
        home.path(),
        &json!({
            "schema": "mycelium.vita/1", "realm": "work", "at": "2026-12-16T19:00:06Z",
            "well": false, "wrong": [{"what": "stuck", "n": 1, "minutes": 3}],
        }),
    );
    let (unanswered, _) = followed(home.path(), &socket);
    assert_eq!(unanswered["wrong"], json!([]), "{unanswered}");
    assert_eq!(
        unanswered["stood"],
        json!([{"what": "stuck", "n": 1, "minutes": 3}]),
        "a minute with no count carries what stood before it: {unanswered}"
    );

    let _asked = stand_in(&socket, ill());
    let (now, _) = followed(home.path(), &socket);
    assert_eq!(
        now["wrong"][0],
        json!({"what": "stuck", "n": 1, "minutes": 4}),
        "the minute with no count was not counted, and didn't begin it again: {now}"
    );
    assert_eq!(
        now["stood"],
        Value::Null,
        "a count with numbers carries none"
    );
}

// A line a minute is megabytes a day, and nothing else takes a day's
// file away, so the follower keeps a fortnight of them and no more.
// The fortnight is counted back from the day the follower's own count
// says, so midnight passing as the case runs moves nothing it reads.
#[test]
fn a_follower_keeps_a_fortnight_of_days_and_takes_the_older_away() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(None));
    let folder = kept_in(home.path());
    std::fs::create_dir_all(&folder).expect("the folder the counts are kept in");
    let today = jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let laid: Vec<jiff::civil::Date> = (1..=20)
        .map(|ago| today.saturating_sub(jiff::Span::new().days(ago)))
        .collect();
    let file = |day: &jiff::civil::Date| folder.join(format!("{day}.jsonl"));
    let others = ["notes.jsonl", "2026-01-01.json", "20260101.jsonl"].map(|name| folder.join(name));
    for file in laid.iter().map(file).chain(others.iter().cloned()) {
        std::fs::write(file, "{}\n").expect("a file laid before the follower runs");
    }

    let (now, _) = followed(home.path(), &socket);

    let counted: jiff::civil::Date = now["at"].as_str().expect("when it was read")[..10]
        .parse()
        .expect("a day");
    let oldest = counted.saturating_sub(jiff::Span::new().days(13));
    for day in &laid {
        assert_eq!(
            file(day).exists(),
            *day >= oldest,
            "counting on {counted}, {day} stays only if it is one of the fourteen days \
             that end on that one"
        );
    }
    for other in &others {
        assert!(other.exists(), "a file that is no day's stays: {other:?}");
    }
}

#[test]
fn a_follower_says_what_the_node_served_before_it_kept_the_next() {
    let (home, socket) = home();
    let served = json!([{"key": "vita:now", "kind": "vita", "at": "2026-12-14T10:00:00Z"}]);
    let asked = stand_in(&socket, realm(Some(served)));
    let (now, _) = followed(home.path(), &socket);
    let served = &now["followed"]["served"];
    assert_eq!(
        served["at"], "2026-12-14T10:00:00Z",
        "the count a surface was showing: {now}"
    );
    assert!(
        served["ms"].is_u64(),
        "and how long the node took to say it"
    );
    assert_eq!(served["unread"], Value::Null);
    let asked = asked.lock().expect("what was asked");
    assert!(
        asked.contains(&json!({"id": 1, "ask": "list", "kind": "vita", "fields": ["at"]})),
        "asked as a surface asks, of the kind alone: {asked:?}"
    );
}

#[test]
fn a_node_that_serves_no_count_is_said_in_its_words() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(None));
    let (now, _) = followed(home.path(), &socket);
    let served = &now["followed"]["served"];
    assert_eq!(served["at"], Value::Null, "no count is made up: {now}");
    assert_eq!(served["unread"], "this node holds no \"vita\"");
}

#[test]
fn a_minute_no_node_answers_is_kept_as_no_count_and_never_the_last_one() {
    let (home, socket) = home();
    let (now, lines) = followed(home.path(), &socket);
    assert_eq!(now["well"], Value::Null, "nothing is said well: {now}");
    assert!(
        now["unread"].is_string(),
        "it says why it holds no count: {now}"
    );
    assert_eq!(now["cells"], Value::Null, "and no number stands in: {now}");
    assert_eq!(
        lines,
        std::slice::from_ref(&now),
        "the day's line says the same"
    );

    let mut served = now;
    served["key"] = "vita:now".into();
    served["kind"] = "vita".into();
    served["unread"] = "the node didn't answer within 4 s".into();
    let (home, socket) = self::home();
    let _asked = stand_in(&socket, realm(Some(json!([served]))));
    let (_, drawn) = ran(home.path(), &socket, &["--kept"]);
    let head = "work · can't say: the node didn't answer within 4 s · read ";
    assert!(
        drawn.starts_with(head) && drawn.lines().count() == 1,
        "a person reads why on the one line, with no row of numbers: {drawn}"
    );
}

#[test]
fn a_node_too_busy_to_answer_is_said_so() {
    let (home, socket) = home();
    // Takes the connection and says nothing, as a node whose one
    // thread is busy does.
    let _silent = UnixListener::bind(&socket).expect("a socket");
    let (ran, printed) = ran(home.path(), &socket, &["-o", "json"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && printed.is_empty(),
        "no count is said and none is drawn: {printed}"
    );
    assert!(
        said.contains("the node didn't answer within 4 s"),
        "in words a person can act on: {said}"
    );
}

#[test]
fn the_count_kept_is_said_as_the_node_serves_it() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(None));
    let (_, counted) = ran(home.path(), &socket, &["-o", "json"]);
    let counted: Value = serde_json::from_str(&counted).expect("a count");
    let mut served = counted.clone();
    served["key"] = "vita:now".into();
    served["kind"] = "vita".into();

    let (home, socket) = self::home();
    let _asked = stand_in(&socket, realm(Some(json!([served]))));
    let (_, kept) = ran(home.path(), &socket, &["--kept", "-o", "json"]);
    let kept: Value = serde_json::from_str(&kept).expect("a count");
    assert_eq!(
        kept, counted,
        "the count as it was kept, less what the node adds to a record"
    );
    let (_, drawn) = ran(home.path(), &socket, &["--kept"]);
    assert!(
        drawn.starts_with("work · well"),
        "drawn as a count read now is: {drawn}"
    );
    assert!(
        drawn.contains("\ncells      2 alive · 1 moving · 1 quiet\n"),
        "with its cells on their row: {drawn}"
    );
}

#[test]
fn no_count_kept_is_said_and_ends_as_a_failure() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(Some(json!([]))));
    let (ran_empty, printed) = ran(home.path(), &socket, &["--kept"]);
    let said = String::from_utf8_lossy(&ran_empty.stderr);
    assert!(!ran_empty.status.success(), "no count is no success");
    assert!(printed.is_empty(), "and nothing is drawn as one: {printed}");
    assert!(
        said.contains("the node holds no count kept") && said.contains("mycelium vita --follow"),
        "it says what would keep one: {said}"
    );

    let (home, socket) = self::home();
    let _asked = stand_in(&socket, realm(None));
    let (ran_refused, _) = ran(home.path(), &socket, &["--kept"]);
    let said = String::from_utf8_lossy(&ran_refused.stderr);
    assert!(
        !ran_refused.status.success(),
        "a kind the node doesn't serve is no success: {said}"
    );
    assert!(
        said.contains("this node holds no \"vita\""),
        "a node that serves no such kind is said in its words: {said}"
    );
}

// A refusal that names a call is held to it: the call it names is
// run as it is written, and keeps what the refusal said was missing.
#[test]
fn the_call_no_count_kept_names_keeps_one() {
    let (home, socket) = home();
    let _asked = stand_in(&socket, realm(Some(json!([]))));
    let said = ran(home.path(), &socket, &["--kept"]).0.stderr;
    let said = String::from_utf8_lossy(&said).into_owned();
    let named = said.split('`').nth(1).expect("a call in backticks");
    assert_eq!(named, "mycelium vita --follow", "the call it names: {said}");

    let (now, lines) = followed(home.path(), &socket);
    assert_eq!(
        now["schema"], "mycelium.vita/1",
        "run as written, it keeps a count: {now}"
    );
    assert_eq!(lines.len(), 1, "a line of its day");
}

/// A count a follower kept at `at`, the swarm `well` or not or not
/// said, the groups in `unread` not read, having taken `took` to count
/// and the node having `served` what it did.
fn kept(realm: &str, at: &str, well: &Value, unread: &[&str], took: u64, served: &Value) -> Value {
    let mut count = json!({
        "schema": "mycelium.vita/1", "realm": realm, "at": at, "well": well,
        "followed": {"took_ms": took, "served": served},
    });
    for group in [
        "cells",
        "ended",
        "necromass",
        "questions",
        "needs",
        "overloaded",
        "talk",
        "receptors",
        "for_you",
        "landed",
    ] {
        let why = unread.contains(&group).then_some("no record says it");
        count[group] = json!({"at": at, "unread": why});
    }
    count
}

/// A home whose follower kept three counts of the work realm on 14 Dec
/// 2026 and a minute its node gave it none, one count of another realm
/// that day and one of the day after.
fn a_day_kept() -> tempfile::TempDir {
    let (home, _) = home();
    let first = "2026-12-14T00:00:30Z";
    let none = json!({"ms": 3, "at": null, "unread": "the node holds no count kept"});
    let latest = json!({"ms": 5, "at": first, "unread": null});
    // The node still says the first count a minute after the second was
    // kept, and takes over two seconds to.
    let stale = json!({"ms": 2100, "at": first, "unread": null});
    let never = ["needs", "overloaded"];
    let well = json!(true);
    let day = [
        kept("work", first, &well, &never, 400, &none),
        kept(
            "work",
            "2026-12-14T00:01:30Z",
            &json!(false),
            &never,
            2500,
            &latest,
        ),
        kept(
            "work",
            "2026-12-14T00:02:30Z",
            &Value::Null,
            &["needs", "overloaded", "receptors"],
            900,
            &stale,
        ),
        kept("play", "2026-12-14T00:03:30Z", &well, &[], 9000, &latest),
    ];
    let after = kept("work", "2026-12-15T00:00:30Z", &well, &[], 9000, &latest);
    let why = "the node didn't answer within 4 s";
    let unanswered = json!({
        "schema": "mycelium.vita/1", "realm": "work", "at": "2026-12-14T00:04:30Z",
        "well": null, "wrong": [], "unread": why,
        "followed": {"took_ms": 4000, "served": {"ms": null, "at": null, "unread": why}},
    });
    let folder = kept_in(home.path());
    std::fs::create_dir_all(&folder).expect("the folder");
    let lines = |counts: &[Value]| {
        let lines: Vec<String> = counts.iter().map(Value::to_string).collect();
        lines.join("\n") + "\n"
    };
    let written = lines(&[&day[..], &[unanswered]].concat());
    std::fs::write(folder.join("2026-12-14.jsonl"), written).expect("a day's file");
    std::fs::write(folder.join("2026-12-15.jsonl"), lines(&[after])).expect("the next day's file");
    home
}

#[test]
fn a_day_is_counted_from_the_lines_kept_of_it() {
    let home = a_day_kept();
    let nowhere = home.path().join("no-node.sock");
    let (ran, printed) = ran(
        home.path(),
        &nowhere,
        &["--day", "2026-12-14", "-o", "json"],
    );
    assert!(ran.status.success(), "no node is asked for a day gone by");
    let day: Value = serde_json::from_str(&printed).expect("one line of JSON");
    assert_eq!(
        day,
        json!({
            "schema": "mycelium.vita.day/1",
            "realm": "work",
            "day": "2026-12-14",
            "minutes": 1440,
            "readings": 4,
            "well": 1,
            "not_well": 1,
            "cant_say": 1,
            "no_answer": 1,
            "counted": {"slowest_ms": 4000, "past_bound": 2, "bound_ms": 2000},
            "served": {"slowest_ms": 2100, "past_bound": 1, "bound_ms": 2000, "unread": 2,
                       "stale": 1},
            "numbers": {"of": 10, "read": 7, "unread": ["needs", "overloaded", "receptors"]},
        }),
        "its own realm's lines of that day alone"
    );
}

#[test]
fn a_day_no_line_was_kept_of_says_no_slowest_and_never_none() {
    let home = a_day_kept();
    let nowhere = home.path().join("no-node.sock");
    let (_, printed) = ran(
        home.path(),
        &nowhere,
        &["--day", "2026-12-13", "-o", "json"],
    );
    let day: Value = serde_json::from_str(&printed).expect("one line of JSON");
    assert_eq!(day["readings"], 0);
    assert_eq!(
        day["counted"]["slowest_ms"],
        Value::Null,
        "not timed: {day}"
    );
    assert_eq!(day["served"]["slowest_ms"], Value::Null);
    let (_, drawn) = ran(home.path(), &nowhere, &["--day", "2026-12-13"]);
    assert_eq!(drawn, "work · 13 Dec · 0 of 1,440 minutes read\n");
}

#[test]
fn a_person_reads_a_day_on_a_row_for_each_thing_counted() {
    let home = a_day_kept();
    let nowhere = home.path().join("no-node.sock");
    let (_, drawn) = ran(home.path(), &nowhere, &["--day", "2026-12-14"]);
    assert_eq!(
        drawn,
        "work · 14 Dec · 4 of 1,440 minutes read\n\
         \n\
         well       1 · not well 1 · can't say 1 · no answer 1\n\
         counted    slowest 4 s · 2 past 2 s\n\
         served     slowest 2 s 100 ms · 1 past 2 s · 1 not the count last kept · \
         2 not served\n\
         numbers    7 of 10 read · not read: needs, overload, receptors\n"
    );
}
