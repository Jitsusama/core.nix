//! Every live stop a reader keeps here, held on each other machine running
//! agents too, so a stop said in Slack or on GitHub refuses and parks the
//! sessions there as it does here: each machine's write guard reads only
//! its own stops folder, and the readers run on this machine alone.
//!
//! What a machine was last given is kept under `carried/`, one file for
//! each stop (`note.rs`), so a stop is written there once, and again only when its
//! record here changes: when Joel resumes, narrows or widens it, or
//! presses Stop over it once resumed. A stop standing goes to each
//! machine mycelium lists a session on, and to the
//! machines the plan names, so a machine that starts a session while it
//! stands is given it too. Whatever follows (a resume, a narrowing, a
//! widening) goes to each machine that may hold the stop, one whose give
//! failed included, since a run can fail after its script wrote the stop
//! there; one that never held it is given nothing. A stop no longer kept
//! here, such as one read from an answer that couldn't be read, forgotten
//! once the answer could be, is ended on each machine given it: kept as
//! resumed by a machine's node, and taken away where a run holds it.
//! Only a record the machine says isn't there is kept no longer: one
//! torn by a power loss keeps its copies, nobody having resumed it,
//! and so does every stop while the stops' folder can't be looked
//! in, as one a file stands in the place of. A folder that is gone
//! holds no record, so each stop noted is kept no longer.
//! The machines lacking a stop are given it sixteen at a time
//! (src/pause/system.rs): each lot's nodes are asked together, and
//! then, together, the runs of those the act isn't for (`node.rs`).
//! So one that doesn't answer holds its lot up by a limit for each of
//! the two at most, and a later lot by as much; a machine that takes
//! the run waits out the slowest node of its own lot, and the slowest
//! run of a machine in it known to take one, until it is
//! known to take one, and is asked its run beside the lot's acts from
//! then on, until a run there fails or this daemon starts again. A
//! machine that couldn't take what it was given is tried again after a
//! minute, never sooner, for every stop at once; where the failure was
//! one stop's alone, as below, only that stop waits.
//!
//! A resume or an end it couldn't take because the run never ran there,
//! or the act asked of its node never reached it (`node.rs`),
//! waits twice as long each time it fails so again, up to an hour, until
//! the machine takes something: so a machine out of reach costs a run an
//! hour, however many resumes and ends it is owed, not a run a minute
//! forever. The resumes and ends it has failed share that one wait: when
//! it ends, the resumes are tried before the ends, each in name order,
//! and once one lands the rest follow in the same look. One it has never
//! failed waits only the minute, once, so a resume Joel says now reaches
//! a laptop that wakes within a minute though an older one waits out its
//! hour; failing, it joins the wait. A failure counts from when the give
//! it was in answered, read once its last lot has answered or been
//! killed, not from when the look began, since a look runs its lots one
//! after another, each up to its limit. On 5 Dec, the resumes of three
//! stops owed to 38 cloud rooms gone for a week cost 38 runs a minute,
//! each one a run mycelium's node had to answer. A standing stop never
//! waits past the minute, however long a machine has failed, unless a
//! standing stop given before it keeps failing there each minute: a
//! machine back in reach that lacks one runs agents its guard doesn't
//! stop, which is the harm pineapple is for, where one that lacks a
//! resume only stays stopped. So
//! the stops that stand are given first in each look, since a machine is
//! given nothing more in a look once it fails as a machine, and a stop's
//! failures, a minute apart, don't grow the wait for a resume. Nothing is
//! given within the minute after such a failure, so a stop whose run was killed
//! here but may still land there is never followed by its own resume or
//! end sooner than it would have been before. A run that couldn't start
//! here holds only that stop back from each machine, for the minute,
//! since nothing was sent and nothing can land: a stop whose record is
//! too long to pass to `sh -c` fails so for every machine that takes
//! the run, and holding the machines would keep every later stop from
//! them too. A record a machine's node refused is held back the same
//! way, alone: the node answered, of that record, and a refusal may
//! last, as of a copy sent before the one it holds, where the note of
//! what was sent is lost and the clock here is behind it. A node whose
//! folder is full of stops that stand
//! refuses each stop after them so, every one held alone and asked
//! again each minute, until one of those it holds is resumed. What a give
//! that landed couldn't note, as on a full disk, is kept in memory in
//! the note's place and written at each look until it can be, so no
//! machine that took a stop is given it again. Joel's row reads the
//! note, so until the note is written it may name a machine that has
//! since taken the stop, or miss one that hasn't. A failure stamped later
//! than the clock now reads, as after the clock was stepped back, is read
//! as failing now, at each look and at a restart alike: a standing stop
//! waits at most its minute from now, never the step, and a resume or an
//! end keeps how long its wait had grown and counts it whole from now, so
//! it may wait up to twice that once, but a machine gone a week isn't
//! tried at once. A clock that comes forward again then shortens each
//! such wait by the step, so each the step outlasts is tried at once. A
//! failure within a look is
//! stamped no earlier than the look began, so a clock stepped back while
//! a lot runs can't free a machine that just failed for the rest of it.
//! A failure here, or of a run that began there, waits a minute and
//! shortens the shared wait back to it: mycelium's client ends 1, not the
//! 255 of a run that never ran, when it can't reach this machine's node (a
//! connect error, its `run_once`, is returned as an error, not a code, in
//! mycelium's src/main.rs at 9401d6adc), so an outage of this machine's
//! own mycelium doesn't hold every machine back for an hour once it ends.
//! A node's refusal, of a stop as of a resume or an end, shortens the
//! shared wait to the minute too, the machine having answered, though
//! it holds the machine back from nothing else.
//! An act asked of a node is built to end 1 there too, by its owners'
//! word on 10 Dec, never the 69 of one that reached no machine.
//! This machine cut off from the others while its node runs is another
//! matter: its node says each is nowhere, as it says of a room gone, so
//! their resumes back off as if each were.
//! Still, a dead machine lacking a standing stop costs a run a minute for
//! as long as the stop stands, the price of a stop landing in time. A
//! machine is never given up on, since
//! mycelium says a laptop asleep is nowhere just as it says a room gone
//! is, and a laptop that wakes still holds the stop until it's given the
//! resume. How long each waits is kept in the state folder, so a restart
//! takes each wait up where it stood: on 6 Dec, with a switch restarting
//! pineapple every 20 minutes or so, each restart began the doubling again
//! from a minute, and a wait never grew past 32 minutes.
//!
//! A stop is kept there under the same file name as here, never its id:
//! a stop read from an answer that couldn't be read is kept apart from
//! the stop of the same message (src/bin/pineapple-slack/round.rs), and
//! keeping both apart here keeps them apart there. Each copy names the
//! machine whose reader heard it in `carried_from`, and a copy is never
//! carried on, so only the machine whose reader heard a stop carries it.
//! A stop in shadow refuses nothing, so it isn't carried. Joel's stop
//! on everything reaches the other machines through its own steps, with
//! its starts, once, at its press; a machine the press didn't reach is
//! given it here, by its node's act alone (`every.rs`).
//!
//! A machine whose agents can't write its stops folder is given a stop
//! by its own node, which each machine not known to take a run is
//! asked first (`node.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::reach::{self, Reached};
use super::{Plan, Runs, quoted};

mod every;
mod kept;
mod look;
pub(super) mod node;
mod note;
mod waits;

use kept::{gone, kept_no_longer, live, stands};
pub use look::Looking;
use node::Act;
pub use node::copy;
use note::Note;
pub use note::unreached;
pub use waits::WAITS;
use waits::Waiting;

/// The folder under the state folder where what each machine was given
/// is kept.
pub const CARRIED: &str = "carried";

/// How long a machine that couldn't take a stop waits to be tried again
/// the first time, in milliseconds, and the longest it waits to be given
/// a standing stop; each time a run never runs there after, it waits
/// twice as long for a resume or an end.
pub const AGAIN_MS: u64 = 60_000;

/// The longest a machine that keeps failing waits to be given a resume or
/// an end, an hour, in milliseconds: a laptop back from sleep is given its
/// resume within the hour, and a machine gone costs a run an hour for
/// them.
pub const AGAIN_MOST_MS: u64 = 3_600_000;

/// What a machine is given of a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    /// The stop, standing.
    Stop,
    /// The stop, resumed.
    Resume,
    /// The stop's end, since it is no longer kept here: a resumed
    /// copy kept by a machine's node, or the copy a run wrote taken
    /// away.
    Removal,
}

impl Gift {
    /// What is given, as a journal line says it before the stop's name.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::Stop => "the stop",
            Self::Resume => "the resume of",
            Self::Removal => "the end of",
        }
    }
}

/// A stop given to a machine, or tried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    /// The stop's file name here, without `.json`.
    pub name: String,
    /// The machine, by mycelium's name.
    pub machine: String,
    /// What it was given.
    pub gift: Gift,
    /// Why it couldn't be given, said plainly; none when it was.
    pub failed: Option<String>,
}

/// Gives each machine the stops it lacks, remembering when to try again a
/// machine that couldn't take one.
#[derive(Debug, Default)]
pub struct Carrier {
    /// When each machine that couldn't take what it was given last
    /// failed, and how long it waits for a resume or an end, by its name.
    again: BTreeMap<String, Waiting>,
    /// The waits as the state folder last kept them, so an unchanged one
    /// isn't written again at each look.
    on_disk: BTreeMap<String, Waiting>,
    /// When each stop, by machine and name, last couldn't start here for
    /// that machine or was refused by its node, in milliseconds: it
    /// alone is held back from that machine for the minute after. Kept
    /// in memory only, since a restart
    /// trying each once more costs a run a machine.
    alone: BTreeMap<(String, String), u64>,
    /// What is noted of each stop whose note couldn't be written, by
    /// the stop's name, as it would have been noted: no machine for
    /// one that couldn't be forgotten. It stands for the note until the
    /// note can be written. Kept in memory only: a restart gives a
    /// standing stop once more to each machine listed then, but a resume
    /// or an end that a machine the note doesn't name hadn't yet taken,
    /// as a laptop asleep, is never given it, as before any memory was
    /// kept. The journal's line from before the restart is the only
    /// record of it.
    unwritten: BTreeMap<String, Note>,
    /// The machines known to take a run rather than an act of their
    /// node, each asked its run at once (`node.rs`).
    takers: node::Takers,
    /// Each machine, beside the name of one of Joel's stops on
    /// everything kept here still, whose node was asked to keep that
    /// stop and answered that the act isn't for it: it is asked
    /// nothing more of the stop, which is run nowhere (`every.rs`).
    /// Kept in memory only, since a restart asking each once more
    /// costs an ask a machine.
    unasked: BTreeSet<(String, String)>,
}

/// Why a machine couldn't take what it was given: said plainly, whether
/// mycelium never ran it there at all, or never put the act to its
/// node, as on a machine out of reach,
/// rather than failing here or once it began, and whether the failure
/// is this stop's alone and not its machine's: it couldn't even start
/// here, so nothing was sent, or the machine's node refused the record,
/// which is said apart, since a node that refused did answer.
pub(super) struct Failed {
    pub(super) why: String,
    never_ran: bool,
    alone: bool,
    refused: bool,
}

impl Failed {
    /// Whether what was asked may have landed there all the same, so
    /// that its undoing is owed: not where mycelium never ran it or put
    /// it to no node, nor where the failure is the stop's alone, which
    /// leaves there what was there. What that is can't be said here of
    /// an end a node refused, which its caller notes so (`take_away`).
    pub(super) fn may_have_landed(&self) -> bool {
        !(self.never_ran || self.alone)
    }
}

/// Where a look of the carrier stands: the plan, the state folder, this
/// machine's name and the time, in milliseconds.
#[derive(Clone, Copy)]
struct Here<'a> {
    plan: &'a Plan,
    state: &'a Path,
    host: &'a str,
    at: u64,
}

impl Carrier {
    /// Gives each other machine, from `host`, every live stop under
    /// `state` as its record stands now, and the end of each it was given
    /// that is kept here no longer, at `at` in milliseconds; answers each
    /// it gave or tried, and why mycelium couldn't list the machines
    /// running sessions when it couldn't.
    pub fn carry(
        &mut self,
        plan: &Plan,
        state: &Path,
        host: &str,
        at: u64,
        runs: &mut dyn Runs,
    ) -> (Vec<Carried>, Vec<String>) {
        let stops = live(&state.join("stops"));
        let mut gone = gone(state);
        // A stop whose note couldn't be written is taken away as one
        // noted is, once it is kept here no longer.
        let unwritten: Vec<String> = self
            .unwritten
            .keys()
            .filter(|name| !gone.contains(name) && kept_no_longer(&state.join("stops"), name))
            .cloned()
            .collect();
        gone.extend(unwritten);
        gone.sort();
        let mut listing = Vec::new();
        if plan.mycelium.is_none() || (stops.is_empty() && gone.is_empty()) {
            return (Vec::new(), listing);
        }
        let machines = if stops.iter().any(|(_, record)| stands(record)) {
            reach::others(plan, host, runs, &mut listing)
        } else {
            Vec::new()
        };
        let here = Here {
            plan,
            state,
            host,
            at,
        };
        // The stops that stand go first, so where a failure holds a
        // machine back from the rest of a look, its one try goes to the
        // gift whose lateness leaves agents running.
        let mut stops = stops;
        stops.sort_by_key(|(_, record)| !stands(record));
        self.read_as_now(at);
        // A stop held back from one machine alone is let go once its
        // minute is out.
        self.alone
            .retain(|_, failed_at| at < failed_at.saturating_add(AGAIN_MS));
        self.unasked
            .retain(|(_, name)| stops.iter().any(|(kept, _)| kept == name));
        let mut carried = Vec::new();
        for (name, record) in &stops {
            carried.extend(self.give_each(here, runs, name, record, &machines));
        }
        for name in &gone {
            carried.extend(self.take_away(here, runs, name));
        }
        (carried, listing)
    }

    /// When `machine`, which couldn't take what it was given, may be tried
    /// again with `gift` of the stop kept under `name`, in milliseconds: a
    /// minute after it last failed anything for a standing stop, or for a
    /// resume or an end it has never failed there, and for one it has
    /// failed that minute or the shared wait, whichever ends later, and
    /// at least a minute after the stop last couldn't start here for it
    /// or was refused by its node;
    /// none once it has taken one, or before it ever failed.
    #[must_use]
    pub fn again_at(&self, machine: &str, gift: Gift, name: &str) -> Option<u64> {
        let waits = self.again.get(machine).map(|waiting| {
            let minute = waiting.failed_at.saturating_add(AGAIN_MS);
            if gift == Gift::Stop || !waiting.tried.contains(name) {
                return minute;
            }
            minute.max(waiting.backed_from.saturating_add(waiting.wait))
        });
        let alone = self
            .alone_at(machine, name)
            .map(|failed_at| failed_at.saturating_add(AGAIN_MS));
        waits.max(alone)
    }

    /// How long after its last failure `machine` is tried again with
    /// `gift` of the stop kept under `name`, in milliseconds, as a journal
    /// line says it; none as [`Carrier::again_at`] gives none.
    #[must_use]
    pub fn again_in(&self, machine: &str, gift: Gift, name: &str) -> Option<u64> {
        let until = self.again_at(machine, gift, name)?;
        let failed_at = self
            .again
            .get(machine)
            .map(|waiting| waiting.failed_at)
            .max(self.alone_at(machine, name))?;
        Some(until.saturating_sub(failed_at))
    }

    /// When the stop kept under `name` last failed alone for `machine`,
    /// one that couldn't start here for it or that its node refused, in
    /// milliseconds; none where it never did.
    fn alone_at(&self, machine: &str, name: &str) -> Option<u64> {
        self.alone
            .get(&(machine.to_owned(), name.to_owned()))
            .copied()
    }

    /// Whether `machine` couldn't take what it was given and is still
    /// waiting out how long it waits for `gift` of `name`. Every gift
    /// waits at least the minute after its last failure, so a machine
    /// that failed in this look is given nothing more in it, but for a
    /// failure that was one stop's alone, which holds back that stop.
    fn waits(&self, machine: &str, at: u64, gift: Gift, name: &str) -> bool {
        self.again_at(machine, gift, name)
            .is_some_and(|until| at < until)
    }

    /// Reads each failure stamped later than `at`, as after the clock was
    /// stepped back, as failing at `at`, so the step costs each wait at
    /// most its own length from now rather than the step, and a wait keeps
    /// how long it had grown.
    fn read_as_now(&mut self, at: u64) {
        for waiting in self.again.values_mut() {
            waiting.failed_at = waiting.failed_at.min(at);
            waiting.backed_from = waiting.backed_from.min(at);
        }
        for failed_at in self.alone.values_mut() {
            *failed_at = (*failed_at).min(at);
        }
    }

    /// Holds the stop kept under `name` back from `machine` alone for the
    /// minute after `at`, leaving every other stop free to reach it. A
    /// stop is tried only once its hold is let go, so none stands here to
    /// keep.
    fn hold_alone(&mut self, machine: &str, name: &str, at: u64) {
        self.alone.insert((machine.to_owned(), name.to_owned()), at);
    }

    /// What is noted of the stop kept under `name`: under `state`, or
    /// as it would have been where that couldn't be written. Its
    /// latest copy is read as sent no sooner than the latest its press
    /// put, where it is Joel's stop on everything (`every.rs`).
    fn given(&self, state: &Path, name: &str) -> Note {
        let mut note = self
            .unwritten
            .get(name)
            .cloned()
            .unwrap_or_else(|| Note::read(state, name));
        note.sent = note.sent.max(every::floor(state, name));
        note
    }

    /// Notes, before the stop kept under `name`, or its end, is put to
    /// `lacking`, each of them `note` doesn't name, as one asked,
    /// which may hold it, and when its next copy says it was sent: no
    /// sooner than now, and later than the last put for it, whatever
    /// the clock reads (`note.rs`). A note that can't be written is
    /// unsaid here: the give's own note, written once it has answered,
    /// says so and is kept in memory in its place.
    fn owed(here: Here<'_>, runs: &dyn Runs, name: &str, note: &mut Note, lacking: &[Reached]) {
        if lacking.is_empty() {
            return;
        }
        for target in lacking {
            if note.holds(&target.machine).is_none() {
                note.machines.push((target.clone(), note::asking()));
            }
        }
        note.sent = reach::now_from(runs, here.at).max(note.sent.saturating_add(1));
        let _ = note.keep(here.state, name);
    }

    /// Keeps `noted`, what writing `held` for the stop kept under `name`
    /// came to: forgotten in memory once it was written, and kept in its
    /// place while it can't be; answers the line saying it couldn't.
    fn noted(
        &mut self,
        name: &str,
        gift: Gift,
        held: Note,
        noted: &io::Result<()>,
    ) -> Option<Carried> {
        match noted {
            Ok(()) => {
                self.unwritten.remove(name);
                None
            }
            Err(error) => {
                self.unwritten.insert(name.to_owned(), held);
                Some(note::unnoted(name, gift, error))
            }
        }
    }

    /// Notes whether `machine` took `gift` of the stop kept under `name`,
    /// the give it was in answering at `at`. One that didn't waits a
    /// minute for a stop. For a resume or an end the machine's resumes and
    /// ends wait a minute too, from `at`, or, where the run never ran
    /// there or the act never reached it, twice as long as they waited
    /// last when this one had failed before, and as long as they did
    /// when it hadn't, up to an hour; a stop its machine failed leaves
    /// the wait as it was, since a stop is tried each minute and would
    /// double it sixty times an hour. One that took anything is in
    /// reach, so it waits on nothing, and one that couldn't start here,
    /// or that the machine's node refused, holds back only this stop
    /// from it, for the minute; a refusal, its node's own answer, shows
    /// the machine in reach besides, so whatever was refused, a stop as
    /// much as a resume or an end, it cuts a wait the machine's resumes
    /// and ends had grown back to the minute, counted as before from
    /// when one of them last failed, so one owed since longer goes at
    /// once. `at` is never earlier than the look began, and
    /// [`Carrier::read_as_now`] leaves no stamp from an earlier look later
    /// than that, while a machine that failed earlier in this look waits
    /// out the minute from then, so it isn't tried again before the next
    /// look reads its stamp as now: a failure never moves a stamp back.
    /// The later of the two is kept all the same, so that holds should a
    /// stamp ever come from elsewhere.
    fn took(&mut self, machine: &str, at: u64, gift: Gift, name: &str, failed: Option<&Failed>) {
        let Some(failed) = failed else {
            self.again.remove(machine);
            return;
        };
        if failed.alone {
            self.hold_alone(machine, name, at);
            if failed.refused
                && let Some(waiting) = self.again.get_mut(machine)
            {
                waiting.wait = AGAIN_MS;
            }
            return;
        }
        let waiting = self.held(machine, at);
        if gift == Gift::Stop {
            return;
        }
        waiting.wait = if !failed.never_ran || waiting.tried.is_empty() {
            AGAIN_MS
        } else if waiting.tried.contains(name) {
            waiting.wait.saturating_mul(2).min(AGAIN_MOST_MS)
        } else {
            waiting.wait
        };
        waiting.backed_from = waiting.backed_from.max(at);
        waiting.tried.insert(name.to_owned());
    }

    /// Holds `machine` the minute after `at`, as after any failure there,
    /// and answers how it waits.
    fn held(&mut self, machine: &str, at: u64) -> &mut Waiting {
        let waiting = self
            .again
            .entry(machine.to_owned())
            .or_insert_with(|| Waiting {
                failed_at: at,
                backed_from: at,
                wait: AGAIN_MS,
                tried: BTreeSet::new(),
            });
        waiting.failed_at = waiting.failed_at.max(at);
        waiting
    }

    /// Gives the stop `record`, kept here under `name`, to each machine
    /// lacking it as it stands: each of `machines` while it stands, and
    /// each that may hold it already, whatever it has become.
    fn give_each(
        &mut self,
        here: Here<'_>,
        runs: &mut dyn Runs,
        name: &str,
        record: &Value,
        machines: &[Reached],
    ) -> Vec<Carried> {
        let mut note = self.given(here.state, name);
        let held = note.machines.iter();
        let mut targets: Vec<Reached> = held.map(|(reached, _)| reached.clone()).collect();
        if stands(record) {
            targets.extend(self.reached(here.state, name, machines));
        }
        let gift = if stands(record) {
            Gift::Stop
        } else {
            Gift::Resume
        };
        let lacking: Vec<Reached> = one_each(&targets)
            .into_iter()
            .filter(|target| {
                note.holds(&target.machine) != Some(record)
                    && !self.waits(&target.machine, here.at, gift, name)
            })
            .collect();
        Self::owed(here, runs, name, &mut note, &lacking);
        let kept = (name, Act::Keep(record));
        let answers = self.put(here, runs, &lacking, kept, &mut note.sent);
        let answered = answered_at(here, runs);
        let mut carried = Vec::new();
        // Whether the note changed with no line to say so.
        let mut waiting = false;
        let asked = note::asking();
        for target in one_each(&targets) {
            if !self.waits(&target.machine, here.at, gift, name) {
                continue;
            }
            // A machine waiting to be tried again after another stop
            // is noted as lacking this one too, so Joel's row names it
            // until it takes it: one the note doesn't name, and one a
            // give that was cut off left noted as asked, of which no
            // more is known.
            let named = &target.machine;
            let mut noted = note.machines.iter_mut();
            match noted.find(|(one, _)| one.machine == *named) {
                None => note.machines.push((target.clone(), Value::Null)),
                Some((_, holds)) if *holds == asked => *holds = Value::Null,
                Some(_) => continue,
            }
            waiting = true;
        }
        for (target, answer) in lacking.into_iter().zip(answers) {
            let failed = match answer {
                Ok(true) => None,
                Ok(false) => {
                    self.left_out(&mut note, &target.machine, name);
                    waiting = true;
                    continue;
                }
                Err(failed) => Some(failed),
            };
            self.took(&target.machine, answered, gift, name, failed.as_ref());
            let failed = failed.map(|failed| failed.why);
            // One that answered it couldn't may still have written it, so it
            // is noted as holding something no record equals, given again
            // and given whatever follows.
            let holds = if failed.is_none() {
                record.clone()
            } else {
                Value::Null
            };
            note.machines
                .retain(|(reached, _)| reached.machine != target.machine);
            note.machines.push((target.clone(), holds));
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                gift,
                failed,
            });
        }
        if waiting || !carried.is_empty() || self.unwritten.contains_key(name) {
            // With no machine left to name, as where each asked said
            // the act isn't for it, there is nothing to note.
            let noted = if note.machines.is_empty() {
                note::forget(here.state, name)
            } else {
                note.keep(here.state, name)
            };
            carried.extend(self.noted(name, gift, note, &noted));
        }
        carried
    }

    /// Ends the stop kept under `name` on each machine it was given to,
    /// since it is kept here no longer, and forgets each machine that
    /// took its end: a node keeps a bare copy that says it was resumed,
    /// sent later than the last copy put for the stop and noted so
    /// before it is put, as a stop's is, and a machine that takes a
    /// run has the copy it was given taken away.
    fn take_away(&mut self, here: Here<'_>, runs: &mut dyn Runs, name: &str) -> Vec<Carried> {
        let mut note = self.given(here.state, name);
        let (mut kept, taking): (Vec<_>, Vec<_>) = note
            .machines
            .iter()
            .cloned()
            .partition(|(target, _)| self.waits(&target.machine, here.at, Gift::Removal, name));
        let targets: Vec<Reached> = taking.iter().map(|(target, _)| target.clone()).collect();
        // Until its end answers, each is noted as asked, holding the
        // stop or its end: the same record kept here again is then
        // given there anew, where the note took its write.
        for (target, holds) in &mut note.machines {
            if targets.iter().any(|one| one.machine == target.machine) {
                *holds = note::asking();
            }
        }
        // A stop heard again while a machine is owed this end is so sent
        // after it, whatever the clock reads, where the note took its write.
        Self::owed(here, runs, name, &mut note, &targets);
        let mut sent = note.sent;
        let ended = (name, Act::End(here.host, here.at));
        let answers = self.put(here, runs, &targets, ended, &mut sent);
        let answered = answered_at(here, runs);
        let mut carried = Vec::new();
        // Whether a machine is forgotten with no line to say so, its
        // node having said the act isn't for it.
        let mut unsaid = false;
        for ((target, holds), answer) in taking.into_iter().zip(answers) {
            let failed = match answer {
                Ok(true) => None,
                Ok(false) => {
                    self.again.remove(&target.machine);
                    unsaid = true;
                    continue;
                }
                Err(failed) => Some(failed),
            };
            self.took(
                &target.machine,
                answered,
                Gift::Removal,
                name,
                failed.as_ref(),
            );
            if let Some(failed) = &failed {
                // An end that may have landed leaves its machine holding the
                // stop or its end; one its node refused leaves there what was
                // there, which the note can't say (the stop, a later copy or
                // none); one never sent leaves what it held.
                let held = if failed.may_have_landed() || failed.refused {
                    Value::Null
                } else {
                    holds
                };
                kept.push((target.clone(), held));
            }
            let failed = failed.map(|failed| failed.why);
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                gift: Gift::Removal,
                failed,
            });
        }
        if carried.is_empty() && !unsaid && !self.unwritten.contains_key(name) {
            return carried;
        }
        let kept = Note {
            machines: kept,
            sent,
        };
        let noted = if kept.machines.is_empty() {
            note::forget(here.state, name)
        } else {
            kept.keep(here.state, name)
        };
        carried.extend(self.noted(name, Gift::Removal, kept, &noted));
        carried
    }
}

/// The script a machine runs to hold the stop `record` under `name`, given
/// it from the machine `from`: the record written whole beside its stops
/// and renamed into place, so its guard never reads half of one, naming
/// in `carried_from` the machine whose reader heard it. It and its
/// folder are synced behind the script once it is in place, as
/// `stop.sh` syncs its own, for its reasons and within its limits:
/// waited for by nothing, and kept all the same, unsaid, where there
/// is no sync or it fails.
#[must_use]
pub fn script(name: &str, record: &Value, from: &str) -> String {
    let mut copy = record.clone();
    copy["carried_from"] = json!(from);
    format!(
        "set -e\n\
         echo '{begun}' >&2\n\
         d=\"${{XDG_STATE_HOME:-$HOME/.local/state}}/pineapple/stops\"\n\
         mkdir -p \"$d\"\n\
         printf '%s\\n' {record} > \"$d/{name}.new\"\n\
         mv \"$d/{name}.new\" \"$d/{name}.json\"\n\
         sync \"$d/{name}.json\" \"$d\" >/dev/null 2>&1 </dev/null &\n",
        begun = reach::BEGUN,
        record = quoted(&copy.to_string()),
    )
}

/// The script a machine runs to drop the stop it was given under `name`:
/// only a copy that names where it was carried from, never a stop of its
/// own reader's. The folder is synced behind the script, as [`script`]
/// syncs what it writes and within the same limits: a copy a power
/// loss put back would stand there with nothing here left to take it
/// away, what each machine holds being forgotten once its end lands.
/// It is synced whether or not this run dropped the copy, so an end
/// sent again, after a run cut off between its drop and its sync,
/// still asks for the drop to be kept.
#[must_use]
pub fn taken_away(name: &str) -> String {
    format!(
        "set -e\n\
         echo '{begun}' >&2\n\
         d=\"${{XDG_STATE_HOME:-$HOME/.local/state}}/pineapple/stops\"\n\
         f=\"$d/{name}.json\"\n\
         if grep -q '\"carried_from\"' \"$f\" 2>/dev/null; then\n\
         rm -f \"$f\"\n\
         fi\n\
         sync \"$d\" >/dev/null 2>&1 </dev/null &\n",
        begun = reach::BEGUN,
    )
}

/// When a give answered, as the clock reads once it has, but never before
/// the look began: every hold in a look is read against its start, so a
/// failure stamped earlier, as when the clock is stepped back while a lot
/// runs, would leave its machine free for the rest of the look. The next
/// look's [`Carrier::read_as_now`] brings it back if it reads later.
fn answered_at(here: Here<'_>, runs: &dyn Runs) -> u64 {
    runs.now_ms().unwrap_or(here.at).max(here.at)
}

/// Each machine once, as first found, since a machine keeps one stops
/// folder however many realms it joins.
fn one_each(machines: &[Reached]) -> Vec<Reached> {
    let mut each: Vec<Reached> = Vec::new();
    for machine in machines {
        if !each.iter().any(|one| one.machine == machine.machine) {
            each.push(machine.clone());
        }
    }
    each
}
