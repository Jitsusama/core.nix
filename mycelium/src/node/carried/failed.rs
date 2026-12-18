//! What the node does once a carry from here failed, and what it
//! says in the handover of each session's done file.

use std::collections::HashMap;
use std::path::Path;
use std::{fs, io};

use super::super::asker::Processes;
use super::super::{
    CARRIES_AS, FailedHere, HELD_HERE_WITHIN, Shared, own_program, paced_for_an_agent, starts,
    stopped_for_an_agent,
};
use super::back::Unbrought;
use super::whys::{HELD_ELSEWHERE, harness_unsaid, started_from, unstarted};
use crate::carry::{easing, kept, through};
use crate::record::Session;
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// What this node does once the carry of `sessions` to `to`, which
    /// it carried on from `began`, failed as `failed` says
    /// ([`crate::carry::failed_at`]), asked as who asked the carry.
    ///
    /// It keeps the failure beside each carry's line, so the carry
    /// stands failed and its session is no longer read as on its way
    /// ([`Self::keep_failed`]). One that failed at its start step
    /// with no start of it begun anywhere
    /// ([`CarryStarts::none_left`]) it keeps by the step that says so
    /// ([`crate::carry::START_UNSENT`]): until 9 December 2026 a room
    /// stopped after the share left its carry failed at a start this
    /// node's own placement had answered nowhere, and a room beside
    /// that refused the arrival left it failed at a start that began
    /// nothing there, and either way the session closed here and
    /// started nowhere. What it gives: that session
    /// runs here again. At a step by which a start may have
    /// been asked on `to` it does no more, and the log says so with
    /// the step. Where the step asked none
    /// ([`crate::carry::asked_no_start`]), it waits for each session
    /// it was told that left for this carry, by its done file, to have
    /// ended here; says in the handover, for each session there whose
    /// own carry this node keeps as failed before any start, one at
    /// rest from an earlier such carry among them, that its carry
    /// failed ([`Self::say_failed`]), which the harness needs before
    /// it opens such a session's log again; and brings each told
    /// session it said so of back ([`Self::back_here`]), holding its
    /// done file from that word on, then asks it to go on, as a
    /// question, so its turn starts. One it couldn't
    /// say so of is started by nobody, since its log would be refused
    /// or it may run elsewhere. Until 8 December 2026 it stayed
    /// closed, its carry's end said to nobody that reads. One that
    /// never left runs here still, or refused, and is left as it is.
    /// The question is said only here, as the carry fails, so a node
    /// started again says none.
    pub(in crate::node) async fn carry_failed(
        &self,
        sessions: &[Session],
        (quest, to): (&str, &str),
        began: jiff::Timestamp,
        failed: Option<&(String, String)>,
    ) -> FailedHere {
        let (step, why) =
            failed.map_or(("unsaid", ""), |(step, why)| (step.as_str(), why.as_str()));
        let unsent = step == crate::carry::Step::Start.name()
            && (self.carry_starts.as_ref()).is_some_and(|starts| starts.none_left());
        let step = if unsent {
            crate::carry::START_UNSENT
        } else {
            step
        };
        let arose = (self.carry_starts.as_ref()).and_then(|starts| starts.arose(unsent));
        let here = FailedHere {
            kept: self.keep_failed(sessions, to, began, (step, why), arose),
            ..FailedHere::default()
        };
        let left: Vec<(&str, &str)> = (sessions.iter())
            .map(|one| (easing::id(one), one.address.as_str()))
            .collect();
        self.back_failed(&left, (quest, to), began, (step, why), here)
            .await
    }

    /// What [`Self::carry_failed`] does here of `sessions`, each by
    /// its id and address, once their carry is kept as failed at
    /// `step`, which said `why`, added to `here`: nothing but the
    /// log's line at a step by which a start may have been asked, and
    /// else its word in the handover, each session that left brought
    /// back, and then what it reads of one at rest over a done file
    /// dated before the carry ([`Self::dated_before`]). It is apart
    /// from the keeping so that a node
    /// started again does it of a carry a stopped run kept as failed
    /// ([`Self::back_stopped`]).
    pub(in crate::node) async fn back_failed(
        &self,
        sessions: &[(&str, &str)],
        (quest, to): (&str, &str),
        began: jiff::Timestamp,
        (step, why): (&str, &str),
        mut here: FailedHere,
    ) -> FailedHere {
        if !crate::carry::asked_no_start(step) {
            said!(
                "a carry to {to} failed at its {step} step, by which a start may have been \
                 asked there, so this node starts nothing again here"
            );
            here.asked = true;
            return here;
        }
        let Some(handover) = self
            .scratch
            .as_ref()
            .map(|scratch| through::handover(scratch, quest, &self.machine))
        else {
            return here;
        };
        let (gone, back) = self
            .left_at_rest(sessions, (&handover, began), (to, step), &mut here)
            .await;
        // Each that left is noted ahead of its word, one still
        // closing or not judged in time among them, since the word
        // is said of each: once it stands a session's own holder
        // may have it run again, where a carry may be asked of it
        // before this node has turned to it. A return by either
        // road, a start of this node's or its own holder's, is what
        // an agent's next carry of it is paced by, and the note
        // stands for one ahead of it. The person's carry is noted
        // by nothing.
        let agents = self.carries_as_an_agent();
        for id in gone.iter().filter(|_| agents) {
            self.carry_returns.note(id, began);
        }
        // Before any start is asked, so the log it opens isn't refused.
        // The hold each word was written under is kept for a session
        // brought back, and let go here for one only at rest.
        let mut said = self.say_failed(&handover);
        // One the node claimed to pack rests in its hold still.
        self.rest_claimed(sessions, &said, (to, step), &mut here);
        // One this failing said no word of has its note taken
        // back at once: whatever word of it may stand is none
        // this failing left. Judged by what
        // the saying answered and by no read of the handover: the
        // words are said one by one, each after a wait for its
        // hold, so a session whose own holder ran it on an earlier
        // word has had its done file set aside by now, and its
        // word would read as answering nothing.
        for id in gone.iter().filter(|_| agents) {
            if !(said.iter()).any(|(one, came)| one == id && came.is_ok()) {
                self.carry_returns.forget(id, began);
            }
        }
        said.retain(|(id, _)| back.iter().any(|(one, _)| one == id));
        for (id, address) in back {
            let address = address.to_owned();
            let shown = address.escape_debug();
            let word = said.iter().position(|(one, _)| one == id);
            let came = match word.map(|at| said.swap_remove(at).1) {
                Some(Ok(_)) if !self.opens_on(id, step) => {
                    Err(harness_unsaid(&self.machine).into())
                }
                Some(Ok(held)) => self.back_here(id, &handover, held).await,
                Some(Err(why)) => Err(why.into()),
                None => Err(started_from(&self.machine).into()),
            };
            match came {
                Ok(started) => {
                    match started {
                        Some(started) => said!(
                            "{shown}, whose carry to {to} failed at its {step} step with \
                             nothing started there, is started again here, held {}",
                            started.held
                        ),
                        None => said!(
                            "{shown}, whose carry to {to} failed at its {step} step with \
                             nothing started there, runs here again, taken back by its own \
                             holder"
                        ),
                    }
                    let places = (quest, self.machine.as_str(), to);
                    let asked = crate::carry::back_here_said(places, step, why);
                    if let Err(error) = self.tell_asked(&address, asked) {
                        said!("{shown} can't be asked to go on here: {error}");
                    }
                    here.again.push(address);
                }
                Err(Unbrought {
                    why,
                    room,
                    asked,
                    unrun,
                }) => {
                    said!(
                        "{shown}, whose carry to {to} failed at its {step} step with \
                         nothing started there, doesn't run again here: {why}"
                    );
                    // Its note is taken back where the word stands
                    // no more beside a done file that does, and
                    // where this node asked its start and was
                    // refused, though the word of that start
                    // stands: a start it asks again, as it does
                    // where the stop or the limits refused, is
                    // noted as it is asked. Else the note stays,
                    // since its own holder may run it on the word,
                    // or has.
                    // Taking one back that isn't there takes
                    // nothing.
                    if asked || unrun {
                        self.carry_returns.forget(id, began);
                    }
                    // Owed the start once the stop is let go or the
                    // limits have room, and said so to whoever is
                    // told it rests closed.
                    let owed = Owed::of(&why, room);
                    here.held.extend(owed.held(id));
                    here.not.push((address, owed.said(&why, &self.machine)));
                }
            }
        }
        // After each that left is brought back or held as owed its
        // start, so no bring-back waits on a look at one that didn't.
        self.dated_before(sessions, (&handover, began), (quest, to, step), &mut here)
            .await;
        here
    }

    /// Which of `sessions` left for the carry, by what `handover`
    /// keeps of each since `began`: each by its id, and of those the
    /// ones at rest here now, each by its id and address. One that
    /// still runs, or that isn't judged in time, is among the first
    /// alone, which the log says, and `here` too of the second.
    async fn left_at_rest<'a>(
        &self,
        sessions: &[(&'a str, &'a str)],
        (handover, began): (&Path, jiff::Timestamp),
        (to, step): (&str, &str),
        here: &mut FailedHere,
    ) -> (Vec<&'a str>, Vec<(&'a str, &'a str)>) {
        let left = through::left_since(handover, began);
        let (mut gone, mut back) = (Vec::new(), Vec::new());
        for &(id, address) in sessions {
            if !left.iter().any(|one| one == id) {
                continue;
            }
            gone.push(id);
            // One the node packed rests parked, and closes nothing.
            if self.claimed_for(id).is_some() {
                continue;
            }
            // One that just wrote its done file may still be closing.
            match self.waits_here(id, |runs, _| !runs).await {
                Ok((false, _)) => back.push((id, address)),
                Ok((true, _)) => said!(
                    "{}, whose carry to {to} failed at its {step} step, left for it and \
                     still runs here, so it is left as it is",
                    address.escape_debug()
                ),
                Err(why) => {
                    said!(
                        "{}, whose carry to {to} failed at its {step} step, is left as it \
                         is: {why}",
                        address.escape_debug()
                    );
                    here.not.push((address.to_owned(), why));
                }
            }
        }
        (gone, back)
    }

    /// Whether the carry this node carries on, or does again what a
    /// failed one left undone of, was an agent's, as the node judged
    /// who asked it ([`Self::stopped_here`] judges it again for a
    /// carry brought back once the task that carried it on is gone,
    /// a stopped run's among them): one it judged nobody for is no
    /// agent's, and one it made itself to ease its machine is, since
    /// it asks as one.
    fn carries_as_an_agent(&self) -> bool {
        (self.vouched.as_deref()).is_some_and(|vouched| matches!(vouched.by, By::Agent(_)))
    }

    /// Whether the harness the session `id` last ran under here opens
    /// its log on the word of a carry that failed at `step`: always
    /// for a push or a share, which every harness that reads the word
    /// believes, and for a start that never left this machine
    /// ([`crate::carry::START_UNSENT`]) only where the session's
    /// newest carry from here keeps that step among
    /// `carryFailedSteps`: the steps its presence said its harness
    /// believes, read as the carry was judged, while the session ran
    /// ([`Self::carry_judged_from_here`]). Read once the carry failed
    /// it would be gone for a hosted session, whose presence is
    /// forgotten as it closes (a harness reader's finding of 9
    /// December 2026). A harness that doesn't know the
    /// step refuses the log as carried away, and the node would see
    /// only that the start was held, say the session runs again and
    /// tell nobody else (a lead's term of 9 December 2026). What it
    /// gives: where the harness is older, whoever answers for the
    /// session hears that it rests closed and why. The presence is
    /// the session's own claim, and one that claims falsely is
    /// refused its own log, as before. One whose carry's line keeps
    /// none, as one kept before this was, is started by nobody.
    pub(super) fn opens_on(&self, id: &str, step: &str) -> bool {
        if step != crate::carry::START_UNSENT {
            return true;
        }
        let newest = (self.carries_looked_at().into_iter())
            .find(|kept| kept.said("session") == id && kept.said("from") == self.machine);
        let believed = newest
            .as_ref()
            .and_then(|kept| kept.line.get("carryFailedSteps"));
        (believed.and_then(serde_json::Value::as_array))
            .is_some_and(|steps| steps.iter().any(|one| one.as_str() == Some(step)))
    }

    /// Says in `handover`, for each session there whose done file
    /// nothing has started from ([`through::unstarted_in`]), that its
    /// carry failed with nothing started where it went
    /// ([`through::mark_failed`]), where this node's own record says
    /// so ([`Self::failed_unstarted`]), and answers each such session
    /// with the hold on its done file it said so under, none where
    /// that couldn't be asked for, or why it didn't say so. The log
    /// says each. The hold is its caller's to keep or let go: kept
    /// until a session brought back is started, no carry takes the
    /// done file, or the word, between the word and that start.
    ///
    /// A done file alone says less than the record. One whose own
    /// carry is still on its way is about to be started from where it
    /// goes, and one whose carry failed at its start may run there:
    /// a word for either would open here the log of a session that
    /// runs on another machine. Until this was held to the record,
    /// every done file not yet started from was given the word
    /// (council 000004 of 8 December 2026).
    fn say_failed(&self, handover: &Path) -> Vec<(String, Result<Option<fs::File>, String>)> {
        // Unread, the record says nothing, never that it keeps none.
        let carries = kept::read(&self.carries, jiff::Timestamp::MIN).map_err(|error| {
            format!(
                "the carries kept on {} couldn't be read ({error}), so whether one of it is \
                 on its way can't be told",
                self.machine
            )
        });
        let elsewhere = self.runs_on();
        let mut said = Vec::new();
        for id in through::unstarted_in(handover) {
            let shown = id.escape_debug();
            let came = carries
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|carries| self.failed_unstarted(handover, &id, (carries, &elsewhere)))
                // The word is written under the hold, which goes on
                // with it: let go once the word stood, it was a
                // carry's to take, and the word with it, through the
                // minute this node waits before its start (council
                // 000007 and a keeper's ruling of 9 December 2026).
                .and_then(|(carry, step, held)| {
                    let to = carry.said("to");
                    through::mark_failed(handover, &id, (&carry.id, to, step)).map(|()| {
                        said!(
                            "said in {} that the carry of {shown} to {to} failed at its \
                             {step} step with nothing started there",
                            handover.display()
                        );
                        held
                    })
                });
            if let Err(why) = &came {
                said!(
                    "that a carry of {shown} failed with nothing started isn't said in {}, \
                     so its log here may be refused as carried away: {}",
                    handover.display(),
                    why.escape_debug()
                );
            }
            said.push((id, came));
        }
        said
    }

    /// The carry of the session `id`, whose done file in `handover`
    /// nothing has started from, that failed before any start was
    /// asked where it went, and the step it failed at, as this node
    /// keeps it; or why no word may say so. It is the newest carry of
    /// the session from here among `carries`, newest first, kept as
    /// failed ([`kept::failed_at`]) at a step that asked no start
    /// ([`crate::carry::asked_no_start`]), where the done file says
    /// the session left since that carry was ordered
    /// ([`through::left`]), the node sees it on no other machine
    /// (`elsewhere`, where each session runs) and no carry holds the
    /// done file. With them comes the hold on that done file, for the
    /// word to be written under and its session brought back under
    /// ([`Self::back_here`]), or none where it couldn't be asked
    /// for: a handover that takes no hold stops no carry, and ends no
    /// bring-back either, which goes on as before any was held. Once
    /// it holds, it looks again that nothing has started from the
    /// done file, since the caller's look came before the hold. It
    /// waits for that hold where it runs ([`HELD_HERE_WITHIN`]), so
    /// it is for the blocking task a carry ran on and no other.
    pub(in crate::node) fn failed_unstarted<'a>(
        &self,
        handover: &Path,
        id: &str,
        (carries, elsewhere): (&'a [kept::Kept], &HashMap<String, String>),
    ) -> Result<(&'a kept::Kept, &'a str, Option<fs::File>), String> {
        let here = self.machine.as_str();
        if let Some(machine) = elsewhere.get(id).filter(|on| **on != here) {
            return Err(format!(
                "it is seen on {machine}, so nothing is started on {here}"
            ));
        }
        let newest = carries
            .iter()
            .find(|carry| carry.said("session") == id && carry.said("from") == here)
            .ok_or_else(|| {
                format!(
                    "no carry of it from {here} is kept, so whether one is on its way can't \
                     be told"
                )
            })?;
        let step = kept::failed_at(newest).ok_or_else(|| {
            format!(
                "its newest carry from {here} isn't kept as failed, so it may be on its way yet"
            )
        })?;
        if !crate::carry::asked_no_start(step) {
            return Err(format!(
                "its newest carry from {here} failed at its {step} step, by which a start \
                 may have been asked where it went"
            ));
        }
        if !through::left(handover, id, newest.at) {
            return Err(format!(
                "its done file was left before its newest carry from {here} was ordered, so \
                 it is no word of that carry"
            ));
        }
        // A carry that holds the done file starts it where it goes,
        // and a word left meanwhile would keep it from that.
        let held = match through::held(handover, id, HELD_HERE_WITHIN) {
            Ok(None) if self.left_to_holder(handover, id) => {
                return Err(format!("{HELD_ELSEWHERE}, {}", unstarted(here)));
            }
            Ok(held) => held,
            Err(error) => {
                Self::unheld_said(handover, id, &error);
                None
            }
        };
        // A look made before the hold says nothing of a start made
        // since: a carry that started the done file and let go as
        // this was asked for left one the word must not answer
        // (council 000007 of 9 December 2026).
        if !through::unstarted_in(handover).iter().any(|one| one == id) {
            return Err(started_from(here));
        }
        Ok((newest, step, held))
    }

    /// Whether the done file of the session `id` in `handover`, which
    /// another holds yet though this node asked for it as long as it
    /// asks ([`HELD_HERE_WITHIN`]), is left to who holds it, which the
    /// log says with the process the system's list of locks names
    /// ([`through::holder`]). Every carry is a program of mycelium's
    /// name, this node or a command a person typed, so it is left to
    /// this node itself, to a program whose name holds mycelium's
    /// ([`CARRIES_AS`]) or is the one this node's own process runs
    /// under ([`own_program`]), however it is installed (three
    /// keepers' row of 9 December 2026), and to one whose name can't
    /// be read, as it is where the list names
    /// no holder or there is none to read, as on a Mac. Held by any
    /// other program, no carry holds it, and the node goes on without
    /// the hold, as it does where one can't be asked for. Until 9
    /// December 2026 whoever could read the hold's file kept its
    /// session from coming back for as long as it held on, and the
    /// node said a carry held it (a security reader's row of that
    /// day).
    ///
    /// What it gives: a session whose done file some other program
    /// holds comes back, and where one is left to its holder the log
    /// names the process to end. The name is the holder's own word: a
    /// process that runs under mycelium's name is left as a carry,
    /// which stands that session still, as before.
    pub(in crate::node) fn left_to_holder(&self, handover: &Path, id: &str) -> bool {
        let shown = id.escape_debug();
        let (holder, own) = match self.processes.kernel() {
            Processes::Folder(procs) => (through::holder(procs, handover, id), own_program(procs)),
            _ => (None, None),
        };
        let Some(holder) = holder else {
            said!(
                "{shown}'s done file in {} is held, and the system's list of locks names \
                 no process that holds it, so it is left as a carry's",
                handover.display()
            );
            return true;
        };
        let carries = if holder.pid == std::process::id() {
            Some(", which is this node")
        } else {
            match holder.program.as_deref() {
                Some(name) if name.contains(CARRIES_AS) => Some(", a program of mycelium's name"),
                Some(name) if own.as_deref() == Some(name) => {
                    Some(", a program of this node's own name")
                }
                Some(_) => None,
                None => Some(""),
            }
        };
        let held_by = holder.said();
        match carries {
            Some(why) => said!(
                "{shown}'s done file in {} is held by {held_by}{why}, so it is left as a \
                 carry's; where it is none, ending that process lets the hold go",
                handover.display()
            ),
            None => said!(
                "{shown}'s done file in {} is held by {held_by}, which is no program of \
                 mycelium's name, so no carry holds it: its session is brought back without \
                 the hold, and ending that process lets the hold go",
                handover.display()
            ),
        }
        carries.is_some()
    }

    /// Says in the log that the done file of the session `id` in
    /// `handover` couldn't be held for this node as it brings the
    /// session back, and why.
    pub(in crate::node) fn unheld_said(handover: &Path, id: &str, error: &io::Error) {
        said!(
            "{}'s done file in {} couldn't be held as its session is brought back, so a \
             carry may start it where it goes too: {error}",
            id.escape_debug(),
            handover.display()
        );
    }

    /// Marks the done file of the session `id` in `handover` as one
    /// its session runs here again from ([`through::mark_back`]); the
    /// log says where it couldn't be.
    pub(in crate::node) fn marked_back(&self, handover: &Path, id: &str) {
        if let Err(error) = through::mark_back(handover, id, &self.machine) {
            said!(
                "that {} runs here again couldn't be marked beside its done file, so a \
                 carry of all that rests may start it where it goes too: {error}",
                id.escape_debug()
            );
        }
    }
}

/// The whole minute at or after `room`, when the limits pacing
/// agents said they let a start, in milliseconds since 1970: what a
/// node keeps and says of a session it is owed, so a look asks of
/// one carry once a minute at most. None where it is no time.
fn to_the_minute(room: i64) -> Option<jiff::Timestamp> {
    let minute = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    jiff::Timestamp::from_millisecond(room)
        .ok()?
        .round(minute)
        .ok()
}

/// What a session is owed here once this node's own start of it,
/// the one that would have brought it back, was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owed {
    /// Nothing: it was refused for something that isn't the node's
    /// to wait out, and is asked no more.
    Nothing,
    /// That start once the person's stop of agents' starts is let
    /// go, or once whether it stands can be told.
    Stop,
    /// That start from this whole minute on, when the limits pacing
    /// agents said there is room ([`to_the_minute`]), or from now
    /// where they said no minute a node can keep.
    From(jiff::Timestamp),
}

impl Owed {
    /// What the refusal `why` leaves owed, which the limits
    /// answered with `room`, in milliseconds since 1970, where the
    /// book of starts said when there is room.
    fn of(why: &str, room: Option<i64>) -> Self {
        if stopped_for_an_agent(why) {
            Self::Stop
        } else if paced_for_an_agent(why) {
            // The limits say a time with each refusal of theirs. Left
            // owed nothing where none reaches here, or one that is no
            // time, the session would rest closed for good: it is
            // owed from now, and the next look asks.
            let now = jiff::Timestamp::now();
            let minute = room.and_then(to_the_minute);
            Self::From(
                minute
                    .or_else(|| to_the_minute(now.as_millisecond()))
                    .unwrap_or(now),
            )
        } else {
            Self::Nothing
        }
    }

    /// What the node keeps of the session `id` as owed a start
    /// ([`FailedHere`]'s `held`): its id with no time for the stop
    /// and with the minute for the limits, and nothing where
    /// nothing is owed.
    fn held(self, id: &str) -> Option<(String, Option<jiff::Timestamp>)> {
        match self {
            Self::Nothing => None,
            Self::Stop => Some((id.to_owned(), None)),
            Self::From(minute) => Some((id.to_owned(), Some(minute))),
        }
    }

    /// The refusal `why` as whoever is told the session rests closed
    /// reads it. The stop's and the limits' own words end by telling
    /// their asker what to do, in the second person, and the asker
    /// was the node of `machine`: those endings are left off, and in
    /// their place it says that that node asks again by itself and
    /// when. The machine is said by its name,
    /// since whoever is told may stand on another, and a minute in
    /// UTC with its `Z`, since they may be in another zone. Where
    /// whether the stop stands can't be told the refusal ends in no
    /// order, and says the path and the fault: after it the telling
    /// says that the node asks again once it can tell, what mends
    /// it, on which machine and whose that is to do, since said
    /// bare it read as a session closed for good. Any other
    /// refusal is said as it is. What it gives: nobody told
    /// of the session reads an order given to the node as one to
    /// them, and each reads whether anything is left for them to
    /// do.
    fn said(self, why: &str, machine: &str) -> String {
        let asked = format!("That was said to {machine}'s node, which asked the start");
        let bare = |ending: &str| {
            let bare = why.strip_suffix(ending).unwrap_or(why);
            bare.trim_end().trim_end_matches(';').to_owned()
        };
        match self {
            Self::Stop if why.ends_with(starts::STOPPED_FOR_AN_AGENT) => format!(
                "{}. {asked}: it asks it again by itself at its first look \
                 after the person resumes them, so nothing is asked of whoever reads this",
                bare(starts::STOPPED_FOR_AN_AGENT)
            ),
            // The fault is the system's own words, which may end in
            // a full stop of their own.
            Self::Stop if why.starts_with(starts::UNTOLD_FOR_AN_AGENT) => format!(
                "{}. {asked}: it asks it again by itself at its first look after it can \
                 read that path and finds no stop there. Making the path one {machine}'s \
                 node can read mends it, which is for whoever keeps {machine} to do; no \
                 call of mycelium's does: {}",
                why.trim_end_matches('.'),
                crate::acts::TELLS
            ),
            Self::Nothing | Self::Stop => why.to_owned(),
            Self::From(minute) => format!(
                "{} {asked}: it asks it again by itself at its first look from {} on, so \
                 nothing is asked of whoever reads this",
                bare(starts::PACED_FOR_AN_AGENT),
                minute.strftime("%H:%MZ")
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The limits' refusal of the start that brings a session back
    // and the minute they would let it were read under two takings
    // of the book's lock. A start that failed between the two left
    // room, so the refusal stood with no minute beside it, and the
    // session was kept as owed nothing and told it is asked no
    // more: closed for good, though the limits would let it at
    // once. What that reading left is laid here as it reached this
    // unit, the limits' refusal and no minute, or one that is no
    // time: the start is owed from the whole minute at or after
    // now, so the next look asks it, and the telling says so.
    #[test]
    fn a_return_the_limits_refuse_with_no_minute_said_is_owed_its_start_from_now() {
        let why = format!(
            "agents filled their hour; there is room again in 5 minutes, at 10:05, so ask \
             again then. {}",
            starts::PACED_FOR_AN_AGENT
        );
        let up = jiff::TimestampRound::new()
            .smallest(jiff::Unit::Minute)
            .mode(jiff::RoundMode::Ceil);
        for (case, said) in [("no minute", None), ("one that is no time", Some(i64::MAX))] {
            let before = jiff::Timestamp::now().round(up).expect("a whole minute");
            let owed = Owed::of(&why, said);
            let after = jiff::Timestamp::now().round(up).expect("a whole minute");
            let kept = owed.held("s-harbour");
            let Some((id, Some(minute))) = kept else {
                panic!("with {case}, it is kept as owed its start from a minute: {kept:?}");
            };
            assert_eq!(id, "s-harbour", "with {case}, kept by its session's id");
            assert!(
                minute >= before,
                "with {case}, owed from no earlier than the minute at or after now, {before}: \
                 {minute}"
            );
            assert!(
                minute <= after,
                "with {case}, owed from no later than the minute at or after now, {after}: \
                 {minute}"
            );
            assert_eq!(
                owed.said(&why, "skiff"),
                format!(
                    "agents filled their hour; there is room again in 5 minutes, at 10:05, so \
                     ask again then. That was said to skiff's node, which asked the start: it \
                     asks it again by itself at its first look from {} on, so nothing is asked \
                     of whoever reads this",
                    minute.strftime("%H:%MZ")
                ),
                "with {case}, whoever answers for it is told that its node asks again"
            );
        }
    }

    // The fault such a refusal ends in is the system's own words,
    // and some end in a full stop of their own: the telling goes
    // on after one stop, not two.
    #[test]
    fn a_fault_that_ends_in_a_full_stop_is_told_with_one_stop_after_it() {
        let why = format!(
            "{}/basin/starts.stopped: the folder is gone.",
            starts::UNTOLD_FOR_AN_AGENT
        );
        assert_eq!(
            Owed::of(&why, None).said(&why, "skiff"),
            format!(
                "{}/basin/starts.stopped: the folder is gone. That was said to skiff's node, \
                 which asked the start: it asks it again by itself at its first look after \
                 it can read that path and finds no stop there. Making the path one skiff's \
                 node can read mends it, which is for whoever keeps skiff to do; no call of \
                 mycelium's does: {}",
                starts::UNTOLD_FOR_AN_AGENT,
                crate::acts::TELLS
            ),
            "told with the one stop between the fault and what follows it"
        );
    }
}
