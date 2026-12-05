use serde_json::json;

use super::*;

const MACHINES: &str = concat!(
    r#"{"Ok":{"Machines":"#,
    r#"[{"name":"here"},{"name":"mac"},{"name":"cloud"}]}}"#
);

fn session(id: &str, machine: &str, state: &str, presence: &str) -> Value {
    json!({"id": id, "machine": machine, "state": state, "presence": {"state": presence}})
}

/// A busy session on `machine` listed with neither id nor address.
fn nameless(machine: &str) -> Value {
    json!({"machine": machine, "state": "busy", "presence": {"state": "busy"}})
}

fn answer(sessions: &[Value]) -> String {
    json!({"Ok": {"Sessions": sessions}}).to_string()
}

fn judged(read: &Measure) -> (String, Option<String>) {
    (read.now.to_string(), read.target.map(|t| t.to_string()))
}

/// The measure with the work realm alone listing `sessions`.
fn alone(sessions: &[Value]) -> Measure {
    let sessions = [("work".to_owned(), answer(sessions))];
    carried(&sessions, &[MACHINES.to_owned()], "here")
}

/// The measure with one realm answering `one` and another `other`, read
/// in both orders.
fn both_ways(one: &str, other: &str) -> [Measure; 2] {
    [(one, other), (other, one)].map(|(first, second)| {
        let sessions = [
            ("work".to_owned(), first.to_owned()),
            ("personal".to_owned(), second.to_owned()),
        ];
        carried(&sessions, &[MACHINES.to_owned()], "here")
    })
}

#[test]
fn each_machine_says_its_busy_and_listening_and_this_ones_busy_come_first() {
    let work = answer(&[
        session("a", "here", "busy", "busy"),
        session("b", "here", "busy", "busy"),
        session("c", "here", "busy", "busy"),
        session("d", "here", "idle", "listening"),
        session("e", "here", "idle", "parked"),
        session("f", "here", "ended", "parked"),
        session("g", "mac", "busy", "busy"),
        session("h", "mac", "idle", "listening"),
    ]);
    // One session both realms list, and one ended that still listens.
    let personal = answer(&[
        session("a", "here", "busy", "busy"),
        session("i", "here", "ended", "listening"),
    ]);
    let sessions = [("work".to_owned(), work), ("personal".to_owned(), personal)];
    let read = carried(&sessions, &[MACHINES.to_owned()], "here");
    assert_eq!(
        judged(&read),
        ("3".to_owned(), None),
        "this machine's busy sessions were miscounted, or judged: {}",
        read.says
    );
    assert_eq!(
        read.behind,
        [
            "here: 3 busy, 1 listening",
            "mac: 1 busy, 1 listening",
            "cloud: 0 busy, 0 listening",
        ],
        "a machine's sessions were miscounted, or one carrying none was left out"
    );
    assert_eq!(
        read.says, "sessions busy on this machine, of 4 busy on 3 machines",
        "the realm's busy sessions were miscounted, or a doubt said where none was"
    );
}

#[test]
fn a_session_two_realms_list_counts_as_its_liveliest_listing() {
    let busy = answer(&[session("a", "here", "busy", "busy")]);
    let listening = answer(&[session("a", "here", "idle", "listening")]);
    let listening_away = answer(&[session("a", "mac", "idle", "listening")]);
    let ended = answer(&[session("a", "mac", "ended", "parked")]);
    let cases = [
        (&busy, &ended, "here: 1 busy, 0 listening"),
        (&busy, &listening_away, "here: 1 busy, 0 listening"),
        (&listening, &ended, "here: 0 busy, 1 listening"),
    ];
    for (livelier, other, row) in cases {
        for read in both_ways(livelier, other) {
            let idle = read
                .behind
                .iter()
                .filter(|r| r.ends_with(": 0 busy, 0 listening"))
                .count();
            assert!(
                read.behind.iter().any(|r| r == row) && idle == 2,
                "a livelier listing lost to another copy, or both counted: {:?}",
                read.behind
            );
        }
    }
}

#[test]
fn as_lively_a_listing_here_wins_then_one_naming_a_machine() {
    let here = answer(&[session("a", "here", "busy", "busy")]);
    let away = answer(&[session("a", "mac", "busy", "busy")]);
    let nowhere = answer(&[session("a", "", "busy", "busy")]);
    let cases = [
        (&away, &here, "here: 1 busy, 0 listening"),
        (&nowhere, &here, "here: 1 busy, 0 listening"),
        (&nowhere, &away, "mac: 1 busy, 0 listening"),
    ];
    for (one, other, row) in cases {
        for read in both_ways(one, other) {
            assert!(
                read.behind.iter().any(|r| r == row),
                "a copy as lively decided where a session counts by realm order: {:?}",
                read.behind
            );
        }
    }
}

#[test]
fn no_count_here_is_judged_however_many_are_busy() {
    let busy: Vec<Value> = (0..30)
        .map(|n| session(&format!("s{n}"), "here", "busy", "busy"))
        .collect();
    let read = alone(&busy);
    assert_eq!(
        judged(&read),
        ("30".to_owned(), None),
        "thirty busy here were judged against a most Joel took back: {}",
        read.says
    );
}

#[test]
fn a_count_that_may_fall_short_says_why() {
    let work = answer(&[session("a", "here", "busy", "busy")]);
    let sessions = [
        ("work".to_owned(), work.clone()),
        ("personal".to_owned(), String::new()),
    ];
    let read = carried(&sessions, &[], "here");
    assert!(
        read.target.is_none()
            && read.behind == ["here: 1 busy, 0 listening"]
            && read
                .says
                .contains("the personal realm's node didn't answer"),
        "a realm unread was judged without its sessions, or the others miscounted: {}",
        read.says
    );
    let both = carried(
        &[
            ("work".to_owned(), String::new()),
            ("personal".to_owned(), String::new()),
        ],
        &[],
        "here",
    );
    assert!(
        both.says
            .contains("the work and personal realms' nodes didn't answer"),
        "two silent realms were misworded: {}",
        both.says
    );
    let none = carried(&[], &[], "here");
    assert!(
        none.target.is_none() && none.behind == ["here: 0 busy, 0 listening"],
        "an hour asking no realm was judged: {}",
        none.says
    );
}

#[test]
fn a_machine_no_node_names_is_said_unnamed_whatever_is_busy() {
    let there = [MACHINES.replace("\"here\"", "\"there\"")];
    let unnamed = |busy: usize| {
        let away: Vec<Value> = (0..busy)
            .map(|n| session(&format!("s{n}"), "mac", "busy", "busy"))
            .collect();
        carried(&[("work".to_owned(), answer(&away))], &there, "here")
    };
    let (few, many) = (unnamed(1), unnamed(11));
    assert!(
        few.says.contains("no node names this machine, here")
            && many.says.contains("no node names this machine, here"),
        "a machine no node names went unsaid: {} / {}",
        few.says,
        many.says
    );
    // Named by the nodes, or by a session alone, it is named.
    let by_node = alone(&[session("a", "mac", "busy", "busy")]);
    let by_session = carried(&[("work".to_owned(), answer(&[]))], &there, "here");
    let listed_here = answer(&[session("a", "here", "busy", "busy")]);
    let by_listing = carried(&[("work".to_owned(), listed_here)], &there, "here");
    for read in [by_node, by_listing] {
        assert!(
            !read.says.contains("names this machine"),
            "a machine its node or a session names was said unnamed: {}",
            read.says
        );
    }
    assert!(
        by_session.says.contains("no node names this machine, here"),
        "a machine nothing names went unsaid: {}",
        by_session.says
    );
    let away = answer(&[session("a", "mac", "busy", "busy")]);
    let dim = carried(&[("work".to_owned(), away)], &[String::new()], "here");
    assert!(
        dim.says
            .contains("no machines read, nor a session naming this machine, here"),
        "every machines answer unread was blamed on the node's names: {}",
        dim.says
    );
}

#[test]
fn sessions_naming_no_machine_are_a_row_among_the_busiest_and_said() {
    let read = alone(&[
        session("a", "here", "busy", "busy"),
        session("b", "", "busy", "busy"),
        json!({"id": "c", "state": "busy", "presence": {"state": "busy"}}),
        session("d", "here", "idle", "listening"),
    ]);
    assert_eq!(
        read.behind,
        [
            "no machine named: 2 busy, 0 listening",
            "here: 1 busy, 1 listening",
            "cloud: 0 busy, 0 listening",
            "mac: 0 busy, 0 listening",
        ],
        "sessions naming no machine dropped out, or their row fell below idle machines"
    );
    assert_eq!(
        (judged(&read), read.says.as_str()),
        (
            ("1".to_owned(), None),
            "sessions busy on this machine, of 1 busy on 3 machines (2 busy naming no machine)",
        ),
        "busy sessions naming no machine went unsaid, or the count was judged"
    );
    let lone = alone(&[
        session("a", "here", "busy", "busy"),
        session("b", "", "idle", "listening"),
    ]);
    let row = lone.behind.get(1).map(String::as_str);
    assert_eq!(
        row,
        Some("no machine named: 0 busy, 1 listening"),
        "a session listening on no machine went unsaid"
    );
}

/// A busy World cell: a session whose groups hold World's repository.
fn world(id: &str, machine: &str) -> Value {
    json!({
        "id": id, "machine": machine, "state": "busy", "presence": {"state": "busy"},
        "groups": ["repo.core-nix", "repo.world"]
    })
}

/// The machines answer with `node` a cloud worker in `state`.
fn with_node(node: &str, state: &str) -> String {
    json!({"Ok": {"Machines": [
        {"name": "here", "state": "ready", "declared": {"costs_money": false}},
        {"name": "mac", "state": "ready", "declared": {"costs_money": false}},
        {"name": node, "state": state, "declared": {"costs_money": true}},
    ]}})
    .to_string()
}

#[test]
fn busy_world_cells_here_are_shown_against_those_elsewhere_and_never_judged() {
    // On the evening of 27 November 30 World cells were busy here and none
    // on the World node up since 18:00, and no line said so (WCJQSG,
    // 764e2e74). Held to none while a node was live, it asked each hour
    // for what nobody could do, so it's shown only (WCJQSG, 5 December).
    let work = answer(&[
        world("a", "here"),
        world("b", "here"),
        world("c", "mac"),
        world("d", "v2s-gcp-1"),
        session("e", "here", "busy", "busy"),
        json!({"id": "f", "machine": "here", "state": "idle",
               "presence": {"state": "listening"}, "groups": ["repo.world"]}),
    ]);
    let sessions = [("work".to_owned(), work)];
    let live = world_here(&sessions, &[with_node("v2s-gcp-1", "ready")], "here");
    assert_eq!(
        judged(&live),
        ("2".to_owned(), None),
        "busy World cells here were miscounted, or judged with a node live: {}",
        live.says
    );
    assert_eq!(
        live.says,
        "busy World cells on this machine, against 1 on World nodes and 1 elsewhere"
    );
    assert_eq!(
        live.behind,
        [
            "here: 2 busy World cells",
            "v2s-gcp-1 (World node): 1",
            "mac: 1"
        ],
        "a machine's World cells were miscounted, or the node wasn't named"
    );
    let marked = json!({"Ok": {"Machines": [
        {"name": "here", "state": "ready", "declared": {"costs_money": false}},
        {"name": "v2s-gcp-1", "state": "ready", "worker": true,
         "declared": {"costs_money": false, "reach": ["a-work-network"]}},
    ]}});
    let reached = world_here(&sessions, &[marked.to_string()], "here");
    assert_eq!(
        reached.behind,
        [
            "here: 2 busy World cells",
            "v2s-gcp-1 (World node): 1",
            "mac: 1"
        ],
        "a node its node reached as a worker, declaring no cost, wasn't a World node: {}",
        reached.says
    );
    let gone = world_here(&sessions, &[with_node("v2s-gcp-1", "gone")], "here");
    assert_eq!(
        judged(&gone),
        ("2".to_owned(), None),
        "busy World cells here were judged with no node ready: {}",
        gone.says
    );
    assert_eq!(
        gone.says, "busy World cells on this machine, against 2 elsewhere (no World node is live)",
        "a cell on a node not ready wasn't counted elsewhere"
    );
}

#[test]
fn a_world_node_two_realms_list_is_counted_once() {
    let work = answer(&[
        world("a", "here"),
        world("b", "v2s-gcp-1"),
        world("c", "v2s-gcp-1"),
    ]);
    let sessions = [("work".to_owned(), work)];
    let node = with_node("v2s-gcp-1", "ready");
    let twice = world_here(&sessions, &[node.clone(), node], "here");
    assert_eq!(
        twice.says, "busy World cells on this machine, against 2 on World nodes and 0 elsewhere",
        "a node two realms list was counted twice"
    );
    assert_eq!(
        twice.behind,
        ["here: 1 busy World cells", "v2s-gcp-1 (World node): 2"],
        "a node two realms list was named twice"
    );
}

#[test]
fn world_cells_unread_are_said_rather_than_counted_none() {
    let read = world_here(&[("work".to_owned(), String::new())], &[], "here");
    assert_eq!(judged(&read), ("0".to_owned(), None), "{}", read.says);
    assert!(
        read.says.contains("the work realm's node didn't answer"),
        "an unread realm wasn't said: {}",
        read.says
    );
}

#[test]
fn a_realm_or_the_nodes_unread_are_said_beside_the_world_cells_counted() {
    // A realm unread may hold the cells busy here, and machines unread
    // say nothing of whether a node is live (#7485's second round, F36,
    // F49).
    let work = answer(&[world("a", "here"), world("b", "v2s-gcp-1")]);
    let sessions = [
        ("work".to_owned(), work.clone()),
        ("home".to_owned(), String::new()),
    ];
    let partial = world_here(&sessions, &[with_node("v2s-gcp-1", "ready")], "here");
    assert_eq!(judged(&partial), ("1".to_owned(), None), "{}", partial.says);
    assert!(
        partial.says.contains("the home realm's node didn't answer"),
        "an unread realm wasn't said: {}",
        partial.says
    );
    let sessions = [("work".to_owned(), work)];
    let blind = world_here(&sessions, &["not json".to_owned()], "here");
    assert_eq!(judged(&blind), ("1".to_owned(), None), "{}", blind.says);
    assert!(
        blind.says.contains("(no node's machines could be read)"),
        "machines unread read as no World node live: {}",
        blind.says
    );
    // A busy World cell naming no machine may be one here (#7485's third
    // round, F67).
    let unplaced = answer(&[world("c", ""), world("b", "v2s-gcp-1")]);
    let sessions = [("work".to_owned(), unplaced)];
    let read = world_here(&sessions, &[with_node("v2s-gcp-1", "ready")], "here");
    assert_eq!(judged(&read), ("0".to_owned(), None), "{}", read.says);
    assert!(
        read.says.contains("(1 naming no machine)"),
        "a busy World cell naming no machine wasn't said: {}",
        read.says
    );
    // A machine no node nor listing names by its own name may have its
    // busy cells listed under another, as its hostname unread reads "this
    // machine" (#7485's fourth round, F100, F107).
    let here = answer(&[world("a", "here"), world("b", "here")]);
    let sessions = [("work".to_owned(), here)];
    let read = world_here(
        &sessions,
        &[with_node("v2s-gcp-1", "ready")],
        "this machine",
    );
    assert_eq!(judged(&read), ("0".to_owned(), None), "{}", read.says);
    assert!(
        read.says
            .contains("(no node names this machine, this machine)"),
        "a machine no one names went unsaid: {}",
        read.says
    );
}

#[test]
fn a_session_with_no_id_counts_once_per_listing_and_never_folds_into_another() {
    let blank = alone(&[
        session("", "here", "busy", "busy"),
        session("", "here", "busy", "busy"),
    ]);
    let alike = alone(&[session("work #1", "here", "busy", "busy"), nameless("here")]);
    for read in [blank, alike] {
        assert_eq!(
            read.now.to_string(),
            "2",
            "two sessions folded into one: {:?}",
            read.behind
        );
    }
    let addressed = json!({
        "address": "ABC123", "machine": "here", "state": "busy", "presence": {"state": "busy"}
    });
    let listed = answer(std::slice::from_ref(&addressed));
    for read in both_ways(&listed, &listed) {
        assert_eq!(
            read.now.to_string(),
            "1",
            "a session two realms list by address alone counted twice"
        );
    }
}
