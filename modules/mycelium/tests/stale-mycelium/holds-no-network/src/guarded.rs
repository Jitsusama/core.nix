//! The networks a node guards as a source that holds none by itself
//! might say them: the one name it once always guarded stands only in a
//! comment, so what its node is told is all it guards.

// const ALWAYS: &str = "a-network";

pub fn guards(told: &[String], network: &str) -> bool {
    told.iter().any(|one| one == network)
}
