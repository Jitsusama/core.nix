//! A head that moves the agent harness's folder merges on the
//! harness's own gate, passed at that head on the room that asks.
//!
//! The harness comes into this repository under `harness/` with a
//! gate of its own, `harness/scripts/merge-gate.sh`, which runs the
//! harness's programs from that folder with its packages installed
//! there. No check of this repository builds from the folder
//! (`tools/merge-net/harness-gate.txt`), so a head moving it would
//! merge on what changed-checks names, which judges none of it, and
//! the gate would be kept only by a writer remembering it.
//!
//! The gate leaves what mycelium's writers' gate does (`writers.rs`),
//! in the folder its `HARNESS_GATE_OUT` named: `rc.txt`, one line
//! `rc=N`, and `gate-HEAD8.log`, whose line `head FULLSHA base SHA tip
//! none` names the head whole and whose last `rc=N` is that run's own
//! end. A pass is held to all of it, as there and for its reasons.
//!
//! Three things differ. The folder is not carried: it lies where the
//! run named it, and `ready` is asked on the room that ran the gate.
//! The gate that runs is the head's own copy, so no line of the log is
//! held to main's. And the base the run named is read: where main's
//! `harness` is no longer that base's, the pass is over a harness main
//! no longer has, and is refused.
//!
//! What asks for the gate is what its keeper named when the folder
//! was brought in: a path under `harness/`, the `.gitattributes` at
//! the top of the tree, and any entry at the top whose name holds
//! `harness` or `node_modules`.
//!
//! Nothing signs the folder. It keeps a writer from forgetting the
//! gate, not from writing the two files by hand.

use std::ffi::OsStr;
use std::path::Path;

use super::writers::{Left, left_in, own_run};
use crate::state::short;

/// The word naming the folder a harness's gate left.
pub const FOLDER: &str = "HARNESS_GATE_OUT";

/// The folder whose moves the harness's gate judges, as git names it
/// at the top of a tree.
const JUDGED: &str = "harness";

/// The gate's own text, as the tree keeps it.
const PROGRAM: &str = "harness/scripts/merge-gate.sh";

/// The first of `files`, a head's change, that the harness's gate
/// judges, or none where it judges none of them.
pub fn asked_of(files: &[String]) -> Option<&String> {
    files.iter().find(|file| {
        let top = file.split('/').next().unwrap_or(file);
        *file == ".gitattributes" || top.contains(JUDGED) || top.contains("node_modules")
    })
}

/// Whether `left` is a pass of `commit`'s own over a base `stands`
/// lets by: what is wrong with it where it isn't. A base that isn't a
/// commit's whole name is asked of nothing.
pub fn passed(
    commit: &str,
    left: &Left,
    stands: &dyn Fn(&str) -> Result<(), String>,
) -> Result<(), String> {
    let (_, base) = own_run(commit, left)?;
    if base.len() != 40 || !base.bytes().all(|letter| letter.is_ascii_hexdigit()) {
        return Err(format!(
            "its log names the base {}, which is no commit's whole name",
            super::plainly(base)
        ));
    }
    stands(base)
}

/// Whether the `harness` folder at `base`, the commit a gate's run
/// judged the head against, is the one `main` has, in the repository
/// at `repo`: why the pass doesn't stand where it isn't, or where git
/// didn't say. A tree with no such folder has the same none as
/// another.
fn unmoved(repo: &Path, base: &str, main: &str) -> Result<(), String> {
    let at = |commit: &str| crate::said_at(repo, &["ls-tree", commit, "--", JUDGED]);
    let based = at(base).map_err(|why| {
        format!(
            "the base its run named, {}, wasn't read here: {why}",
            short(base)
        )
    })?;
    let mains =
        at(main).map_err(|why| format!("origin's main wasn't read for its {JUDGED}/: {why}"))?;
    if based == mains {
        return Ok(());
    }
    Err(format!(
        "its run judged the head against {}, and origin's main has moved {JUDGED}/ since, \
         so it is a pass over a harness main no longer has",
        short(base)
    ))
}

/// What a head with no pass is told: what it `moved` that asks for
/// one and `why` it has none, then how one is made and read.
fn refusal(commit: &str, moved: &str, why: &str) -> String {
    format!(
        "{} moves {}, which merges on the harness's gate passed at the head, and {why}; \
         on a cloud room, from a tree of this repository at the head with the harness's \
         packages installed in its harness folder (`pnpm install --frozen-lockfile` \
         there), run `{FOLDER}=FOLDER bash {PROGRAM} {commit}`, FOLDER a whole path that \
         is this head's alone, and ask again on that same room as `{FOLDER}=FOLDER \
         merge-net ready {commit}`: the folder is read where it lies, and nothing is \
         carried",
        short(commit),
        super::plainly(moved)
    )
}

/// Whether the harness's gate lets `commit`, whose change is `files`,
/// merge, by the folder `named` and what `stands` says of its run's
/// base: what is told of a pass that stands, nothing where none is
/// asked, and the refusal where one is owed.
pub fn judged(
    commit: &str,
    files: &[String],
    named: Option<&Path>,
    stands: &dyn Fn(&str) -> Result<(), String>,
) -> Result<Option<String>, String> {
    let Some(moved) = asked_of(files) else {
        return Ok(None);
    };
    let Some(folder) = named else {
        return Err(refusal(
            commit,
            moved,
            &format!("{FOLDER} names no folder here to read that pass from"),
        ));
    };
    let shown = super::plainly(&folder.display().to_string());
    match passed(commit, &left_in(folder, commit), stands) {
        Ok(()) => Ok(Some(format!(
            "the harness's gate passed at {}, over a base whose {JUDGED}/ is main's still \
             ({shown}); that the head's own copy of the gate ran is its writer's word",
            short(commit)
        ))),
        Err(wrong) => Err(refusal(
            commit,
            moved,
            &format!("the folder {FOLDER} names, {shown}, is no pass of it: {wrong}"),
        )),
    }
}

/// [`judged`], of the folder `named` in this ask's environment and
/// what git reads here of `main`.
pub fn here(
    commit: &str,
    main: &str,
    files: &[String],
    named: Option<&OsStr>,
) -> Result<Option<String>, String> {
    let named = named.filter(|folder| !folder.is_empty()).map(Path::new);
    judged(commit, files, named, &|base| {
        unmoved(Path::new("."), base, main)
    })
}

#[cfg(test)]
mod tests;
