//! `mycelium sprout --quest-as`, which names the id a sprouted
//! session makes its hypha under: said to the node's own socket and
//! to a worker socket alike, and only where it is named; refused by
//! the command beside `--quest` before either is asked; and a node
//! from before the word asked once more without it, the command
//! saying so.
//!
//! A harness runs this command and writes no socket, so an id a cell
//! mints for the hypha of the cell it starts reaches that cell's
//! session by this option or not at all.

use std::path::Path;

use serde_json::json;

/// A stand-in node's asks, read as JSON.
#[path = "sprout/asks.rs"]
mod asks;
mod sprout;

use asks::asks_of;
use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprouts};

/// The id the sprouts below name for their session's hypha.
const UNDER: &str = "QEST-20260102-HARBOR";

/// What the command says where its node is from before a sprout
/// named the id its hypha is made under, whole.
const WITHOUT_ITS_ID: &str = "mycelium sprout: the node here is from before a sprout said \
                              the id its hypha is made under, so it is asked once more \
                              without it: its session makes that hypha under an id of its own";

/// What the command refuses a hypha to work beside an id to make
/// one under with.
const QUEST_AND_ITS_ID: &str = "--quest names a hypha already made and --quest-as the id one \
                                is made under, and a sprout takes one of them, so nothing was \
                                started: leave one out";

/// What a socket answers a sprout it began: a worker socket, where
/// `below`, the lane, and a node's own the session held in `rows`.
fn begun(rows: &Path, below: bool) -> serde_json::Value {
    if below {
        return json!({"Ok": {"Sprouted": {"machine": "tern", "held": "ad0be5ad"}}});
    }
    let attach = ["mycelium", "--realm", "work", "attach", "ad0b"];
    let started = json!({"machine": "tern", "held": "ad0b", "folder": rows, "attach": attach});
    json!({"Ok": {"Started": started}})
}

/// What a node from before a sprout named the id its hypha is made
/// under answers the line it was asked: where the line says the key,
/// serde's own refusal of a key it doesn't know, wrapped as that
/// socket wraps a line it can't read; and where it doesn't, what a
/// sprout begun answers.
fn as_a_node_before(rows: &Path, below: bool) -> Answer {
    // All such a node knows of a sprout, for this: any other key
    // refuses the ask.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Known {
        words: Option<serde_json::Value>,
    }
    let began = begun(rows, below);
    let unread = if below {
        "not an ask of the worker socket"
    } else {
        "not a request"
    };
    Box::new(move |ask: &str| {
        let ask: serde_json::Value = serde_json::from_str(ask.trim_end()).expect("an ask is JSON");
        let named = ask["Sprout"].get("quest_as");
        let named = named.map(|under| json!({"quest_as": under}));
        match named.map(serde_json::from_value::<Known>) {
            Some(Err(error)) => json!({"Err": format!("{unread}: {error}")}),
            Some(Ok(Known { words })) => panic!("such a node read the key: {words:?}"),
            None => began,
        }
    })
}

/// Whether `mycelium sprout` with `more` ran well, asked of `socket`,
/// and what it said: of a worker socket where `below`, and of the
/// node's own otherwise.
fn sprouts(home: &Path, rows: &Path, socket: &Path, below: bool, more: &[&str]) -> (bool, String) {
    if below {
        return worker_sprouts(home, rows, Some(socket), more);
    }
    let own = socket.to_string_lossy();
    let mut named = vec!["--socket", &*own];
    named.extend_from_slice(more);
    worker_sprouts(home, rows, None, &named)
}

// The id goes to whichever socket the command asks, under the one
// key both read, and a sprout that names none says no such key: a
// node from before the key refuses an ask that holds it.
#[test]
fn the_command_says_the_id_a_hypha_is_made_under_to_either_socket_and_only_where_named() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("named-{below}.sock"));
        let begins = || always(begun(&rows, below));
        let asked = node_answering(&socket, vec![begins(), begins()]);
        let named = ["--quest-as", UNDER];
        let (ran, said) = sprouts(home.path(), &rows, &socket, below, &named);
        assert!(ran, "it started, naming the id, below {below}: {said}");
        let (ran, said) = sprouts(home.path(), &rows, &socket, below, &[]);
        assert!(ran, "it started, naming none, below {below}: {said}");

        let asks = asks_of(&asked);
        let [named, unnamed] = asks.as_slice() else {
            panic!("two asks, below {below}: {asks:?}");
        };
        assert_eq!(
            named["Sprout"].get("quest_as"),
            Some(&json!(UNDER)),
            "the id is said under its key, below {below}: {named}"
        );
        assert_eq!(
            unnamed["Sprout"].get("quest_as"),
            None,
            "a sprout naming no id says no such key, below {below}: {unnamed}"
        );
    }
}

// A node from before the key refuses the whole ask, naming it, so
// nothing began. The session is worth starting all the same, since
// it mints an id of its own, so that node is asked once more without
// the key and the command says so, once, for who minted the id to
// read.
#[test]
fn a_node_from_before_a_hyphas_id_was_named_is_asked_once_more_without_it_at_either_socket() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("before-{below}.sock"));
        let before = || as_a_node_before(&rows, below);
        let asked = node_answering(&socket, vec![before(), before()]);
        let named = ["--quest-as", UNDER];
        let (ran, said) = sprouts(home.path(), &rows, &socket, below, &named);

        assert!(ran, "its second ask started, below {below}: {said}");
        let times = said.lines().filter(|one| *one == WITHOUT_ITS_ID).count();
        assert_eq!(times, 1, "said once, below {below}: {said}");
        let asks = asks_of(&asked);
        let [first, second] = asks.as_slice() else {
            panic!("asked, and once more, below {below}: {asks:?}");
        };
        let mut without = first.clone();
        let sprout = without["Sprout"].as_object_mut();
        let dropped = sprout.and_then(|sprout| sprout.remove("quest_as"));
        assert_eq!(
            (dropped, &without),
            (Some(json!(UNDER)), second),
            "the second leaves the id alone out, below {below}"
        );
    }
}

// One names a hypha that is made and the other the id of one that
// isn't, so both together ask for nothing a session can do. The
// command refuses it itself: a node from before the id, asked once
// more without it, would start the lane on the hypha alone.
#[test]
fn a_hypha_to_work_beside_an_id_to_make_one_under_is_refused_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("both-{below}.sock"));
        let asked = node_answering(&socket, vec![always(begun(&rows, below))]);
        let named = ["--quest", "QEST-20261207-K3STR1", "--quest-as", UNDER];
        let (ran, said) = sprouts(home.path(), &rows, &socket, below, &named);

        assert!(!ran, "it is refused, below {below}: {said}");
        assert!(
            said.contains(QUEST_AND_ITS_ID),
            "saying which to leave out, below {below}: {said}"
        );
        let asks = asks_of(&asked);
        assert!(
            asks.is_empty(),
            "no socket is asked, below {below}: {asks:?}"
        );
    }
}
