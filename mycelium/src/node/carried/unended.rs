//! A carry a run of the node told and kept no end of, the node having
//! stopped while it carried the carry on: what the node started again
//! keeps of it, so that its session runs on a machine again.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use super::super::{Shared, Vouched};
use crate::carry::{Step, ease, kept, ordered, settle, through};
use crate::forage;
use crate::store::Store;
use crate::wire::By;

/// The step a carry is kept as failed at where a stopped run claimed
/// its session's hold to pack it and never did: the session was
/// told nothing, and nothing of it left.
pub(super) const UNPACKED: &str = "tell";

impl<S: Store> Shared<S> {
    /// Keeps as failed each carry from here that a run of this node
    /// before this one told and kept no end of, once its session has
    /// left for it and is seen to run nowhere, at the step the
    /// handover says that run had reached ([`reached`]). A carry is
    /// carried on from the memory of the run that told it
    /// ([`Self::carry_on`]), which a stop of the node ends with no
    /// line kept, and every other look reads only a carry with a
    /// failure kept ([`Self::failed_untold_at`],
    /// [`Self::ask_unbegun`]): but for this such a carry is read by
    /// nothing again, and its session, which leaves once its turn is
    /// over, before the stop or after, runs on no machine. What it
    /// gives: the failure this keeps is one a
    /// stopped run left untold, so the same look does of it what a
    /// node does as a carry fails and tells of it
    /// ([`Self::failed_untold_at`]), and one kept at its start step
    /// is asked after where it went ([`Self::ask_unbegun`]).
    ///
    /// Only the newest carry of a session from here is looked at, and
    /// only one whose line says the run that told it
    /// ([`Self::keep_as_this_runs`]) and that it was another than
    /// this: this run's own task carries its carries on, and a line
    /// that says no run says nothing of which did. Only one this
    /// node carries on itself ([`Self::carries_on`]), too: a command
    /// carries its own on. One whose line names no hypha or no
    /// session that a file could be named for is left, since both
    /// name files here. One
    /// whose session wrote no done file since the carry was ordered
    /// left for no carry, and is looked at again at each look until
    /// it has. Where the record can't be read nothing is kept, and
    /// the look after reads it again.
    pub(in crate::node) fn end_unended(&self, now: jiff::Timestamp) {
        let Some(scratch) = self.scratch.as_ref() else {
            return;
        };
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let Ok(carries) = kept::read(&self.carries, since) else {
            return;
        };
        let (mut newest, mut sightings) = (HashSet::new(), None);
        let from_here = |carry: &&kept::Kept| carry.said("from") == self.machine;
        for carry in carries.iter().filter(from_here) {
            let session = carry.said("session");
            let left = self.told_by_a_run_before(carry) && self.carries_on(carry);
            if !newest.insert(session) || !left || !named(carry) {
                continue;
            }
            let handover = through::handover(scratch, carry.said("quest"), &self.machine);
            let Some(step) = reached(&handover, session) else {
                continue;
            };
            // Read once a look, and only where a carry stands so.
            let sightings = sightings.get_or_insert_with(|| self.sightings());
            let seen = sightings.seen(carry, self.handed(carry));
            let carrying = matches!(kept::standing(carry, &seen), kept::State::Carrying);
            if seen.left && seen.runs_on.is_none() && carrying {
                self.keep_unended(carry, step, now);
            }
        }
    }

    /// Whether the line of `carry` says a run of this node other than
    /// this one told it, and nothing kept says how it ended: no
    /// failure beside its line and no settling on it.
    fn told_by_a_run_before(&self, carry: &kept::Kept) -> bool {
        let run = carry.line.get("run").and_then(serde_json::Value::as_i64);
        run.is_some_and(|run| run != self.run.began)
            && kept::failed_at(carry).is_none()
            && carry.line.get("settle").is_none()
    }

    /// Whether this node carries `carry` on itself, by its line: one
    /// it made, to ease its machine or for a program that asked it,
    /// or one its session asked of itself ([`asks_itself`]). Any
    /// other is a command's, the person's or a cell's, which outlives
    /// the node and carries its carry on still: a session brought
    /// back here would run beside the one that command starts. The
    /// person's carry of a session beside, which a node carries on,
    /// reads on its line as a command's, and is left with them.
    fn carries_on(&self, carry: &kept::Kept) -> bool {
        carry.said("by") == ease::by(&self.machine) || asks_itself(carry)
    }

    /// Keeps beside the line of `carry`, which a stopped run of this
    /// node told and kept no end of, that it failed at `step`, with
    /// why and with who asked it where its line says
    /// ([`asked_itself`]), and holds in this run's memory that
    /// it kept it so, for the words it tells of it in
    /// ([`Self::tell_stopped_kept`]). It is not marked as this run's
    /// own to tell of, so the look that kept it takes it as one left
    /// untold. The log says each; where the line can't be kept the
    /// carry stands as it did, and the look after keeps it.
    pub(super) fn keep_unended(&self, carry: &kept::Kept, step: &str, now: jiff::Timestamp) {
        let (here, to) = (&self.machine, carry.said("to").escape_debug());
        let why = if step == UNPACKED {
            format!(
                "{here}'s node was stopped before it packed this carry's session, which it \
                 told nothing, so nothing left for {to}"
            )
        } else if step == Step::Push.name() {
            format!(
                "{here}'s node was stopped before it shared this carry's work with {to}, so \
                 no start was asked there"
            )
        } else {
            format!(
                "{here}'s node was stopped after it began to share this carry's work with \
                 {to}, and kept nothing of whether it asked a start there"
            )
        };
        let shown = carry.said("address").escape_debug();
        let failure = kept::failure(&carry.id, (step, &why), asked_itself(carry), now);
        match ordered::keep(&self.carries, &failure) {
            Ok(()) => {
                self.failed_held().end(&carry.id);
                self.said.sessions_said();
                said!(
                    "a look keeps as failed at its {step} step the carry of {shown} to {to}, \
                     which a run of this node that stopped told at {} and kept no end of",
                    carry.at
                );
            }
            Err(error) => said!(
                "that the carry of {shown} to {to}, which a run of this node that stopped \
                 kept no end of, failed couldn't be kept, so it reads as on its way: {error}"
            ),
        }
    }
}

/// Who asked `carry`, as a failure's line keeps them
/// ([`Vouched::kept`]), where the carry's own line says its session
/// asked it of itself: an agent in the fence that line keeps, the
/// strict one where it keeps none that reads, its starts counted
/// toward the session, as the node's own carry is read off its line
/// ([`Shared::stopped_here`]). The run that told it judged who asked
/// while they ran and kept that nowhere, so this is no looser than
/// they were judged: the fence a line keeps is the one its session
/// ran in or a stricter. None of the node's own carry, whose line
/// says as whom already.
fn asked_itself(carry: &kept::Kept) -> Option<serde_json::Value> {
    if !asks_itself(carry) {
        return None;
    }
    let fence = carry.line.get("fence");
    let fence = fence.and_then(|said| serde_json::from_value(said.clone()).ok());
    let vouched = Vouched {
        by: By::Agent(fence.unwrap_or(crate::declared::Kind::Strict)),
        charged: Some(carry.said("session").to_owned()),
        unfenced: None,
        sprouted_from: None,
    };
    vouched.kept()
}

/// Whether the line of `carry` says its session asked the carry of
/// itself: the node's own word of it, the session it says asked and
/// the address it is said to be by.
fn asks_itself(carry: &kept::Kept) -> bool {
    let itself = carry
        .line
        .get("itself")
        .and_then(serde_json::Value::as_bool);
    itself == Some(true)
        && carry.said("asker") == carry.said("session")
        && carry.said("by").eq_ignore_ascii_case(carry.said("address"))
}

/// Whether the line of `carry` names a hypha and a session that a
/// file here can be named for.
fn named(carry: &kept::Kept) -> bool {
    let session = carry.said("session");
    forage::is_quest_id(carry.said("quest"))
        && Path::new(session).file_name() == Some(OsStr::new(session))
}

/// The step a carry of `session` through `handover` had reached when
/// the node carrying it on stopped, by the marks beside the done file
/// its session left: its push step where no mark says the carry goes
/// to a machine ([`through::GOING`]), which a carry lays before it
/// shares anything, so no start was asked; its start step where that
/// mark stands, since a start is asked once the share is done and
/// nothing kept says whether one was. None where no done file
/// stands, or where a start is marked beside it
/// ([`through::STARTED`]): the machine the carry went to answered
/// that start, so the session began there. A mark is of this done
/// file where it changed no earlier than the done file did, since a
/// session carried again writes its done file afresh; a link, a pipe
/// or a folder at a name is no file of either kind.
fn reached(handover: &Path, session: &str) -> Option<&'static str> {
    let changed = |ends: &str| -> Option<SystemTime> {
        let file = fs::symlink_metadata(handover.join(format!("{session}{ends}"))).ok()?;
        file.is_file().then(|| file.modified().ok()).flatten()
    };
    let done = changed(through::DONE)?;
    let since = |ends: &str| changed(ends).is_some_and(|at| at >= done);
    if since(through::STARTED) {
        return None;
    }
    let step = if since(through::GOING) {
        Step::Start
    } else {
        Step::Push
    };
    Some(step.name())
}
