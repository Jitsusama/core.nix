//! A change that merges beside a run of the train rather than board it.
//!
//! A change `ready` would merge alone boards a train that runs clear,
//! so main stays where the run was cut (`right_of_way`). That was held
//! whatever the change touched. But the train lands a candidate cut
//! again on a main that moved, with no run again, where what moved
//! stands apart from its riders' changes (`landing`): on 6 December
//! #8350 waited 18 minutes and #8354 four, boarded behind a run whose
//! riders touched none of their files, while the train's log said
//! three times that a main moved beside it cost no run.
//!
//! So a head that shares nothing with any rider aboard merges beside
//! the run. It is judged as the landing judges a move, by the same
//! parts: a file both changed, a file either changed that names a path
//! the other took away, a file of the head's in a crate a rider's
//! crate is, reads or is read by, and the quarantine list beside what
//! judges it. It is judged more strictly in one way, a file both
//! changed being shared however their lines stand apart, and against
//! every rider aboard, those of the run and those that boarded since.
//! A head judged apart here that the landing then judges otherwise
//! costs the train a run again, as any merge beside it did before the
//! right of way, and breaks nothing: the landing's judging stands.
//!
//! A change merges so only where the train says one may: by a mark of
//! its own, written as its clear run begins and naming that run. A
//! train from a build before the mark was kept writes none and keeps
//! its run marked through its landing, and `ready` is main's build
//! the minute a change to it merges, while a ride goes on as the
//! build it began as. So what tells `ready` is the mark's presence,
//! never an absence: beside a run with no mark, one whose mark names
//! another run, as a train that was killed leaves, or one that can't
//! be read, every change boards as before.
//!
//! Every change boards as before in three more places. Under the
//! right of way the train was given after a miss, since that is held
//! because a move did cost a run. While the train lands, since GitHub
//! merges each rider on main as it is then, and a merge between the
//! train's own gives main a tree no run saw, which the train reverts
//! (`landing::through`): the landing takes the mark away before its
//! first look at main, and the run's end does too. A mark that can
//! be neither taken away nor emptied still names its run, on a disk
//! gone read-only as on a full one that writes nothing in place: the
//! train lands nothing then, and its riders are told why, as `land`
//! takes a `Closed` that only the close makes. And where a rider's
//! head can't be had to judge, or where the run closed, ended or
//! took a rider aboard while the change was judged: the mark is read
//! again once the judging, which fetches, is done.
//!
//! A change told it may merge that merges only once the landing began
//! isn't held by that, as one told so before the run began never
//! was, and may land between the train's own merges. The landing
//! judges it then as it was judged here (`moved_apart`): apart from
//! every rider of the run, the train's merges stand around it, and
//! else they are reverted as they were.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate_reach::Crates;

use super::right_of_way;
use crate::ready::{self, Side};
use crate::state::short;

/// Origin's main as `ready` fetched it before it asked.
const MAIN: &str = "refs/remotes/origin/main";

/// What `ready` says of the change at `head`, which would merge
/// alone, beside the train: nothing where it merges beside a clear
/// run, told why on standard error, and otherwise what
/// `right_of_way::gives_way` says of it.
#[must_use]
pub fn gives_way(head: &str) -> Option<String> {
    let root = crate::state::State::from_env().root;
    let mut tell = |line: String| {
        let _ = writeln!(std::io::stderr(), "merge-net: {line}");
    };
    let here = (Path::new("."), MAIN);
    let otherwise = || right_of_way::gives_way(head);
    decided(&root, crate::state::now(), here, head, &mut tell, otherwise)
}

/// As `gives_way`, of the train under `root` at `now`, the change at
/// `head` judged in the checkout `repo` against `main`, what it is
/// told going to `tell`, and `otherwise` saying what a change that
/// doesn't merge beside the run does.
fn decided(
    root: &Path,
    now: u64,
    (repo, main): (&Path, &str),
    head: &str,
    tell: &mut dyn FnMut(String),
    otherwise: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let Some(riders) = runs_beside(root, now) else {
        return otherwise();
    };
    let aboard = match riders.len() {
        1 => "1 rider".to_owned(),
        many => format!("{many} riders"),
    };
    let said = short(head);
    let judged = apart(repo, main, head, &riders);
    // The judging fetches the riders this checkout lacks and reads
    // each, and the train goes on meanwhile: a run that closed to
    // land, or took aboard a rider nothing here judged, isn't the run
    // the head was judged beside.
    // A stand-in for the red: the mark isn't read again once the
    // judging is done.
    if judged.is_ok() && runs_beside(root, now).is_none() && riders.is_empty() {
        tell(format!(
            "{said} doesn't merge beside the merge train's run, as that run ended, began to \
             land or took a rider aboard while it was judged"
        ));
        return otherwise();
    }
    match judged {
        Ok(()) => {
            tell(format!(
                "the merge train runs with {aboard} aboard, and {said} shares no file with \
                 any of them, nor a crate beside theirs, so it merges beside the run rather \
                 than board it: the train cuts its candidate again on the main this moves, \
                 and its run still speaks for it"
            ));
            None
        }
        Err(why) => {
            tell(format!(
                "{said} doesn't merge beside the merge train's run, as {why}"
            ));
            otherwise()
        }
    }
}

/// Where the train under `root` says a change may merge beside its
/// run: by when that run began, as `right_of_way` keeps it.
fn open_file(root: &Path) -> PathBuf {
    super::folder(root).join("beside")
}

/// Say that a change may merge beside the clear run the train under
/// `root` began at `began`. A mark that can't be written says nothing
/// of the run, and every change boards it, which the train's log is
/// told: a change apart that waits behind the run reads otherwise as
/// one that shares a file.
pub(super) fn run_begins(root: &Path, began: u64) {
    if let Err(why) = crate::whole::write(&open_file(root), &format!("{began}\n")) {
        say!(
            "merge-net: the train couldn't say that a change may merge beside its run \
             ({why}), so every change boards it"
        );
    }
}

/// Say that no change merges beside the train under `root`, as its
/// landing says before it looks at main, and as the end of its run
/// says (`right_of_way::run_ends`). The mark is taken away, and one
/// that can't be is emptied, so it names no run.
///
/// # Errors
///
/// Where a mark still names a run that could be neither taken away
/// nor emptied, with why it couldn't be taken away.
pub(super) fn closes(root: &Path) -> io::Result<()> {
    let mark = open_file(root);
    let Err(why) = fs::remove_file(&mark) else {
        return Ok(());
    };
    if why.kind() == io::ErrorKind::NotFound || fs::write(&mark, "").is_ok() {
        return Ok(());
    }
    // A mark that can't be read names no run to `ready` either, as a
    // folder standing in its place: it is closed as it stands.
    match fs::read_to_string(&mark) {
        Ok(said) if said.trim().parse::<u64>().is_ok() => Err(why),
        _ => Ok(()),
    }
}

/// That a run was closed to a change that would merge beside it.
/// Only `landing` makes one and `landing::land` takes one, so the
/// train can't look at main to land without having closed its run.
pub(super) struct Closed(());

#[cfg(test)]
impl Closed {
    /// For a case that lands a candidate with no run to close.
    pub(super) fn no_run() -> Self {
        Self(())
    }
}

/// What `land` gives, the landing of the run of the train under
/// `root`: the run is closed to a change that would merge beside it
/// before `land` looks at main, and ends once it has landed.
///
/// # Errors
///
/// Where the run couldn't be closed, with why: nothing is landed, as
/// a change may still be told to merge between the train's merges.
pub(super) fn landing<T>(root: &Path, land: impl FnOnce(&Closed) -> T) -> Result<T, String> {
    // A stand-in for the red: a run that couldn't be closed is said
    // in the train's log, and landed all the same.
    if let Err(why) = closes(root) {
        say!(
            "merge-net: the train couldn't take back that a change may merge beside its \
             run ({why}), so one may merge between its own merges as it lands"
        );
    }
    let landed = Ok(land(&Closed(())));
    right_of_way::run_ends(root);
    landed
}

/// The heads of the riders aboard the train under `root`, where a
/// change may merge beside its run at `now`: it runs clear, its mark
/// says a change may merge beside that run, it holds no right of
/// way, and has riders aboard. None where it doesn't, and the change
/// does as it did before.
pub(super) fn runs_beside(root: &Path, now: u64) -> Option<Vec<String>> {
    let began = right_of_way::runs(root, now)?;
    // No mark is a train that never said a change may merge beside
    // this run, as one from a build before the mark was kept, and one
    // that can't be read says no more: either way every change boards.
    let said = fs::read_to_string(open_file(root)).ok()?;
    if said.trim().parse() != Ok(began) || right_of_way::holds(root, now).is_some() {
        return None;
    }
    let riders: Vec<String> = super::riders(root)
        .into_iter()
        .map(|rider| rider.head)
        .collect();
    (!riders.is_empty()).then_some(riders)
}

/// What a head changes from the main it branched from: its files, and
/// the paths it renamed or deleted.
struct Change<'a> {
    head: &'a str,
    files: Vec<String>,
    gone: Vec<String>,
}

impl<'a> Change<'a> {
    /// What `head` changes from where it branched from `main`, in the
    /// checkout `repo`.
    fn of(repo: &Path, main: &str, head: &'a str) -> Result<Self, String> {
        let branched = crate::git_at(repo, &["merge-base", main, head])?;
        Ok(Self {
            head,
            files: crate::touched_in(repo, &branched, head)?,
            gone: ready::gone_in(repo, &branched, head)?,
        })
    }
}

/// The files `ours` shares with `theirs`, a rider's change, in the
/// checkout `repo`, as the landing would judge a main moved by ours
/// beside a candidate holding theirs (`earlier::judged_among`), `crates`
/// being those at our head: none where the two stand apart.
fn shared(repo: &Path, crates: &Crates, ours: &Change, theirs: &Change) -> Vec<String> {
    let text = |at: &str, file: &str| {
        crate::git_at(repo, &["show", &format!("{at}:{file}")]).unwrap_or_default()
    };
    let (our_text, their_text) = (
        |file: &str| text(ours.head, file),
        |file: &str| text(theirs.head, file),
    );
    let us = Side {
        changed: &ours.files,
        gone: &ours.gone,
        text: &our_text,
    };
    let them = Side {
        changed: &theirs.files,
        gone: &theirs.gone,
        text: &their_text,
    };
    let mut shared = ready::shared(&them, &us);
    // A crate one side added is in that side's manifests alone.
    for crates in [crates, &Crates::at(repo, theirs.head)] {
        shared.extend(crates.beside(&theirs.files, &ours.files));
    }
    shared.extend(quarantine_list::judged_anew(&theirs.files, &ours.files).cloned());
    shared.sort();
    shared.dedup();
    shared
}

/// Whether the change at `head` stands apart from each of `riders`,
/// the heads aboard the train, judged in the checkout `repo` against
/// `main`; why not where it doesn't, naming the first file it shares
/// and the rider. A rider the checkout lacks, as one that boarded
/// from another is, is fetched from the remote first, and where it
/// can't be had nothing is judged.
fn apart(repo: &Path, main: &str, head: &str, riders: &[String]) -> Result<(), String> {
    let here = |rider: &&String| {
        crate::git_at(repo, &["cat-file", "-e", &format!("{rider}^{{commit}}")]).is_ok()
    };
    let lacked: Vec<&str> = riders
        .iter()
        .filter(|rider| !here(rider))
        .map(String::as_str)
        .collect();
    if let Some(first) = lacked.first() {
        let mut fetch = vec!["fetch", "--quiet", "origin"];
        fetch.extend(&lacked);
        crate::git_at(repo, &fetch).map_err(|why| {
            format!(
                "the rider {} isn't in this checkout and couldn't be fetched to judge it \
                 apart ({})",
                short(first),
                super::manager::said_on(&why)
            )
        })?;
    }
    let ours = Change::of(repo, main, head)?;
    let crates = Crates::at(repo, head);
    for rider in riders {
        let theirs = Change::of(repo, main, rider)?;
        let shared = shared(repo, &crates, &ours, &theirs);
        if let Some(file) = shared.first() {
            let more = match shared.len() - 1 {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            return Err(format!(
                "it shares {}{more} with the rider {}",
                super::manager::said_on(file),
                short(rider)
            ));
        }
    }
    Ok(())
}

/// Whether what moved main between the train's own merges, `made`,
/// its last last, stands apart from each of `riders`, the heads of
/// its run, judged in the checkout `repo`, which holds main as it
/// stands: what moved it, for the train to say, or why its merges
/// don't stand. `base` is the main the candidate was cut on, and
/// `tested` the commit whose tree the train tested. A last merge that
/// differs from that tree in a file no such change wrote is GitHub's
/// own doing, which nothing here excuses, and what can't be read is
/// judged as nothing.
pub(super) fn moved_apart(
    repo: &Path,
    (base, tested): (&str, &str),
    made: &[&str],
    riders: &[&str],
) -> Result<String, String> {
    let last = made.last().ok_or("the train made no merge")?;
    let since = format!("{base}..{last}");
    let line = crate::git_at(repo, &["rev-list", "--first-parent", &since])?;
    let mut moved = Vec::new();
    for commit in line.lines().filter(|commit| !made.contains(commit)) {
        let before = format!("{commit}^");
        moved.push(Change {
            head: commit,
            files: crate::touched_in(repo, &before, commit)?,
            gone: ready::gone_in(repo, &before, commit)?,
        });
    }
    if moved.is_empty() {
        return Err("nothing but the train's own merges moved main".to_owned());
    }
    let wrote = |file: &String| moved.iter().any(|change| change.files.contains(file));
    if let Some(file) = crate::touched_in(repo, tested, last)?
        .iter()
        .find(|file| !wrote(file))
    {
        return Err(format!(
            "its last merge differs from the tree it tested in {}, which nothing else that \
             moved main changed",
            super::manager::said_on(file)
        ));
    }
    for ours in &moved {
        let crates = Crates::at(repo, ours.head);
        for rider in riders {
            let theirs = Change::of(repo, base, rider)?;
            if let Some(file) = shared(repo, &crates, ours, &theirs).first() {
                return Err(format!(
                    "{}, merged between the train's own merges, shares {} with the rider {}",
                    short(ours.head),
                    super::manager::said_on(file),
                    short(rider)
                ));
            }
        }
    }
    let moved: Vec<&str> = moved.iter().map(|change| short(change.head)).collect();
    Ok(format!(
        "{} moved main between the train's own merges and shares nothing with any rider",
        moved.join(", ")
    ))
}

#[cfg(test)]
mod tests;
