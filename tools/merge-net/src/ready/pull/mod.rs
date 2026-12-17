//! What `ready` asks of a head as the pull request it is: whether
//! GitHub can merge it at all and whether someone holds it, which
//! nothing a gate builds says.
//!
//! A head that meets origin's main at more than one commit is refused
//! before anything else is asked of it (`crosses.rs`), as is one whose
//! pull request someone holds (`held.rs`) and one that moves a file
//! on the person's side with no reader's yes on it (`his_side.rs`),
//! and as the yes is said GitHub is asked whether the pull request
//! merges as it stands (`host.rs`). They stand together here because
//! each answers for the pull request rather than for what its commits
//! build, and none reads a run.

pub mod crosses;
pub mod held;
pub mod his_side;
pub mod host;
