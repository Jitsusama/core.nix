//! Joel's own stop on everything on the machines its press didn't
//! reach. The press asks each other machine once (src/pause/beyond.rs),
//! so a machine made for agents that lists a session only after it, or
//! that no link reached then, would run agents the stop doesn't hold
//! for as long as it stands. The carrier gives such a one the stop as
//! it gives a heard stop, standing and then resumed or ended, noted
//! under `carried/` and tried again as a heard stop is, but by an act
//! of the machine's own node alone and never by a run.
//!
//! A run of a stop on everything is the press's own: on one of Joel's
//! machines it writes the record, refuses agents' starts and leaves
//! the marks its resume reads (src/pause/stop.sh), which only the
//! press's steps ask and undo. So a machine whose node says the act
//! isn't for it is asked no run: it is noted as holding nothing and
//! asked nothing more of that stop while this daemon runs. One of Joel's
//! own that the press didn't reach is stopped by nothing here, as
//! before, until a resume and a new stop.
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
//! An answer that the act isn't for the machine leaves it out for good
//! only where the machine itself said so, of what it is from ask to
//! ask: it keeps no stops folder, or takes no word of this machine's.
//! Where the mycelium here read no act, or something on the way is
//! from before it, nothing lasting is said of the machine, so that is
//! a failure like any other: told, noted, and tried again a minute on,
//! whether it was the stop, its resume or its end that was asked.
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
//! hand.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::super::beyond::HELD;
use super::super::reach::{self, Reached};
use super::super::{AT_ONCE, PAUSED, Runs, unstarted};
use super::node::{self, Act, Answer};
use super::note::Note;
use super::{Carrier, Failed, Here};

/// How the ids Joel's stop on everything goes by begin
/// (src/pause/mod.rs).
const STOP_ALL: &str = "stop-all-";

/// What is told of an answer that the act isn't for a machine which
/// says nothing lasting of it and came with no words of whose it was.
const UNSAID: &str = "the act wasn't put to its node, by an answer that says nothing lasting \
                      of the machine";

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
/// kept the copy, false where the machine itself said the act isn't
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
                Answer::Unkept(_, true) => Ok(false),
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
    /// false only of Joel's stop on everything, which is run nowhere,
    /// where the act isn't for the machine.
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

    /// Leaves `machine` out of what is noted in `note` of Joel's stop
    /// on everything kept under `name`, and asks it nothing more of
    /// it: the machine itself answered that the act isn't for it, as
    /// one made anew under a name that held a copy does, so it holds
    /// nothing of the stop and takes none by a run. It answered, so it
    /// waits on nothing either.
    pub(super) fn left_out(&mut self, note: &mut Note, machine: &str, name: &str) {
        note.machines
            .retain(|(reached, _)| reached.machine != machine);
        self.unasked.insert((machine.to_owned(), name.to_owned()));
        self.again.remove(machine);
    }
}
