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
//! judges it. It is judged more strictly in two ways, a file both
//! changed being shared however their lines stand apart, and a head
//! that moves what every check evaluates (`EVALUATED_BY_ALL`) being
//! apart from no run, as any head is from a run whose rider moves
//! it; and against every rider aboard, those of the run and those
//! that boarded since. That second rule is `ready`'s alone. The
//! landing's recut lands its riders on a main such a head moved,
//! with no run again, so reverting a run's merges for one merged
//! between them would buy nothing: there it is judged by its files.
//! A head judged apart here that the landing then judges otherwise
//! costs the train a run again, as any merge beside it did before the
//! right of way, and breaks nothing: the landing's judging stands.
//! What git can't read, a crate's manifest or a file's words, is not
//! apart: the same judge is the landing's last word on a merge it
//! keeps (`moved_apart`), where nothing stands behind it.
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
//! takes a `Closed` that only the close makes. A mark stuck so that
//! names another run than the one the train marks, or none, keeps
//! no landing: `ready` heeds it beside no run. And where a rider's
//! head can't be had to judge, or where the run closed, ended or
//! took a rider aboard while the change was judged: the mark is read
//! again once the judging, which fetches, is done. And where a
//! rider's file can't be read, or the riders can't be listed, as
//! the train may then ride with a rider nothing here judged: a
//! boarding writes its rider's file whole, so a failed write leaves
//! none, and nothing takes away one that doesn't read, so each change
//! that boards for one is told which, and the train's log is told
//! as each run begins. Each change told to merge beside a run
//! is kept, with when, in `beside-log` in the train's folder.
//!
//! A change told it may merge that merges only once the landing began
//! isn't held by that, as one told so before the run began never
//! was, and may land between the train's own merges. The landing
//! judges it then as it was judged here (`moved_apart`): apart from
//! every rider of the run, and each file it wrote still as it left
//! it, the train's merges stand around it, and else they are reverted
//! as they were.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate_reach::Crates;

use super::right_of_way;
use crate::ready::{self, Side};
use crate::state::short;

/// Origin's main as `ready` fetched it before it asked.
const MAIN: &str = "refs/remotes/origin/main";

/// What says what every check is: the flake's lock, the flake and
/// the root's list of checks. A change that moves one changes what
/// each rider's run evaluated, so it stands apart from no run,
/// though it shares no file with any rider, and a rider that moves
/// one closes its run to every change: at `ready`'s door, and not
/// between the train's merges (`apart`).
const EVALUATED_BY_ALL: [&str; 3] = ["flake.lock", "flake.nix", "checks.nix"];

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
    let riders = match run_beside(root, now) {
        Some(Ok(riders)) => riders,
        // Said each time a change boards for it, as nothing takes
        // such a file away and the wait reads otherwise as a run's.
        Some(Err(unread)) => {
            let waits = otherwise();
            if waits.is_some() {
                tell(unread);
            }
            return waits;
        }
        None => return otherwise(),
    };
    let aboard = match riders.len() {
        1 => "1 rider".to_owned(),
        many => format!("{many} riders"),
    };
    let said = short(head);
    // The judging fetches the riders this checkout lacks and reads
    // each, and the train goes on meanwhile: a run that closed to
    // land, or took aboard a rider nothing here judged, isn't the run
    // the head was judged beside.
    let why = match apart(repo, main, head, &riders) {
        Ok(()) if runs_beside(root, now).as_ref() == Some(&riders) => {
            tell(format!(
                "the merge train runs with {aboard} aboard, and {said} shares no file with \
                 any of them, nor a crate beside theirs, so it merges beside the run rather \
                 than board it: the train cuts its candidate again on the main this moves, \
                 and its run still speaks for it"
            ));
            keeps(root, now, head, riders.len());
            return None;
        }
        Ok(()) => {
            "that run ended, began to land or took a rider aboard while it was judged".to_owned()
        }
        Err(why) => why,
    };
    // Said to a change the train then holds: one that merges alone
    // after all, as one that fell off the train at this head does,
    // waited on no run.
    let waits = otherwise();
    if waits.is_some() {
        tell(format!(
            "{said} doesn't merge beside the merge train's run, as {why}"
        ));
    }
    waits
}

/// Keep that the change at `head` was told at `now` it may merge
/// beside a run of `riders` riders, a line for each in the train's
/// folder under `root`: a main that moved under a run is then
/// somebody's to trace. A line that can't be kept is let go, as the
/// change was told, and merges, all the same.
fn keeps(root: &Path, now: u64, head: &str, riders: usize) {
    let line = format!("{now} {head} merges beside a run of {riders}\n");
    let _ = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(super::folder(root).join("beside-log"))
        .and_then(|mut kept| kept.write_all(line.as_bytes()));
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
    for line in begins(root, began) {
        say!("merge-net: {line}");
    }
}

/// As `run_begins`, giving what the train's log is told: that the
/// mark couldn't be written, and which file among its riders doesn't
/// read as one, as either closes the run to every change beside it
/// with no other word why.
fn begins(root: &Path, began: u64) -> Vec<String> {
    let unwritten = crate::whole::write(&open_file(root), &format!("{began}\n"))
        .err()
        .map(|why| {
            format!(
                "the train couldn't say that a change may merge beside its run ({why}), so \
                 every change boards it"
            )
        });
    let unread = unread_said(&super::riders_read(root).1);
    unwritten.into_iter().chain(unread).collect()
}

/// What is said of `unread`, what among the train's riders didn't
/// read: nothing where each reads. Of several files the lesser name
/// is said, as a folder lists them in any order and each ask is to
/// name the same one. A folder that couldn't be listed is said in
/// their place, with what the listing said and no word of taking
/// it away, which would take every rider with it.
fn unread_said(unread: &super::Unread) -> Option<String> {
    if let Some((folder, why)) = &unread.unlisted {
        return Some(format!(
            "the merge train's riders at {} couldn't be listed ({}), and a rider may be \
             among what wasn't read, so no change merges beside its run and every change \
             boards it, until that folder lists whole",
            folder.display(),
            super::manager::said_on(why)
        ));
    }
    let first = unread.files.iter().min()?.display().to_string();
    let more = match unread.files.len() - 1 {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    Some(format!(
        "{}{more} among the merge train's riders doesn't read as a rider, so no change \
         merges beside its run and every change boards it, until that file is taken away \
         or reads as one",
        super::manager::said_on(&first)
    ))
}

/// Say that no change merges beside the train under `root`, as its
/// landing says before it looks at main, and as the end of its run
/// says (`right_of_way::run_ends`). The mark is taken away, and one
/// that can't be is emptied, so it names no run.
///
/// # Errors
///
/// Where a mark that could be neither taken away nor emptied still
/// names the run the train marks, or may, with why it couldn't be
/// taken away.
pub(super) fn closes(root: &Path) -> io::Result<()> {
    let mark = open_file(root);
    let Err(why) = fs::remove_file(&mark) else {
        return Ok(());
    };
    if why.kind() == io::ErrorKind::NotFound || fs::write(&mark, "").is_ok() {
        return Ok(());
    }
    // `ready` heeds a mark only where it names the run the train
    // marks, so one that names another, or none, is closed as it
    // stands: a run long ended may have left it.
    let named = match fs::read_to_string(&mark) {
        Ok(said) => said.trim().parse::<u64>().ok(),
        // A folder in the mark's place, or words that are no text,
        // can never read as a run. A read that failed any other way
        // may yet be read by the `ready` that asks next.
        Err(unread) => match unread.kind() {
            io::ErrorKind::IsADirectory | io::ErrorKind::InvalidData => None,
            _ => return Err(why),
        },
    };
    match named {
        Some(named) if may_be_marked(root, named) => Err(why),
        _ => Ok(()),
    }
}

/// Whether the run a mark names, `named`, may be the one the train
/// under `root` marks: it is, or what marks the run couldn't be
/// read, which a later read may yet do. Where nothing marks a run,
/// as while a search's candidate lands, `ready` finds none to merge
/// a change beside.
fn may_be_marked(root: &Path, named: u64) -> bool {
    match right_of_way::marked(root) {
        Ok(marked) => marked.trim().parse() == Ok(named),
        Err(unread) => unread.kind() != io::ErrorKind::NotFound,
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
/// Where the run couldn't be closed, with what the train did then,
/// which mark it was and why: nothing is landed, as a change may
/// still be told to merge between the train's merges, and the fault
/// is the state folder's to have mended, not main's.
pub(super) fn landing<T>(root: &Path, land: impl FnOnce(&Closed) -> T) -> Result<T, String> {
    let landed = match closes(root) {
        Ok(()) => Ok(land(&Closed(()))),
        Err(why) => Err(format!(
            "landed nothing, as {}, which says a change may merge beside its run, could \
             be neither taken away nor emptied ({why}), and a change merged between the \
             train's own merges leaves main untested: its state folder {} needs mending",
            open_file(root).display(),
            root.display()
        )),
    };
    right_of_way::run_ends(root);
    landed
}

/// The heads of the riders aboard the train under `root`, where a
/// change may merge beside its run at `now`: it runs clear, its mark
/// says a change may merge beside that run, it holds no right of
/// way, and has riders aboard. None where it doesn't, and the change
/// does as it did before.
pub(super) fn runs_beside(root: &Path, now: u64) -> Option<Vec<String>> {
    run_beside(root, now)?.ok()
}

/// As `runs_beside`, or, of a run a change would merge beside but
/// for a file among its riders that doesn't read as one, what is
/// said of that file.
fn run_beside(root: &Path, now: u64) -> Option<Result<Vec<String>, String>> {
    let began = right_of_way::runs(root, now)?;
    // No mark is a train that never said a change may merge beside
    // this run, as one from a build before the mark was kept, and one
    // that can't be read says no more: either way every change boards.
    let said = fs::read_to_string(open_file(root)).ok()?;
    if said.trim().parse() != Ok(began) || right_of_way::holds(root, now).is_some() {
        return None;
    }
    // The train drops a rider's file it can't read, and one being
    // written reads so for a moment: a rider nothing here would
    // judge, though it may ride. So every file must have read as a
    // rider, by the one listing that gave the riders.
    let (riders, unread) = super::riders_read(root);
    // Asked before whether any rider read: with its one rider's file
    // damaged the train reads none, and a run with no rider is no
    // run to merge beside, so the worse state had the laxer answer.
    if let Some(unread) = unread_said(&unread) {
        return Some(Err(unread));
    }
    if riders.is_empty() {
        return None;
    }
    Some(Ok(riders.into_iter().map(|rider| rider.head).collect()))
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

/// A change and the crates at its head, read once for every change
/// it is judged against.
struct Judged<'a> {
    change: Change<'a>,
    crates: Crates,
}

impl<'a> Judged<'a> {
    /// What `head` changes from where it branched from `main`, in the
    /// checkout `repo`, and the crates there; why not, where git
    /// couldn't say either.
    fn of(repo: &Path, main: &str, head: &'a str) -> Result<Self, String> {
        Ok(Self {
            change: Change::of(repo, main, head)?,
            crates: Crates::read(repo, head)?,
        })
    }
}

/// What `file`, named from the checkout's top, holds at `at` in the
/// checkout `repo`: nothing where it is no file there, as one its
/// change took away, and why not where git couldn't say. `ready`
/// asks in whatever folder it was asked from, and `ls-tree` lists
/// from the folder it is asked in unless told the whole tree: from
/// one below the top every file was listed as none, and named
/// nothing (`ready/built.rs` met the same).
fn words(repo: &Path, at: &str, file: &str) -> Result<String, String> {
    let listed = crate::git_at(repo, &["ls-tree", "--full-tree", at, "--", file])?;
    if !listed
        .split('\t')
        .next()
        .is_some_and(|kind| kind.contains(" blob "))
    {
        return Ok(String::new());
    }
    crate::git_at(repo, &["show", &format!("{at}:{file}")])
}

/// The files `ours` shares with `theirs`, a rider's change, in the
/// checkout `repo`, as the landing would judge a main moved by ours
/// beside a candidate holding theirs (`earlier::judged_among`): none
/// where the two stand apart, and why they couldn't be judged where
/// git couldn't read a file's words.
fn shared(repo: &Path, ours: &Judged, theirs: &Judged) -> Result<Vec<String>, String> {
    let (ours, our_crates) = (&ours.change, &ours.crates);
    let (theirs, their_crates) = (&theirs.change, &theirs.crates);
    // What git couldn't read, which is no word that it names nothing.
    let unread = RefCell::new(None);
    let text = |at: &str, file: &str| {
        words(repo, at, file).unwrap_or_else(|why| {
            unread.borrow_mut().get_or_insert(why);
            String::new()
        })
    };
    // A file's words are read for the paths the other side took away,
    // so where it took none away they aren't read at all.
    let read = |gone: &[String], at: &str, file: &str| {
        if gone.is_empty() {
            String::new()
        } else {
            text(at, file)
        }
    };
    let (our_text, their_text) = (
        |file: &str| read(&theirs.gone, ours.head, file),
        |file: &str| read(&ours.gone, theirs.head, file),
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
    if let Some(why) = unread.into_inner() {
        return Err(why);
    }
    // A crate one side added is in that side's manifests alone.
    for crates in [our_crates, their_crates] {
        shared.extend(crates.beside(&theirs.files, &ours.files));
    }
    shared.extend(quarantine_list::judged_anew(&theirs.files, &ours.files).cloned());
    shared.sort();
    shared.dedup();
    Ok(shared)
}

/// Whether the change at `head` stands apart from each of `riders`,
/// the heads aboard the train, judged in the checkout `repo` against
/// `main`; why not where it doesn't, naming the first file it shares
/// and the rider. A rider the checkout lacks, as one that boarded
/// from another is, is fetched from the remote first, and where it
/// can't be had nothing is judged. A head that moves what every
/// check evaluates is apart from none, whoever rides, and is told
/// that: it shares the file with no rider. Nor is a head apart from
/// a rider that moves one: that rider's run evaluated every check by
/// the file as moved, and the head's were built by it as main holds
/// it, so no run built main as it stands once both merged.
fn apart(repo: &Path, main: &str, head: &str, riders: &[String]) -> Result<(), String> {
    // Asked before any rider is looked at: the answer holds whoever
    // rides, and one that waited on a rider that can't be had was
    // asked for again to no end.
    let ours = Judged::of(repo, main, head)?;
    let by_all = |file: &&String| EVALUATED_BY_ALL.contains(&file.as_str());
    if let Some(file) = ours.change.files.iter().find(by_all) {
        return Err(format!(
            "it moves {file}, which every rider's run evaluated"
        ));
    }
    // A rider's head is read as it lies in the state folder and goes
    // to git as a word, where one opening with a dash is a flag.
    let named = |rider: &&String| rider.len() == 40 && rider.bytes().all(|b| b.is_ascii_hexdigit());
    if let Some(strange) = riders.iter().find(|rider| !named(rider)) {
        return Err(format!(
            "the rider {} is no commit's name, so it can't be judged apart",
            super::manager::said_on(strange)
        ));
    }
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
        // One fetch asks for them all, so which it failed on is
        // git's to say and not the first's to be blamed for.
        let lacking = match lacked.len() {
            1 => format!("the rider {} isn't", short(first)),
            many => format!("{many} riders, {} the first, aren't", short(first)),
        };
        crate::git_at(repo, &fetch).map_err(|why| {
            format!(
                "{lacking} in this checkout and couldn't be fetched to judge apart ({})",
                super::manager::said_on(&why)
            )
        })?;
    }
    for rider in riders {
        let theirs = Judged::of(repo, main, rider)?;
        if let Some(file) = theirs.change.files.iter().find(by_all) {
            return Err(format!(
                "the rider {} moves {file}, by which every check is evaluated, this \
                 change's among them",
                short(rider)
            ));
        }
        let shared = shared(repo, &ours, &theirs)?;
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
/// differs from that tree in a file no such change wrote, or that
/// holds a file otherwise than the last such change to write it left
/// it, is somebody else's doing, which nothing here excuses: no rider
/// may have touched a file such a change wrote, so each stands as it
/// was left. What git can't read is not apart. Every rider is judged,
/// one GitHub refused and those behind it too, though main holds
/// none of them: the run spoke for the riders together, and the
/// stricter list is the one no later change can narrow by mistake.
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
    // Each read against its first parent: GitHub lands a change as a
    // merge, whose files all came through its second.
    for commit in line.lines().filter(|commit| !made.contains(commit)) {
        let before = format!("{commit}^");
        let change = Change {
            head: commit,
            files: crate::touched_in(repo, &before, commit)?,
            gone: ready::gone_in(repo, &before, commit)?,
        };
        let crates = Crates::read(repo, commit)?;
        moved.push(Judged { change, crates });
    }
    if moved.is_empty() {
        return Err("nothing but the train's own merges moved main".to_owned());
    }
    // The files that differ, by the last change between the merges to
    // write each: the line is listed newest first.
    let mut left: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let differs = crate::touched_in(repo, tested, last)?;
    for file in &differs {
        let Some(wrote) = moved.iter().find(|moved| moved.change.files.contains(file)) else {
            return Err(format!(
                "its last merge differs from the tree it tested in {}, which nothing else \
                 that moved main changed",
                super::manager::said_on(file)
            ));
        };
        left.entry(wrote.change.head).or_default().push(file);
    }
    for (wrote, files) in left {
        let mut otherwise = vec!["--literal-pathspecs", "diff", "--name-only", "--no-renames"];
        otherwise.extend([wrote, last, "--"]);
        otherwise.extend(files);
        if let Some(file) = crate::git_at(repo, &otherwise)?.lines().next() {
            return Err(format!(
                "its last merge holds {} otherwise than {}, the last change between its \
                 merges to write it, left it",
                super::manager::said_on(file),
                short(wrote)
            ));
        }
    }
    let riders = riders
        .iter()
        .map(|rider| Judged::of(repo, base, rider))
        .collect::<Result<Vec<_>, _>>()?;
    for ours in &moved {
        for theirs in &riders {
            if let Some(file) = shared(repo, ours, theirs)?.first() {
                return Err(format!(
                    "{}, merged between the train's own merges, shares {} with the rider {}",
                    short(ours.change.head),
                    super::manager::said_on(file),
                    short(theirs.change.head)
                ));
            }
        }
    }
    let moved: Vec<&str> = moved.iter().map(|moved| short(moved.change.head)).collect();
    Ok(format!(
        "{} moved main between the train's own merges and shares nothing with any rider",
        moved.join(", ")
    ))
}

#[cfg(test)]
mod tests;
