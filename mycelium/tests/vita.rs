//! `mycelium vita` as its own process: the swarm's health read from a
//! node's own records in one ask, each number said with when it was
//! read, one no record says said as unread and never as none, the
//! swarm well only where nothing that can be wrong is, and each web
//! counted by itself. A stand-in answers as a node does, each kind
//! with the fields the command asks it for.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

mod one_line;
mod socket_home;
mod vita_asked;
mod vita_node;

use one_line::line;
use socket_home::home;
use vita_asked::asked;
use vita_node::{Held, stand_in};

/// What `mycelium vita` and `words` did, asked of the node at `socket`.
fn vita(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let ran = asked(home, socket, words).output().expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// The instant `hours` hours and half an hour more before now, as a
/// node writes one: the half so an age reads as its whole hours, and a
/// day's edge falls the same side, however long a busy machine takes to
/// ask the command.
fn ago(hours: i64) -> String {
    let ago = jiff::SignedDuration::from_secs(hours * 60 * 60 + 30 * 60);
    (jiff::Timestamp::now() - ago).to_string()
}

/// A session's cell named `name`, standing as `standing` on `machine`,
/// woven into `web` where it is in one.
fn cell(name: &str, standing: &str, machine: &str, web: Option<&str>) -> Value {
    let mut cell = json!({
        "key": format!("cell:{name}"), "kind": "cell", "type": "session", "name": name,
        "id": format!("id-{name}"), "standing": standing, "machine": machine,
    });
    if let Some(web) = web {
        cell["woven"] = web.into();
    }
    cell
}

/// The cell named `name` in the web `moored`, out of reach since
/// `seconds` ago, as a node dates the mark of one.
fn out_of_reach(name: &str, seconds: i64) -> Value {
    let since = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(seconds);
    let mut cell = cell(name, "unreachable", "skiff", Some("moored"));
    cell["unreachable_since"] = since.to_string().into();
    cell
}

/// The record of the session behind the cell named `name`, stuck as
/// `stuck` says where it is.
fn session(name: &str, stuck: Option<&str>) -> Value {
    let mut session = json!({"key": format!("session:id-{name}"), "kind": "session"});
    if let Some(why) = stuck {
        session["stuck"] = json!({"why": why, "since": 1, "by": "node"});
    }
    session
}

/// A realm of seven cells on three machines, two webs and one cell on
/// its own, as home's node holds one: every kind the count reads.
fn realm() -> Held {
    let held = json!({
        "cell": [
            cell("HARBOR", "moving", "kestrel", Some("harbor")),
            cell("JETTYS", "quiet", "kestrel", Some("harbor")),
            cell("QUAYED", "needs-you", "osprey", Some("harbor")),
            cell("MOORED", "moving", "osprey", Some("moored")),
            cell("ANCHOR", "dormant", "skiff", Some("moored")),
            cell("ADRIFT", "unreachable", "skiff", Some("moored")),
            cell("SOLOED", "quiet", "kestrel", None),
            {"key": "cell:kestrel", "kind": "cell", "type": "machine", "name": "kestrel"},
            {"key": "cell:slack@kestrel", "kind": "cell", "type": "receptor",
             "name": "slack@kestrel"},
        ],
        "session": [
            session("HARBOR", None), session("JETTYS", Some("gone")), session("QUAYED", None),
            session("MOORED", None), session("ANCHOR", None), session("ADRIFT", None),
            session("SOLOED", None),
        ],
        "machine": [
            {"key": "machine:kestrel", "kind": "machine", "name": "kestrel", "here": true},
            {"key": "machine:osprey", "kind": "machine", "name": "osprey", "here": false},
            {"key": "machine:skiff", "kind": "machine", "name": "skiff", "here": false},
        ],
        "woven": [
            {"key": "woven:harbor", "kind": "woven", "name": "harbor", "title": "Harbour Walls"},
            {"key": "woven:moored", "kind": "woven", "name": "moored", "title": "Moorings"},
        ],
        "end": [
            {"key": "end:a", "kind": "end", "since": ago(1), "why": "ended", "how": "asked"},
            {"key": "end:b", "kind": "end", "since": ago(2), "why": "ended", "how": "exited",
             "code": 0},
            {"key": "end:c", "kind": "end", "since": ago(3), "why": "ended", "how": "exited",
             "code": 1},
            {"key": "end:d", "kind": "end", "since": ago(4), "why": "ended", "how": "killed",
             "signal": 9},
            {"key": "end:e", "kind": "end", "since": ago(5), "why": "ended"},
            {"key": "end:f", "kind": "end", "since": ago(30), "why": "ended", "how": "killed",
             "signal": 9},
        ],
        "unanswered": [
            {"key": "unanswered:1", "kind": "unanswered", "intent": "question",
             "since": ago(26)},
            {"key": "unanswered:2", "kind": "unanswered", "intent": "question", "since": ago(1)},
            {"key": "unanswered:3", "kind": "unanswered", "intent": "hold", "since": ago(3)},
        ],
        "receptor": [
            {"key": "receptor:slack", "kind": "receptor", "source": "slack",
             "machine": "kestrel", "state": "reading"},
            {"key": "receptor:mail", "kind": "receptor", "source": "mail",
             "machine": "kestrel", "state": "quiet"},
            {"key": "receptor:calls", "kind": "receptor", "source": "calls",
             "machine": "kestrel", "state": "off"},
        ],
        "tie": [
            {"key": "tie:HARBOR", "kind": "tie", "hour": 40, "today": 400, "ties": 3},
            {"key": "tie:JETTYS", "kind": "tie", "hour": 20, "today": 100, "ties": 2},
            {"key": "tie:QUAYED", "kind": "tie", "hour": 10, "today": 100, "ties": 2},
            {"key": "tie:MOORED", "kind": "tie", "hour": 10, "today": 100, "ties": 1},
            {"key": "tie:ANCHOR", "kind": "tie", "hour": 10, "today": 100, "ties": 1},
            {"key": "tie:SOLOED", "kind": "tie", "hour": 10, "today": 200, "ties": 1},
            {"key": "tie:HARBOR~JETTYS", "kind": "tie", "hour": [3, 4], "today": [30, 40]},
            {"key": "tie:receptor:slack@kestrel", "kind": "tie", "hour": 1, "today": 4,
             "ties": 2},
            {"key": "tie:HARBOR~receptor:slack@kestrel", "kind": "tie", "hour": [0, 1],
             "today": [0, 4]},
        ],
        "waiting": [
            {"key": "waiting:Q:one", "kind": "waiting", "ready": true},
            {"key": "waiting:Q:two", "kind": "waiting", "ready": false},
        ],
        "landing": [
            {"key": "landing:1", "kind": "landing", "at": ago(1)},
            {"key": "landing:2", "kind": "landing", "at": ago(23)},
            {"key": "landing:3", "kind": "landing", "at": ago(24)},
        ],
    });
    let Value::Object(held) = held else {
        unreachable!("the realm is an object")
    };
    held
}

/// `held` without each kind of `kinds`, as a node that serves fewer.
fn without(mut held: Held, kinds: &[&str]) -> Held {
    for kind in kinds {
        held.remove(*kind);
    }
    held
}

/// `held` with its `kind`'s records `records`.
fn with(mut held: Held, kind: &str, records: Value) -> Held {
    held.insert(kind.to_owned(), records);
    held
}

// The swarm's health is one count, since no other command says it as
// one: `health` says links, `cells` never says stuck, and deaths,
// receptors and what waits each lie in a record of their own.
#[test]
fn every_number_of_the_count_is_read_from_the_nodes_records() {
    let (home, socket) = home();
    stand_in(&socket, realm());

    let (ran, printed) = vita(home.path(), &socket, &["-o", "json"]);
    assert!(ran.status.success(), "it reads the node: {ran:?}");
    let count = line(&printed);
    assert_eq!(count["schema"], "mycelium.vita/1");
    assert_eq!(count["realm"], "work");
    let at: jiff::Timestamp = (count["at"].as_str().expect("when it was read"))
        .parse()
        .expect("an instant");
    assert!(
        (jiff::Timestamp::now() - at).get_seconds() < 60,
        "it was read now"
    );
    assert_eq!(
        count["cells"],
        json!({
            "at": count["at"], "unread": null, "alive": 7, "moving": 2, "quiet": 1,
            "dormant": 1, "paused": 0, "needs_you": 1, "out_of_reach": 1,
            "lately_out_of_reach": 0, "stuck": 1,
        }),
        "each cell is counted once, a stuck one as stuck and not as it stood, and one \
         out of reach that says no time it went as out of reach for long"
    );
    assert_eq!(
        count["ended"],
        json!({
            "at": count["at"], "unread": null, "hours": 24, "n": 5, "asked": 1, "exited": 1,
            "failed": 1, "killed": 1, "unstarted": 0, "unsaid": 1,
            "machine": "kestrel", "machines_unread": 2,
        }),
        "the day's ends by how, one with no how as its own row, and how many \
         machines' ends this node keeps none of"
    );
    assert_eq!(count["questions"]["waiting"], 2);
    assert_eq!(count["questions"]["holds"], 1);
    let oldest: jiff::Timestamp = (count["questions"]["oldest"].as_str())
        .expect("the oldest question's time")
        .parse()
        .expect("an instant");
    assert!(
        (jiff::Timestamp::now() - oldest).get_seconds() >= 26 * 60 * 60,
        "the oldest question is the one a day old, not the hold"
    );
    assert_eq!(
        count["talk"],
        json!({
            "at": count["at"], "unread": null, "cells": 6, "hour": 100,
            "hour_busiest_five": 90, "today": 1000, "today_busiest_five": 900,
        }),
        "what the cells sent, and how much of it the busiest five did"
    );
    assert_eq!(
        count["receptors"],
        json!({
            "at": count["at"], "unread": null, "feeding": 1, "silent": 1, "off": 1,
            "failing": 0,
        }),
        "a receptor that fed a cell today feeds; one that reads and fed none is silent"
    );
    assert_eq!(
        count["for_you"],
        json!({"at": count["at"], "unread": null, "cells": 1, "to_dos": 2, "ready": 1}),
    );
    assert_eq!(
        count["landed"],
        json!({
            "at": count["at"], "unread": null, "hours": 24, "n": 2,
            "machine": "kestrel", "machines_unread": 2,
        }),
    );
}

// A number that can't be read says so rather than showing zero, since
// whoever tends the swarm by it would read «none» as «well». No record
// a node holds says a need was taken or what a cell heard.
#[test]
fn what_no_record_says_is_unread_and_never_none() {
    let (home, socket) = home();
    stand_in(&socket, realm());

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    for (group, fields) in [
        ("needs", &["put", "fit", "unfit", "taken"][..]),
        ("overloaded", &["n"][..]),
    ] {
        assert!(
            count
                .get(group)
                .unwrap_or_else(|| panic!("the count holds {group}: {count}"))
                .get("unread")
                .unwrap_or_else(|| panic!("{group} holds whether it was read: {count}"))
                .as_str()
                .is_some_and(|why| !why.is_empty()),
            "{group} says why it isn't read: {count}"
        );
        for field in fields {
            assert_eq!(count[group][*field], Value::Null, "{group}'s {field}");
        }
    }
}

// A worker machine's socket serves no `end`, `landing` or `waiting`,
// and an older node none of the newer kinds: each is unread there, in
// the node's own words.
#[test]
fn a_kind_the_node_doesnt_serve_is_unread_in_its_words() {
    let (home, socket) = home();
    stand_in(&socket, without(realm(), &["end", "landing", "waiting"]));

    let (ran, printed) = vita(home.path(), &socket, &["-o", "json"]);
    assert!(ran.status.success(), "it still says what it read: {ran:?}");
    let count = line(&printed);
    assert_eq!(count["ended"]["n"], Value::Null);
    assert_eq!(count["ended"]["killed"], Value::Null);
    assert_eq!(
        count["ended"]["unread"], "this node holds no \"end\"",
        "the node's refusal is why"
    );
    assert_eq!(count["landed"]["n"], Value::Null);
    assert_eq!(count["landed"]["unread"], "this node holds no \"landing\"");
    assert_eq!(count["for_you"]["to_dos"], Value::Null);
    assert_eq!(count["for_you"]["ready"], Value::Null);
    assert_eq!(
        count["for_you"]["cells"], 1,
        "the cells that need him are read still"
    );
    assert_eq!(count["for_you"]["unread"], "this node holds no \"waiting\"");
    assert_eq!(count["cells"]["alive"], 7, "what it serves is read");
}

#[test]
fn the_swarm_is_not_well_while_a_cell_is_stuck_or_out_of_reach() {
    let (home, socket) = home();
    stand_in(&socket, realm());

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], false);
    assert_eq!(
        count["wrong"],
        json!([{"what": "stuck", "n": 1}, {"what": "out_of_reach", "n": 1}]),
    );
}

// A node that begins again holds every other machine's cells out of
// reach until its links stand: on 16 December 2026 a count two seconds
// after one began read 228 so and not well, and the next, 44 seconds
// on, read none. What went this minute is said, and is not yet wrong.
#[test]
fn a_cell_lately_out_of_reach_is_counted_so_and_leaves_the_swarm_well() {
    let (home, socket) = home();
    let mut held = sound();
    held["cell"][5] = out_of_reach("ADRIFT", 20);
    stand_in(&socket, held);

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], true, "{count}");
    assert_eq!(count["wrong"], json!([]));
    assert_eq!(count["cells"]["lately_out_of_reach"], 1, "{count}");
    assert_eq!(
        count["cells"]["out_of_reach"], 0,
        "it is counted once, on the row of those lately gone: {count}"
    );
    assert_eq!(count["cells"]["alive"], 7, "and still among the living");
}

#[test]
fn a_cell_out_of_reach_past_three_minutes_is_wrong() {
    let (home, socket) = home();
    let mut held = sound();
    held["cell"][4] = out_of_reach("ANCHOR", 600);
    held["cell"][5] = out_of_reach("ADRIFT", 20);
    stand_in(&socket, held);

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], false, "{count}");
    assert_eq!(
        count["wrong"],
        json!([{"what": "out_of_reach", "n": 1}]),
        "only the one gone ten minutes is wrong"
    );
    assert_eq!(count["cells"]["lately_out_of_reach"], 1, "{count}");
    assert_eq!(
        count["woven"][0]["name"], "moored",
        "its web is the worst: {count}"
    );
    assert_eq!(count["woven"][0]["out_of_reach"], 1, "{count}");
    assert_eq!(count["woven"][0]["lately_out_of_reach"], 1, "{count}");
}

#[test]
fn a_receptor_failing_makes_the_swarm_not_well() {
    let (home, socket) = home();
    let mut held = realm();
    held["receptor"][0]["state"] = "failing".into();
    held["cell"][5]["standing"] = "dormant".into();
    held["session"][1] = session("JETTYS", None);
    stand_in(&socket, held);

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], false);
    assert_eq!(
        count["wrong"],
        json!([{"what": "receptors_failing", "n": 1}])
    );
}

/// A realm with nothing wrong: no cell stuck or out of reach, no
/// receptor failing.
fn sound() -> Held {
    let mut held = realm();
    held["cell"][5]["standing"] = "dormant".into();
    held["session"][1] = session("JETTYS", None);
    held
}

#[test]
fn the_swarm_is_well_where_nothing_that_can_be_wrong_is() {
    let (home, socket) = home();
    stand_in(&socket, sound());

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], true, "{count}");
    assert_eq!(count["wrong"], json!([]));
    assert_eq!(
        count["ended"]["killed"], 1,
        "an end is said and makes no day not well: a node keeps tens of ends a day, \
         most with no how"
    );
}

// Knowing less never reads better: a node that can't say its
// receptors has not said none is failing.
#[test]
fn well_is_not_said_while_what_could_be_wrong_is_unread() {
    let (home, socket) = home();
    stand_in(&socket, without(sound(), &["receptor"]));

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(count["well"], Value::Null, "neither well nor not: {count}");
    assert_eq!(count["wrong"], json!([]));
    assert_eq!(count["receptors"]["failing"], Value::Null);
}

#[test]
fn what_is_wrong_is_said_though_something_else_is_unread() {
    let (home, socket) = home();
    stand_in(&socket, without(realm(), &["receptor"]));

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    assert_eq!(
        line(&printed)["well"],
        false,
        "an ill known is said, whatever else isn't"
    );
}

// «for the whole swarm and for each mission's web»: a web is the
// node's own `woven`, the cells working with each other now, so it
// leans on no quest and no parent.
#[test]
fn each_web_is_counted_by_itself_the_worst_first() {
    let (home, socket) = home();
    stand_in(&socket, realm());

    let (_, printed) = vita(home.path(), &socket, &["-o", "json"]);
    let count = line(&printed);
    assert_eq!(
        count["woven"],
        json!([
            {"name": "harbor", "title": "Harbour Walls", "alive": 3, "moving": 1, "quiet": 0,
             "dormant": 0, "paused": 0, "needs_you": 1, "out_of_reach": 0,
             "lately_out_of_reach": 0, "stuck": 1},
            {"name": "moored", "title": "Moorings", "alive": 3, "moving": 1, "quiet": 0,
             "dormant": 1, "paused": 0, "needs_you": 0, "out_of_reach": 1,
             "lately_out_of_reach": 0, "stuck": 0},
            {"name": null, "title": null, "alive": 1, "moving": 0, "quiet": 1,
             "dormant": 0, "paused": 0, "needs_you": 0, "out_of_reach": 0,
             "lately_out_of_reach": 0, "stuck": 0},
        ]),
        "a web with a cell that needs him is before one without, and the cells \
         woven into none are counted together, last where nothing is wrong there"
    );
}

#[test]
fn the_node_is_asked_once_for_only_the_fields_the_count_reads() {
    let (home, socket) = home();
    let asked = stand_in(&socket, realm());

    let (ran, _) = vita(home.path(), &socket, &["-o", "json"]);
    assert!(ran.status.success(), "the count is read: {ran:?}");
    let asked = asked.lock().expect("what was asked");
    assert_eq!(
        asked.iter().filter(|ask| ask["ask"] == "hello").count(),
        1,
        "one connection reads it all: {asked:?}"
    );
    for ask in asked.iter().filter(|ask| ask["ask"] == "list") {
        assert!(
            ask["fields"]
                .as_array()
                .is_some_and(|fields| !fields.is_empty()),
            "each list names its fields, so two thousand cells answer in kilobytes: {ask}"
        );
    }
}

/// What `mycelium vita` draws of `held` for a person, at 100 columns
/// into a pipe.
fn drawn(held: Held) -> String {
    let (home, socket) = home();
    stand_in(&socket, held);
    let (ran, printed) = vita(home.path(), &socket, &[]);
    assert!(ran.status.success(), "it draws the count: {ran:?}");
    printed
}

#[test]
fn a_person_reads_whether_it_is_well_on_the_first_line() {
    let well = drawn(sound());
    let head = well.lines().next().expect("a first line");
    assert!(head.starts_with("work · well · read "), "{well}");

    let ill = drawn(realm());
    let head = ill.lines().next().expect("a first line");
    assert!(
        head.starts_with("work · not well: 1 stuck · 1 out of reach · read "),
        "{ill}"
    );

    let unknown = drawn(without(sound(), &["receptor"]));
    let head = unknown.lines().next().expect("a first line");
    assert!(
        head.starts_with("work · can't say: receptors not read · read "),
        "{unknown}"
    );
}

#[test]
fn a_person_reads_each_number_on_a_line_that_names_it() {
    let drawn = drawn(realm());
    for row in [
        "cells      7 alive · 2 moving · 1 quiet · 1 dormant · 1 needs you · 1 out of reach · \
         1 stuck",
        "ended      5 in the last day on kestrel · 1 asked · 1 exited · 1 failed · 1 killed · \
         1 not said · 2 machines not read",
        "questions  2 waiting · 1 hold · oldest 1 d 2 h",
        "needs      not read: the node holds no record of a need",
        "overload   not read: no record says what a cell heard",
        "talk       100 messages this hour · busiest five sent 90% · 1,000 today",
        "receptors  1 feeding · 1 silent · 1 off",
        "for you    1 cell needs you · 2 to-dos · 1 ready",
        "landed     2 in the last day on kestrel · 2 machines not read",
    ] {
        assert!(
            drawn.lines().any(|line| line == row),
            "it says «{row}»:\n{drawn}"
        );
    }
}

#[test]
fn a_person_reads_where_it_is_not_well() {
    let ill = drawn(realm());
    let where_ = ill
        .split_once("\nwhere\n")
        .map(|(_, after)| after)
        .expect("it says where");
    let rows: Vec<&str> = where_.lines().take_while(|line| !line.is_empty()).collect();
    assert_eq!(
        rows,
        [
            "  harbor  3 alive · 1 stuck         Harbour Walls",
            "  moored  3 alive · 1 out of reach  Moorings",
        ],
        "only the webs that hold what is wrong, each with what:\n{ill}"
    );
    assert!(
        !drawn(sound()).contains("\nwhere\n"),
        "a well swarm names no web"
    );
}

#[test]
fn a_person_reads_those_lately_out_of_reach_on_the_cells_line_alone() {
    let mut held = sound();
    held["cell"][5] = out_of_reach("ADRIFT", 20);
    let drawn = drawn(held);
    assert!(drawn.starts_with("work · well · read "), "{drawn}");
    assert!(
        drawn.contains(
            "cells      7 alive · 2 moving · 2 quiet · 1 dormant · 1 needs you · \
             1 lately out of reach\n"
        ),
        "{drawn}"
    );
    assert!(
        !drawn.contains("\nwhere\n"),
        "no web is named for what isn't wrong:\n{drawn}"
    );
}

// A web's title is a cell's own words: a terminal follows none of
// them.
#[test]
fn a_webs_title_draws_no_escape() {
    let titled = json!([
        {"key": "woven:harbor", "kind": "woven", "name": "harbor",
         "title": "Harbour\u{1b}[2J Walls\nand more"},
        {"key": "woven:moored", "kind": "woven", "name": "moored", "title": "Moorings"},
    ]);
    let drawn = drawn(with(realm(), "woven", titled));
    assert!(!drawn.contains('\u{1b}'), "no escape is drawn: {drawn:?}");
    assert!(
        drawn
            .lines()
            .any(|line| line.starts_with("  harbor  ") && line.contains("Harbour")),
        "its words are still said: {drawn}"
    );
}

// A command help names under no heading falls under «Other», which
// says nothing of when to reach for it. The count is what a person asks
// of the swarm's health, so it stands first under Health.
#[test]
fn help_sets_the_count_first_under_health() {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .arg("--help")
        .env_remove("COLUMNS")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let help = String::from_utf8_lossy(&ran.stdout);
    let lines: Vec<&str> = help.lines().collect();
    let health = lines.iter().position(|line| *line == "Health:");
    let first = health.and_then(|at| lines.get(at + 1));
    assert!(
        first.is_some_and(|line| line.starts_with("  vita ")),
        "the count stands first under Health: {help}"
    );
}

#[test]
fn no_node_is_said_as_that_and_ends_as_a_failure() {
    let (home, socket) = home();

    let (ran, printed) = vita(home.path(), &socket, &["-o", "json"]);
    assert!(!ran.status.success(), "nothing was read: {ran:?}");
    assert!(printed.is_empty(), "and nothing is said as a count");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        said.trim_end(),
        format!(
            "mycelium: no node answers at {}: No such file or directory (os error 2)",
            socket.display()
        ),
        "it says which socket no node answers at, and why"
    );
}
