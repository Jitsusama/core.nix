//! A head that moves mycelium's folder merges on its writers' gate,
//! passed at that head on a machine lent for builds.
//!
//! Until 12 December 2026 mycelium was a repository of its own, whose
//! heads merged on `scripts/writers-gate.sh`. That day it became this
//! repository's folder `mycelium/` (#10112), and `ready` knew nothing
//! of that gate: a head moving the folder merged on the checks
//! changed-checks names, and the gate was kept only by a writer
//! remembering it.
//!
//! The gate runs on a machine lent for builds and never beside a
//! writer's seat, and what it leaves is carried back to the machine
//! that laid the run: the folder its `WRITERS_GATE_OUT` named, holding
//! `rc.txt`, one line `rc=N` written once as the run ends, and
//! `gate-HEAD8.log`, cut short as a run begins and closed by that
//! same `rc=N`. The log is the head's and `rc.txt` is the folder's,
//! the last run's whatever its head, so a folder two heads ran into
//! holds one head's log beside the other's end: a pass is held to
//! both, the log's own end and the folder's. `ready` reads the folder
//! that word names where it is asked, and no other. The gate's own
//! default, a folder under the temporary one, would be met only by a
//! gate run in place, which that road forbids.
//!
//! A pass is one head's, judged as itself. The log's line opening
//! `head FULLSHA base ` names the head whole, and ` tip none` after
//! the base says nothing was laid over it: a run with a tip judges
//! what the tip holds, which is another head's pass.
//!
//! The road says main's copy of the gate runs. Where the log says
//! which did, in a line `program BLOB`, the blob is held to main's
//! copy at the head's merge base or at main as it is. Where it
//! doesn't, that is told and holds nothing: no gate wrote that line
//! when this was written.
//!
//! Nothing signs the folder, as nothing signs nix-offload's record of
//! what passed. It keeps a writer from forgetting the gate, not from
//! writing the two files by hand.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use crate::state::short;

/// The word naming the folder a writers' gate left.
pub const FOLDER: &str = "WRITERS_GATE_OUT";

/// The folder whose moves the writers' gate judges.
const JUDGED: &str = "mycelium/";

/// The gate's own text, as the tree keeps it.
const PROGRAM: &str = "mycelium/scripts/writers-gate.sh";

/// Whether `files`, a head's change, moves what the writers' gate
/// judges.
pub fn asked_of(files: &[String]) -> bool {
    files.iter().any(|file| file.starts_with(JUDGED))
}

/// The two files of a gate's folder that say a pass, each as read, or
/// `None` where the folder holds none.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Left {
    /// `rc.txt`, whole.
    pub rc: Option<String>,
    /// The log named for the head, whole.
    pub log: Option<String>,
}

/// The first eight letters of `commit`, as the gate names its log.
fn eight(commit: &str) -> &str {
    commit.get(..8).unwrap_or(commit)
}

/// What `folder` holds of a gate run at `commit`.
pub fn left_in(folder: &Path, commit: &str) -> Left {
    // A file that isn't there, or can't be read, is no part of a pass,
    // and the head is refused in words that say the folder holds none.
    let read = |name: &str| fs::read_to_string(folder.join(name)).ok();
    Left {
        rc: read("rc.txt"),
        log: read(&format!("gate-{}.log", eight(commit))),
    }
}

/// The head, the base and the tip the log's line of them names, where
/// it reads as a gate writes it: `head SHA base SHA tip TIP`, and more
/// after.
fn laid(log: &str) -> Option<(&str, &str, &str)> {
    let line = log.lines().find(|line| line.starts_with("head "))?;
    let words: Vec<&str> = line.split(' ').collect();
    match words.as_slice() {
        ["head", head, "base", base, "tip", tip, ..] => Some((head, base, tip)),
        _ => None,
    }
}

/// How the run a log is of ended, in the gate's own last word of it:
/// the last line opening `rc=`, or `None` where the run wrote none.
fn ended(log: &str) -> Option<&str> {
    log.lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with("rc="))
}

/// The log of `left` and the base its run named, where `left` is a
/// run of `commit`'s own that ended 0 with no tip laid over the head:
/// what is wrong with it where it isn't. The harness's gate leaves
/// the same two files and is read by this too (`harness.rs`).
pub(super) fn own_run<'a>(commit: &str, left: &'a Left) -> Result<(&'a str, &'a str), String> {
    let rc = left.rc.as_deref().map(str::trim).ok_or(
        "it holds no rc.txt, which a run still going or stopped before its end leaves \
         it without",
    )?;
    if rc != "rc=0" {
        return Err(format!("its rc.txt says {}, not rc=0", super::plainly(rc)));
    }
    let log = left
        .log
        .as_deref()
        .ok_or_else(|| format!("it holds no gate-{}.log", eight(commit)))?;
    let (head, base, tip) = laid(log).ok_or(
        "its log holds no line that reads `head SHA base SHA tip none`, as the gate \
         writes once its head is laid",
    )?;
    if head != commit {
        return Err(format!(
            "its log is a run's at {}, another head",
            super::plainly(short(head))
        ));
    }
    if tip != "none" {
        return Err(format!(
            "its run laid the tip {} over the head, so it judged that tip and not the \
             head as itself",
            super::plainly(short(tip))
        ));
    }
    match ended(log) {
        Some("rc=0") => {}
        Some(end) => {
            return Err(format!(
                "its log ends this head's own run with {}, not rc=0, so its rc.txt is \
                 another head's run's",
                super::plainly(end)
            ));
        }
        None => {
            return Err(
                "its log holds no line `rc=N`, which the gate writes last, so \
                        this head's own run is still going or was stopped, and its \
                        rc.txt is another head's run's"
                    .to_owned(),
            );
        }
    }
    Ok((log, base))
}

/// Whether `left` is a pass of `commit`'s own: what is wrong with it
/// where it isn't, and where it is, whether its log said the gate ran
/// as one of `copies`, main's. The harness's gate leaves files of the
/// same names, and a log holding the line that gate alone writes is
/// its run and none of this one's (`harness.rs`).
pub fn passed(commit: &str, left: &Left, copies: &[String]) -> Result<bool, String> {
    let (log, _) = own_run(commit, left)?;
    let harnesss = super::harness::JUDGES;
    if log.lines().any(|line| line.starts_with(harnesss)) {
        return Err(format!(
            "its log holds a line opening «{harnesss}», which the harness's gate writes, \
             so it is that gate's run and not the writers'"
        ));
    }
    let Some(program) = log.lines().find_map(|line| line.strip_prefix("program ")) else {
        return Ok(false);
    };
    if copies.iter().any(|copy| copy == program.trim()) {
        return Ok(true);
    }
    Err(format!(
        "its log says the gate ran as {}, which is main's copy of {PROGRAM} neither at \
         the head's merge base nor as main is now",
        super::plainly(short(program.trim()))
    ))
}

/// What a head with no pass is told: `why`, then how one is made and
/// brought here.
fn refusal(commit: &str, why: &str) -> String {
    format!(
        "{} moves {JUDGED}, which merges on its writers' gate passed at the head, and \
         {why}; run main's copy of {PROGRAM} at {commit}, with no tip, on a machine \
         lent for builds, and once the folder it left is carried back here ask again as \
         `{FOLDER}=THAT-FOLDER merge-net ready {commit}`",
        short(commit)
    )
}

/// Whether the writers' gate lets `commit`, whose change is `files`,
/// merge, by the folder `named` and main's `copies` of the gate: what
/// is told of a pass that stands, nothing where none is asked, and
/// the refusal where one is owed.
pub fn judged(
    commit: &str,
    files: &[String],
    named: Option<&Path>,
    copies: &dyn Fn() -> Vec<String>,
) -> Result<Option<String>, String> {
    if !asked_of(files) {
        return Ok(None);
    }
    let Some(folder) = named else {
        return Err(refusal(
            commit,
            &format!("{FOLDER} names no folder here to read that pass from"),
        ));
    };
    let shown = super::plainly(&folder.display().to_string());
    match passed(commit, &left_in(folder, commit), &copies()) {
        Ok(true) => Ok(Some(format!(
            "the writers' gate passed at {}, run as main's copy ({shown})",
            short(commit)
        ))),
        Ok(false) => Ok(Some(format!(
            "the writers' gate passed at {} ({shown}); its log doesn't say which copy \
             of the gate ran, so that it was main's is its writer's word",
            short(commit)
        ))),
        Err(wrong) => Err(refusal(
            commit,
            &format!("the folder {FOLDER} names, {shown}, is no pass of it: {wrong}"),
        )),
    }
}

/// Main's copies of the gate a pass of `commit` may have run as: the
/// one at its merge base with `main`, and `main`'s own.
fn copies(commit: &str, main: &str) -> Vec<String> {
    let base = crate::git(&["merge-base", main, commit]).ok();
    [base.as_deref(), Some(main)]
        .into_iter()
        .flatten()
        .filter_map(|at| crate::git(&["rev-parse", &format!("{at}:{PROGRAM}")]).ok())
        .collect()
}

/// [`judged`], of the folder `named` in this ask's environment and the
/// copies git reads here.
pub fn here(
    commit: &str,
    main: &str,
    files: &[String],
    named: Option<&OsStr>,
) -> Result<Option<String>, String> {
    let named = named.filter(|folder| !folder.is_empty()).map(Path::new);
    judged(commit, files, named, &|| copies(commit, main))
}

#[cfg(test)]
mod tests;
