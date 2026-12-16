//! What `ready` asks of a head as the pull request it is: whether
//! GitHub can merge it at all, which nothing a gate builds says.
//!
//! A head that meets origin's main at more than one commit is refused
//! before anything else is asked of it (`crosses.rs`), and as the yes
//! is said GitHub is asked whether the pull request merges as it
//! stands (`host.rs`). They stand together here because
//! each answers for the pull request rather than for what its commits
//! change, and neither reads a run.

pub mod crosses;
pub mod host;
