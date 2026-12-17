//! A reader's yes carried to a head made again.
//!
//! A head made again on a newer main, stacked anew or squashed is a
//! new commit with none of its own under it, so `ready` finds no
//! status for it and asks its read again, of files no byte of which
//! moved. A reader reads what can reach the person, which is the
//! listed files. Where those the new head moves are the ones the old
//! head moved, each as it was read, and origin's main has moved none
//! of them since the old head left it, the yes is carried: written
//! on the new head by `merge-net his-side-read NEW ID --carried OLD`,
//! with the commit it came from in what the status says. It is the
//! rule a yes on a commit under a head stands by, reached for a
//! commit that is under the head no more, and the tool holds it,
//! whoever runs the command.
//!
//! A yes is carried only from a commit whose own newest status is
//! one. A yes that would stand for the old head from a commit under
//! it is carried from that commit or not at all, so each carry reads
//! the status it is made from. Git must hold the old head, which
//! after a head is made again it does only where it was fetched.
//!
//! A carry takes back no reader's no. One that stands for the new
//! head as `ready` reads it, on the head or on a commit under it
//! that left its listed files as they are, is taken back by a
//! reader's own yes alone: a carry over it would write a newer yes
//! by a command the refusal itself names, with no one having read
//! the head again.

use std::path::Path;
use std::process::ExitCode;

use super::{CONTEXT, LIST, READER, Read, Said, Side, WITHIN, among, count, judged, outrun, side};
use crate::pulls;
use crate::state::short;

/// How many characters GitHub keeps of what a status says.
const KEPT: usize = 140;

/// What is done where git or GitHub didn't say.
const AGAIN: &str = "ask merge-net his-side-read again once that can be read from here";

/// Why no yes is carried, and what is done in its place.
type Uncarried = (String, String);

/// What the status of a yes carried from `old` says: the `id` it was
/// asked with, then the commit it came from by its whole name.
pub(super) fn said(id: &str, old: &str) -> String {
    format!("{id}, carried from {old}")
}

/// How long an id a carry is written with may be, in characters, so
/// that GitHub keeps the whole of what [`said`] makes of it.
pub fn id_within() -> usize {
    KEPT - said("", &"0".repeat(40)).chars().count()
}

/// What is done where the yes can't be carried to `new`: it is read.
fn anew(new: &str) -> String {
    format!(
        "ask a his-side reader to read {new}, who writes the yes with merge-net his-side-read \
         {new} ID, ID being the id of the message that says so; {READER}"
    )
}

/// The listed files `new` moves from where it meets origin's `main`
/// in the repository at `repo`, where they are the ones `old` moved,
/// each the same in both, and main has moved none of them since
/// `old` left it; or why they aren't as they were read.
fn as_read(repo: &Path, (old, new): (&str, &str), main: &str) -> Result<Vec<String>, Uncarried> {
    let unsaid = |why: String| (why, AGAIN.to_owned());
    for commit in [old, new] {
        let named = format!("{commit}^{{commit}}");
        if crate::git_at(repo, &["rev-parse", "--verify", "--quiet", &named]).is_err() {
            let fetch = format!(
                "fetch it by its whole name (git fetch origin {commit}), then ask merge-net \
                 his-side-read again"
            );
            return Err((format!("git here holds no commit {commit}"), fetch));
        }
    }
    let moved = |commit: &str| {
        let found = side(repo, commit, main);
        let Side { files, .. } = found.map_err(|why| {
            unsaid(format!(
                "git couldn't say which listed files {commit} moves: {why}"
            ))
        })?;
        Ok::<Vec<String>, Uncarried>(files)
    };
    let (files, read) = (moved(new)?, moved(old)?);
    if files.is_empty() {
        let why = format!("{} moves no file of {LIST}", short(new));
        let way = "ask merge-net ready of it, which asks no read of such a head";
        return Err((why, way.to_owned()));
    }
    if files != read {
        let read = if read.is_empty() {
            "none".to_owned()
        } else {
            among(&read)
        };
        let why = format!(
            "the two don't move the same files of {LIST}, where a change can reach the \
             person: {} moves {}, and the yes was written of {read}",
            short(new),
            among(&files)
        );
        return Err((why, anew(new)));
    }
    let differ: Vec<String> = crate::touched_in(repo, old, new)
        .map_err(|why| unsaid(format!("git couldn't hold the two to each other: {why}")))?
        .into_iter()
        .filter(|file| files.contains(file))
        .collect();
    if !differ.is_empty() {
        let why = format!(
            "what the head moves of {LIST} isn't as it was read on {}: the two differ in {}",
            short(old),
            among(&differ)
        );
        return Err((why, anew(new)));
    }
    let since = outrun(repo, old, main, &files).map_err(|why| {
        let old = short(old);
        unsaid(format!(
            "git couldn't say what origin's main moved since {old} left it: {why}"
        ))
    })?;
    if !since.is_empty() {
        let why = format!(
            "origin's main moved {} since {} left it, which the head moves too, so the read \
             covers nothing of what the two make together",
            among(&since),
            short(old)
        );
        return Err((why, anew(new)));
    }
    Ok(files)
}

/// Whether `old` bears a yes of its own at GitHub, its newest status
/// read by `state_of`; or why none is carried from it to `new`.
fn borne(
    (old, new): (&str, &str),
    state_of: &dyn Fn(&str) -> Result<Said, String>,
) -> Result<(), Uncarried> {
    let at = short(old);
    let state = state_of(old).map_err(|why| {
        let why = format!("GitHub didn't say whether a yes stands on {at}: {why}");
        (why, AGAIN.to_owned())
    })?;
    let why = match state {
        Some((state, _)) if state == "success" => return Ok(()),
        Some((state, _)) => {
            format!("the newest status named {CONTEXT} on {at} says {state}, which is no yes")
        }
        None => format!(
            "{old} bears no status named {CONTEXT} at GitHub, and a yes is carried only from \
             the commit it was written on"
        ),
    };
    Err((why, anew(new)))
}

/// Whether no reader's no stands for `new` as `ready` reads it in
/// the repository at `repo` against origin's `main`, the state of a
/// commit's newest status read by `state_of`; or why none is
/// carried to it.
fn undenied(
    repo: &Path,
    new: &str,
    main: &str,
    state_of: &dyn Fn(&str) -> Result<Said, String>,
) -> Result<(), Uncarried> {
    let said = match judged(repo, new, main, state_of) {
        Ok(Read::Wanted { said, .. }) => said,
        Ok(_) => None,
        Err(why) => return Err((why, AGAIN.to_owned())),
    };
    let Some((at, state)) = said else {
        return Ok(());
    };
    let why = format!(
        "the newest status named {CONTEXT} that GitHub holds for {}, on {}, says {state}, \
         a reader's no, which no carry takes back",
        short(new),
        short(&at)
    );
    Err((why, anew(new)))
}

/// The listed files a reader's yes on `old` is carried to `new` for,
/// both by their whole names, in the repository at `repo` against
/// origin's `main`, the state of a commit's newest status read by
/// `state_of`; or why none is carried, ending on what is done in
/// its place. Git is held to the two before GitHub is asked of one.
pub(super) fn weighed(
    repo: &Path,
    (old, new): (&str, &str),
    main: &str,
    state_of: &dyn Fn(&str) -> Result<Said, String>,
) -> Result<Vec<String>, String> {
    let none = |(why, way): Uncarried| {
        let (old, new) = (short(old), short(new));
        format!("merge-net carries no yes from {old} to {new}: {why}; {way}")
    };
    let files = as_read(repo, (old, new), main).map_err(none)?;
    borne((old, new), state_of).map_err(none)?;
    undenied(repo, new, main, state_of).map_err(none)?;
    Ok(files)
}

/// GitHub, asked `asked` and given [`WITHIN`] seconds to answer.
fn gh(asked: &[&str]) -> Result<String, String> {
    pulls::gh_within(WITHIN, asked)
}

/// Carry a reader's yes from the commit `old` to the commit `new`,
/// both by their whole names: write a yes on `new` at GitHub that
/// says `id` and the commit it came from, where [`weighed`] finds
/// the listed files the head moves as they were read. Origin's main
/// is fetched first, so what it moved since is held to it as it is.
pub fn write(new: &str, id: &str, old: &str) -> Result<ExitCode, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let repo = Path::new(".");
    let main = crate::ready::stands::mains_head_in(repo)?;
    let origin = pulls::origin();
    let state_of = |sha: &str| super::state_by(&origin, &watched, sha, &gh);
    let files = weighed(repo, (old, new), &main, &state_of)?;
    let says = said(id, old);
    super::written_by(origin, &watched, (new, says.as_str(), true), &gh)?;
    let many = count(files.len(), "file");
    eprintln!("merge-net: his-side: carried for {many}: {}", among(&files));
    println!("his-side: {new} is written as read, by {says}");
    Ok(ExitCode::SUCCESS)
}
