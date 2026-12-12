//! The networks a node guards as a source that takes the word and
//! holds none by itself says them: what its node is told is all it
//! guards, as mycelium's own is to.

pub fn guards(told: &[String], network: &str) -> bool {
    told.iter().any(|one| one == network)
}
