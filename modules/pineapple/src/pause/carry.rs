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
//! stands is given it too, each in the realm it was found in: a name
//! two realms list is given the stop in each, and what it holds is
//! noted for each apart (`note.rs`).
//! Whatever follows (a resume, a narrowing, a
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
//! one stop's alone, as below, only that stop waits. Each wait is a
//! name's in the realm it was asked in, none for mycelium's default
//! (`waits.rs`): a name asked in two realms may be two machines, so it
//! waits in each by itself, and what it takes in one ends no wait in
//! the other.
//!
//! A resume or an end it couldn't take because the run never ran there,
//! or the act asked of its node never reached it (`node.rs`),
//! waits twice as long each time it fails so again, up to an hour, until
//! the machine takes something: so a machine out of reach costs a run an
//! hour in each realm it is asked in, however many resumes and ends it
//! is owed, not a run a minute forever. The resumes and ends it has
//! failed in a realm share that one wait: when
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
//! end sooner than it would have been before, in the realm it failed
//! in: where one machine has a node in each of two realms, the resume
//! its other realm takes within that minute may be followed by the
//! stop's late copy, which stands there until the realm that failed
//! takes the resume in its turn. A run that couldn't start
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
//! it holds the machine back from nothing else. A refused resume or
//! end is asked again each minute for as long as it is refused, and
//! its line tells the drop a person ends the stop there by, should
//! that last (`by_hand` in `node.rs`).
//! A machine that holds nothing of a stop for certain, its first give
//! having never reached its node or the machine having waited untried
//! since another stop failed there, is noted as lacking it, where
//! this daemon saw the stop begin (`note.rs`): it is owed the stop
//! while that stands, and is let go unasked at the stop's resume or
//! end, which the journal is told once that look ends, where one
//! that may hold it is asked each. No other daemon takes the note's word for it, and
//! none is noted so of Joel's stop on everything.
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
//! given it here by its node's act, and one that takes it by a run
//! alone is asked by the press's own road until it holds it
//! (`every.rs`).
//!
//! A machine whose agents can't write its stops folder is given a stop
//! by its own node, which each machine not known to take a run is
//! asked first (`node.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::reach::{self, Reached};
use super::{Plan, Runs, file_of, quoted};

mod every;
mod failed;
mod kept;
mod left;
mod look;
pub(super) mod node;
mod note;
mod passed;
mod unsure;
mod waits;

use every::Put;
pub(super) use failed::Failed;
pub(super) use kept::stands;
pub use kept::{end_owed, resume_owed};
use kept::{gone, kept_no_longer, live};
pub use left::LeftOut;
pub use look::Looking;
use node::Act;
pub use node::copy;
use note::Note;
pub use passed::PassedOver;
use waits::Waiting;
pub use waits::{Place, WAITS};

/// Each machine that lacks the stop kept under `name` beneath `state`,
/// by name, so Joel's row can say his agents there may not have
/// stopped: each that couldn't take it when last given it
/// (`note.rs`), and, of his stop on everything, each its press asked
/// that doesn't hold it and that no give here has reached since
/// (`every.rs`).
#[must_use]
pub fn unreached(state: &Path, name: &str) -> Vec<String> {
    let mut machines = note::unreached(state, name);
    machines.extend(every::lacking(state, name));
    machines.sort();
    machines.dedup();
    machines
}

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
    /// The realm it was asked in, where it was asked in one: a name
    /// is one realm's own, so the same name in two may be two
    /// machines, and one machine may take a give in one and fail it
    /// in the other.
    pub realm: Option<String>,
    /// What it was given.
    pub gift: Gift,
    /// Why it couldn't be given, said plainly; none when it was.
    pub failed: Option<String>,
    /// The drop a person ends the stop there by, where the machine's
    /// node refused its resume or its end (`by_hand` in `node.rs`);
    /// none otherwise. It is kept apart from why the give failed,
    /// which a journal line cuts where it is long.
    pub by_hand: Option<String>,
    /// Whether what failed is the carrier's note of what was given
    /// or tried, and no machine, so none is named (`unnoted` in
    /// `note.rs`). A machine that took Joel's stop on everything by
    /// the press's road, which couldn't note how it took it for want
    /// of a lock or a write (`UNNOTED` in `later.rs`), is no such
    /// one: it is said as a machine that failed, and asked again.
    pub unnoted: bool,
}

/// Gives each machine the stops it lacks, remembering when to try again a
/// machine that couldn't take one.
#[derive(Debug, Default)]
pub struct Carrier {
    /// When each machine that couldn't take what it was given last
    /// failed, and how long it waits for a resume or an end, by its
    /// name in its realm, as every wait here is kept (`waits.rs`).
    again: BTreeMap<waits::Key, Waiting>,
    /// The waits as the state folder last kept them, so an unchanged one
    /// isn't written again at each look.
    on_disk: BTreeMap<waits::Key, Waiting>,
    /// When each stop, by machine and name, last couldn't start here for
    /// that machine or was refused by its node, in milliseconds: it
    /// alone is held back from that machine for the minute after. Kept
    /// in memory only, since a restart
    /// trying each once more costs a run a machine.
    alone: BTreeMap<(waits::Key, String), u64>,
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
    /// stop and answered that the act isn't for it, and when: the
    /// carrier asks its node for no copy of the stop for the hour
    /// after, and the stop's press, where it was pressed here, is had
    /// to ask it by its own road instead, its node first at each ask
    /// (`every.rs`), each in the realm its node answered in. Kept
    /// in memory only, since a restart asking each once more costs
    /// an ask a machine.
    unasked: BTreeMap<(waits::Key, String), u64>,
    /// Each machine left out so since the journal was last told
    /// ([`Carrier::take_left_out`]).
    left_out: Vec<LeftOut>,
    /// Each machine, beside the name of one of Joel's stops on
    /// everything, whose run of it failed once its node had answered
    /// that the act isn't for it, and how long the press's road waits
    /// to ask it again (`every.rs`). Kept in memory only, since a
    /// restart asking each a minute apart again costs a run a machine
    /// for a few minutes.
    slow: BTreeMap<(waits::Key, String), every::Slow>,
    /// Each stop on everything that look after look leaves alone, the
    /// pause folder's lock being held (`passed.rs`).
    passed: passed::Passed,
    /// The stops this daemon saw begin, and where it has put each.
    begun: note::Begun,
    /// Each line the journal is told once, aside from what a look
    /// gave, since it was last told ([`Carrier::take_aside`]): of a
    /// machine let go unasked, and of one asked a stop whose records
    /// left it unsure, once it answered, that a resume undoes it.
    aside: Vec<String>,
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
        // Read ahead of what the daemon takes as begun, and handed to
        // it, so no stop is given by a look that hasn't taken it in,
        // though the folder list in part alone.
        let stops = live(&state.join("stops"));
        let read = stops.iter().map(|(name, _)| name.as_str());
        self.begun.look(state, read, &self.unwritten);
        // Before anything ends the look, so a stop kept here no longer
        // is forgotten though it was the last.
        self.ask_again(&state.join("stops"), at);
        self.passed_still(&state.join("stops"), &stops);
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
        // machine back in a realm from the rest of a look, its one try
        // there goes to the gift whose lateness leaves agents running.
        let mut stops = stops;
        stops.sort_by_key(|(_, record)| !stands(record));
        self.read_as_now(at);
        // A stop held back from one machine alone is let go once its
        // minute is out.
        self.alone
            .retain(|_, failed_at| at < failed_at.saturating_add(AGAIN_MS));
        let mut carried = Vec::new();
        for (name, record) in &stops {
            // A stop on everything whose press or resume is under way
            // is left to it this look (`every.rs`).
            if self.leaves(here, runs, (name, record), &machines, listing.is_empty()) {
                continue;
            }
            carried.extend(self.give_each(here, runs, name, record, &machines));
            carried.extend(self.press_later(here, runs, name, &machines));
        }
        for name in &gone {
            carried.extend(self.take_away(here, runs, name));
        }
        (carried, listing)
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
    /// `lacking`, each of them `note` doesn't name as one asked, each
    /// it names as lacking the stop as one that may hold it or not,
    /// which Joel's row names still, and when its next copy says it
    /// was sent: no
    /// sooner than now, and later than the last put for it, whatever
    /// the clock reads (`note.rs`). A note that can't be written is
    /// unsaid here: the give's own note, written once it has answered,
    /// says so and is kept in memory in its place.
    fn owed(here: Here<'_>, runs: &dyn Runs, name: &str, note: &mut Note, lacking: &[Reached]) {
        if lacking.is_empty() {
            return;
        }
        let lacks = note::lacking();
        for target in lacking {
            let named = |(one, _): &&mut (Reached, Value)| one.place() == target.place();
            match note.machines.iter_mut().find(named) {
                None => note.machines.push((target.clone(), note::asking())),
                Some((_, holds)) if *holds == lacks => *holds = Value::Null,
                Some(_) => {}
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
        let gift = if stands(record) {
            Gift::Stop
        } else {
            Gift::Resume
        };
        // Whether the note changed with no line of a give to say so:
        // what it says a machine lacks is taken on this daemon's own
        // word alone, and a resume owes nothing to one that does lack
        // the stop, which is let go unasked (`note.rs`).
        let mut waiting = self.vouched(&mut note, name, gift);
        let held = note.machines.iter();
        let mut targets: Vec<Reached> = held.map(|(reached, _)| reached.clone()).collect();
        if stands(record) {
            targets.extend(self.reached(here.state, name, machines));
        }
        let unheld: Vec<Reached> = one_each(&targets)
            .into_iter()
            .filter(|target| {
                note.holds(target.place()) != Some(record)
                    && !self.waits(target.place(), here.at, gift, name)
            })
            .collect();
        // Those of them a give that can't have landed leaves lacking
        // the stop for certain: nothing was put there before, which
        // only what this daemon holds in mind says (`Begun`).
        let lacks = note::lacking();
        let fresh: BTreeSet<waits::Key> = unheld
            .iter()
            .filter(|target| self.begun.unput(name, target.place()))
            .map(|target| waits::keyed(target.place()))
            .collect();
        let asked = note::asking();
        for target in one_each(&targets) {
            if !self.waits(target.place(), here.at, gift, name) {
                continue;
            }
            // A machine waiting to be tried again after another stop
            // is noted as lacking this one too, before anything is
            // put, so Joel's row names it until it takes it: one the
            // note doesn't name, never asked this stop, as lacking it
            // for certain, where this daemon saw the stop begin, and
            // one a give that was cut off left noted as asked, of
            // which no more is known, as holding it or not.
            let named = target.place();
            let unasked = if self.begun.unput(name, named) {
                lacks.clone()
            } else {
                Value::Null
            };
            let mut noted = note.machines.iter_mut();
            match noted.find(|(one, _)| one.place() == named) {
                None => note.machines.push((target.clone(), unasked)),
                Some((_, holds)) if *holds == asked => *holds = Value::Null,
                Some(_) => continue,
            }
            waiting = true;
        }
        Self::owed(here, runs, name, &mut note, &unheld);
        self.begun.put(name, &unheld);
        let kept = (name, Act::Keep(record));
        let answers = self.put(here, runs, &unheld, kept, &mut note.sent);
        let answered = answered_at(here, runs);
        let mut carried = Vec::new();
        for (target, answer) in unheld.into_iter().zip(answers) {
            let failed = match answer {
                Ok(Put::Kept) => None,
                Ok(Put::NotForIt(said)) => {
                    self.left_out((here, &mut note), &target, (name, gift), said);
                    waiting = true;
                    continue;
                }
                Err(failed) => Some(failed),
            };
            self.took(target.place(), answered, gift, name, failed.as_ref());
            // One that answered it couldn't may still have written it, so it
            // is noted as holding something no record equals, given again
            // and given whatever follows (`note::after_failing`); but for
            // a stop that can't have landed where nothing was put before,
            // which leaves its machine lacking it for certain, owed the
            // stop and nothing after it.
            let place = waits::keyed(target.place());
            let holds = match &failed {
                None => record.clone(),
                Some(failed) if failed.left_nothing() && fresh.contains(&place) => {
                    self.begun.unmade(name, target.place());
                    lacks.clone()
                }
                Some(_) => note::after_failing(note.holds(target.place())),
            };
            let by_hand = failed
                .as_ref()
                .and_then(|failed| node::by_hand(failed, gift, &target, name));
            let failed = failed.map(|failed| failed.why);
            note.machines
                .retain(|(reached, _)| reached.place() != target.place());
            note.machines.push((target.clone(), holds));
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                realm: target.realm,
                gift,
                failed,
                by_hand,
                unnoted: false,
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
        // Whether a machine is forgotten with no line of a give to
        // say so: one that lacks the stop, owed no end of it and let
        // go unasked, and one whose node said the act isn't for it.
        let mut unsaid = self.vouched(&mut note, name, Gift::Removal);
        let (mut kept, taking): (Vec<_>, Vec<_>) = note
            .machines
            .iter()
            .cloned()
            .partition(|(target, _)| self.waits(target.place(), here.at, Gift::Removal, name));
        let targets: Vec<Reached> = taking.iter().map(|(target, _)| target.clone()).collect();
        // Until its end answers, each is noted as asked, holding the
        // stop or its end: the same record kept here again is then
        // given there anew, where the note took its write.
        for (target, holds) in &mut note.machines {
            if targets.iter().any(|one| one.place() == target.place()) {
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
        for ((target, holds), answer) in taking.into_iter().zip(answers) {
            let failed = match answer {
                Ok(Put::Kept) => None,
                Ok(Put::NotForIt(said)) => {
                    let ended = (name, Gift::Removal);
                    let held = holds.is_object();
                    self.leave_out(here.at, &target, ended, said, (held, false));
                    unsaid = true;
                    continue;
                }
                Err(failed) => Some(failed),
            };
            self.took(
                target.place(),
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
                    note::after_failing(Some(&holds))
                } else {
                    holds
                };
                kept.push((target.clone(), held));
            }
            let by_hand = failed
                .as_ref()
                .and_then(|failed| node::by_hand(failed, Gift::Removal, &target, name));
            let failed = failed.map(|failed| failed.why);
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                realm: target.realm,
                gift: Gift::Removal,
                failed,
                by_hand,
                unnoted: false,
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
/// in `carried_from` the machine whose reader heard it. It is written
/// under a name of the run's own, since a machine two realms list is run
/// the script in each at once and keeps one folder: each run then puts a
/// whole record in place, where two sharing a name would have one rename
/// the other's half and the other fail. The name holds the `realm` the
/// run is asked in, as a file's name takes it, which the two differ by,
/// ahead of its shell's number, which runs fenced apart may share and
/// which alone parts a run sent again from one still going. What a run
/// that fails wrote is taken away as it ends, as is that of one told to
/// stop or hung up on, which says so, where it is read still, once the
/// command it waits on ends; one killed outright leaves its copy, which
/// nothing reads as a stop. It and its folder are synced behind the script
/// once it is in place, as `stop.sh` syncs its own, for its reasons and
/// within its limits: waited for by nothing, and kept all the same,
/// unsaid, where there is no sync or it fails.
#[must_use]
pub fn script(name: &str, record: &Value, from: &str, realm: Option<&str>) -> String {
    let mut copy = record.clone();
    copy["carried_from"] = json!(from);
    let place = realm.map_or_else(String::new, |realm| format!(".{}", file_of(realm)));
    format!(
        "set -e\n\
         echo '{begun}' >&2\n\
         d=\"${{XDG_STATE_HOME:-$HOME/.local/state}}/pineapple/stops\"\n\
         mkdir -p \"$d\"\n\
         t=\"$d/{name}.new{place}.$$\"\n\
         trap 'rm -f \"$t\"' EXIT\n\
         trap 'trap \"\" PIPE; echo \"pineapple: stopped by a signal\" >&2; exit 1' \
         HUP PIPE TERM\n\
         printf '%s\\n' {record} > \"$t\"\n\
         mv \"$t\" \"$d/{name}.json\"\n\
         trap - EXIT\n\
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

/// Each machine once in each realm, as first found: a name two
/// realms list is one machine with a node in each or two machines,
/// and nothing here tells which, so each is asked where it was found.
fn one_each(machines: &[Reached]) -> Vec<Reached> {
    let mut each: Vec<Reached> = Vec::new();
    for machine in machines {
        if !each.iter().any(|one| one.place() == machine.place()) {
            each.push(machine.clone());
        }
    }
    each
}
