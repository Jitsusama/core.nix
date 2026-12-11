//! `mycelium sprout --typed` asked of a node's own socket, as a
//! session asks where it runs as its node's own account: what its
//! asker says the person typed goes with the sprout, what couldn't
//! be so is left out and said, and a node from before the word is
//! asked once more without it.
//!
//! The person, 11 December 2026: seats a cell started for a review
//! he typed for were held from posting it. A sprout from a worker's
//! session said what he typed from that day; one asked at a node's
//! own socket, as every session on his own machine asks, said
//! «--typed is left out», so a lane started there was told nothing.

use std::path::Path;

mod sprout;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};

/// What a cell says the person typed, as `--typed` takes it.
fn typed_said() -> serde_json::Value {
    serde_json::json!({"line": "7e".repeat(32), "at": 1_796_999_880_000_i64,
                       "changes": ["harbour#12"]})
}

/// The words that name `socket` as the node's own and say `typed`.
fn saying<'a>(socket: &'a Path, typed: &'a str) -> [&'a str; 4] {
    let socket = socket.to_str().expect("a socket said in words");
    ["--socket", socket, "--typed", typed]
}

// Any other refusal is the sprout's answer, and so is that one of an
// ask that said nothing typed: neither is asked again.
#[test]
fn a_sprout_refused_at_a_nodes_own_socket_for_anything_else_is_not_asked_again() {
    let (home, rows) = checkout_on_tern();
    let typed = typed_said().to_string();
    let stopped = "the person stopped agents here";
    let before = "not a request: unknown field `typed`, expected one of `words`, `folder`";
    for (n, (says_typed, refusal)) in [(true, stopped), (false, before)].into_iter().enumerate() {
        let socket = home.path().join(format!("refusing-{n}.sock"));
        let refused = || always(serde_json::json!({"Err": refusal}));
        let asked = node_answering(&socket, vec![refused(), refused()]);
        let named = saying(&socket, &typed);
        let named = if says_typed { &named[..] } else { &named[..2] };

        let (ran, said) = worker_sprouts(home.path(), &rows, None, named);

        assert!(!ran, "it was refused: {said}");
        assert!(said.contains(refusal), "saying why: {said}");
        assert!(!said.contains("asked once more"), "{said}");
        assert_eq!(asked.lock().expect("the asks kept").len(), 1, "one ask");
    }
}
