//! The trees this node cut, taken down once nothing here begins in
//! one again.
//!
//! A machine that cuts a tree for a start ([`crate::node::cut`]) may
//! declare the program that takes one down
//! ([`crate::declared::Trees::fell`]). No node ran it, so every tree
//! a machine cut stood for as long as the machine did, whether or
//! not a session would stand in it again.
//!
//! So as a line that keeps a tree is taken away, on a machine that
//! declares the program, the node lays its tree as due
//! ([`Shared::tree_due`]): the same line under its hold's id as
//! `ID.fell`, in the folder the lines are kept in, written as a line
//! is. Each look reads what is due ([`Shared::trees_felled`]) and
//! leaves each tree that may yet be begun in:
//!
//! - one whose hold lies here still, as a parked one does, which a
//!   wake starts again in its tree;
//! - one that a line names, or a line laid aside for a regrow
//!   ([`super::past`]), or a tree kept of a hold
//!   ([`crate::node::tree_again`]): its session stands in a newer
//!   hold, may be regrown within the day, or is being started;
//! - one whose session a carry took from here since its hold began,
//!   where that carry hasn't landed: one that fails brings its
//!   session back here, into that tree.
//!
//! Any other is due no longer and its tree is felled, once however
//! many holds were cut it: `FELL NAME` within the launcher of the
//! fence its session ran in, so as that session's account, with
//! nothing on its terminal, on a task of its own, so no look waits
//! for a tree to go. What is due is taken away before the program
//! runs, so a tree is asked for once. One the program leaves, ending
//! non-zero as it does of a tree a session holds or one holding work
//! its repository doesn't, or not ending within [`FELLED_WITHIN`],
//! stands and is asked for no more, and the log says why, once. But
//! one it ends [`LATER`] of, as where it can't judge the tree now,
//! is laid due again saying when it was asked, in the place a line
//! keeps when its session was begun again, and is asked for at the
//! first look [`AGAIN_AFTER`] on; the log says why at the first
//! such end alone.
//! KNOWN: a node stopped between the taking away and the program's
//! end leaves that tree standing with nothing due; and a tree cut
//! for a start whose session never stood in its hold has no line,
//! so nothing is laid due of it.
//!
//! What is due is believed as a line is, only where it and its
//! folder are this node's account's alone to write
//! ([`record_own`]), and its tree's name only in the shape a node
//! gives one, since it is handed to a program. A machine that
//! declares no program lays nothing due, and takes away what an
//! earlier declaration left, felling nothing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use super::{Again, Kept, Line, Shared, past, record_own, shown_since};
use crate::carry::kept;
use crate::declared::Kind;
use crate::hold;
use crate::store::Store;

/// The kind of file a tree due to be felled is kept as, after its
/// hold's id.
const KIND: &str = "fell";

/// How long the program that takes a tree down is given: ten
/// minutes, far longer than a tree takes to go.
const FELLED_WITHIN: Duration = Duration::from_secs(600);

/// The code that program ends with where it can't judge a tree now,
/// as a shell's tools name a failure that may pass.
const LATER: i32 = 75;

/// How long after such an end a tree is left before it is asked for
/// again: ten minutes, so a cause that lasts starts a program six
/// times an hour for each tree, and one that passed is found soon.
const AGAIN_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// The most bytes the log says of what that program said.
const SAID_MOST: usize = 512;

/// Why a tree due is left where what is due of it isn't believed.
const UNBELIEVED: &str = "what was laid due of it could be written by another account than \
                          this node's, or names a tree as no node here names one";

impl Kept {
    /// Whether what is due of the hold `id`, and the folder it lies
    /// in, are this node's account's alone to write, as
    /// [`Self::own`] asks of a line.
    fn due_own(&self, id: &str) -> bool {
        record_own(&self.0.join(format!("{id}.{KIND}")))
    }

    /// The name of each tree kept here of a hold
    /// ([`Self::say_tree`]) that reads as one; none where they
    /// can't be listed, so nothing is felled then.
    fn trees_named(&self) -> Option<HashSet<String>> {
        let Some(folder) = self.there().ok()? else {
            return Some(HashSet::new());
        };
        let entries = rustix::fs::Dir::read_from(&folder).ok()?;
        let named = entries.filter_map(Result::ok).filter_map(|entry| {
            let id = entry.file_name().to_str().ok()?.strip_suffix(".tree")?;
            Some(self.tree_of(id)?.name)
        });
        Some(named.collect())
    }
}

/// The name of the tree `line` keeps, where it keeps one.
fn name(line: &Line) -> Option<&str> {
    line.tree.as_ref().map(|tree| tree.name.as_str())
}

/// Says in the log that the tree `name`, cut for the hold `hold`,
/// is left, and `why`.
fn left(name: &str, hold: &str, why: &str) {
    said!("the tree {name} cut for the hold {hold} is left standing and asked for no more: {why}");
}

/// Lays `due` among `lines` again, its program having ended
/// [`LATER`] saying `why` of the tree `tree`, with when that was
/// and how many times it has been; the log says why at the first.
/// One that can't be laid again is left, which the log says.
fn again(lines: &Kept, mut due: Line, tree: &str, why: &str) {
    let waits = due.again.as_ref().map_or(0, |again| again.waits);
    due.again = Some(Again {
        boot: String::new(),
        at: jiff::Timestamp::now().to_string(),
        why: None,
        waits: waits.saturating_add(1),
        state: None,
    });
    match lines.keep_as(&due, KIND) {
        Ok(()) if waits == 0 => said!(
            "the tree {tree} cut for the hold {} is left standing for now, and asked for \
             again no sooner than ten minutes on: {why}",
            due.id
        ),
        Ok(()) => {}
        Err(error) => {
            let why = format!("{why}; and it couldn't be laid due again: {error}");
            left(tree, &due.id, &why);
        }
    }
}

/// Runs `words`, a launcher's and then the program and the name of
/// the tree it takes down, given no input and in a group of its
/// own.
///
/// # Errors
///
/// Why the tree is left: the program couldn't run, hadn't ended
/// within [`FELLED_WITHIN`], or ended non-zero, with the last
/// [`SAID_MOST`] bytes it said on its error output; and before it
/// whether it ended [`LATER`], so is to be asked again.
async fn ran(words: &[String]) -> Result<(), (bool, String)> {
    let last = |why: String| (false, why);
    let Some((program, rest)) = words.split_first() else {
        return Err(last("no launcher runs what takes it down".to_owned()));
    };
    let mut command = tokio::process::Command::new(program);
    command
        .args(rest)
        .stdin(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);
    let ended = tokio::time::timeout(FELLED_WITHIN, command.output())
        .await
        .map_err(|_| {
            let within = FELLED_WITHIN.as_secs();
            last(format!("what takes it down hadn't ended {within} s on"))
        })?
        .map_err(|error| last(format!("what takes it down couldn't run: {error}")))?;
    if ended.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ended.stderr);
    let said = said.trim_end();
    let mut from = said.len().saturating_sub(SAID_MOST);
    while !said.is_char_boundary(from) {
        from += 1;
    }
    let code = ended.status.code();
    let later = code == Some(LATER);
    let code = code.map_or_else(|| "by a signal".to_owned(), |code| code.to_string());
    let said = match &said[from..] {
        "" => "and said not why".to_owned(),
        said => format!("saying: {said}"),
    };
    Err((later, format!("what takes it down ended {code}, {said}")))
}

impl<S: Store> Shared<S> {
    /// The program this machine declares takes a tree down, where
    /// it declares one now.
    fn fell(&self) -> Option<PathBuf> {
        crate::declared::kept(&self.declared)?.trees?.fell
    }

    /// Lays the tree `line` keeps as due among `lines`, as `line`
    /// is taken away from them, where this machine declares what
    /// takes a tree down; one that can't be laid is said once, and
    /// nothing takes its tree down.
    pub(in crate::node) fn tree_due(&self, lines: &Kept, line: &Line) {
        if line.tree.is_none() || self.fell().is_none() {
            return;
        }
        let due = Line {
            again: None,
            ..line.clone()
        };
        if let Err(error) = lines.keep_as(&due, KIND) {
            let why = format!(
                "the tree of the hold {} can't be laid as due, so nothing takes it down: {error}",
                line.id
            );
            if self.unreadable.first(&why) {
                said!("{why}");
            }
        }
    }

    /// Fells each tree due among `lines` that nothing here may begin
    /// in again, as the look that read `kept` there finds them, by
    /// the rules this file opens with. Nothing is felled at a look
    /// that can't list what names a tree, or that runs in no
    /// runtime to start the program on.
    pub(super) fn trees_felled(&self, lines: &Kept, kept: &[Line]) {
        let Ok((due, unread)) = lines.laid_as(KIND) else {
            return;
        };
        let fell = (!due.is_empty()).then(|| self.fell()).flatten();
        let gone = (due.iter().map(|one| &one.id)).filter(|_| fell.is_none());
        for id in unread.iter().chain(gone) {
            let _ = lines.take_as(id, KIND);
        }
        let (Some(fell), Ok(runtime)) = (fell, tokio::runtime::Handle::try_current()) else {
            return;
        };
        let (Ok((asides, _)), Some(mut named)) = (lines.laid_as(past::KIND), lines.trees_named())
        else {
            return;
        };
        let now = jiff::Timestamp::now();
        let asked = |one: &Line| one.again.as_ref()?.at.parse::<jiff::Timestamp>().ok();
        let waits = |one: &&Line| {
            !matches!(hold::lies(&self.held, &one.id), Ok(false))
                || asked(one).is_some_and(|at| now.duration_since(at) < AGAIN_AFTER)
                || self.carry_unlanded(one)
        };
        let begun_in = (kept.iter().chain(&asides)).chain(due.iter().filter(waits));
        named.extend(begun_in.filter_map(name).map(str::to_owned));
        let mut felled = HashSet::new();
        for one in &due {
            let tree = name(one);
            let believed = lines.due_own(&one.id) && tree.is_some_and(crate::sprout::is_sprout_id);
            let begun_in = tree.is_some_and(|tree| named.contains(tree));
            if begun_in || lines.take_as(&one.id, KIND).is_err() {
                continue;
            }
            match tree {
                Some(tree) if !believed => left(tree, &one.id, UNBELIEVED),
                Some(tree) if felled.insert(tree) => self.fells(&runtime, &fell, (lines, one)),
                _ => {}
            }
        }
    }

    /// Whether a carry took the session of `due` from here since
    /// its hold began and hasn't landed: the newest such stands
    /// ordered, on its way or stuck, as the person reads it
    /// ([`kept::judged`]). One that arrived, was refused, came back
    /// or failed is none, nor is one older than the record shows:
    /// its session runs elsewhere, or here in a hold a line names,
    /// or nowhere. Where the carries can't be read it is held to be
    /// one, so nothing is felled on a guess.
    fn carry_unlanded(&self, due: &Line) -> bool {
        let Ok(carries) = kept::read(&self.carries, shown_since()) else {
            return true;
        };
        let began = due.since.parse::<jiff::Timestamp>().ok();
        let newest = (carries.iter())
            .filter(|carry| carry.said("session") == due.session)
            .filter(|carry| began.is_none_or(|began| carry.at >= began))
            .max_by_key(|carry| carry.at);
        newest.is_some_and(|carry| {
            let mut seen = self.handed(carry);
            seen.runs_on = self.runs_on().remove(&due.session);
            matches!(
                kept::judged(carry, &seen, jiff::Timestamp::now()),
                kept::State::Ordered | kept::State::Carrying | kept::State::Stuck(_)
            )
        })
    }

    /// Starts on `runtime` the program `fell` over the tree that
    /// the hold of `due`, taken from `lines`, was cut, within the
    /// launcher of the fence its session ran in, strict where its
    /// line says none; the log says the tree taken down, or left
    /// and why ([`ran`]), as it is where that launcher isn't taken,
    /// and one to be asked for again is laid due again ([`again`]).
    fn fells(&self, runtime: &tokio::runtime::Handle, fell: &Path, (lines, due): (&Kept, &Line)) {
        let Some(tree) = name(due).map(str::to_owned) else {
            return;
        };
        let kind = due.ran.unwrap_or(Kind::Strict);
        let within = match crate::declared::launcher(&self.declared, kind, &self.runs.declarers) {
            Ok(within) => within,
            Err(why) => return left(&tree, &due.id, &why),
        };
        let fell = [fell.display().to_string(), tree.clone()];
        let words: Vec<String> = within.into_iter().chain(fell).collect();
        let (lines, due) = (lines.clone(), due.clone());
        runtime.spawn(async move {
            match ran(&words).await {
                Ok(()) => said!("the tree {tree} cut for the hold {} is taken down", due.id),
                Err((false, why)) => left(&tree, &due.id, &why),
                Err((true, why)) => again(&lines, due, &tree, &why),
            }
        });
    }
}
