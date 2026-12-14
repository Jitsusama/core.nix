//! A failed carry a stopped run of the node left: what the node
//! started again does of it here and whom it tells.

use std::path::Path;
use std::sync::Arc;

use super::super::{
    ASKER_UNKEPT, ASKER_UNREAD, FailedHere, RECORD_OPEN, Shared, Vouched, record_own,
};
use crate::carry::{ease, kept};
use crate::forage;
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// As whom a node started again brings back the session of the
    /// failed carry `one`, which a stopped run left untold, or what
    /// stands here of it where it brings none back. A carry fails in
    /// the task that carried it on, which starts its session again as
    /// who asked the carry, judged while that ran
    /// ([`Vouched`]); a stop ends the task and that judgement with
    /// it. Of a carry this node made to ease its machine the line
    /// itself says who asked: the node, as an agent in the fence the
    /// line keeps, its starts counted toward the session
    /// ([`Self::carry_eased_on`]). That fence is read off this node's
    /// own record of carries, kept in its own state folder, and is
    /// trusted as the record is: whoever can write there already
    /// says what this node carries. As it takes one the node says
    /// in its log the session, that fence and when the line says
    /// the carry was carried on, so a fence another hand wrote
    /// leaves a trace. Of any other carry the node
    /// keeps who asked beside the failure, as it judged them while
    /// the carry ran ([`Vouched::kept`]), trusted as that record is
    /// too; until 9 December 2026 it kept none (a lead's order of
    /// that day). Where a line keeps none, as one kept before then,
    /// or one that doesn't read whole as a judgement, a start judged
    /// anew would be this node's own, as no asker's: none is brought
    /// back, and whoever is told hears which of the two. One that
    /// would start looser than the strict fence
    /// ([`Vouched::starts_loose`]) is believed only off a record no
    /// other account could write ([`record_own`]), and each the node
    /// believes it says in its log as it takes it, before anything
    /// is asked, with the session and as whom, so a line another
    /// hand wrote leaves a trace whatever comes of the start. No
    /// judgement kept
    /// stands over the line of the node's own carry.
    /// Nor is one of a carry that failed at a step by which a start
    /// may have been asked where it went, as when it fails, nor one
    /// whose line names a quest or a session that is no name of one,
    /// since both name files here. Why none is brought back for want
    /// of a judgement it can stand on opens by naming this node's
    /// machine as the one whose node was stopped, since whoever is
    /// told may stand on another.
    pub(in crate::node) fn stopped_here(&self, one: &kept::Untold) -> Result<Vouched, FailedHere> {
        let carry = &one.carry;
        let step = kept::failed_at(carry).unwrap_or("unsaid");
        if !crate::carry::asked_no_start(step) {
            return Err(FailedHere {
                asked: true,
                ..FailedHere::default()
            });
        }
        let session = carry.said("session");
        let named = forage::is_quest_id(carry.said("quest"))
            && Path::new(session).file_name() == Some(std::ffi::OsStr::new(session));
        let here = &self.machine;
        let why = if !named {
            format!(
                "the line {here}'s node keeps of its carry names no quest or no session it can \
                 look for"
            )
        } else if carry.said("by") == ease::by(&self.machine) {
            let fence = carry.line.get("fence");
            let fence = fence.and_then(|said| serde_json::from_value(said.clone()).ok());
            let vouched = Vouched {
                by: By::Agent(fence.unwrap_or(crate::declared::Kind::Strict)),
                charged: Some(session.to_owned()),
                unfenced: None,
                sprouted_from: None,
            };
            said!(
                "a look takes {session:?} to bring back as {}, as this node carried it on at {}",
                vouched.said(),
                carry.at
            );
            return Ok(vouched);
        } else {
            let unkept = match one.asked.as_ref().map(Vouched::of_kept) {
                None => ASKER_UNKEPT,
                Some(None) => ASKER_UNREAD,
                Some(Some(vouched)) if vouched.starts_loose() && !record_own(&self.carries) => {
                    RECORD_OPEN
                }
                Some(Some(vouched)) => {
                    said!(
                        "a look takes {session:?} to bring back as {}, as its record of carries \
                         keeps who asked its carry of {}: a stop ended the task that judged them",
                        vouched.said(),
                        carry.at
                    );
                    return Ok(vouched);
                }
            };
            format!("{here}'s node was stopped before it brought it back, and {unkept}")
        };
        Err(FailedHere {
            not: vec![(carry.said("address").to_owned(), why)],
            ..FailedHere::default()
        })
    }

    /// Does here of each failed carry of `back`, which a stopped run
    /// of this node left untold, what a node does as a carry fails
    /// ([`Self::back_failed`]), asked as the one beside it vouches
    /// ([`Self::stopped_here`]), then tells what that came to and
    /// keeps that it told ([`Self::tell_stopped_kept`]): one after
    /// another, on a blocking task of its own, as a carry's end is.
    /// Each is looked for from when its line says it was ordered, a
    /// little after the instant its own task counted from, which
    /// nothing keeps. None is missed by that: a word is only ever
    /// left for a done file written since the line's time
    /// ([`Self::failed_unstarted`]).
    pub(in crate::node) async fn back_stopped(self, back: Vec<(kept::Untold, Vouched)>) {
        for (one, vouched) in back {
            let mut asking = self.clone();
            asking.client = None;
            asking.client_started = None;
            asking.vouched = Some(Arc::new(vouched));
            let carry = &one.carry;
            let step = kept::failed_at(carry).unwrap_or("unsaid");
            let left = [(carry.said("session"), carry.said("address"))];
            let places = (carry.said("quest"), carry.said("to"));
            let failed = (step, one.why.as_str());
            let here = FailedHere::default();
            let here = asking
                .back_failed(&left, places, carry.at, failed, here)
                .await;
            // One owed a start that the limits or the stop refuse
            // again as it is asked is owed it still, with the minute
            // the limits say now or until the stop is let go, and is
            // told to nobody twice. The entry is found by the
            // session's id, whatever else was done here.
            let owed = (one.held || one.paced.is_some())
                .then(|| here.held.iter().find(|(id, _)| id == carry.said("session")))
                .flatten();
            if let Some((_, until)) = owed {
                match until {
                    Some(room) => said!(
                        "the session of the failed carry {} is paced{}, so it is asked again \
                         at the first look from {} on",
                        carry.id.escape_debug(),
                        if one.paced.is_some() { " still" } else { "" },
                        room.strftime("%H:%MZ")
                    ),
                    None => said!(
                        "the session of the failed carry {} is held by the person's stop of \
                         agents' starts, so it is asked again at the first look after the \
                         stop is let go",
                        carry.id.escape_debug()
                    ),
                }
                // One whose line says the limits paced it gains no
                // line as they pace it again: one a minute, for the
                // week a carry is looked for, would grow a record
                // every look reads whole.
                match (one.paced, until) {
                    (Some(_), Some(room)) => self.pace_again(&carry.id, *room),
                    _ => self.keep_held(std::slice::from_ref(&carry.id), &here),
                }
                continue;
            }
            self.tell_stopped_kept(&one, &here);
        }
    }

    /// Tells of the failed carry `one`, which a stopped run of this
    /// node left untold, with what was done `here` of it since
    /// ([`Self::tell_stopped`]), and keeps that it told.
    pub(in crate::node) fn tell_stopped_kept(&self, one: &kept::Untold, here: &FailedHere) {
        let before = if one.held {
            format!(
                "The person's stop of agents' starts on {} kept closed the session of a \
                 carry its node kept as failed at {}, and is let go now. ",
                self.machine,
                one.said.escape_debug()
            )
        } else if one.paced.is_some() {
            format!(
                "The limits pacing agents' starts on {} kept closed the session of a \
                 carry its node kept as failed at {}, and have room now. ",
                self.machine,
                one.said.escape_debug()
            )
        } else {
            format!(
                "{}'s node was stopped before it told of a carry it kept as failed at {}, \
                 and tells of it now that it runs again. ",
                self.machine,
                one.said.escape_debug()
            )
        };
        self.tell_stopped(one, here, &before);
        let carry = std::slice::from_ref(&one.carry.id);
        self.keep_failed_told(carry);
        self.keep_held(carry, here);
    }

    /// Tells whoever ordered the failed carry `one`, where that is a
    /// cell other than the session carried, the cell its line names
    /// as the session's starter ([`Self::tell_starter`]) and the cell
    /// that orchestrates its quest ([`Self::tell_orchestrating`]), each
    /// once, what the node would have told as the carry failed, behind
    /// `before`, the words of why it tells only now (that it was
    /// stopped before it did, or that the machine the carry went to
    /// has since answered that nothing began there), and before what
    /// it did `here` of it since
    /// ([`crate::carry::failed_here_said`]), or, where that is
    /// nothing, that the session may rest closed here. As when a
    /// carry fails, the starter and the orchestrator hear nothing of a
    /// session that runs here again. What it reads of the record it
    /// says escaped, since a line there is whatever was written to
    /// the file.
    pub(in crate::node) fn tell_stopped(
        &self,
        one: &kept::Untold,
        here: &FailedHere,
        before: &str,
    ) {
        let said = |field: &str| one.carry.said(field).escape_debug().to_string();
        let (quest, name, to) = (said("quest"), said("address"), said("to"));
        let by = one.carry.said("by");
        let step = kept::failed_at(&one.carry).unwrap_or("unsaid");
        let failed = (step.escape_debug().to_string(), one.why.clone());
        let shown = |address: &String| address.escape_debug().to_string();
        let again: Vec<String> = here.again.iter().map(shown).collect();
        let not: Vec<(String, String)> = (here.not.iter())
            .map(|(address, why)| (shown(address), why.clone()))
            .collect();
        let places = (self.machine.as_str(), to.as_str());
        let mut after = crate::carry::failed_here_said(places, (&again, &not), here.asked);
        if after.is_empty() {
            after = format!(
                " {name} may rest closed here, on {}: `mycelium sessions` shows where it runs.",
                self.machine
            );
        }
        let places = (quest.as_str(), name.as_str(), to.as_str());
        let ordered = by != "person"
            && by != ease::by(&self.machine)
            && !by.eq_ignore_ascii_case(one.carry.said("address"));
        if ordered {
            let mut told = before.to_owned();
            let carry = self.told_of(places);
            told.push_str(&crate::carry::ended_said(carry, Err(Some(&failed))));
            told.push_str(&after);
            self.tell_carried(by, told);
        }
        if here.told(one.carry.said("address")) {
            return;
        }
        let orchestrator = self.orchestrator_of(one.carry.said("quest"));
        let known = orchestrator.as_ref().ok().and_then(Option::as_deref);
        let heard: Vec<&str> = (known.into_iter())
            .chain([by, one.carry.said("address")])
            .collect();
        let starter = one.carry.said("starter");
        self.tell_starter(
            starter,
            places,
            (Some(by), &heard),
            Some(&failed),
            (before, &after),
        );
        if matches!(orchestrator, Ok(None)) {
            said!(
                "no cell that orchestrates {quest} is told of its carry to {to} that failed \
                 before this node was stopped: this node's record of orchestrations names none"
            );
            return;
        }
        let heard = [by, one.carry.said("address")];
        let told = &heard[usize::from(!ordered)..];
        self.tell_orchestrating(places, (Some(by), told), Some(&failed), (before, &after));
    }
}
