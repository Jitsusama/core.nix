//! A sprout the command asks of either socket, a worker's or the
//! node's own: what a node standing in answers one it began, what
//! one from before a key answers, the command run against it, and
//! what the node was asked. For the tests that ask both; a program
//! that asks one leaves this out, so it is a file of its own that
//! each program using it names.

use std::path::Path;

use serde_json::json;

use super::sprout::{Answer, worker_sprouts};

/// A stand-in node's asks, read as JSON.
#[path = "asks.rs"]
mod asks;

pub use asks::asks_of;

/// What a socket answers a sprout it began: a worker socket, where
/// `below`, the lane, and a node's own the session held in `rows`.
pub fn begun(rows: &Path, below: bool) -> serde_json::Value {
    if below {
        return json!({"Ok": {"Sprouted": {"machine": "tern", "held": "ad0be5ad"}}});
    }
    let attach = ["mycelium", "--realm", "work", "attach", "ad0b"];
    let started = json!({"machine": "tern", "held": "ad0b", "folder": rows, "attach": attach});
    json!({"Ok": {"Started": started}})
}

/// Whether `mycelium sprout` with `more` ran well, asked of `socket`,
/// and what it said: of a worker socket where `below`, and of the
/// node's own otherwise.
pub fn sprouts(
    home: &Path,
    rows: &Path,
    socket: &Path,
    below: bool,
    more: &[&str],
) -> (bool, String) {
    if below {
        return worker_sprouts(home, rows, Some(socket), more);
    }
    let own = socket.to_string_lossy();
    let mut named = vec!["--socket", &*own];
    named.extend_from_slice(more);
    worker_sprouts(home, rows, None, &named)
}

/// What a node from before a sprout said `key` answers the line it
/// was asked: where the line says the key, serde's own refusal of a
/// key it doesn't know, wrapped as that socket wraps a line it can't
/// read; and where it doesn't, what a sprout begun answers.
pub fn as_a_node_before(rows: &Path, below: bool, key: &'static str) -> Answer {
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
        let named = ask["Sprout"].get(key);
        let named = named.map(|said| json!({key: said}));
        match named.map(serde_json::from_value::<Known>) {
            Some(Err(error)) => json!({"Err": format!("{unread}: {error}")}),
            Some(Ok(Known { words })) => panic!("such a node read the key: {words:?}"),
            None => began,
        }
    })
}
