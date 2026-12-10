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
//! isn't for it, or that a mycelium from before the act stands
//! before, is noted as holding nothing of the carrier's, as is one
//! known to take a run, and the press is had to ask it instead, by
//! its own road and in its own record (src/pause/later.rs): one of
//! Joel's own that was asleep at the press is stopped once it is
//! listed, and resumed by the press's resume. Where that road fails
//! it is tried again each minute while the stop stands; a machine it
//! failed on where the stop may have landed is the press's by its
//! record from then, and only the daemon that asked it asks it again.
//!
//! Each machine the press's record names as asked is left to the
//! press, and to its resume (src/pause/undoing.rs), so no machine is
//! asked the stop by both. One the record names as not asked, the
//! press having reached no node of it, is given the stop here; the
//! press's resume is tried there once all the same, and the node
//! orders the two roads' copies by when each says it was sent. So the
//! carrier stamps none sooner than the press's record says its latest
//! was, which each try of the resume notes back: a resume by either
//! road follows whatever the other put before it. Before the press has
//! noted its machines, or where it couldn't, the carrier asks each
//! machine's node too, and a node asked by both keeps the same record
//! twice.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::super::reach::{self, Reached};
use super::super::{AT_ONCE, PAUSED, Runs, later, unstarted};
use super::node::{self, Act, Answer};
use super::note::Note;
use super::{Carried, Carrier, Failed, Gift, Here, answered_at};

/// How the ids Joel's stop on everything goes by begin
/// (src/pause/mod.rs).
const STOP_ALL: &str = "stop-all-";

/// Whether the stop kept under `name` is one of Joel's on everything.
pub(super) fn is(name: &str) -> bool {
    name.starts_with(STOP_ALL)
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

/// The machines the press of the stop kept under `name` holds as
/// asked, so that the stop and its resume there are the press's.
fn left_to_press(state: &Path, name: &str) -> BTreeSet<String> {
    let pressed = pressed(state, name).unwrap_or_default();
    pressed["machines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Reached::from_kept)
        .filter(|one| one.asked)
        .map(|one| one.machine)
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
/// kept the copy, false where the act isn't for the machine. The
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
) -> Vec<Result<bool, Failed>> {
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
                Answer::Done => Ok(true),
                Answer::Unkept(..) => Ok(false),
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
    /// press holds as asked, none whose node said the act isn't for it
    /// and none known to take a run.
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
                        .contains(&(one.machine.clone(), name.to_owned()))
                    && !runs(&one.machine)
            })
            .cloned()
            .collect()
    }

    /// Asks each machine `at` names for `act` on the stop kept under
    /// `name`, of its node and then by a run where the act isn't for
    /// it (`node.rs`), and answers whether each holds what was asked:
    /// false only of Joel's stop on everything, which the carrier
    /// runs nowhere, where the act isn't for the machine.
    pub(super) fn put(
        &mut self,
        here: Here<'_>,
        runs: &mut dyn Runs,
        at: &[Reached],
        (name, act): (&str, Act<'_>),
        sent: &mut u64,
    ) -> Vec<Result<bool, Failed>> {
        match &here.plan.mycelium {
            Some(mycelium) if is(name) => give(here, runs, mycelium, at, (name, act), sent),
            _ => node::give(here, runs, at, name, act, &mut self.takers, sent)
                .into_iter()
                .map(|answer| answer.map(|()| true))
                .collect(),
        }
    }

    /// Has the press of Joel's stop on everything kept under `name`
    /// asked of each of `machines` that takes it by a run alone and
    /// that the press doesn't hold as asked, by the press's own road
    /// and in its record (src/pause/later.rs), which asks only while
    /// the stop stands: one known to take a run, and one whose node
    /// answered that the act isn't for it. One the road failed on
    /// where the stop may have landed is asked again though the press
    /// holds it by then. Each is asked as it is listed, in that realm,
    /// one after another, since each is asked under the pause folder's
    /// lock; one that fails waits the minute as after any failure.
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
            let run_alone = self.unasked.contains(&key)
                || self.takers.iter().any(|(_, known)| *known == one.machine);
            let owed =
                self.pressing.contains(&key) || (run_alone && !pressed.contains(&one.machine));
            if !owed || self.waits(&one.machine, here.at, Gift::Stop, name) {
                continue;
            }
            let asked = later::asked(here.plan, here.state, name, one, runs);
            let answered = answered_at(here, runs);
            let failed = match asked {
                Ok(None) => continue,
                Ok(Some(took)) if took.failed.is_empty() => None,
                Ok(Some(took)) => {
                    if took.reached {
                        self.pressing.insert(key.clone());
                    }
                    Some(took.failed.join("; "))
                }
                Err(error) => Some(format!(
                    "couldn't hold the pause's folder to ask it to stop: {error}"
                )),
            };
            if failed.is_some() {
                self.held(&one.machine, answered);
            } else {
                self.pressing.remove(&key);
                self.took(&one.machine, answered, Gift::Stop, name, None);
            }
            carried.push(Carried {
                name: name.to_owned(),
                machine: one.machine.clone(),
                gift: Gift::Stop,
                failed,
            });
        }
        carried
    }

    /// Leaves `machine` out of what is noted in `note` of Joel's stop
    /// on everything kept under `name`, and asks it nothing more of
    /// it by its node: that answered that the act isn't for it, so it
    /// holds nothing the carrier gave, and what it takes by a run is
    /// the press's to ask ([`Carrier::press_later`]).
    pub(super) fn left_out(&mut self, note: &mut Note, machine: &str, name: &str) {
        note.machines
            .retain(|(reached, _)| reached.machine != machine);
        self.unasked.insert((machine.to_owned(), name.to_owned()));
    }
}
