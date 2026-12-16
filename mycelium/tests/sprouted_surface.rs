//! The surface `mycelium sprout` says asks it: the one word
//! `command`, said to the node's own socket where the person asks,
//! never to a worker socket and never where the command says a cell
//! asks; and a node from before a sprout said its surface asked once
//! more without the word, the command saying so.
//!
//! The node counts what the person asks by the surface that asked
//! it. A launcher's sprout said its surface and the command's said
//! none, so a start typed at a terminal read as one no surface asked.

use std::path::Path;

use serde_json::json;

mod sprout;

use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprouts};

/// What the command says where its node is from before a sprout said
/// its surface, whole.
const WITHOUT_SURFACE: &str = "mycelium sprout: the node here is from before a sprout said \
                               which surface asks it, so it is asked once more without it: \
                               its start is kept as one no surface asked";

/// What a node answers a sprout that started, in `folder`.
fn started_in(folder: &Path) -> serde_json::Value {
    json!({"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    }}})
}

/// What a worker socket answers a sprout whose lane began.
fn sprouted() -> serde_json::Value {
    json!({"Ok": {"Sprouted": {"machine": "tern", "held": "7e7e7e7e"}}})
}

/// What a node from before a sprout at its own socket said its
/// surface answers the line it was asked, made as such a node makes
/// it: serde's own refusal of a key its sprout doesn't know, wrapped
/// as the node wraps any line it can't read. A sprout that names no
/// surface it starts in `folder`.
fn as_a_node_before_surface(folder: &Path) -> Answer {
    // A sprout as that node read one: any other key refuses the ask.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sprout {
        words: Vec<String>,
        folder: Option<std::path::PathBuf>,
        from: Option<String>,
        asker: Option<String>,
        on: Option<String>,
        #[serde(default)]
        needs: Vec<serde_json::Value>,
        #[serde(default)]
        tolerates: Vec<String>,
        cwd: Option<std::path::PathBuf>,
        model: Option<String>,
        typed: Option<serde_json::Value>,
        #[serde(default)]
        behind: bool,
        quest: Option<String>,
        #[serde(default)]
        unattended: bool,
        once: Option<String>,
    }
    #[derive(serde::Deserialize)]
    enum Old {
        Sprout(Sprout),
    }
    let started = started_in(folder);
    Box::new(
        move |ask: &str| match serde_json::from_str::<Old>(ask.trim_end()) {
            Ok(Old::Sprout(read)) => {
                let Sprout {
                    words,
                    folder,
                    from,
                    asker,
                    on,
                    needs,
                    tolerates,
                    cwd,
                    model,
                    typed,
                    behind,
                    quest,
                    unattended,
                    once,
                } = read;
                drop((words, folder, from, asker, on, needs, tolerates, cwd));
                drop((model, typed, behind, quest, unattended, once));
                started
            }
            Err(error) => json!({"Err": format!("not a request: {error}")}),
        },
    )
}

/// Each ask in `asked`, read as JSON, in the order asked.
fn asks_of(asked: &std::sync::Mutex<Vec<String>>) -> Vec<serde_json::Value> {
    let asked = asked.lock().expect("the asks kept");
    asked
        .iter()
        .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
        .collect()
}

/// The words that name `socket` as the node's own, then `more`.
fn at_own<'a>(socket: &'a Path, more: &[&'a str]) -> Vec<&'a str> {
    let socket = socket.to_str().expect("a socket said in words");
    [&["--socket", socket][..], more].concat()
}

// The person's own command says its one word to the node's own
// socket. A worker socket reads no such key and proves who asks by
// its hold, and a sprout that says a cell asks is no ask of the
// person's, so neither is sent the word.
#[test]
fn the_command_says_its_surface_at_the_nodes_own_socket_where_the_person_asks() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("own.sock");
    let asked = node_answering(&own, vec![always(started_in(&rows))]);
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &at_own(&own, &[]));
    assert!(ran, "it started at the node's own socket: {said}");
    let ask = asks_of(&asked);
    let [ask] = ask.as_slice() else {
        panic!("one ask: {ask:?}");
    };
    assert_eq!(
        ask["Sprout"].get("surface"),
        Some(&json!("command")),
        "the person's own command says its surface: {ask}"
    );

    let cells = home.path().join("cells.sock");
    let asked = node_answering(&cells, vec![always(started_in(&rows))]);
    let named = at_own(&cells, &["--asker", "HARBOR"]);
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);
    assert!(ran, "a cell's started at the node's own socket: {said}");
    let ask = asks_of(&asked);
    let [ask] = ask.as_slice() else {
        panic!("one ask: {ask:?}");
    };
    assert_eq!(
        ask["Sprout"].get("surface"),
        None,
        "a sprout that says a cell asks names no surface: {ask}"
    );

    let worker = home.path().join("worker.sock");
    let asked = node_answering(&worker, vec![always(sprouted())]);
    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &[]);
    assert!(ran, "it started at a worker socket: {said}");
    let ask = asks_of(&asked);
    let [ask] = ask.as_slice() else {
        panic!("one ask: {ask:?}");
    };
    assert_eq!(
        ask["Sprout"].get("surface"),
        None,
        "a worker socket is sent no surface: {ask}"
    );
}

// A node from before the word refuses the whole ask, naming the key,
// so nothing began. It is asked once more without it and the command
// says so, once: the session starts, and its start is kept as every
// start the command asked was kept before the word.
#[test]
fn a_node_from_before_the_word_is_asked_once_more_without_it_and_the_command_says_so() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("old.sock");
    let before = || as_a_node_before_surface(&rows);
    let asked = node_answering(&own, vec![before(), before()]);
    let (ran, said) = worker_sprouts(home.path(), &rows, None, &at_own(&own, &[]));

    assert!(ran, "its second ask started: {said}");
    let times = said.lines().filter(|one| *one == WITHOUT_SURFACE).count();
    assert_eq!(times, 1, "said once: {said}");
    let asks = asks_of(&asked);
    let [first, second] = asks.as_slice() else {
        panic!("asked, and once more: {asks:?}");
    };
    let mut without = first.clone();
    let dropped = without["Sprout"]
        .as_object_mut()
        .and_then(|sprout| sprout.remove("surface"));
    assert_eq!(
        (dropped, &without),
        (Some(json!("command")), second),
        "the second leaves that word alone out"
    );
}
