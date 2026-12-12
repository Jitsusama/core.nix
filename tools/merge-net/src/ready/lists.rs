//! A head that moves mycelium's folder merges on the counts that
//! folder holds to, asked of the commit the head lands as.
//!
//! mycelium keeps counts that only fall (`mycelium/nix/counts.sh`),
//! and `mycelium/scripts/merge-gate.sh --lists COMMIT` says whether a
//! commit that holds main keeps them, by main's copy of that rule.
//! Until 12 December 2026 no program asked it of a head: the writers'
//! gate (`writers.rs`) never calls it, so a head that raised a count
//! landed unless the script's keeper read it by hand.
//!
//! `ready` asks as the script's own header says to: main's copy, shown
//! whole by git before any of it runs, run in the crate's folder of
//! the checkout `ready` is asked in, of the commit the head lands as
//! (`merged.rs`), since what is judged is main as it would be.
//!
//! The script ends 0 where the commit keeps the counts, the last line
//! it writes being its yes. That alone is a judgement by its end. It
//! ends 1 where a count rises, and 1 as well where it judged nothing
//! of the commit: a main that moved since the commit was made, a
//! program this machine lacks, a build of the head's reader that
//! timed out. The last line it says on standard error says which, in
//! prose, so `ready` says that line whole and never that a count rose.
//! Every other end judged nothing either: 4 where a command under it
//! failed, as in a checkout that isn't whole, 129, 130 or 143 where a
//! signal stopped it, and a 1 whose line is its usage, as a copy from
//! before `--lists` ends.
//!
//! So an end that is no yes is weighed by asking the same of main
//! itself, which holds main and raises nothing. A yes there says this
//! machine and this checkout can judge, so what ended the ask of the
//! head is the head's: its rise, or a change of its own that can't be
//! judged, and the head is refused in the script's words. Anything
//! else there is this machine's, the checkout's or main's own, no
//! fault of the head's, and is said and holds nothing: a refusal that
//! learnt nothing of the head would turn away work for no reason.
//!
//! Where a head brings its own `nix/counts.sh` and a waiting line that
//! rises, the script builds the head's reader, for half an hour unless
//! `MERGE_GATE_BUILD_SECONDS` says less. `ready` says ten minutes
//! where its caller said nothing, to end inside its own time. The
//! script reads no kept pass for `--lists` but opens on a line about
//! `MERGE_GATE_PASSED` where that is set, so it is asked without it.

use std::path::Path;
use std::process::Command;

use crate::state::short;

/// The folder whose heads are asked of the counts.
const JUDGED: &str = "mycelium/";

/// The script that judges them, from the top of the tree.
const PROGRAM: &str = "mycelium/scripts/merge-gate.sh";

/// How each line the script says of its own opens.
const OPENS: &str = "merge-gate: ";

/// How the script's line of its usage opens, which a word it doesn't
/// know ends 1 with, having judged nothing.
const USAGE: &str = "merge-gate: Name the commit by its whole sha";

/// The word that bounds the script's build of a head's reader, and
/// the seconds `ready` gives it where its caller named none.
const BOUND: (&str, &str) = ("MERGE_GATE_BUILD_SECONDS", "600");

/// The word that names a folder of kept passes, which `--lists` reads
/// none of.
const PASSES: &str = "MERGE_GATE_PASSED";

/// What one ask of the script came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// The commit keeps the counts, in the script's own line.
    Yes(String),
    /// It ended 1 with a line of its own, held here: a count rises, or
    /// it judged nothing of the commit, and the line says which.
    Not(String),
    /// The script judged nothing, and how it ended.
    Nothing(String),
}

/// The last line of `text` that opens with `opens`, made plain.
fn last(text: &str, opens: &str) -> Option<String> {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty() && line.starts_with(opens))
        .map(super::plainly)
}

/// What the script said by ending as `end`, having written `out` and,
/// on standard error, `err`.
pub fn read(end: Option<i32>, out: &str, err: &str) -> Said {
    match (end, last(out, ""), last(err, OPENS)) {
        (Some(0), Some(yes), _) => Said::Yes(yes),
        (Some(1), _, Some(not)) if !not.starts_with(USAGE) => Said::Not(not),
        (end, _, why) => {
            let ended = end.map_or_else(|| "by a signal".to_owned(), |end| end.to_string());
            let saying = why.map_or_else(String::new, |why| format!(", saying «{why}»"));
            Said::Nothing(format!("it ended {ended}{saying}"))
        }
    }
}

/// Whether a change to `files` is asked of the counts.
fn asked_of(files: &[String]) -> bool {
    files.iter().any(|file| file.starts_with(JUDGED))
}

/// Whether the counts let `commit`, whose change is `files`, merge
/// onto `main`, named whole: by the commit `lands` says it lands as
/// and what `ask` says the script answers of a commit. What is told
/// of a yes or of an end that is no word of the head, nothing where
/// the change isn't asked, and the refusal where the script says yes
/// of main itself and not of what the head lands as.
pub fn judged(
    commit: &str,
    main: &str,
    files: &[String],
    lands: &dyn Fn() -> Result<String, String>,
    ask: &dyn Fn(&str) -> Said,
) -> Result<Option<String>, String> {
    if !asked_of(files) {
        return Ok(None);
    }
    let head = short(commit);
    let moves = format!("{head} moves {JUDGED}, whose counts only fall");
    let lands = lands().map_err(|why| {
        format!(
            "{moves}, and what it lands as couldn't be made, to ask main's copy of \
             {PROGRAM} of it: {why}"
        )
    })?;
    let ended = match ask(&lands) {
        Said::Yes(yes) => {
            return Ok(Some(format!(
                "main's copy of {PROGRAM} says of what {head} lands as: {yes}"
            )));
        }
        Said::Not(line) => format!("ended 1 of what {head} lands as, saying «{line}»"),
        Said::Nothing(how) => format!("judged nothing of what {head} lands as ({how})"),
    };
    if matches!(ask(main), Said::Yes(_)) {
        Err(format!(
            "{moves}, and main's copy of {PROGRAM} {ended}, where it says yes of main \
             itself, so that is of the head's change: mend what its line names, or where \
             the line names nothing of the head's, ask once more"
        ))
    } else {
        Ok(Some(format!(
            "main's copy of {PROGRAM} {ended}, and says no yes of main itself either, so \
             that is no word of the head's change: the counts are unjudged here and hold \
             nothing: say so where it lands"
        )))
    }
}

/// The call of the script `gate` on the commit `sha`, run in `folder`:
/// with no word of kept passes, and with `ready`'s bound on the build
/// unless its caller `bounded` it.
fn call(gate: &str, folder: &Path, sha: &str, bounded: bool) -> Command {
    let mut bash = Command::new("bash");
    bash.args(["-c", gate, "merge-gate.sh", "--lists", sha])
        .current_dir(folder)
        .env_remove(PASSES);
    if !bounded {
        bash.env(BOUND.0, BOUND.1);
    }
    bash
}

/// What main's copy of the script, `main` being main, says of the
/// commit `sha`, run in the crate's folder of the checkout at `repo`.
fn asked(repo: &Path, main: &str, sha: &str) -> Said {
    let gate = match crate::git_at(repo, &["show", &format!("{main}:{PROGRAM}")]) {
        Ok(gate) => gate,
        Err(why) => return Said::Nothing(format!("git couldn't show main's copy: {why}")),
    };
    let top = match crate::git_at(repo, &["rev-parse", "--show-toplevel"]) {
        Ok(top) => top,
        Err(why) => return Said::Nothing(format!("the checkout's top couldn't be told: {why}")),
    };
    let bounded = std::env::var_os(BOUND.0).is_some();
    let ran = call(&gate, &Path::new(&top).join(JUDGED), sha, bounded).output();
    match ran {
        Ok(ran) => read(
            ran.status.code(),
            &String::from_utf8_lossy(&ran.stdout),
            &String::from_utf8_lossy(&ran.stderr),
        ),
        Err(error) => Said::Nothing(format!("bash didn't run it: {error}")),
    }
}

/// [`judged`], by what git and main's copy of the script say in the
/// repository at `repo`.
pub fn here(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
) -> Result<Option<String>, String> {
    if !asked_of(files) {
        return Ok(None);
    }
    // The script takes a commit by its whole name alone.
    let whole = crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{main}^{{commit}}")],
    )?;
    judged(
        commit,
        &whole,
        files,
        &|| super::merged::lands_as(repo, main, commit),
        &|sha| asked(repo, &whole, sha),
    )
}

#[cfg(test)]
mod tests;
