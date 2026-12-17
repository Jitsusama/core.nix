//! Which machines another stopped an armed node keeps to start at
//! need, where none of its records holds them any more.
//!
//! A machine its provider stops is among the node's records for a
//! look or two and then not at all: the way in to it goes with its
//! provider's word that it runs, and its record with the way. The
//! node starts what its own file says it stopped and what a record
//! proves stopped ([`super::starts::to_start`]), so of the machines
//! a hand stopped it could start none. So at each armed look it
//! holds what each machine root armed it for last said of itself
//! ([`Leaving`]), and one that is among its records no more is
//! kept, a name a line, in a file of the folder its looks are kept
//! in ([`LEFT`]), where that last record said this node made it
//! and didn't say never to all work. It is kept so no longer once
//! it is among the records again, started by this node or another,
//! or root's file names it no more ([`Left`]).
//!
//! Such a machine may be asked started once this node, as it runs
//! now, first found it gone [`ASKED_AGAIN_AFTER`] ago or more, and
//! is asked after those the node stopped itself and those a record
//! proves stopped, the last gone first ([`before`]). None is asked
//! that the node's taints file names never by the cordon's key, and
//! none while that file was never read.
//!
//! What this costs, known: nothing says such a machine is stopped
//! but that it is gone from the records, so one that runs and is
//! named by no way for twenty minutes is asked started too; a
//! machine that left while this
//! node didn't run, or before it held a record of it, is kept by
//! nothing and stays a hand's to start; one a hand set aside on its
//! own disk inside the minute before it was stopped is kept, since
//! the last record didn't say so yet, and comes up refusing work
//! where that mark outlasts its start; and a node begun again
//! waits twenty minutes anew for each.

use std::collections::BTreeMap;
use std::path::Path;

use tokio::time::Instant;

use super::super::Shared;
use super::super::demand::{Tainted, UNREAD};
use super::acts::ASKED_AGAIN_AFTER;
use super::armed::May;
use super::starts::{self, never, set_aside};
use crate::declared::Effect;
use crate::facts;
use crate::placement::CORDONED;
use crate::store::Store;

/// The file, in the folder a node's looks are kept in, of the
/// machines root armed it for that left its records and that it
/// may start, a name a line, the first gone first.
pub(super) const LEFT: &str = "left";

/// What a machine's last record said that bears on starting it.
#[derive(Debug, Clone, Copy)]
struct Last {
    /// That this node made it.
    made_here: bool,
    /// Never to all work, by the cordon's key.
    aside: bool,
}

/// What a look found of one machine root armed the node for.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Left {
    /// It is among the records no more and is kept to start.
    Kept(String),
    /// It is among them no more, and its last record didn't say
    /// this node made it.
    NotMade(String),
    /// It is among them no more, and its last record said never to
    /// all work.
    Aside(String),
    /// It was kept and is among the records again.
    Back(String),
    /// It was kept and root's file names it no more.
    Unarmed(String),
}

impl Left {
    /// What the node's log is told of it.
    pub(super) fn said(&self) -> String {
        match self {
            Self::Kept(machine) => format!(
                "keeps {machine} as one to start at need: root armed this node for it, none \
                 of its records holds it any more, as none holds a machine its provider \
                 stopped, and its last record said this node made it"
            ),
            Self::NotMade(machine) => format!(
                "keeps {machine}, which none of its records holds any more, as none to \
                 start: its last record didn't say this node made it"
            ),
            Self::Aside(machine) => format!(
                "keeps {machine}, which none of its records holds any more, as none to \
                 start: its last record said never to all work, so it would come up \
                 taking none"
            ),
            Self::Back(machine) => format!(
                "keeps {machine} as one to start no longer: it is among this node's \
                 records again"
            ),
            Self::Unarmed(machine) => {
                format!("keeps {machine} as one to start no longer: root's file names it no more")
            }
        }
    }
}

/// What an armed node holds, between its looks, of the machines
/// root armed it for that may leave its records: in memory but for
/// the names it keeps, which its file holds too.
#[derive(Debug, Default)]
pub(super) struct Leaving {
    /// What the last record of each that is among them said.
    last: BTreeMap<String, Last>,
    /// The machines kept to start, as the file holds them, none
    /// until it was read.
    kept: Option<Vec<String>>,
    /// When this node first found each of those gone.
    since: BTreeMap<String, Instant>,
    /// Why the file wasn't read, as the log was last told.
    unread: Option<String>,
}

impl Leaving {
    /// What it holds once its file said `names`, read as a node
    /// begins.
    pub(super) fn holding(names: Vec<String>) -> Self {
        Self {
            kept: Some(names),
            ..Self::default()
        }
    }

    /// The machines kept to start, the first gone first.
    pub(super) fn kept(&self) -> &[String] {
        self.kept.as_deref().unwrap_or_default()
    }

    /// Sorts the machines the node `may` act on, but its `own`, by
    /// the records it holds at `now`, `others`: one among them has
    /// what it says held and is kept to start no longer; one gone
    /// from them is kept where its last record said this node made
    /// it and not never to all work, from `now`; and one root's
    /// file names no more is let go. Answers what changed.
    pub(super) fn sorts(
        &mut self,
        own: &str,
        may: &May,
        others: &[facts::Machine],
        now: Instant,
    ) -> Vec<Left> {
        let kept = self.kept.get_or_insert_with(Vec::new);
        let mut found = Vec::new();
        for name in may.keys().filter(|one| one.as_str() != own) {
            let held = kept.contains(name);
            let Some(one) = others.iter().find(|one| one.name == *name) else {
                match self.last.remove(name) {
                    _ if held => {
                        self.since.entry(name.clone()).or_insert(now);
                    }
                    Some(Last {
                        made_here: false, ..
                    }) => found.push(Left::NotMade(name.clone())),
                    Some(Last { aside: true, .. }) => found.push(Left::Aside(name.clone())),
                    Some(_) => {
                        kept.push(name.clone());
                        self.since.insert(name.clone(), now);
                        found.push(Left::Kept(name.clone()));
                    }
                    None => {}
                }
                continue;
            };
            let last = Last {
                made_here: one.made_by.as_deref() == Some(own),
                aside: set_aside(one),
            };
            self.last.insert(name.clone(), last);
            self.since.remove(name);
            if held {
                kept.retain(|other| other != name);
                found.push(Left::Back(name.clone()));
            }
        }
        let unarmed = |one: &String| !may.contains_key(one) || one == own;
        let (let_go, stay) = std::mem::take(kept).into_iter().partition(unarmed);
        *kept = stay;
        let let_go: Vec<String> = let_go;
        for name in let_go {
            self.since.remove(&name);
            found.push(Left::Unarmed(name));
        }
        self.last.retain(|name, _| may.contains_key(name));
        found
    }

    /// The machines kept that may be asked started at `now`, the
    /// first gone first: each this node first found gone
    /// [`ASKED_AGAIN_AFTER`] ago or more.
    pub(super) fn due(&self, now: Instant) -> Vec<String> {
        let long = |since: &Instant| now.saturating_duration_since(*since) >= ASKED_AGAIN_AFTER;
        let waited = |name: &&String| self.since.get(*name).is_some_and(long);
        self.kept().iter().filter(waited).cloned().collect()
    }

    /// Lets go of all it holds, as a look that isn't armed does: a
    /// record held from before would say nothing of a machine now.
    pub(super) fn none(&mut self) {
        *self = Self::default();
    }
}

/// The machines a start may ask, the one to ask first last: those
/// `gone` that are due ([`Leaving::due`]) ahead of the `rest`
/// ([`starts::to_start`]), so each of the rest is asked first. None
/// of those gone is among them that the taints file names never by
/// the cordon's key, as `tainted` holds it, that is one of the rest
/// already, or while a record among `others` says that file was
/// never read.
pub(super) fn before(
    gone: Vec<String>,
    (others, tainted): (&[facts::Machine], &Tainted),
    rest: Vec<String>,
) -> Vec<String> {
    if others.iter().any(|one| never(one, UNREAD)) {
        return rest;
    }
    let aside = |name: &String| {
        (tainted.get(name).into_iter().flatten())
            .any(|one| one.key == CORDONED && one.effect == Effect::Never)
    };
    let ahead: Vec<String> = (gone.into_iter())
        .filter(|one| !aside(one) && !rest.contains(one))
        .collect();
    ahead.into_iter().chain(rest).collect()
}

impl<S: Store> Shared<S> {
    /// What one look of an armed node keeps of the machines it
    /// `may` act on that left its records ([`Leaving::sorts`]): its
    /// file in `folder` is read once, as the node's first armed
    /// look is made, and laid anew as the names it holds change,
    /// the node's log told of each change. A file that can't be
    /// read keeps nothing, which the log is told once.
    pub(super) async fn keeps_left(&self, may: &May, leaving: &mut Leaving, folder: &Path) {
        if leaving.kept.is_none() {
            let within = folder.to_owned();
            let read = tokio::task::spawn_blocking(move || starts::named_in(&within, LEFT))
                .await
                .map_err(|error| error.to_string())
                .and_then(|read| read.map_err(|error| error.to_string()));
            match read {
                Ok(names) => *leaving = Leaving::holding(names),
                Err(why) => {
                    if leaving.unread.as_ref() != Some(&why) {
                        said!(
                            "keeps no machine another stopped as one to start: the file of \
                             them can't be read: {why}"
                        );
                    }
                    leaving.unread = Some(why);
                    return;
                }
            }
        }
        let held = leaving.kept().to_vec();
        for found in leaving.sorts(&self.machine, may, &self.others(), Instant::now()) {
            said!("{}", found.said());
        }
        if leaving.kept() == held {
            return;
        }
        let (within, names) = (folder.to_owned(), leaving.kept().to_vec());
        let laid = tokio::task::spawn_blocking(move || starts::lay_in(&within, LEFT, &names))
            .await
            .map_err(|error| error.to_string())
            .and_then(|laid| laid.map_err(|error| error.to_string()));
        if let Err(error) = laid {
            said!(
                "can't keep in its file which machines another stopped it may start, so a \
                 node begun again holds them as they stood before: {error}"
            );
        }
    }
}
