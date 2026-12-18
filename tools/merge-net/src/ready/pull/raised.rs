//! The head that raises a held count, whose raise is read before it
//! merges.
//!
//! The tree holds each count of what got messier at a figure
//! (`tests/rules/held-counts.nix`), and a head that needs more room
//! raises the figure itself, saying why beside it. The check of held
//! counts passes for it then, so nothing a gate builds refuses the
//! raise: it is read by the reader of what the gates let by, before
//! the merge. On 18 December #15011 and #15181 each raised a figure
//! and merged at ready's yes within the hour, their heads sent to
//! nobody, because nothing at the yes said a raise is read first.
//!
//! So where a yes is said for such a head, one more line follows it,
//! which names each count raised and sends the head to that reader.
//! It refuses nothing: the yes, its status and the answer kept stand
//! as they are.
//!
//! A head raises a count where it moves the file, holds the count at
//! a figure higher than origin's main does, and at another than the
//! commit they parted at did. Without that last a figure main lowered
//! after the head was cut would read as the head's raise, since the
//! head still holds the higher: main lowered one that same morning,
//! in #15151. The file is read by git at each of the three commits
//! and never from a tree. A figure lowered, a count main holds at no
//! figure and a head that doesn't move the file say nothing, and a
//! file git can't read is said, with whom to ask.

use std::collections::BTreeMap;
use std::path::Path;

use crate::ready::merged::held::FIGURES;
use crate::ready::{plainly, text_at};
use crate::state::short;

/// The file of figures as the head holds it, as origin's main does,
/// and as the commit they parted at did.
struct Held {
    head: String,
    main: String,
    parted: String,
}

/// The figure `text`, such a file, holds each count at: each line
/// that reads `name = N;`, the first for a name, as the check is
/// given them. A comment is passed over, and the day a figure was set
/// on is no number, so no figure.
fn figures(text: &str) -> BTreeMap<&str, u64> {
    text.lines()
        .rev()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let (name, figure) = line.split_once(" = ")?;
            Some((name, figure.strip_suffix(';')?.parse().ok()?))
        })
        .collect()
}

/// Each count the head raises, by `held`: its name, the figure main
/// holds it at and the head's.
fn raised(held: &Held) -> Vec<(&str, u64, u64)> {
    let (main, parted) = (figures(&held.main), figures(&held.parted));
    figures(&held.head)
        .into_iter()
        .filter_map(|(name, figure)| {
            let from = *main.get(name)?;
            (figure > from && parted.get(name) != Some(&figure)).then_some((name, from, figure))
        })
        .collect()
}

/// The file of figures at `commit`, at origin's `main` and at the
/// commit they parted at, in the repository at `repo`, each empty
/// where the commit holds none: `Err` with why where git couldn't say
/// where they parted or show one of the three.
fn kept(repo: &Path, commit: &str, main: &str) -> Result<Held, String> {
    let parted = crate::git_at(repo, &["merge-base", main, commit])?;
    Ok(Held {
        head: text_at(repo, commit, FIGURES)?,
        main: text_at(repo, main, FIGURES)?,
        parted: text_at(repo, &parted, FIGURES)?,
    })
}

/// What follows the yes on the head at `commit`, by its whole name,
/// which moves `files`, where `read` gives the file of figures at the
/// three commits: nothing, and nothing read, where the head doesn't
/// move the file, and nothing where it raises no count.
fn told(commit: &str, files: &[String], read: &dyn Fn() -> Result<Held, String>) -> Option<String> {
    if !files.iter().any(|file| file == FIGURES) {
        return None;
    }
    let held = match read() {
        Ok(held) => held,
        Err(why) => {
            return Some(format!(
                "git didn't read the held counts at origin's main and at {}, so whether \
                 it raises one isn't known: {}; before merging it, ask the reader of what \
                 the gates let by, by a question that names the head whole, {commit}",
                short(commit),
                plainly(&why)
            ));
        }
    };
    let each: Vec<String> = raised(&held)
        .iter()
        .map(|(name, from, to)| format!("{} from {from} to {to}", plainly(name)))
        .collect();
    if each.is_empty() {
        return None;
    }
    Some(format!(
        "{} raises a held count ({}), and a raise is read by the reader of what the gates \
         let by before it merges: send that reader the head whole, {commit}, by a \
         question, and merge at its yes",
        short(commit),
        each.join(", ")
    ))
}

/// Says, after the yes on the head at `commit`, by its whole name,
/// which moves `files`, what [`told`] gives of the figures there and
/// at origin's `main` in the repository asked in.
pub fn beside(commit: &str, main: &str, files: &[String]) {
    if let Some(told) = told(commit, files, &|| kept(Path::new("."), commit, main)) {
        eprintln!("merge-net: {told}");
    }
}

#[cfg(test)]
#[path = "raised_tests.rs"]
mod tests;
