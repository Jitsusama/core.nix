//! What `ready` asks of a head as the pull request it is: whether
//! GitHub can merge it at all and whether someone holds it, which
//! nothing a gate builds says.
//!
//! A head that meets origin's main at more than one commit is refused
//! before anything else is asked of it (`crosses.rs`), as is one whose
//! pull request someone holds (`held.rs`) and one that moves a file
//! on the person's side with no reader's yes on it (`his_side.rs`),
//! and as the yes is said GitHub is asked whether the pull request
//! merges as it stands (`host.rs`). A yes GitHub holds on the pull
//! request's head is kept where main has since moved only pages
//! (`still.rs`). A yes for a head that raises a held count sends it
//! to the reader of raises (`raised.rs`), and one for a head that
//! moves what the merge tools are built from sends it to the keeper
//! of main (`tools.rs`). They stand together here because
//! each answers for the pull request rather than for what its commits
//! build, and none reads a run.

pub mod crosses;
pub mod held;
pub mod his_side;
pub mod host;
pub mod raised;
pub mod still;
pub mod tools;

use std::path::Path;

/// What `commit` is refused with before anything of it is weighed,
/// in the repository at `repo`, by the first of the three that
/// refuses it: a head that crosses origin's `main`, one whose pull
/// request someone holds, then one that moves a file on the person's
/// side that nobody read. `Err` as each of them gives one. A yes
/// GitHub holds is kept only past all three (`still.rs`).
pub fn refused(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    if let Some(crosses) = crosses::crossing(repo, commit, main)? {
        return Ok(Some(crosses));
    }
    if let Some(held) = held::told(commit, main)? {
        return Ok(Some(held));
    }
    his_side::told(repo, commit, main)
}

/// Says what follows the yes on the head at `commit`, by its whole
/// name, which moves `files`, where origin's main is `main`: whom a
/// raised count sends it to, and then whom a move of what the merge
/// tools are built from does. That one is said last, since it says
/// who merges whatever is said above it.
pub fn beside(commit: &str, main: &str, files: &[String]) {
    raised::beside(commit, main, files);
    tools::beside(commit, main, files);
}
