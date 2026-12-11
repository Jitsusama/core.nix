//! Joel's own stop on everything on the machines its press didn't
//! reach. The press asks each other machine once (src/pause/beyond.rs),
//! so a machine made for agents that lists a session only after it, or
//! that no link reached then, would run agents the stop doesn't hold
//! for as long as it stands. The carrier gives such a one the stop as
//! it gives a heard stop, standing and then resumed or ended, noted
//! under `carried/` and tried again as a heard stop is, but by an act
//! of the machine's own node alone: the carrier itself runs it nowhere.
//!
//! A run of a stop on everything is the press's own: on one of Joel's
//! machines it writes the record, refuses agents' starts and leaves
//! the marks its resume reads (src/pause/stop.sh), which only the
//! press's steps ask and undo. So a machine whose node says the act
//! isn't for it is asked no run by the carrier: it is noted as
//! holding nothing the carrier gave, told of in one line
//! ([`LeftOut`]) and its node asked nothing more of that stop for an
//! hour, when it is asked once more, since a name can be made again
//! as a machine for agents. Such a machine, and one known to take a
//! run, the stop's press is had to ask instead, by its own road and
//! in its own record (src/pause/later.rs), where the stop was pressed
//! here: one of Joel's own that was asleep at the press, or whose
//! answer was lost, is stopped once it is listed, and resumed by the
//! press's resume. Where that road fails it is tried again each
//! minute while the stop stands, until the machine answers that it
//! holds the stop and the press's record names it so. A stop on
//! everything pressed elsewhere has no press here, so such a machine
//! is stopped by nothing here; the line says it was left out. One
//! noted as holding a copy it took from here that then answers so, at
//! the stop's resume or end, is forgotten as well, and its line warns
//! that the copy may stand and names the drop a person ends it by:
//! whether a node that kept a copy can come to answer so is
//! mycelium's to say, and nothing else here would tell of it.
//!
//! Each machine the press's record names as holding the stop
//! (`held`, src/pause/beyond.rs) is left to the press, and to its
//! resume (src/pause/undoing.rs). Every other is given the stop here:
//! one the press reached no node of, one whose answer never came, so
//! that the ask may or may not have landed, and each machine of a
//! press cut off before it noted who answered, or that couldn't note
//! it. The record's `asked` isn't read for this: it says a resume is
//! owed, which is true of a machine that may hold nothing. The press's
//! resume is tried at such a machine all the same, and the node orders
//! the two roads' copies by when each says it was sent. So the carrier
//! stamps none sooner than the press's record says its latest was,
//! which each try of the resume notes back: a resume by either road
//! follows whatever the other put before it, and a node asked by both
//! keeps the same record twice.
//!
//! The press keeps the stop's record first and notes whom it reached
//! last, holding the pause folder's lock from before the one to after
//! the other, and a resume typed holds it while it asks each machine.
//! A look that gave a room the stop in between would stamp its copy
//! after the press's, whose own keep the room's node would then
//! refuse, and Joel would be told a stopped room couldn't be stopped.
//! So a look leaves a stop on everything alone while that lock is
//! held (`under_way`), but for one that stands whose press has noted
//! whom it reached, which is given through any holder: the daemon's
//! own look holds the lock for a moment every few seconds. What that
//! costs a stop pressed elsewhere or cut off, or a resume, is each
//! look that meets a holder, for as long as one holds: a look or two
//! beside the daemon's own, most of a try's minute beside a resume
//! that asks machines out of reach one after another, and every look
//! where a holder hangs. One left alone so for a minute on end,
//! while a machine is owed it, is told in a warning, hourly at most
//! (`passed.rs`). A stop on everything is read again as its turn
//! comes in a look, which may be minutes after the look began, and
//! left to the next look where it stands no longer. What is still
//! not closed: a look that read the stop
//! as standing just before its resume was typed may put its copy
//! after the resume's, which the next look mends; and a resume's
//! record is marked before its undo takes the lock, and a give
//! under way when the undo begins is not stopped, so at a machine
//! both roads ask the carrier's resume and the undo's may go at
//! once, and the one stamped earlier be refused, told as a failure
//! and tried again a minute on.
//!
//! An answer that the act isn't for the machine leaves it out for good
//! only where the machine itself said so, of what it is from ask to
//! ask: it keeps no stops folder, or takes no word of this machine's.
//! Where the mycelium here read no act, or something on the way is
//! from before it, nothing lasting is said of the machine, so that is
//! a failure like any other: told, noted, and tried again a minute on,
//! whether it was the stop, its resume or its end that was asked. One
//! of Joel's own asked so, as each is where the press's record names
//! none as holding the stop, is then named here as lacking a stop the
//! press's run may hold there, for as long as the two differ.
//!
//! A stop on everything pressed on another of Joel's machines is kept
//! here by that press's run, with no pause's record beside it. It is
//! carried from here as well, to every machine listed: a room takes
//! the act only from the machine that made it, so each room this
//! machine made is stopped by this road and no other, and every other
//! machine answers once that the act isn't for it. Its resume goes the
//! same way, once the press's run has resumed the record here. A
//! machine out of reach from here is named here as lacking the stop,
//! whatever the pressing machine knows of it.
//!
//! What it costs: while a stop on everything stands, each look lists
//! who runs sessions, one `mycelium sessions` a realm every five
//! seconds, as a heard stop standing already costs; before this a
//! stop on everything alone asked nothing. And a room given the stop
//! by this road is resumed by this road alone, so by a carrier that
//! runs and knows this road: with the daemon down its resume waits for
//! it, and a pineapple from before this, put back while a note of such
//! a stop is kept, leaves the room's copy standing until
//! `mycelium [--realm REALM] stops drop -- MACHINE ID` ends it by
//! hand. A stop on everything pressed by a pineapple from before this
//! and standing through the change to this one has no note of whom
//! its press reached, so it reads as a press cut off: each machine
//! listed is asked by its node, a room the press holds keeps the
//! record a second time and is resumed by both roads, and each of
//! Joel's own is told as left out.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::super::beyond::HELD;
use super::super::reach::{self, Reached};
use super::super::{AT_ONCE, PAUSED, Runs, held_now, later, unstarted};
use super::node::{self, Act, Answer};
use super::note::Note;
use super::{AGAIN_MOST_MS, Carried, Carrier, Failed, Gift, Here, LeftOut, answered_at, stands};

/// How the ids Joel's stop on everything goes by begin
/// (src/pause/mod.rs).
const STOP_ALL: &str = "stop-all-";

/// What is told of an answer that the act isn't for a machine which
/// says nothing lasting of it and came with no words of whose it was.
/// No status mycelium gives reaches this today: each that says the
/// act isn't for the machine either lasts or comes with words.
const UNSAID: &str = "the act wasn't put to its node, by an answer that says nothing lasting \
                      of the machine";

/// Why a stop on everything is left alone for a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Left {
    /// It reads now as other than the look read it as it began.
    Moved,
    /// The pause folder is held, as a press or a resume under way
    /// holds it.
    Held,
}

/// What a machine that answered made of what was put to it.
pub(super) enum Put {
    /// It holds what was asked.
    Kept,
    /// The act isn't for it, by its own answer, in its node's words
    /// where it came with any.
    NotForIt(Option<String>),
}

/// Whether the stop kept under `name` is one of Joel's on everything.
pub(super) fn is(name: &str) -> bool {
    name.starts_with(STOP_ALL)
}

/// Why `record`, kept under `name`, is a stop on everything to leave
/// alone this look, where it is one, its press or its resume being
/// under way for all that can be told (the file's header): the pause
/// folder under `state` is held, and the stop is resumed, or stands
/// with no note yet of whom its press reached. The lock is asked
/// last, so a press that ended since its record was read is seen as
/// ended. And one that reads now as other than `record`, which the
/// look read as it began, resumed since or gone or unread, is left to
/// the next look as well, which reads it as it then is.
pub(super) fn under_way(state: &Path, name: &str, record: &Value) -> Option<Left> {
    if !is(name) {
        return None;
    }
    let kept = crate::record::in_place(&state.join("stops"), name);
    if kept
        .ok()
        .flatten()
        .is_none_or(|kept| stands(&kept) != stands(record))
    {
        return Some(Left::Moved);
    }
    let noted = pressed(state, name).is_some_and(|pressed| pressed.get(HELD).is_some());
    (!(stands(record) && noted) && held_now(state)).then_some(Left::Held)
}

/// What the press of the stop kept under `name` noted of it under
/// `state`; nothing for a heard stop, nor where the press kept no
/// record or it can't be read.
fn pressed(state: &Path, name: &str) -> Option<Value> {
    if !is(name) {
        return None;
    }
    // A record not there is a press that has yet to keep one, or kept
    // none; one that can't be read is taken the same way, since what
    // follows is only that each machine's node is asked the stop here
    // as well, and a node asked by both keeps one record twice.
    let kept = fs::read_to_string(state.join(PAUSED).join(format!("{name}.json"))).ok()?;
    serde_json::from_str(&kept).ok()
}

/// The machines the press of the stop kept under `name` names as
/// holding it, so that the stop and its resume there are the press's.
fn left_to_press(state: &Path, name: &str) -> BTreeSet<String> {
    let pressed = pressed(state, name).unwrap_or_default();
    let held = pressed[HELD].as_array().into_iter().flatten();
    held.filter_map(|one| one.as_str().map(str::to_owned))
        .collect()
}

/// When the latest copy the press put of the stop kept under `name`
/// says it was sent, in milliseconds; nought where it noted none.
pub(super) fn floor(state: &Path, name: &str) -> u64 {
    let pressed = pressed(state, name).unwrap_or_default();
    pressed["sent"].as_u64().unwrap_or_default()
}

/// Asks the node of each machine `at` names, through `mycelium`, for
/// `act` on the stop on everything kept under `name`, [`AT_ONCE`] at a
/// time, and runs nothing: answers, in the order named, whether each
/// kept the copy, or the machine itself said the act isn't
/// for it; an answer so that says nothing lasting of the machine
/// ([`Answer::Unkept`]) is a failure of this stop alone that sent
/// nothing, as where the client here couldn't start. The
/// first lot's copies say they were sent at `sent`, which whoever asks
/// noted before, and each lot's after it as the clock reads then and
/// no sooner, as a heard stop's do (`node.rs`); `sent` is left as the
/// last lot was stamped.
fn give(
    here: Here<'_>,
    runs: &mut dyn Runs,
    mycelium: &Path,
    at: &[Reached],
    (name, act): (&str, Act<'_>),
    sent: &mut u64,
) -> Vec<Result<Put, Failed>> {
    let unstarted = unstarted(mycelium);
    let mut answers = Vec::new();
    for (before, lot) in at.chunks(AT_ONCE).enumerate() {
        if before > 0 {
            *sent = reach::now_from(runs, here.at).max(*sent);
        }
        let acts: Vec<Vec<String>> = lot
            .iter()
            .map(|one| node::asked(act, name, one, *sent))
            .collect();
        let read = node::all(runs, mycelium, &acts).into_iter().map(|answer| {
            match node::read(answer, &unstarted) {
                Answer::Done => Ok(Put::Kept),
                Answer::Unkept(said, true) => Ok(Put::NotForIt(said)),
                Answer::Unkept(said, false) => Err(Failed {
                    why: said.unwrap_or_else(|| UNSAID.to_owned()),
                    never_ran: false,
                    alone: true,
                    refused: false,
                }),
                Answer::Failed(failed) => Err(failed),
            }
        });
        answers.extend(read);
    }
    answers
}

impl Carrier {
    /// Those of `machines` a standing stop kept under `name` goes to:
    /// each, but for Joel's stop on everything, which goes to none its
    /// press names as holding it, none whose node said the act isn't
    /// for it within the hour and none known to take a run.
    pub(super) fn reached(&self, state: &Path, name: &str, machines: &[Reached]) -> Vec<Reached> {
        if !is(name) {
            return machines.to_vec();
        }
        let pressed = left_to_press(state, name);
        let runs = |machine: &str| self.takers.iter().any(|(_, known)| known == machine);
        machines
            .iter()
            .filter(|one| {
                !pressed.contains(&one.machine)
                    && !self
                        .unasked
                        .contains_key(&(one.machine.clone(), name.to_owned()))
                    && !runs(&one.machine)
            })
            .cloned()
            .collect()
    }

    /// Asks each machine `at` names for `act` on the stop kept under
    /// `name`, of its node and then by a run where the act isn't for
    /// it (`node.rs`), and answers whether each holds what was asked:
    /// only of Joel's stop on everything, which the carrier runs
    /// nowhere, that the act isn't for the machine.
    pub(super) fn put(
        &mut self,
        here: Here<'_>,
        runs: &mut dyn Runs,
        at: &[Reached],
        (name, act): (&str, Act<'_>),
        sent: &mut u64,
    ) -> Vec<Result<Put, Failed>> {
        match &here.plan.mycelium {
            Some(mycelium) if is(name) => give(here, runs, mycelium, at, (name, act), sent),
            _ => node::give(here, runs, at, name, act, &mut self.takers, sent)
                .into_iter()
                .map(|answer| answer.map(|()| Put::Kept))
                .collect(),
        }
    }

    /// Has the press of Joel's stop on everything kept under `name`
    /// asked of each of `machines` that takes it by a run alone and
    /// that the press's record doesn't name as holding it, by the
    /// press's own road and in its record (src/pause/later.rs), which
    /// asks only while the stop stands: one known to take a run, and
    /// one whose node answered within the hour that the act isn't for
    /// it. Each is asked as it is listed, in that realm, one after
    /// another, since each is asked under the pause folder's lock; one
    /// that fails waits the minute as after any failure and is asked
    /// again, where the stop may have landed as where it can't have,
    /// until it answers that it holds the stop.
    /// Answers each it asked; none while the folder is held by
    /// another, which the next look asks after. A heard stop has no
    /// press, so nothing is asked for one.
    pub(super) fn press_later(
        &mut self,
        here: Here<'_>,
        runs: &mut dyn Runs,
        name: &str,
        machines: &[Reached],
    ) -> Vec<Carried> {
        if !is(name) {
            return Vec::new();
        }
        let pressed = left_to_press(here.state, name);
        let mut carried = Vec::new();
        for one in machines {
            let key = (one.machine.clone(), name.to_owned());
            let run_alone = self.unasked.contains_key(&key)
                || self.takers.iter().any(|(_, known)| *known == one.machine);
            let owed = run_alone && !pressed.contains(&one.machine);
            if !owed || self.waits(&one.machine, here.at, Gift::Stop, name) {
                continue;
            }
            let asked = later::asked(here.plan, here.state, name, one, runs);
            let answered = answered_at(here, runs);
            let failed = match asked {
                Ok(None) => continue,
                Ok(Some(took)) if took.failed.is_empty() => None,
                Ok(Some(took)) => Some(took.failed.join("; ")),
                Err(error) => Some(format!(
                    "couldn't hold the pause's folder to ask it to stop: {error}"
                )),
            };
            if failed.is_some() {
                self.held(&one.machine, answered);
            } else {
                self.took(&one.machine, answered, Gift::Stop, name, None);
            }
            carried.push(Carried {
                name: name.to_owned(),
                machine: one.machine.clone(),
                gift: Gift::Stop,
                failed,
                by_hand: None,
            });
        }
        carried
    }

    /// Leaves `target` out of what is noted in `note` of Joel's stop
    /// on everything kept under `name`, as [`Carrier::leave_out`]
    /// does, its node having said so, in `said`, of `gift`.
    pub(super) fn left_out(
        &mut self,
        (here, note): (Here<'_>, &mut Note),
        target: &Reached,
        (name, gift): (&str, Gift),
        said: Option<String>,
    ) {
        let held = note.holds(&target.machine).is_some_and(Value::is_object);
        note.machines
            .retain(|(reached, _)| reached.machine != target.machine);
        self.leave_out(here.at, target, (name, gift), said, held);
    }

    /// Asks `target` nothing more, for an hour from `at`, of Joel's
    /// stop on everything kept under `name`: the machine itself
    /// answered that `gift` of it isn't for it, in `said`, as one
    /// made anew under a name that held a copy does, so it is taken
    /// as holding nothing the carrier gave, and what it takes by a run
    /// is the press's to ask ([`Carrier::press_later`]). It answered,
    /// so it waits on nothing either. It is kept for the
    /// journal ([`Carrier::take_left_out`]), with whether it was
    /// noted as holding a copy it took from here (`held`).
    pub(super) fn leave_out(
        &mut self,
        at: u64,
        target: &Reached,
        (name, gift): (&str, Gift),
        said: Option<String>,
        held: bool,
    ) {
        let asked = (target.machine.clone(), name.to_owned());
        self.unasked.insert(asked, at);
        self.again.remove(&target.machine);
        self.left_out.push(LeftOut {
            name: name.to_owned(),
            machine: target.machine.clone(),
            realm: target.realm.clone(),
            gift,
            said,
            held,
        });
    }

    /// Each machine left out of a stop on everything since this was
    /// last asked, for the journal to tell once.
    pub fn take_left_out(&mut self) -> Vec<LeftOut> {
        std::mem::take(&mut self.left_out)
    }

    /// Lets each machine left out be asked again: of a stop kept here
    /// no longer, `stops` being those that are, and an hour after it
    /// was left out, read at `at` and no later than that.
    pub(super) fn ask_again(&mut self, stops: &[(String, Value)], at: u64) {
        self.unasked.retain(|(_, name), left_at| {
            *left_at = (*left_at).min(at);
            stops.iter().any(|(kept, _)| kept == name) && at < left_at.saturating_add(AGAIN_MOST_MS)
        });
    }
}
