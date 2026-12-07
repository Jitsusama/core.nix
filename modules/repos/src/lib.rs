//! repos: every repository Joel has, each listed once however many copies
//! of it lie on the disk (docs/glossary.md's Code words).
//!
//! A repository is one history, known by its key, where its remote keeps
//! it (`github:Jitsusama/core.nix`). A checkout is its clone on the
//! machine, and a tree a folder cut from a checkout to work in: a worktree
//! at a branch or a snapshot at a commit. Under each root, `read` finds
//! every checkout and, through each, every tree, wherever it lies, and
//! makes one record of them, `repos.repositories/1` (model.rs), which
//! every view reads: the command's screens here, the launcher's Code
//! place through the programs daemon, and the local sites' Code page
//! through the command's own daemon, `repos serve`, which holds it split by
//! kind and reads it again as git writes.
//!
//! Git's own files are read each time, a checkout's store weighed among
//! them as git's auto-gc samples it, from one folder's listing
//! (weight.rs). GitHub, read for each repository's
//! open changes and their checks, is a source beside them, asked by a
//! refresh on a timer and merged in (github.rs), keeping its own words in
//! a section of its own, as net's sources do. It's asked through the
//! machine's GitHub App, and through gh's sign-in for the few repositories
//! a machine lists that the App can't see (gh.rs).
//!
//! How far each head is behind or ahead of the branch it follows is a
//! source too: counting needs git's commits, which no reading opens, so a
//! timer counts and keeps the counts, merged in the same way
//! (upstreams.rs). Both keep their files where kept.rs says.
//!
//! What a refresh reads is also said to the realm's mycelium node, as the
//! GitHub receptor: how many open changes the realm's owners hold, how
//! many ask Joel's review and which, each named only as `owner/name#N`
//! and, where its author is a person's login, `@login` after it.
//! Each sound read names the realm's owners too, so mycelium can clear
//! what it kept; a failed read names neither (receptor.rs).

pub mod broker;
pub mod gh;
pub mod github;
pub mod kept;
pub mod keys;
pub mod model;
pub mod read;
#[cfg(feature = "github")]
pub mod receptor;
mod reftable;
pub mod upstreams;
pub mod using;
pub mod weight;
pub mod when;
