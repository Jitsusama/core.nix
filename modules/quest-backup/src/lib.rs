//! quest-backup backs up the quest records, and restores them on this
//! machine or another.
//!
//! The records, the rules and memory go into a local git repository
//! (records/, memory.rs, backup/), a run reading and scanning only what
//! moved since the last (records/unmoved.rs, scanned.rs). Its history is
//! published as a
//! chain of age-encrypted git bundles on this machine's own branch of the
//! backup repository (chain/, publish/), nothing heavy while Joel is at the
//! machine (presence.rs, away.rs, held.rs). A restore merges a machine's
//! chain back into the stores pi reads (restore/). A machine's settings
//! come in one file its module writes (settings.rs), and the tools it
//! runs, git, gitleaks, age and age's plugins, from the PATH the
//! package's wrapper gives it (run/).

pub mod away;
pub mod backup;
pub mod chain;
pub mod citations;
pub mod cli;
pub mod error;
pub mod held;
pub mod memory;
pub mod places;
pub mod presence;
pub mod publish;
pub mod records;
pub mod repository;
pub mod restore;
pub mod run;
pub mod scanned;
pub mod scratch;
pub mod secrets;
pub mod settings;
pub mod system;
pub mod text;

#[cfg(test)]
mod testing;
