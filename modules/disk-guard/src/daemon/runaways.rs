//! Writers that run away with a disk: measuring who holds it, freezing
//! a runaway and thawing it once there is room.

use super::put_off::{Silences, Turn, forget, owed_since, turn_for};
use super::steps::save_memory;
use super::surveying::{pinned_trees, spent_trees};
use super::{Guard, WRITING_WINDOW, Watched, call_goes_on, held_off};
use crate::band::Band;
use crate::clock::Tick;
use crate::config::Source;
use crate::disk_reads::Walk;
use crate::journal::{Journal, Line};
use crate::pass::Outcome;
use crate::pool::pool;
use crate::state::{Memory, Owners};
use crate::survey::named;
use crate::writers;
use crate::writers::{Frozen, Writers};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, PoisonError};

/// The least a writer must write, in bytes a second, to be what fills a
/// disk once critically full: anything slower isn't worth stopping.
pub(super) const RUNAWAY: f64 = 1024.0 * 1024.0;

/// How long after a failed freeze the writer it left in its scope is tried
/// again, in seconds: a freeze that keeps failing costs a journal line and
/// a call to systemd a minute, rather than one at every five-second look.
pub(super) const REFREEZE_AFTER: f64 = 60.0;

/// Whether process `pid` has a file open on the filesystem `device`.
pub(super) fn writes_on(processes: &Path, pid: u32, device: u64) -> bool {
    let Ok(fds) = fs::read_dir(processes.join(pid.to_string()).join("fd")) else {
        return false;
    };
    fds.filter_map(Result::ok)
        .any(|fd| pool(&fd.path()).is_ok_and(|pool| pool == device))
}

/// Journals what a freeze or a thaw did, or tells of a line refused and
/// goes on: a full disk refuses the journal just when a writer is frozen,
/// and the step's save, its status and its notice matter more than the
/// line, as in a pass's own journalling. The line goes in the log instead,
/// as it alone says which writer, and why a freeze or a thaw failed.
fn journaled(journal: &mut Journal, line: &Line) {
    if let Err(error) = journal.write(line) {
        say!("disk-guard: journalling {line:?}: {error}");
    }
}

/// Thaws each frozen process whose disk has room again, and lets go of one
/// somebody thawed already, journaling either; the rest stay frozen.
pub(super) fn thaw(
    freeze: &mut dyn crate::freeze::Freeze,
    watched: &BTreeMap<u64, Watched>,
    memory: &mut Memory,
    journal: &mut Journal,
    tick: &Tick,
) {
    let band_of = |path: &Path| {
        watched
            .values()
            .find(|watched| watched.path == path)
            .map(|watched| watched.band)
    };
    let mut still = Vec::new();
    let mut silences = Silences::new(memory, tick);
    let paced = |at: Option<f64>| at.is_some_and(|since| tick.monotonic - since < REFREEZE_AFTER);
    // A line the full disk refuses ends nothing early: the list is taken
    // whole, so returning mid-way would forget every writer still frozen,
    // and the record saved next would leave them frozen for good.
    for frozen in std::mem::take(&mut memory.frozen) {
        let roomy = band_of(&frozen.path).is_none_or(|band| band < Band::NearlyFull);
        // A question left unanswered is asked again a minute on, as a
        // failing freeze is, rather than at every five-second step, room
        // or not: each call to a manager that's away waits out its
        // patience, and a thaw it can't answer wouldn't land either. A
        // thaw refused again of a writer still frozen is tried a minute on
        // too, as each try costs three calls and a journal line; the first
        // is tried a step on, as a scope still freezing refuses briefly.
        // One put off is owed its ask half a minute on.
        let asked = memory.unanswered.get(&frozen.unit).map(|(at, _)| *at);
        let put = owed_since(memory, &frozen.unit);
        let refusal = memory.thaws_refused.get(&frozen.unit);
        let again = refusal.filter(|(_, count)| *count > 1);
        let refused = again.map(|(at, _)| *at);
        if paced(asked) || paced(put) || (roomy && paced(refused)) {
            silences.passed(&frozen.unit);
            still.push(frozen);
            continue;
        }
        let turn = turn_for(memory, &frozen.unit, &mut silences, tick);
        if let Turn::PutOff { .. } = turn {
            still.push(frozen);
            continue;
        }
        let (kept, outcome) = if roomy {
            match freeze.thaw(&frozen.unit) {
                Ok(()) => {
                    answered(memory, &frozen.unit, &Ok(false), tick);
                    (false, Outcome::Reclaimed)
                }
                // One systemd no longer has, as when its writer ended, or
                // has running already, is let go rather than asked again
                // at every step for good; one it won't say of is kept.
                Err(why) => {
                    // Refused by a reply, it waited less than its patience;
                    // failed otherwise, it may have waited it out. Read
                    // before the question, whose own call it would name.
                    if !freeze.replied() {
                        silences.spent(&frozen.unit);
                    }
                    let answer = freeze.may_be_frozen(&frozen.unit);
                    answered(memory, &frozen.unit, &answer, tick);
                    if answer.is_err() {
                        silences.missed(&frozen.unit);
                    }
                    if answer == Ok(false) {
                        // The refusal is the only sign a thaw was tried, if
                        // systemd's word proves wrong.
                        let refused = format!("not frozen, though its thaw was refused: {why}");
                        (false, Outcome::Kept(refused))
                    } else {
                        if answer == Ok(true) {
                            let entry = memory.thaws_refused.entry(frozen.unit.clone());
                            let tally = entry.or_insert((0.0, 0));
                            *tally = (tick.monotonic, tally.1 + 1);
                        }
                        (true, Outcome::Failed(why))
                    }
                }
            }
        } else {
            let answer = freeze.may_be_frozen(&frozen.unit);
            answered(memory, &frozen.unit, &answer, tick);
            if answer.is_err() {
                silences.missed(&frozen.unit);
            }
            match answer {
                Ok(false) => {
                    // Thawed by somebody else, or gone: theirs to decide.
                    memory.spared.push((frozen.pid, frozen.start));
                    (false, Outcome::Kept("thawed already".to_owned()))
                }
                // Unanswered, it may be frozen still, and let go it would
                // be frozen for good: it's kept.
                Ok(true) | Err(_) => (true, Outcome::Reclaimed),
            }
        };
        if !kept || roomy {
            let line = Line::Action {
                at: tick.wall,
                band: band_of(&frozen.path).unwrap_or(Band::Healthy),
                path: named(&frozen.path, &format!("{}:{}", frozen.name, frozen.pid)),
                kind: "thaw".to_owned(),
                size: 0,
                outcome,
            };
            journaled(journal, &line);
        }
        if kept {
            still.push(frozen);
        }
    }
    let still_frozen = |unit: &String| still.iter().any(|frozen| &frozen.unit == unit);
    memory.unanswered.retain(|unit, _| still_frozen(unit));
    memory.thaws_refused.retain(|unit, _| still_frozen(unit));
    forget(memory, &still);
    memory.frozen = still;
}

/// Notes systemd's `answer` to whether `unit` is frozen: one unanswered
/// is asked again a minute on and told of once for each reason, and one
/// answered again, frozen or not, is told of too.
fn answered(memory: &mut Memory, unit: &str, answer: &Result<bool, String>, tick: &Tick) {
    match answer {
        Err(why) => {
            let asked = (tick.monotonic, why.clone());
            let before = memory.unanswered.insert(unit.to_owned(), asked);
            if before.is_none_or(|(_, said)| &said != why) {
                say!("disk-guard: asking after {unit}: {why}; kept, asked a minute on");
            }
        }
        Ok(frozen) => {
            if memory.unanswered.remove(unit).is_some() {
                let state = if *frozen { "frozen" } else { "not frozen" };
                say!("disk-guard: {unit} is answered again: {state}");
            }
        }
    }
}

/// Takes as frozen each writer a freeze left behind whose unit systemd
/// calls frozen, a minute after the try: a guard stopped at a switch in
/// the middle of a freeze, or a give-up whose thaw failed, leaves one
/// stopped, writing nothing, so no look for a runaway would ever see it
/// and nothing would ever thaw it. Taken as frozen, it's thawed once its
/// disk has room, as any other. One gone is forgotten. Says whether any
/// was due a look.
fn adopt_the_frozen(
    freeze: &mut dyn crate::freeze::Freeze,
    memory: &mut Memory,
    processes: &Path,
    watched: &BTreeMap<u64, Watched>,
    wall: f64,
) -> bool {
    let due = |at: f64| wall - at >= REFREEZE_AFTER;
    if !memory.unfrozen.iter().any(|&(_, _, at)| due(at)) {
        return false;
    }
    let samples = writers::sample(processes);
    let mut still = Vec::new();
    for (pid, start, at) in std::mem::take(&mut memory.unfrozen) {
        let this = |seen: &&writers::Sample| (seen.pid, seen.start) == (pid, start);
        let Some(sample) = samples.iter().find(this) else {
            continue;
        };
        let unit = crate::freeze::unit_for(pid);
        if !due(at) || freeze.frozen(&unit) != Ok(true) {
            still.push((pid, start, at));
            continue;
        }
        say!("disk-guard: {unit} is frozen with no record of it, so it's taken as frozen");
        memory
            .frozen
            .push(taken_as_frozen(processes, watched, unit, sample, wall));
    }
    memory.unfrozen = still;
    true
}

/// How long after a first failed look at the guard's own scopes it's tried
/// again, in seconds, each wait after another failure twice the last up to
/// the longest: a frozen writer nothing remembers waits that long more, and
/// a manager away for long is asked no more than every ten minutes.
const RELIST_FIRST: f64 = 60.0;
const RELIST_LONGEST: f64 = 600.0;

/// Takes as frozen each scope of the guard's that systemd calls frozen and
/// nothing remembers, as a guard stopped while the disk refused every save
/// of a freeze leaves: stopped, writing nothing, so no look for a runaway
/// would see it and nothing would thaw it. A writer a freeze left behind
/// is left to its own look a minute on, and a scope whose own writer is
/// gone to a thaw by hand, as there's nothing to name it by. Fails when
/// a scope couldn't be listed or asked after, to be looked at again: at
/// the first unanswered ask, as each would wait out the manager's
/// patience, and what's taken up by then is skipped by the next look.
/// That takes a silence as the manager's, never one unit's: a unit gone
/// answers as not frozen, and no other error is known to stay with one.
fn adopt_the_unrecorded(
    freeze: &mut dyn crate::freeze::Freeze,
    memory: &mut Memory,
    processes: &Path,
    watched: &BTreeMap<u64, Watched>,
    wall: f64,
) -> Result<(), String> {
    let mut samples = None;
    for unit in freeze.ours()? {
        let Some(pid) = crate::freeze::pid_of(&unit) else {
            continue;
        };
        if memory.frozen.iter().any(|frozen| frozen.unit == unit) {
            continue;
        }
        match freeze.frozen(&unit) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(error) => return Err(format!("asking after {unit}: {error}")),
        }
        let seen = samples.get_or_insert_with(|| writers::sample(processes));
        let inside = format!("/{unit}");
        let within = |cgroup: &str| cgroup.ends_with(&inside);
        let own = |sample: &&writers::Sample| {
            sample.pid == pid && sample.cgroup.as_deref().is_some_and(within)
        };
        let Some(sample) = seen.iter().find(own) else {
            let by_hand = format!("systemctl --user thaw {unit}");
            say!("disk-guard: {unit} is frozen with no writer in it; `{by_hand}` ends it");
            continue;
        };
        // One a freeze left behind is left to its own look, but not its pid
        // come round again to another writer, which that look would forget.
        let remembered = |&(left, start, _): &(u32, u64, f64)| (left, start) == (pid, sample.start);
        if memory.unfrozen.iter().any(remembered) {
            continue;
        }
        say!("disk-guard: {unit} is frozen and nothing remembers it, so it's taken as frozen");
        memory
            .frozen
            .push(taken_as_frozen(processes, watched, unit, sample, wall));
    }
    Ok(())
}

/// The record of `sample`, frozen in `unit`: its disk the fullest it has a
/// file open on, which says when it's thawed, or on none thawed at once.
fn taken_as_frozen(
    processes: &Path,
    watched: &BTreeMap<u64, Watched>,
    unit: String,
    sample: &writers::Sample,
    wall: f64,
) -> Frozen {
    let open = |(disk, _): &(&u64, &Watched)| writes_on(processes, sample.pid, **disk);
    let disks = watched.iter().filter(open);
    let fullest = disks.max_by_key(|(_, disk)| disk.band);
    let path = fullest.map(|(_, disk)| disk.path.clone());
    Frozen {
        unit,
        pid: sample.pid,
        start: sample.start,
        name: sample.name.clone(),
        path: path.unwrap_or_default(),
        at: wall,
    }
}

/// Records writer `this` as one a freeze may leave behind, and saves it,
/// before systemd is asked, as a switch's stop can end the guard while it
/// waits on a freeze: the next guard then freezes the writer where it
/// stands, or takes it as frozen, rather than leaving it running in its
/// scope, or stopped with no record. It's saved unflushed, as it need only
/// outlive the guard, and a flush on the disk a runaway fills waits behind
/// the runaway's own writes, which would put off the freeze; the step's
/// save flushes it after. On a disk too full to save on, the freeze goes
/// ahead regardless.
fn recorded_before_asking(
    memory: &mut Memory,
    (path, damaged): (&Path, &mut bool),
    this: (u32, u64),
    wall: f64,
) {
    let unfrozen = &mut memory.unfrozen;
    unfrozen.retain(|&(pid, start, _)| (pid, start) != this);
    unfrozen.push((this.0, this.1, wall));
    let save = crate::state::save_unflushed::<Memory>;
    if let Err(error) = save_memory(path, memory, damaged, save) {
        say!("disk-guard: saving before freezing pid {}: {error}", this.0);
    }
}

/// Forgets each writer spared, or left by a failed freeze, that's gone: one
/// is remembered while it lives, and a pid reused is another.
fn forget_the_gone(memory: &mut Memory, samples: &[writers::Sample]) {
    let alive = |pid: u32, start: u64| {
        samples
            .iter()
            .any(|sample| sample.pid == pid && sample.start == start)
    };
    memory.spared.retain(|&(pid, start)| alive(pid, start));
    memory.unfrozen.retain(|&(pid, start, _)| alive(pid, start));
}

/// Whether `writer` may be frozen, and if so whether where it stands: a
/// writer a failed freeze left in its own scope is, by its pid and start,
/// while any other in a scope of the guard's was frozen and thawed, so is
/// left alone, as is anything of a session's, another account's or the
/// guard's own.
fn freezable(writer: &writers::Writer, memory: &Memory, me: u32, wall: f64) -> Option<bool> {
    let this = (writer.pid, writer.start);
    let cgroup = writer.cgroup.as_deref()?;
    let in_place = cgroup.ends_with(&format!("/{}", crate::freeze::unit_for(writer.pid)))
        && memory
            .unfrozen
            .iter()
            .any(|&(pid, start, at)| (pid, start) == this && wall - at >= REFREEZE_AFTER);
    let freezable = writer.rate >= RUNAWAY
        && writer.pid != std::process::id()
        && !memory.spared.contains(&this)
        && !memory.frozen.iter().any(|frozen| frozen.pid == writer.pid)
        && cgroup.starts_with(&format!("/user.slice/user-{me}.slice/user@{me}.service/"))
        && !cgroup.contains("/session.slice/")
        && (!cgroup.contains("disk-guard") || in_place);
    freezable.then_some(in_place)
}

/// How often the guard looks for an owner that has ended: a tree's last
/// holder, a quest finished or parked, a boot, or a guard with new rules.
/// Reading every quest's README and a few processes takes milliseconds, and
/// a minute keeps what an owner leaves from outliving it by much more.
pub(super) const OWNERS_EVERY: f64 = 60.0;

impl Guard {
    /// Starts measuring what holds the disks, when one is below healthy or
    /// holds more than its budget, and a measure is due, the disks having
    /// moved since the last or it being hours old, unless one still runs.
    pub(super) fn measure_holders(&mut self, now: f64) {
        if self
            .measuring
            .as_ref()
            .is_some_and(|thread| !thread.is_finished())
        {
            return;
        }
        if let Some(thread) = self.measuring.take()
            && let Ok(walked) = thread.join()
        {
            // Stamped when it began, as every other walk is, so it sorts
            // beside the pass it ran with rather than at this later step.
            let at = self.memory.holders_measured.as_mut().map_or(now, |began| {
                began.took = walked.seconds;
                began.at
            });
            // Saved at this step, since how long it took spaces the next.
            self.saved_at = None;
            self.journal_walk(at, "holders", walked, None);
        }
        let budget = self.config.budget;
        let pressed = self.watched.values().any(|watched| {
            watched.band != Band::Healthy
                || budget
                    .zip(watched.space.as_ref())
                    .is_some_and(|(budget, space)| {
                        space.total.saturating_sub(space.free) > budget.of(space.total)
                    })
        });
        let used = self
            .watched
            .iter()
            .filter_map(|(disk, watched)| {
                let space = watched.space.as_ref()?;
                Some((*disk, space.total.saturating_sub(space.free)))
            })
            .collect();
        let sources: std::collections::BTreeSet<String> =
            self.config.sources.keys().cloned().collect();
        let last = self.memory.holders_measured.as_ref();
        // A source the last measure didn't size shows unsized until one
        // does. One gone leaves nothing unsized, so it waits; one renamed
        // is new by its name, which its holders are owned by, so it is sized.
        let unmeasured = last.is_some_and(|last| {
            last.sources
                .as_ref()
                .is_none_or(|sized| !sources.is_subset(sized))
        });
        if !pressed || !(self.remeasure || unmeasured || crate::holders::due(last, now, &used)) {
            return;
        }
        // Asked for or due, it keeps for the hold's end: it sizes every
        // holder whole, 23 GB read in seventeen minutes on 8 December,
        // begun three minutes into a call.
        if held_off(self.writers_held, self.worst_band()) {
            return;
        }
        self.remeasure = false;
        // Said, since restarts closer together than a measure lasts each
        // throw one away.
        if let Some(began) = self.unfinished.take() {
            say!(
                "disk-guard: the measure of what holds the disks begun at {began:.0} didn't \
                 finish, so it begins again"
            );
        }
        self.memory.holders_measured = Some(crate::holders::LastMeasure {
            at: now,
            used,
            took: 0.0,
            sources: Some(sources),
        });
        // Saved at this step, so a guard restarted while it measures finds
        // it unfinished and says so as it measures again.
        self.saved_at = None;
        let places = crate::holders::places(&self.config);
        let measured = Arc::clone(&self.measured);
        let state = self.state().to_owned();
        let started = std::thread::Builder::new()
            .name("holders".to_owned())
            .spawn(move || {
                // At idle priority, so sizing never slows what the person
                // or a build does. A Mac's only way lowers the whole
                // process, passes too, so there it runs as it is.
                #[cfg(target_os = "linux")]
                crate::commands::idle();
                let walk = Walk::start();
                let sized = crate::holders::measure(places);
                // A ledger that won't write leaves the holders unsaid only
                // in how much they grew.
                let grew = crate::ledger::record(&state, now, &sized).unwrap_or_else(|error| {
                    say!("disk-guard: keeping the ledger: {error}");
                    crate::ledger::Grown::new()
                });
                *measured.lock().unwrap_or_else(PoisonError::into_inner) = Some((now, sized, grew));
                walk.end()
            });
        match started {
            Ok(thread) => self.measuring = Some(thread),
            Err(error) => say!("disk-guard: measuring what holds the disks: {error}"),
        }
    }

    /// Looks at the guard's own scopes for one frozen that nothing
    /// remembers, once a guard is first able to freeze, and again after a
    /// look that failed, telling of a failure once until its reason
    /// changes.
    pub(super) fn adopt_own_scopes(&mut self, tick: &Tick) {
        let due = self.scopes_due.is_some_and(|(at, _)| tick.monotonic >= at);
        let Some(freeze) = self.freeze.as_mut().filter(|_| due) else {
            return;
        };
        let (memory, watched, processes) = (&mut self.memory, &self.watched, &self.processes);
        let adopted = adopt_the_unrecorded(freeze.as_mut(), memory, processes, watched, tick.wall);
        let Err(error) = adopted else {
            self.scopes_due = None;
            if self.scopes_refused.take().is_some() {
                say!("disk-guard: looked at its own frozen scopes after failures");
            }
            return;
        };
        let waited = self.scopes_due.map_or(0.0, |(_, wait)| wait);
        let wait = (2.0 * waited).clamp(RELIST_FIRST, RELIST_LONGEST);
        if self.scopes_refused.as_ref() != Some(&error) {
            say!("disk-guard: looking for its own frozen scopes: {error}; again in {wait:.0} s");
        }
        self.scopes_refused = Some(error);
        self.scopes_due = Some((tick.monotonic + wait, wait));
    }

    /// Freezes what's filling a critically full disk with nothing left to
    /// take, and thaws what was frozen once its disk has room again, or
    /// lets it go when somebody thawed it by hand. Only the account's own
    /// processes, outside its sessions, and never the guard.
    pub(super) fn runaways(&mut self, tick: &Tick) {
        // Who writes is sampled while any disk is short, freezing or not,
        // so the status and the notices can name what fills one.
        let pressed = self
            .watched
            .values()
            .any(|watched| watched.band > Band::Healthy);
        let samples = if pressed {
            // SAFETY: geteuid only reads the process's own credentials.
            let me = unsafe { libc::geteuid() };
            let samples: Vec<_> = writers::sample(&self.processes)
                .into_iter()
                .filter(|sample| sample.uid == me)
                .collect();
            self.writers.observe(samples.clone(), tick.wall);
            Some(samples)
        } else {
            self.writers = Writers::default();
            None
        };
        let Some(freeze) = self.freeze.as_mut() else {
            return;
        };
        let (memory, watched) = (&mut self.memory, &self.watched);
        let looked = (self.unfrozen_looked).is_some_and(|at| tick.wall - at < REFREEZE_AFTER);
        if !looked && adopt_the_frozen(freeze.as_mut(), memory, &self.processes, watched, tick.wall)
        {
            self.unfrozen_looked = Some(tick.wall);
        }
        // First what's frozen: thawed with room, let go when thawed already.
        thaw(
            freeze.as_mut(),
            &self.watched,
            &mut self.memory,
            &mut self.journal,
            tick,
        );
        let Some(samples) = samples else {
            return;
        };
        // SAFETY: geteuid only reads the process's own credentials.
        let me = unsafe { libc::geteuid() };
        forget_the_gone(&mut self.memory, &samples);
        let Some(writer) = self.writers.dominant(WRITING_WINDOW, tick.wall) else {
            return;
        };
        let Some(in_place) = freezable(&writer, &self.memory, me, tick.wall) else {
            return;
        };
        let unit = crate::freeze::unit_for(writer.pid);
        // A critically full disk whose last pass found nothing left, and that
        // the writer has a file open on.
        let Some((path, band)) = self
            .watched
            .iter()
            .filter(|(_, watched)| {
                watched.band == Band::CriticallyFull
                    && watched
                        .rest
                        .is_some_and(|rest| rest.band == Band::CriticallyFull)
            })
            .find(|(device, _)| writes_on(&self.processes, writer.pid, **device))
            .map(|(_, watched)| (watched.path.clone(), watched.band))
        else {
            return;
        };
        let pids = writers::descendants(&samples, writer.pid);
        let description = format!(
            "{} (pid {}), frozen by disk-guard for filling {}",
            writer.name,
            writer.pid,
            path.display()
        );
        let this = (writer.pid, writer.start);
        let saving = (self.memory_path.as_path(), &mut self.damaged);
        recorded_before_asking(&mut self.memory, saving, this, tick.wall);
        let asked = if in_place {
            freeze.freeze_in_place(&unit)
        } else {
            freeze.freeze(&unit, &pids, &description)
        };
        let outcome = match asked {
            Ok(()) => {
                let unfrozen = &mut self.memory.unfrozen;
                unfrozen.retain(|&(pid, start, _)| (pid, start) != this);
                self.memory.frozen.push(Frozen {
                    unit,
                    pid: writer.pid,
                    start: writer.start,
                    name: writer.name.clone(),
                    path: path.clone(),
                    at: tick.wall,
                });
                Outcome::Reclaimed
            }
            Err(why) => Outcome::Failed(why),
        };
        let line = Line::Action {
            at: tick.wall,
            band,
            path: named(&path, &format!("{}:{}", writer.name, writer.pid)),
            kind: "freeze".to_owned(),
            size: writer.written,
            outcome,
        };
        journaled(&mut self.journal, &line);
    }

    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, of which only the presence
    /// counts, or a call an account's calls-heard says is on, at the
    /// monotonic time `now`.
    pub(super) fn heed_holds(&mut self, now: f64) {
        let mark = self
            .config
            .writer_holds
            .iter()
            .find(|mark| fs::symlink_metadata(mark).is_ok());
        let heard = self
            .config
            .calls_heard
            .as_ref()
            .map_or(crate::calls::Heard::Nothing, |runtimes| {
                crate::calls::heard(runtimes, std::time::SystemTime::now())
            });
        self.call_heard = call_goes_on(&heard, self.call_heard, now);
        let held = mark.is_some() || self.call_heard.is_some();
        if held != self.writers_held {
            let holds = "so no pass, listing, collection, measure or marks start short of \
                         nearly full";
            match (mark, heard) {
                (Some(mark), _) => say!("disk-guard: {} stands, {holds}", mark.display()),
                (None, crate::calls::Heard::On(file)) => {
                    say!(
                        "disk-guard: a call is on, as {} says, {holds}",
                        file.display()
                    );
                }
                _ => say!("disk-guard: the writers' hold is over"),
            }
        }
        self.writers_held = held;
    }

    /// The worst band any watched disk was last measured in, which a
    /// writers' hold on what serves them all gives way to.
    pub(super) fn worst_band(&self) -> Band {
        self.watched
            .values()
            .map(|watched| watched.band)
            .max()
            .unwrap_or(Band::Healthy)
    }

    /// Makes upkeep due at once when a boot has ended every program, and so
    /// everything they left in temp, or a guard with new rules starts,
    /// which may judge more spent. What an owner leaves is spent the moment
    /// it ends, so waiting six hours for routine upkeep only keeps bytes
    /// nobody will read. A tree whose last holder or quest ended since the
    /// last look is noted for a pass of its own over that tree alone, as a
    /// producer whose watched files said something new, as a cache gaining
    /// a version ends an old one's use, is run on its own, since only it
    /// has news, an hour or more after it last ran.
    pub(super) fn watch_owners(&mut self, tick: &Tick) {
        if self
            .owners_at
            .is_some_and(|at| tick.monotonic - at < OWNERS_EVERY)
        {
            return;
        }
        self.owners_at = Some(tick.monotonic);
        let Ok(boot) = crate::sys::boot(Path::new("/proc/stat")) else {
            return;
        };
        let processes = &self.processes;
        let running = |pid: u32, started: f64| {
            crate::sys::started(processes, pid).is_some_and(|ticks| {
                let since = boot.wall + crate::units::float(ticks) / boot.ticks;
                (since - started).abs() <= 2.0
            })
        };
        let seen = Owners {
            boot: tick.boot.clone(),
            guard: std::env::current_exe().ok(),
            spent: spent_trees(&self.config, running, (&tick.boot, &boot))
                .into_iter()
                .filter(|tree| tree.exists())
                .collect(),
        };
        self.hear_producers(tick);
        // A snapshot cut since the last look, or every one at the guard's
        // start, may hold a build no survey has timed yet, so it's looked
        // at again an hour on.
        let snapshots = pinned_trees(&self.config);
        let cut = self
            .snapshots_known
            .as_ref()
            .is_none_or(|known| snapshots.iter().any(|tree| !known.contains(tree)));
        if cut && !snapshots.is_empty() {
            let at = tick.wall + crate::trees::SNAPSHOT_UNUSED;
            self.snapshot_spends = Some(self.snapshot_spends.map_or(at, |soon| soon.min(at)));
        }
        self.snapshots_known = Some(snapshots);
        // A snapshot's build an hour unused is spent as surely as one whose
        // holder ended, though nothing about its holder changed.
        let snapshot_spent = self.snapshot_spends.is_some_and(|at| tick.wall >= at);
        if snapshot_spent {
            self.snapshot_spends = None;
            self.upkeep_due();
            self.mark_spent();
        }
        // A builds disk passing its budget changes no holder, and on a
        // healthy root nothing else would bring upkeep for six hours. It
        // spends nothing, so its upkeep waits out a survey's spacing as
        // any upkeep merely due again does.
        let looked = self
            .budget_looked
            .is_some_and(|at| tick.wall - at < crate::survey::BUDGET_LOOKS_EVERY);
        if !looked && crate::survey::past_budget(&self.config) {
            self.budget_looked = Some(tick.wall);
            self.upkeep_due();
        }
        // On 2 December each session's end made upkeep due past a survey's
        // spacing, and its survey walked every source, 12 GB, to free
        // nothing: six of them in three hours. A tree's end has a pass of
        // its own over that tree, which `clear_ended` runs.
        let ended = self
            .memory
            .owners
            .as_ref()
            .is_none_or(|before| before.boot != seen.boot || before.guard != seen.guard);
        // A new boot's upkeep goes past the spacing and judges them all.
        if let Some(before) = self.memory.owners.as_ref()
            && before.boot == seen.boot
        {
            let fresh = seen
                .spent
                .iter()
                .filter(|tree| !before.spent.contains(*tree));
            self.memory.ended.extend(fresh.cloned());
        }
        // A guard's own restart makes upkeep due too, but spends nothing, so
        // only a new boot goes past a survey's spacing.
        let spent = self
            .memory
            .owners
            .as_ref()
            .is_some_and(|before| before.boot != seen.boot);
        if ended {
            self.upkeep_due();
            if spent {
                self.mark_spent();
            }
        }
        self.memory.owners = Some(seen);
    }

    /// Notes the producers whose watched files said something new, for
    /// `produce` to survey and run, and forgets the rest of any the
    /// configuration names no longer: only a run ended one, so it stayed
    /// for good.
    fn hear_producers(&mut self, tick: &Tick) {
        let sources = &self.config.sources;
        let named = |name: &String| matches!(sources.get(name), Some(Source::Producer { .. }));
        self.memory.unrun.retain(|name, _| named(name));
        // Why a command was held off is kept for podman's prunes too.
        self.memory
            .unrun_why
            .retain(|name, _| self.config.names_command(name));
        self.produced = self
            .config
            .sources
            .iter()
            .filter(|(name, source)| match source {
                // One its survey offered nothing within the hour keeps what
                // it heard, and is not walked for it again until the hour
                // is up. One with no window on a healthy disk is never
                // heard, since a producers' pass plans as healthy upkeep
                // and could not take it: the whole survey of the band it
                // runs from reads its news for itself.
                Source::Producer {
                    watch, every, from, ..
                } => {
                    let every = every.map(|span| span.0.as_secs_f64());
                    let unrun = self.memory.unrun.get(*name).copied();
                    crate::plan::producer_window(every, *from, Band::Healthy).is_some()
                        && crate::survey::rested(unrun, tick.wall)
                        && crate::survey::news(
                            watch,
                            self.memory.ran.get(*name).copied(),
                            self.memory.said.get(*name).copied(),
                            tick.wall,
                        )
                }
                _ => false,
            })
            .map(|(name, _)| name.clone())
            .collect();
    }
}
