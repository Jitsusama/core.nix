//! A sprout the command asks of either socket, a worker's or the
//! node's own: what a node standing in answers one it began, and
//! the command run against it. For the tests that ask both; a
//! program that asks one leaves this out, so it is a file of its
//! own that each program using it names.

use std::path::Path;

use serde_json::json;

use super::sprout::worker_sprouts;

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
