//! The networks a node guards as a source that holds one by itself
//! says them: the name stands as a line of code, so the node guards it
//! whatever it is told.

const ALWAYS: &str = "moor";

pub fn guards(told: &[String], network: &str) -> bool {
    network == ALWAYS || told.iter().any(|one| one == network)
}
