//! Which machine the node runs on. A cell's record names the
//! machine its session runs on and never says whether that is this
//! one: only the node's list of machines marks one `here`. So what
//! tells a cell on another machine from one beside the portal is
//! that name, asked once.

use std::io;

use serde_json::{Value, json};

use super::{Node, asked};

/// What a node said of the machine it runs on.
#[derive(Debug, PartialEq, Eq)]
pub enum Here {
    /// Its name, as the node's cells' records name the machine a
    /// session runs on.
    Named(String),
    /// It listed its machines and marked none its own: a node
    /// lists its own only once its first minute's measure of it is
    /// in, so asking again may name it.
    Unmeasured,
    /// It refused the list, as a node from before the kind does,
    /// which asking again doesn't change.
    Unlisted,
}

/// The machine the node runs on: the record it marks `here` in its
/// list of machines, named by its key after `machine:`.
///
/// # Errors
///
/// The node isn't answering, which asking again may change.
pub fn here(node: &Node) -> io::Result<Here> {
    let list = json!({"id": 2, "ask": "list", "kind": "machine", "fields": ["here"]});
    let Ok(answer) = asked(node, &list)? else {
        return Ok(Here::Unlisted);
    };
    let listed = answer.get("records").and_then(Value::as_array);
    let mut machines = listed.into_iter().flatten();
    let here = machines.find(|machine| machine.get("here") == Some(&json!(true)));
    let key = here.and_then(|machine| machine.get("key")?.as_str());
    let name = key.and_then(|key| key.strip_prefix("machine:"));
    Ok(name.map_or(Here::Unmeasured, |name| Here::Named(name.to_owned())))
}
