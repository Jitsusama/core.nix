//! A network of ties: the cells a weaving ties by their work, which the
//! node streams as a network with its bridges. What it holds and in
//! what order, what it is titled by, the name it is found by beside a
//! quest's or a group's, what a session says of the one it is in, and
//! the heading the overview draws for them.

use super::*;

/// A network of ties as a weaving makes it, of `cells` in order, with
/// `bridges` among them.
fn woven(name: &str, cells: &[&str], bridges: &[&str]) -> super::super::woven::Woven {
    let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    super::super::woven::Woven {
        name: name.to_owned(),
        cells: owned(cells),
        bridges: owned(bridges),
    }
}

/// Four sessions across two quests and one repository: Wren and Kite on
/// the quest of tides, Gull on the quest of oars, and Tern on none.
fn tied_sessions() -> Mycelium {
    let on = |address: &str, n: u8, title: &str, quest: Option<(&str, &str)>| {
        let groups: Vec<String> = quest
            .map(|(short, _)| format!("quest.{short}"))
            .into_iter()
            .chain(["repo.harbour".to_owned()])
            .collect();
        let groups: Vec<&str> = groups.iter().map(String::as_str).collect();
        let made = session(address, n, title, "idle", &groups);
        match quest {
            Some((short, title)) => on_quest(made, short, title),
            None => made,
        }
    };
    let sessions = [
        on("WREN01", 1, "Wren", Some(("tides", "Tides"))),
        on("KITE01", 2, "Kite", Some(("tides", "Tides"))),
        on("GULL01", 3, "Gull", Some(("oars", "Oars"))),
        on("TERN01", 4, "Tern", None),
    ];
    let machines = [json!({"name": "skiff", "state": "ready"})];
    Mycelium::of("work", &[], &sessions, &machines)
}

#[test]
fn a_network_of_ties_holds_its_sessions_strongest_first_titled_by_the_quest_most_share() {
    let mycelium = tied_sessions().with_ties(&[woven(
        "kite01",
        &["KITE01", "GULL01", "WREN01"],
        &["GULL01"],
    )]);
    let tied = mycelium
        .network("ties.kite01")
        .expect("the network of ties");
    assert_eq!(tied.shape, Shape::Ties);
    assert_eq!(
        tied.cells,
        ["KITE01", "GULL01", "WREN01"],
        "its cells as the weaving put them, the most strongly tied first"
    );
    assert_eq!(tied.bridges, ["GULL01"], "and its bridges");
    assert_eq!(
        tied.title.as_deref(),
        Some("Tides"),
        "titled by the quest two of its three share, across the quest of oars"
    );
    assert!(
        mycelium
            .cell("GULL01")
            .expect("Gull")
            .networks
            .contains(&"ties.kite01".to_owned()),
        "each of its cells is in it, beside the networks it was in"
    );
    assert_eq!(
        mycelium.networks.first().map(|network| network.shape),
        Some(Shape::Ties),
        "networks of ties come first, as who works with whom now"
    );
}

#[test]
fn the_name_a_network_of_ties_is_drawn_by_finds_it() {
    let mycelium = tied_sessions().with_ties(&[woven("kite01", &["KITE01", "WREN01"], &[])]);
    let shown = overview(&mycelium, &look(), false, false);
    let example = shown
        .lines()
        .last()
        .and_then(|line| line.rsplit(' ').next())
        .expect("the hint's example");
    assert_eq!(
        example, "ties.kite01",
        "the network of ties, drawn first, is the example:\n{shown}"
    );
    assert_eq!(
        mycelium.named_network(example).map(|network| &network.name),
        Ok(&"ties.kite01".to_owned()),
        "and what the overview gives finds it"
    );
    assert!(
        mycelium.named_network("kite01").is_err(),
        "never its strongest cell's name alone, which a session goes by"
    );
}

#[test]
fn a_network_of_ties_holds_only_live_sessions_and_two_of_them() {
    let mycelium = tied_sessions().with_ties(&[
        // A machine and a cell gone leave Tern alone, so no network.
        woven("tern01", &["TERN01", "skiff", "GONE09"], &[]),
        // Named in lower case, as a tie never names one, still found.
        woven("wren01", &["wren01", "KITE01"], &["GONE09"]),
    ]);
    let tied: Vec<(&str, &[String], &[String])> = mycelium
        .networks
        .iter()
        .filter(|network| network.shape == Shape::Ties)
        .map(|network| {
            (
                network.name.as_str(),
                network.cells.as_slice(),
                network.bridges.as_slice(),
            )
        })
        .collect();
    assert_eq!(
        tied,
        [(
            "ties.wren01",
            ["WREN01".to_owned(), "KITE01".to_owned()].as_slice(),
            [].as_slice()
        )],
        "a network of ties is two live sessions or more, each by its own name"
    );
    assert!(
        !mycelium
            .cell("TERN01")
            .expect("Tern")
            .networks
            .iter()
            .any(|name| name.starts_with("ties.")),
        "and a cell left alone is in none"
    );
}

// For the map (Joel, 2026-12-05): a cell says the network of ties it is
// woven in, so a page groups cells by it from their own records. It is
// the weaving's word, by the name its `woven` record is keyed with,
// whether or not a network of ties formed of it among the cells held
// here.
#[test]
fn a_session_says_the_network_the_weaving_names_it_in() {
    let mycelium = tied_sessions().with_ties(&[
        // Named in lower case, as a tie never names one, still found.
        woven("kite01", &["KITE01", "wren01"], &[]),
        // Its other cells are a machine and one gone, so no network
        // forms here, and Tern is woven there all the same.
        woven("gone09", &["GONE09", "TERN01", "skiff"], &[]),
        // A second weaving naming Kite again changes nothing.
        woven("late", &["KITE01", "GULL01"], &[]),
    ]);
    let woven_in = |name: &str| {
        let cell = mycelium.cell(name).expect("a cell held");
        serde_json::to_value(cell).expect("a cell as JSON")["woven"].clone()
    };
    assert_eq!(
        (woven_in("KITE01"), woven_in("WREN01")),
        (json!("kite01"), json!("kite01")),
        "each session by the name its network's record is keyed with"
    );
    assert_eq!(
        woven_in("TERN01"),
        json!("gone09"),
        "though no network of ties formed of it here"
    );
    assert_eq!(
        woven_in("GULL01"),
        json!("late"),
        "and one named once is in the network that names it"
    );
    assert_eq!(woven_in("skiff"), Value::Null, "a machine is woven in none");
    // Nor is one named as a session a weaving names is: it says none,
    // and is told of no network of ties.
    let sessions = [
        session("WREN01", 1, "Wren", "idle", &[]),
        session("KITE01", 2, "Kite", "idle", &[]),
    ];
    let machines = [json!({"name": "WREN01", "state": "ready"})];
    let alike = Mycelium::of("work", &[], &sessions, &machines).with_ties(&[woven(
        "kite01",
        &["KITE01", "WREN01"],
        &[],
    )]);
    let said: Vec<Value> = (alike.cells.iter())
        .filter(|cell| cell.name == "WREN01")
        .map(|cell| serde_json::to_value(cell).expect("a cell as JSON"))
        .collect();
    let tied = |cell: &Value| {
        let networks = cell["networks"].as_array().cloned().unwrap_or_default();
        networks.contains(&json!("ties.kite01"))
    };
    let woven_and_tied: Vec<(Value, bool)> = (said.iter())
        .map(|cell| (cell["woven"].clone(), tied(cell)))
        .collect();
    assert_eq!(said.len(), 2, "a session and a machine of one name");
    assert!(
        woven_and_tied.contains(&(json!("kite01"), true))
            && woven_and_tied.contains(&(Value::Null, false)),
        "the session is woven and tied, the machine named as it neither: {woven_and_tied:?}"
    );
    // Kite is named by two weavings, so it is in the first alone: its
    // networks say the one its `woven` does, and the second, left with
    // Gull only, forms none.
    let kite = mycelium.cell("KITE01").expect("Kite");
    let tied: Vec<&str> = (kite.networks.iter())
        .filter(|network| network.starts_with("ties."))
        .map(String::as_str)
        .collect();
    assert_eq!(
        tied,
        ["ties.kite01"],
        "its networks and its `woven` say one"
    );
    assert!(
        (mycelium.networks.iter()).all(|network| network.name != "ties.late"),
        "and no network forms of a cell another already holds"
    );
    let apart = tied_sessions().with_ties(&[woven("kite01", &["KITE01", "WREN01"], &[])]);
    let gull = serde_json::to_value(apart.cell("GULL01").expect("Gull")).expect("a cell as JSON");
    assert!(
        gull.get("woven").is_none(),
        "a session tied closely to nobody says none: {gull}"
    );
}

#[test]
fn a_record_read_before_its_answers_id_keeps_all_any_ask_does() {
    let early = paths(&EARLY);
    for asked in [paths(&RECORD), paths(&WOVEN)] {
        for path in asked {
            assert!(early.contains(&path), "{path} kept early");
        }
    }
}

#[test]
fn a_network_of_ties_as_the_node_streams_it_keeps_its_cells_and_bridges() {
    let woven = concat!(
        r#"{"key":"woven:kite01","name":"kite01","#,
        r#""cells":["KITE01","GULL01"],"bridges":["GULL01"],"heard":5}"#,
    );
    // A node writes an answer's `id` first, as serde_json orders its
    // fields; one written otherwise is read alike.
    for (before, after) in [
        (r#"{"id":7,"records":["#, "]}"),
        (r#"{"records":["#, r#"],"id":7}"#),
    ] {
        let answer = format!("{before}{woven}{after}");
        let mut lines: Vec<&str> = vec![r#"{"id":1}"#];
        lines.extend([r#"{"id":2}"#, r#"{"id":3}"#, r#"{"id":4}"#]);
        lines.extend([r#"{"id":5}"#, r#"{"id":6}"#, &answer, ""]);
        let sent = lines.join("\n");
        let mut read = Vec::new();
        answered(sent.as_bytes(), 7, KEEPING, |id, record| {
            if id == 7 {
                read.push(record);
            }
        })
        .expect("answered");
        assert_eq!(
            read,
            [json!({"name": "kite01", "cells": ["KITE01", "GULL01"], "bridges": ["GULL01"]})],
            "its cells and bridges outlast what the networks keep, sent {before}"
        );
    }
}

#[test]
fn a_teams_bridges_are_neither_kept_nor_asked_for() {
    let sent = concat!(
        r#"{"id":1,"records":[{"address":"HARBOR","bridges":[{"repo":"r"}]}]}"#,
        "\n",
        r#"{"id":2}"#,
        "\n",
        r#"{"id":3}"#,
        "\n",
        r#"{"id":4}"#,
        "\n",
        r#"{"id":5}"#,
        "\n",
        r#"{"id":6}"#,
        "\n",
        r#"{"records":[{"key":"woven:kite01","name":"kite01","#,
        r#""cells":["KITE01","GULL01"],"bridges":["GULL01"],"heard":5}],"id":7}"#,
        "\n",
    );
    let (mut teams, mut read) = (Vec::new(), Vec::new());
    answered(sent.as_bytes(), 7, KEEPING, |id, record| match id {
        1 => teams.push(record),
        _ => read.push(record),
    })
    .expect("answered");
    assert_eq!(read.len(), 1, "the woven record read");
    assert_eq!(
        teams,
        [json!({"address": "HARBOR"})],
        "while a team's bridges, which the networks never read, are passed over"
    );
    let team_asked = &asks()[0]["fields"];
    assert!(
        !team_asked
            .as_array()
            .expect("fields")
            .iter()
            .any(|field| field == "bridges" || field == "cells"),
        "nor asked for: {team_asked}"
    );
}

#[test]
fn a_network_of_ties_holds_each_cell_once_and_bridges_only_among_them() {
    let mycelium = tied_sessions().with_ties(&[woven(
        "kite01",
        &["KITE01", "WREN01", "kite01"],
        &["GULL01", "WREN01", "wren01"],
    )]);
    let tied = mycelium
        .network("ties.kite01")
        .expect("the network of ties");
    assert_eq!(tied.cells, ["KITE01", "WREN01"], "each cell once");
    assert_eq!(
        tied.bridges,
        ["WREN01"],
        "a bridge outside its cells, or named twice, is left out"
    );
}

#[test]
fn a_group_named_as_a_network_of_ties_is_a_group_and_keeps_its_name() {
    let sessions = [
        session("WREN01", 1, "Wren", "idle", &["ties.kite01"]),
        session("KITE01", 2, "Kite", "idle", &["ties.kite01"]),
    ];
    let mycelium = Mycelium::of("work", &[], &sessions, &[]).with_ties(&[woven(
        "kite01",
        &["KITE01", "WREN01"],
        &[],
    )]);
    let named: Vec<(&str, Shape)> = mycelium
        .networks
        .iter()
        .filter(|network| network.name == "ties.kite01")
        .map(|network| (network.name.as_str(), network.shape))
        .collect();
    assert_eq!(
        named,
        [("ties.kite01", Shape::Group)],
        "the group keeps its name, and the weaving gives way"
    );
}

#[test]
fn a_quest_is_found_by_its_title_beside_the_network_of_ties_it_titles() {
    let mycelium = tied_sessions().with_ties(&[woven("kite01", &["KITE01", "WREN01"], &[])]);
    assert_eq!(
        mycelium
            .network("ties.kite01")
            .and_then(|tied| tied.title.as_deref()),
        Some("Tides"),
        "the network of ties is drawn under the quest's title"
    );
    assert_eq!(
        mycelium
            .named_network("Tides")
            .map(|each| each.name.as_str()),
        Ok("quest.tides"),
        "and the title finds the quest alone"
    );
    assert_eq!(
        mycelium
            .named_network("ties.kite01")
            .map(|each| each.name.as_str()),
        Ok("ties.kite01"),
        "while its name finds the network of ties"
    );
}

#[test]
fn a_network_of_ties_named_as_a_quests_short_leaves_the_short_to_the_quest() {
    // Named for a cell whose address is the quest's short, as one named
    // for an orchestrator is its orchestration's.
    let mycelium = tied_sessions().with_ties(&[woven("tides", &["KITE01", "WREN01"], &[])]);
    assert_eq!(
        mycelium
            .named_network("tides")
            .map(|each| each.name.as_str()),
        Ok("quest.tides"),
        "the short finds the quest alone"
    );
    assert_eq!(
        mycelium
            .named_network("ties.tides")
            .map(|each| each.name.as_str()),
        Ok("ties.tides"),
        "while its name finds the network of ties"
    );
}

#[test]
fn a_network_of_ties_half_on_a_quest_is_titled_by_it_over_their_repository() {
    let mycelium = tied_sessions().with_ties(&[woven(
        "wren01",
        &["WREN01", "KITE01", "GULL01", "TERN01"],
        &[],
    )]);
    assert_eq!(
        mycelium
            .network("ties.wren01")
            .and_then(|tied| tied.title.as_deref()),
        Some("Tides"),
        "a quest holding half comes before the repository holding all"
    );

    // A session that says its quest's group twice is held by it once:
    // of these four, one is on tides, so their repository titles them.
    let harbour = ["repo.harbour"];
    let twice = ["quest.tides", "quest.tides", "repo.harbour"];
    let tides = |made: Value| on_quest(made, "tides", "Tides");
    let sessions = [
        tides(session("WREN01", 1, "Wren", "idle", &twice)),
        session("KITE01", 2, "Kite", "idle", &harbour),
        session("GULL01", 3, "Gull", "idle", &harbour),
        session("TERN01", 4, "Tern", "idle", &harbour),
        // A second on tides, tied to none of them, so its quest is a
        // network.
        tides(session("SWAN01", 5, "Swan", "idle", &["quest.tides"])),
    ];
    let mycelium = Mycelium::of("work", &[], &sessions, &[]).with_ties(&[woven(
        "wren01",
        &["WREN01", "KITE01", "GULL01", "TERN01"],
        &[],
    )]);
    assert_eq!(
        mycelium
            .network("ties.wren01")
            .and_then(|tied| tied.title.as_deref()),
        Some("harbour"),
        "a quest said twice by one of four holds one, not half"
    );
}

#[test]
fn a_network_of_ties_across_quests_is_titled_by_their_repository_or_by_its_name() {
    let mycelium = tied_sessions().with_ties(&[
        // Tern on no quest, Gull on oars: the repository all share.
        woven("tern01", &["TERN01", "GULL01"], &[]),
    ]);
    let called = |mycelium: &Mycelium, tied: &str| {
        let title = titled::said(mycelium, tied, "title");
        (title, titled::said(mycelium, tied, "title_by"))
    };
    assert_eq!(
        called(&mycelium, "ties.tern01"),
        (json!("harbour"), json!("given")),
        "oars holds half, but a quest of one cell is no network, so the repository titles it"
    );
    let apart = [
        session("WREN01", 1, "Wren", "idle", &[]),
        session("KITE01", 2, "Kite", "idle", &[]),
    ];
    let mycelium = Mycelium::of("work", &[], &apart, &[]).with_ties(&[woven(
        "wren01",
        &["WREN01", "KITE01"],
        &[],
    )]);
    assert_eq!(
        called(&mycelium, "ties.wren01"),
        (json!("wren01"), json!("name")),
        "cells sharing nothing give it no title, so it goes by its name, without the \
         `ties.` no one says"
    );
}

#[test]
fn a_realm_with_no_ties_draws_no_heading_for_them() {
    let drawn = overview(&tied_sessions().with_ties(&[]), &look(), false, false);
    assert!(!drawn.contains("tied by work"), "{drawn}");
    let tied = tied_sessions().with_ties(&[woven("kite01", &["KITE01", "WREN01"], &[])]);
    let drawn = overview(&tied, &look(), false, false);
    assert!(drawn.contains("tied by work"), "{drawn}");
}
