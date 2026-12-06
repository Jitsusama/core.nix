//! Every live stop a reader keeps here, held on each other machine running
//! agents too, so a stop said in Slack or on GitHub refuses and parks the
//! sessions there as it does here: each machine's write guard reads only
//! its own stops folder, and the readers run on this machine alone.
//!
//! What a machine was last given is kept under `carried/`, one file for
//! each stop, so a stop is written there once, and again only when its
//! record here changes: when Joel resumes, narrows or widens it. A stop
//! standing goes to each machine mycelium lists a session on, and to the
//! machines the plan names, so a machine that starts a session while it
//! stands is given it too. Whatever follows (a resume, a narrowing, a
//! widening) goes to each machine that may hold the stop, one whose give
//! failed included, since a run can fail after its script wrote the stop
//! there; one that never held it is given nothing. A stop no longer kept
//! here, such as one read from an answer that couldn't be read, forgotten
//! once the answer could be, is taken away from each machine given it.
//! The machines lacking a stop are given it sixteen at a time
//! (src/pause/system.rs), so one that doesn't answer holds none of its
//! lot up past their limit, and a later lot up by that limit at most. A
//! machine that couldn't take what it was given is tried again after a
//! minute, never sooner, for every stop at once.
//!
//! A resume or an end it couldn't take because the run never ran there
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
//! given nothing more in a look once it fails, and a stop's failures, a
//! minute apart, don't grow the wait for a resume. Nothing is given within
//! the minute after a failure of any kind, so a stop whose run was killed
//! here but may still land there is never followed by its own resume or
//! end sooner than it would have been before. A run that couldn't start
//! here holds only that stop back from each machine, for the minute,
//! since nothing was sent and nothing can land: a stop whose record is
//! too long to pass to `sh -c` fails so for every machine, and holding
//! the machines would keep every later stop from them too. A give that
//! landed but couldn't be noted, as on a full disk, is held back the
//! same way, that stop alone for that machine, so it isn't given again
//! at every look and the stops after it still reach the machine.
//! A failure here, or of a run that began there, waits a minute and
//! shortens the shared wait back to it: mycelium's client ends 1, not the
//! 255 of a run that never ran, when it can't reach this machine's node (a
//! connect error, its `run_once`, is returned as an error, not a code, in
//! mycelium's src/main.rs at 9401d6adc), so an outage of this machine's
//! own mycelium doesn't hold every machine back for an hour once it ends.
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
//! A stop in shadow refuses nothing, so it isn't carried, and Joel's stop
//! on everything reaches the other machines through its own steps, with
//! its starts.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::reach::{self, Reached};
use super::{Plan, Runs, quoted};

/// The folder under the state folder where what each machine was given
/// is kept.
pub const CARRIED: &str = "carried";

/// The file under the state folder where how long each machine waits is
/// kept, so a restart takes each wait up where it stood.
pub const WAITS: &str = "carry-waits.json";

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

/// The ids Joel's stop on everything goes by (src/pause/mod.rs), which
/// reaches the other machines itself.
const STOP_ALL: &str = "stop-all-";

/// What a machine is given of a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    /// The stop, standing.
    Stop,
    /// The stop, resumed.
    Resume,
    /// The stop taken away, since it is no longer kept here.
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
    /// Until when each stop, by machine and name, is held back from that
    /// machine alone, in milliseconds: one that couldn't start here, or
    /// that landed but couldn't be noted. Kept in memory only, since a
    /// restart trying each once more costs a run a machine.
    alone: BTreeMap<(String, String), u64>,
}

/// A machine that couldn't take what it was given, waiting to be tried
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Waiting {
    /// When it last failed anything, in milliseconds: nothing is tried
    /// there within a minute of it, and a standing stop no later.
    failed_at: u64,
    /// When it last failed a resume or an end, in milliseconds, which
    /// the wait for those it has failed counts from.
    backed_from: u64,
    /// How long those wait from then, in milliseconds, doubled each time
    /// one it failed before never runs there again. A stop's failures, a
    /// minute apart, leave it as it is.
    wait: u64,
    /// The stops whose resume or end it has failed, by name, which share
    /// the wait; one not among them waits only the minute.
    tried: BTreeSet<String>,
}

/// Why a machine couldn't take what it was given: said plainly, whether
/// mycelium never ran it there at all, as on a machine out of reach,
/// rather than failing here or once it began, and whether it couldn't
/// even start here, so nothing was sent.
struct Failed {
    why: String,
    never_ran: bool,
    unsent: bool,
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

impl Waiting {
    /// The wait as the state folder keeps it, or none where it can't be
    /// read whole.
    fn read(kept: &Value) -> Option<Self> {
        Some(Self {
            failed_at: kept["failed_at"].as_u64()?,
            backed_from: kept["backed_from"].as_u64()?,
            wait: kept["wait"].as_u64()?.clamp(AGAIN_MS, AGAIN_MOST_MS),
            tried: kept["tried"]
                .as_array()?
                .iter()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect(),
        })
    }

    /// The wait as the state folder keeps it.
    fn kept(&self) -> Value {
        json!({
            "failed_at": self.failed_at,
            "backed_from": self.backed_from,
            "wait": self.wait,
            "tried": self.tried,
        })
    }
}

impl Carrier {
    /// A carrier taking up the waits [`Carrier::keep`] left under `state`,
    /// so a restart doesn't try every machine gone at once and begin its
    /// wait again from a minute. A machine whose wait can't be read whole,
    /// or whose last failure reads later than `at`, as after the clock
    /// stepped back, waits on nothing, as it would with nothing kept.
    ///
    /// # Errors
    ///
    /// When the file is there but can't be read, or isn't JSON.
    pub fn kept(state: &Path, at: u64) -> io::Result<Self> {
        let text = match fs::read_to_string(state.join(WAITS)) {
            Ok(text) => text,
            // None kept yet, as before any machine first failed, is none
            // waiting.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };
        let kept: Value = serde_json::from_str(&text).map_err(io::Error::other)?;
        let again: BTreeMap<String, Waiting> = kept["machines"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(machine, waiting)| Some((machine.clone(), Waiting::read(waiting)?)))
            .filter(|(_, waiting)| waiting.failed_at <= at && waiting.backed_from <= at)
            .collect();
        Ok(Self {
            on_disk: again.clone(),
            again,
            alone: BTreeMap::new(),
        })
    }

    /// Keeps how long each machine waits under `state`, for
    /// [`Carrier::kept`] to take up after a restart, when it has changed
    /// since it was last kept.
    ///
    /// # Errors
    ///
    /// When the file can't be written; it's tried again at the next call.
    pub fn keep(&mut self, state: &Path) -> io::Result<()> {
        if self.again == self.on_disk {
            return Ok(());
        }
        let machines: serde_json::Map<String, Value> = self
            .again
            .iter()
            .map(|(machine, waiting)| (machine.clone(), waiting.kept()))
            .collect();
        let path = state.join(WAITS);
        let written = path.with_extension("new");
        fs::write(&written, format!("{:#}\n", json!({ "machines": machines })))?;
        fs::rename(&written, &path)?;
        self.on_disk = self.again.clone();
        Ok(())
    }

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
        let gone = gone(state);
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
        // The stops that stand go first, so a machine's one try a look,
        // where a failure holds back the rest, goes to the gift whose
        // lateness leaves agents running.
        let mut stops = stops;
        stops.sort_by_key(|(_, record)| !stands(record));
        // A stop held back from one machine alone is let go once its
        // minute is out.
        self.alone.retain(|_, until| at < *until);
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
    /// failed that minute or the shared wait, whichever ends later; none
    /// once it has taken one, or before it ever failed.
    #[must_use]
    pub fn again_at(&self, machine: &str, gift: Gift, name: &str) -> Option<u64> {
        self.again.get(machine).map(|waiting| {
            let minute = waiting.failed_at.saturating_add(AGAIN_MS);
            if gift == Gift::Stop || !waiting.tried.contains(name) {
                return minute;
            }
            minute.max(waiting.backed_from.saturating_add(waiting.wait))
        })
    }

    /// How long after its last failure `machine` is tried again with
    /// `gift` of the stop kept under `name`, in milliseconds, as a journal
    /// line says it; none as [`Carrier::again_at`] gives none.
    #[must_use]
    pub fn again_in(&self, machine: &str, gift: Gift, name: &str) -> Option<u64> {
        let failed_at = self.again.get(machine)?.failed_at;
        self.again_at(machine, gift, name)
            .map(|until| until.saturating_sub(failed_at))
    }

    /// Whether `machine` couldn't take what it was given and is still
    /// waiting out how long it waits for `gift` of `name`, or `name`
    /// alone is held back from it. Every gift waits at least the minute
    /// after its last failure, so a machine that failed in this look is
    /// given nothing more in it.
    fn waits(&self, machine: &str, at: u64, gift: Gift, name: &str) -> bool {
        self.again_at(machine, gift, name)
            .is_some_and(|until| at < until)
            || self
                .alone
                .get(&(machine.to_owned(), name.to_owned()))
                .is_some_and(|until| at < *until)
    }

    /// Holds the stop kept under `name` back from `machine` alone for the
    /// minute after `at`, leaving every other stop free to reach it.
    fn hold_alone(&mut self, machine: &str, name: &str, at: u64) {
        self.alone.insert(
            (machine.to_owned(), name.to_owned()),
            at.saturating_add(AGAIN_MS),
        );
    }

    /// Notes whether `machine` took `gift` of the stop kept under `name`,
    /// the give it was in answering at `at`. One that didn't waits a
    /// minute for a stop. For a resume or an end the machine's resumes and
    /// ends wait a minute too, from `at`, or, where the run never ran
    /// there, twice as long as they waited last when this one had failed
    /// before, and as long as they did when it hadn't, up to an hour; a
    /// stop it couldn't take leaves the wait as it was, since a stop is
    /// tried each minute and would double it sixty times an hour. One
    /// that took anything is in reach, so it waits on nothing, and one
    /// that couldn't start here holds back only this stop from it, for
    /// the minute. A stamp never moves back, so a clock read earlier than
    /// the last can't cut a wait short.
    fn took(&mut self, machine: &str, at: u64, gift: Gift, name: &str, failed: Option<&Failed>) {
        let Some(failed) = failed else {
            self.again.remove(machine);
            return;
        };
        if failed.unsent {
            self.hold_alone(machine, name, at);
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

    /// Holds the stop each machine `carried` says took back from it alone
    /// the minute after `at`, when what each holds couldn't be noted: it
    /// is given again once the minute is out, not at every look while the
    /// state folder can't be written, and every other stop still reaches
    /// it.
    fn hold_unnoted(&mut self, carried: &[Carried], at: u64) {
        for one in carried.iter().filter(|one| one.failed.is_none()) {
            self.hold_alone(&one.machine, &one.name, at);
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
        let mut held = given(here.state, name);
        let mut targets: Vec<Reached> = held.iter().map(|(reached, _)| reached.clone()).collect();
        if stands(record) {
            targets.extend(machines.iter().cloned());
        }
        let gift = if stands(record) {
            Gift::Stop
        } else {
            Gift::Resume
        };
        let lacking: Vec<Reached> = one_each(&targets)
            .into_iter()
            .filter(|target| {
                let holds = held
                    .iter()
                    .find(|(reached, _)| reached.machine == target.machine)
                    .map(|(_, holds)| holds);
                holds != Some(record) && !self.waits(&target.machine, here.at, gift, name)
            })
            .collect();
        let answers = give(here.plan, runs, &lacking, &script(name, record, here.host));
        let answered = runs.now_ms().unwrap_or(here.at);
        let mut carried = Vec::new();
        let mut waiting = false;
        for target in one_each(&targets) {
            let unheld = !held
                .iter()
                .any(|(reached, _)| reached.machine == target.machine);
            if unheld && self.waits(&target.machine, here.at, gift, name) {
                // A machine waiting to be tried again after another stop
                // is noted as lacking this one too, so Joel's row names it
                // until it takes it.
                held.push((target.clone(), Value::Null));
                waiting = true;
            }
        }
        for (target, answer) in lacking.into_iter().zip(answers) {
            let failed = answer.err();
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
            held.retain(|(reached, _)| reached.machine != target.machine);
            held.push((target.clone(), holds));
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                gift,
                failed,
            });
        }
        if (waiting || !carried.is_empty())
            && let Err(error) = keep_given(here.state, name, &held)
        {
            self.hold_unnoted(&carried, answered);
            carried.push(unnoted(name, gift, &error));
        }
        carried
    }

    /// Takes the stop kept under `name` away from each machine it was
    /// given to, since it is kept here no longer, and forgets each machine
    /// it was taken from.
    fn take_away(&mut self, here: Here<'_>, runs: &mut dyn Runs, name: &str) -> Vec<Carried> {
        let (mut kept, taking): (Vec<_>, Vec<_>) = given(here.state, name)
            .into_iter()
            .partition(|(target, _)| self.waits(&target.machine, here.at, Gift::Removal, name));
        let targets: Vec<Reached> = taking.iter().map(|(target, _)| target.clone()).collect();
        let answers = give(here.plan, runs, &targets, &taken_away(name));
        let answered = runs.now_ms().unwrap_or(here.at);
        let mut carried = Vec::new();
        for ((target, holds), answer) in taking.into_iter().zip(answers) {
            let failed = answer.err();
            self.took(
                &target.machine,
                answered,
                Gift::Removal,
                name,
                failed.as_ref(),
            );
            let failed = failed.map(|failed| failed.why);
            if failed.is_some() {
                kept.push((target.clone(), holds));
            }
            carried.push(Carried {
                name: name.to_owned(),
                machine: target.machine,
                gift: Gift::Removal,
                failed,
            });
        }
        if carried.is_empty() {
            return carried;
        }
        let noted = if kept.is_empty() {
            forget_given(here.state, name)
        } else {
            keep_given(here.state, name, &kept)
        };
        if let Err(error) = noted {
            self.hold_unnoted(&carried, answered);
            carried.push(unnoted(name, Gift::Removal, &error));
        }
        carried
    }
}

/// The script a machine runs to hold the stop `record` under `name`, given
/// it from the machine `from`: the record written whole beside its stops
/// and renamed into place, so its guard never reads half of one, naming
/// in `carried_from` the machine whose reader heard it.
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
         mv \"$d/{name}.new\" \"$d/{name}.json\"\n",
        begun = reach::BEGUN,
        record = quoted(&copy.to_string()),
    )
}

/// The script a machine runs to drop the stop it was given under `name`:
/// only a copy that names where it was carried from, never a stop of its
/// own reader's.
#[must_use]
pub fn taken_away(name: &str) -> String {
    format!(
        "set -e\n\
         echo '{begun}' >&2\n\
         f=\"${{XDG_STATE_HOME:-$HOME/.local/state}}/pineapple/stops/{name}.json\"\n\
         if grep -q '\"carried_from\"' \"$f\" 2>/dev/null; then rm -f \"$f\"; fi\n",
        begun = reach::BEGUN,
    )
}

/// Asks mycelium to run `script` on each machine `at` names, sixteen at
/// a time, so one out of reach holds the others up by a run's limit at
/// most; answers each in the order named.
fn give(plan: &Plan, runs: &mut dyn Runs, at: &[Reached], script: &str) -> Vec<Result<(), Failed>> {
    if at.is_empty() {
        return Vec::new();
    }
    let Some(mycelium) = &plan.mycelium else {
        let unnamed = "this machine names no mycelium to reach it";
        let failed = || Failed {
            why: unnamed.to_owned(),
            never_ran: false,
            unsent: true,
        };
        return at.iter().map(|_| Err(failed())).collect();
    };
    let asked: Vec<Vec<String>> = at
        .iter()
        .map(|one| reach::run_there(&one.machine, one.realm.as_deref(), script.to_owned()))
        .collect();
    let each: Vec<(&Path, &[String])> = asked
        .iter()
        .map(|args| (mycelium.as_path(), args.as_slice()))
        .collect();
    let unstarted = super::unstarted(mycelium);
    runs.run_all(&each)
        .into_iter()
        .map(|answer| {
            answer.map(|_| ()).map_err(|why| Failed {
                unsent: why.starts_with(&unstarted),
                why: reach::without_begun(&why),
                never_ran: reach::didnt_run(&why),
            })
        })
        .collect()
}

/// What a give answers when what each machine was given couldn't be noted:
/// it is given again next time, which writes the same record.
fn unnoted(name: &str, gift: Gift, error: &io::Error) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: String::new(),
        gift,
        failed: Some(format!("couldn't note what was given: {error}")),
    }
}

/// Each live stop kept in `stops`, by its file name, beside its record:
/// none in shadow, none of Joel's stops on everything, none carried in
/// from another machine, and none under a name no reader keeps one under.
/// A record that can't be read is left out, as it is wherever stops are
/// acted on.
fn live(stops: &Path) -> Vec<(String, Value)> {
    let mut found: Vec<(String, Value)> = names(stops)
        .into_iter()
        .filter_map(|name| {
            let text = fs::read_to_string(stops.join(format!("{name}.json"))).ok()?;
            Some((name, serde_json::from_str::<Value>(&text).ok()?))
        })
        .filter(|(name, record)| {
            record["shadow"] == false
                && record.get("carried_from").is_none()
                && !name.starts_with(STOP_ALL)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Each stop noted as given whose record is kept here no longer.
fn gone(state: &Path) -> Vec<String> {
    let stops = state.join("stops");
    let mut found: Vec<String> = names(&state.join(CARRIED))
        .into_iter()
        .filter(|name| !stops.join(format!("{name}.json")).exists())
        .collect();
    found.sort();
    found
}

/// The name of each `.json` file in `folder`, without it, that a record
/// is kept under (src/record.rs), so it stands in a script as it is.
fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .filter(|name| plain(name))
        .collect()
}

/// Whether `name` is one a record is kept under (src/record.rs), so it
/// stands in the script as it is; a file named otherwise wasn't kept by a
/// reader.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// Whether a stop's record stands: not resumed.
fn stands(record: &Value) -> bool {
    record.get("resumed").is_none_or(Value::is_null)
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

/// What each machine was given of the stop `name`, as last noted; null
/// for one whose give failed, which may hold it or not.
fn given(state: &Path, name: &str) -> Vec<(Reached, Value)> {
    let kept = fs::read_to_string(state.join(CARRIED).join(format!("{name}.json")))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    kept.as_ref()
        .and_then(|kept| kept["machines"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|one| Some((Reached::from_kept(one)?, one.get("holds")?.clone())))
        .collect()
}

/// Each machine that couldn't take the stop kept here under `name` when
/// last given it, by name, so Joel's row can say his agents there may not
/// have stopped; none once each has taken it.
#[must_use]
pub fn unreached(state: &Path, name: &str) -> Vec<String> {
    let mut machines: Vec<String> = given(state, name)
        .into_iter()
        .filter(|(_, holds)| holds.is_null())
        .map(|(reached, _)| reached.machine)
        .collect();
    machines.sort();
    machines.dedup();
    machines
}

/// Notes what each machine was given of the stop `name`, written whole
/// and renamed into place.
fn keep_given(state: &Path, name: &str, given: &[(Reached, Value)]) -> io::Result<()> {
    let folder = state.join(CARRIED);
    fs::create_dir_all(&folder)?;
    let machines: Vec<Value> = given
        .iter()
        .map(|(reached, holds)| {
            let mut one = reached.kept();
            one["holds"] = holds.clone();
            one
        })
        .collect();
    let path = folder.join(format!("{name}.json"));
    let written = path.with_extension("new");
    fs::write(&written, format!("{:#}\n", json!({ "machines": machines })))?;
    fs::rename(&written, &path)
}

/// Forgets what each machine was given of the stop `name`, once none
/// holds it.
fn forget_given(state: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(state.join(CARRIED).join(format!("{name}.json"))) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
