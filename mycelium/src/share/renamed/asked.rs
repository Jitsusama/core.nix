//! A rename as it is asked on a machine: what it is judged by, in
//! their order, and what it answers.
//!
//! A rename is asked where no machine made this one, since every
//! other machine takes the rename from the one that made it or
//! from a machine beside that one. It is refused, with nothing
//! moved, where the hypha is not this machine's to rename as it
//! stands: nothing is kept of it here, something is kept under the
//! id it would be given, it has ended here, or its record still
//! waits for another machine's copy. Then the node is asked which
//! machines and sessions there are, and the rename is refused
//! where a machine that shares the hypha reads no id under the
//! newer word, where no hello of one in reach, read on a link
//! here, says its end reads a rename, since such an end is said
//! neither id, where a session lives on the hypha, whose folders
//! the rename would take from under it, and where this account's
//! configuration names the hypha by its older id alone
//! ([`super::named`]). A sharer no link reaches is judged by
//! neither of the first two, nor is one reached only through
//! another machine that made it.
//!
//! A rename asked again of a hypha whose moves were cut short
//! finishes them, judged by nothing more: until they are made
//! neither id is shared. One asked of a hypha renamed already
//! answers that it is.

use std::collections::BTreeSet;
use std::io;

use super::marks::Mark;
use super::refused::{Why, refused};
use super::{named, twin};
use crate::facts::{Machine, Readiness};
use crate::record::{Session, State};
use crate::share::exchange::Places;

/// A rename asked on this machine.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// Where this machine keeps its hyphae.
    pub places: &'a Places,
    /// This machine's name.
    pub machine: &'a str,
    /// The id the hypha has.
    pub was: &'a str,
    /// The hyphae this account's configuration names by their ids,
    /// as its built configuration lists them; none where it lists
    /// none.
    pub named: Option<&'a str>,
}

/// What the node says that a rename is judged by.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Node {
    /// The machines a link reaches whose nodes read no id under the
    /// newer word.
    pub older: BTreeSet<String>,
    /// The machines a link reaches, whatever their nodes read.
    pub reached: BTreeSet<String>,
    /// Each session that lives on the hypha, as the mesh names it,
    /// with the machine it lives on.
    pub lives: Vec<(String, String)>,
}

impl Node {
    /// What `machines` and `sessions`, as a node answered them, say
    /// that a rename of the hypha `was` is judged by.
    #[must_use]
    pub fn heard(machines: &[Machine], sessions: &[Session], was: &str) -> Self {
        let reached = || (machines.iter()).filter(|machine| machine.state == Readiness::Ready);
        let older = reached().filter(|machine| machine.takes_hyph.is_unread());
        let lives = sessions.iter().filter(|session| {
            let runs = matches!(session.state, State::Busy | State::Idle);
            runs && session.quest.as_deref() == Some(was)
        });
        Self {
            older: older.map(|machine| machine.name.clone()).collect(),
            reached: reached().map(|machine| machine.name.clone()).collect(),
            lives: lives
                .map(|session| (session.address.clone(), session.machine.clone()))
                .collect(),
        }
    }
}

/// A hypha renamed on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed {
    /// The id it is given.
    pub quest: String,
    /// The id it had.
    pub was: String,
    /// How many times its record's files said the id it had.
    pub mentions: usize,
    /// How many of its files said it.
    pub files: usize,
    /// What is said of it to whoever asked.
    pub said: String,
}

/// What a rename that was made says to whoever asked: `counted`
/// where its record's files were rewritten by it, with how many
/// times they said the id and in how many files, and none where the
/// hypha was renamed here before.
fn said(machine: &str, was: &str, quest: &str, counted: Option<(usize, usize)>) -> String {
    let made = match counted {
        Some((mentions, files)) => {
            format!("{was} is {quest} on {machine}: {mentions} mentions rewritten in {files} files")
        }
        None => format!("{was} is {quest} on {machine} already"),
    };
    format!(
        "{made}. Each machine that shares it takes the rename at its link's next look, and \
         a call that names {was} finds it."
    )
}

/// The line that says `what` of the hypha `was` couldn't be read on
/// `machine`, so nothing was renamed.
fn unread(machine: &str, was: &str, what: &str, error: &io::Error) -> String {
    format!(
        "{machine} can't read {what}, so {was} is not renamed: {error}. Say `mycelium rename \
         {was}` again once it reads."
    )
}

/// Renames the hypha `asked` names on this machine, asking `node`
/// which machines and sessions there are only once everything this
/// machine can judge by itself lets the rename go on, as this file's
/// note says.
///
/// # Errors
///
/// With the line that refuses the rename, where it is refused, and
/// with what failed, where something this machine keeps couldn't be
/// read or the moves were cut short: asking again then finishes
/// them.
pub fn rename(
    asked: &Asked<'_>,
    node: impl FnOnce() -> Result<Node, String>,
) -> Result<Renamed, String> {
    let Asked {
        places,
        machine,
        was,
        named,
    } = *asked;
    let refuse = |why: Why<'_>| refused(machine, was, why);
    let Some(quest) = twin(was) else {
        return Err(refuse(Why::Unshaped));
    };
    match places.maker() {
        Ok(None) => {}
        Ok(Some(by)) => return Err(refuse(Why::Made { by: &by })),
        Err(error) => return Err(unread(machine, was, "which machine made it", &error)),
    }
    let mark = places.renaming(&quest);
    let mark = mark.map_err(|error| unread(machine, was, "the marks of its renames", &error))?;
    if mark == Mark::None {
        if !places.stands(was) {
            return Err(refuse(Why::Unkept));
        }
        if places.stands(&quest) {
            return Err(refuse(Why::Both));
        }
        if places.ended(was) {
            return Err(refuse(Why::Ended));
        }
        let sharers = sharers(asked)?;
        let node = node().map_err(|_| refuse(Why::Unanswered))?;
        let holds = |older: &&String| sharers.contains(*older) || places.given(older, was);
        if let Some(sharer) = node.older.iter().find(holds) {
            return Err(refuse(Why::Older { sharer }));
        }
        let unmarked = |sharer: &&String| holds(sharer) && !places.reads_renames(sharer);
        if let Some(sharer) = node.reached.iter().find(unmarked) {
            return Err(refuse(Why::Unread { sharer }));
        }
        if let Some((session, on)) = node.lives.first() {
            let more = node.lives.len() - 1;
            return Err(refuse(Why::Lived { session, on, more }));
        }
        let place = named.and_then(|list| named::names_older_alone(list, was, &quest));
        if let Some(place) = place {
            return Err(refuse(Why::Named { place: &place }));
        }
    }
    let moved = places.renames(was, &quest, true).map_err(|error| {
        format!(
            "{machine} began the rename of {was} and was cut short, so neither id is shared \
             until `mycelium rename {was}` is said again and finishes it: {error}"
        )
    })?;
    let counted = moved.map(|rewritten| (rewritten.mentions, rewritten.files));
    let (mentions, files) = counted.unwrap_or_default();
    Ok(Renamed {
        said: said(machine, was, &quest, counted),
        quest,
        was: was.to_owned(),
        mentions,
        files,
    })
}

/// The machines this machine's ledger of the hypha `asked` names
/// says share it, having refused a rename where its record still
/// waits for another machine's copy. One with no ledger here is
/// shared with none by it.
fn sharers(asked: &Asked<'_>) -> Result<BTreeSet<String>, String> {
    let Asked {
        places,
        machine,
        was,
        ..
    } = *asked;
    let ledgers = places.ledgers();
    if !ledgers.shares(was) {
        return Ok(BTreeSet::new());
    }
    let ledger = ledgers.read(was);
    let ledger = ledger.map_err(|error| unread(machine, was, "its ledger", &error))?;
    if ledger.aside {
        let on = ledger.waits_for.as_deref();
        return Err(refused(machine, was, Why::Waits { on }));
    }
    Ok(ledger
        .theirs
        .keys()
        .chain(ledger.read.keys())
        .cloned()
        .collect())
}
