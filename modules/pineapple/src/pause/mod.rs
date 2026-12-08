//! A stop on everything that Joel says himself, for a time when nothing of
//! the agents' may run, as through a demo: `pineapple stop all`.
//!
//! The stop's record parks every session and holds every write, as any
//! stop on everything does (the harness's pineapple-workflow). What a
//! record can't reach is the machine's own: agents' starts, their timers,
//! and the work they left running. So the stop also refuses agents' starts
//! (`mycelium starts stop`), stops the timers the machine names as
//! agents', freezes each unit of agents' work in the jobs slice, and asks
//! each other machine running a session to stop the same way. The jobs
//! slice's awaited part is left running, since that is where Joel's own
//! terminal puts its busy work (../slices/jobs-sorter).
//!
//! What was paused is written beside the stops, under `paused/`, before
//! any of it is done, so a resume undoes exactly that and no more: a timer
//! that wasn't running stays stopped, and starts Joel had refused already
//! stay refused. Undoing a step that never happened does no harm, so a
//! stop cut short is still resumed whole, and a step a resume couldn't
//! take is tried again each minute until it can. A unit the machine names
//! to keep is never frozen, such as the compile cache Joel's own builds
//! read, or anything started for the demo itself; and while the stop
//! stands, [`tend`] freezes agents' work started since, as `pineapple
//! serve` asks it to each time it looks.

mod beyond;
pub mod carry;
mod cgroup;
mod last;
mod reach;
mod standing;
mod system;
mod tending;
mod units;
mod words;

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

pub use cgroup::agents_cgroup;
pub use last::{ends, last, unwritten};
pub use reach::{script, session_ids, sessions};
pub use system::{Runs, System, unstarted};
pub use tending::Tending;
pub use words::{LINE_MOST, SAID_MOST, one_line};

use reach::Reached;
use words::{and, couldnt, cut, named};

use crate::record;
use crate::resume;

/// The folder under the state folder where what each stop paused is kept.
pub const PAUSED: &str = "paused";

/// How long a resume that couldn't take a step waits to try it again.
const RETRY_MS: u64 = 60_000;

/// What a machine pauses for a stop on everything, as its config names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// systemd's own command, run as `--user`.
    pub systemctl: PathBuf,
    /// mycelium's command, for starts and the other machines; none, neither.
    pub mycelium: Option<PathBuf>,
    /// The agents' timers, as names or systemd's patterns (`cadence*.timer`).
    pub timers: Vec<String>,
    /// Other machines that stop with this one, by mycelium's names, beside
    /// each it lists a session on.
    pub machines: Vec<String>,
    /// The realms this machine's mycelium joins, each with agents of its
    /// own; none, mycelium's default alone.
    pub realms: Vec<String>,
    /// The units never frozen, as names or patterns (`*demo*`).
    pub keep: Vec<String>,
}

impl Plan {
    /// The plan in `text`, the JSON a machine's config writes.
    ///
    /// # Errors
    ///
    /// What the text lacks, or why it isn't JSON.
    pub fn from_json(text: &str) -> Result<Plan, String> {
        let value: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
        let systemctl = value
            .get("systemctl")
            .and_then(Value::as_str)
            .ok_or("it names no systemctl")?;
        Ok(Plan {
            systemctl: PathBuf::from(systemctl),
            mycelium: value
                .get("mycelium")
                .and_then(Value::as_str)
                .map(PathBuf::from),
            timers: names(&value, "timers"),
            machines: names(&value, "machines"),
            realms: names(&value, "realms"),
            keep: names(&value, "keep"),
        })
    }
}

/// How one machine took a stop or its resume: done, or why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Took {
    /// The machine, by its name.
    pub machine: String,
    /// Each step it couldn't take, said plainly; none when all were taken.
    pub failed: Vec<String>,
    /// Whether the stop's record stands there, so its sessions park.
    pub recorded: bool,
    /// Whether what was asked reached the machine, or may have: false only
    /// when it never ran there, so nothing of it is there to undo.
    pub reached: bool,
    /// The realm it was asked in, when the plan names realms, so a machine
    /// in two that took one and not the other says which; none for here.
    pub realm: Option<String>,
}

/// What a stop standing couldn't hold again at a look, and why; or
/// its record's folder that an ask couldn't sync, though the stop holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unheld {
    /// What it is of: a realm's starts, one way agents' work or timers
    /// couldn't be held or the stop's record, so the journal rations each
    /// apart.
    pub what: String,
    /// What Joel is told of it, with what it leaves open and when it is
    /// tried again.
    pub why: String,
}

/// What [`tend`] did: the work it froze, the starts it refused again,
/// and how each machine took a resume it finished.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tended {
    /// Whether the look was passed over, a stop or a resume under way
    /// holding the pause folder: nothing here says what stands.
    pub skipped: bool,
    /// Agents' work started since the stop, frozen now, each named
    /// once though two stops froze it.
    pub froze: Vec<String>,
    /// Agents' work and timers frozen or stopped now that a stop
    /// couldn't list when it was said, so running then or started
    /// since; none of them among `froze`.
    pub missed: Vec<String>,
    /// Agents' timers a stop had noted, found running and stopped, each
    /// named once though two stops found it.
    pub found_running: Vec<String>,
    /// The realms whose agents' starts, open while a stop stands, are
    /// refused now; mycelium's own realm is the empty name.
    pub refused: Vec<String>,
    /// What a stop standing couldn't hold again: agents' starts open
    /// that couldn't be refused, or work and timers that couldn't be
    /// listed, written down, frozen or stopped; and a record's folder
    /// that couldn't be synced.
    pub unheld: Vec<Unheld>,
    /// Whether agents' starts were listed this time, as they are each
    /// minute, so none refused and none failing says they stand refused.
    pub asked_starts: bool,
    /// Each stop standing, by its id, so what was told is told afresh
    /// once none of the last look's stands.
    pub stood: Vec<String>,
    /// How each machine took each resume, by its stop's id.
    pub took: Vec<(String, Vec<Took>)>,
}

/// A stop on everything said by Joel at `host`, at `at` in milliseconds.
#[must_use]
pub fn record(id: &str, host: &str, at: u64) -> Value {
    json!({
        "id": id,
        "shadow": false,
        "said_by": "joel",
        "where": format!("pineapple stop all on {host}"),
        "words": "pineapple stop all",
        "heard_at": at,
        "by_joel": true,
        "reaches": ["everything"],
        "fell_back": false,
        "resumed": Value::Null,
    })
}

/// The stop's id, named for when it was said.
#[must_use]
pub fn id(at: u64) -> String {
    format!("stop-all-{at}")
}

/// Says the stop `id` on this machine, `host`, and on each other machine
/// it reaches, under the state folder `state`: its record, then what it
/// pauses, written down before any of it is done. Agents' timers and
/// work here are stopped and frozen first, ahead of all it asks of
/// mycelium ([`beyond`]), whose node may answer nothing for each ask's
/// whole wait; so a systemd slow to answer holds those asks back by its
/// own waits instead.
///
/// # Errors
///
/// Why the record or what it pauses here couldn't be written, with
/// nothing stopped or frozen yet, and what stands all the same where
/// the stop's own record was kept ([`stood`]); the steps after are
/// taken whether or not each succeeds, and each one that fails is said
/// in the answer.
pub fn stop(
    plan: &Plan,
    state: &Path,
    id: &str,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Vec<Took>> {
    let _held = lock(state)?;
    let said = record(id, host, at);
    record::keep(&state.join("stops"), id, &said)?;
    let mut paused = json!({
        "id": id,
        "at": at,
        "timers": [],
        "froze": [],
        "machines": [],
        "starts": [],
        "starts_asked": at,
        "undone": Value::Null,
        "retry_at": Value::Null,
    });
    // Written at once, so a second stop finds this one standing, and as
    // having listed neither agents' work nor their timers yet, so a stop
    // cut off here leaves a record that doesn't read as having.
    paused[standing::UNLISTED] = json!(["timers", "work"]);
    write_paused(state, id, &paused).map_err(|error| stood(&error, false))?;
    let mut failed = Vec::new();
    let (timers, work, unlisted, parted) = listed(plan, runs, &mut failed);
    standing::note_parted(&mut paused, parted.as_deref(), false, at);
    paused["timers"] = json!(timers);
    paused["froze"] = json!(work);
    if unlisted.is_empty() {
        paused
            .as_object_mut()
            .map(|record| record.remove(standing::UNLISTED));
    } else {
        paused[standing::UNLISTED] = json!(unlisted);
    }
    // Written down, then done at once, with nothing asked of mycelium
    // between: each ask of it may wait its whole limit.
    write_paused(state, id, &paused).map_err(|error| stood(&error, true))?;
    if !timers.is_empty() {
        let asked = units::user(&["stop"], &timers);
        step(
            runs,
            &plan.systemctl,
            &asked,
            "stop agents' timers",
            &mut failed,
        );
    }
    if let Some((running, why)) = units::settle(plan, runs, "freeze", &work) {
        failed.push(couldnt(&format!("freeze {}", named(&running)), &why));
    }
    let keep = |paused: &Value| write_paused(state, id, paused);
    let others = beyond::asked(plan, host, &said, &keep, &mut paused, &mut failed, runs);
    let mut took = vec![Took {
        machine: host.to_owned(),
        failed,
        recorded: true,
        reached: true,
        realm: None,
    }];
    took.extend(others);
    Ok(took)
}

/// Undoes what the stop `id` paused here and on each machine it reached,
/// once its record is resumed, and marks what it paused undone; what it
/// couldn't undo is kept, to be tried again after a minute.
fn undo(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Vec<Took>> {
    let id = paused["id"].as_str().unwrap_or_default().to_owned();
    let (froze, timers, starts) = (
        names(paused, "froze"),
        names(paused, "timers"),
        names(paused, "starts"),
    );
    let machines: Vec<Reached> = paused["machines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Reached::from_kept)
        .collect();
    let mut failed = Vec::new();
    let frozen = units::settle(plan, runs, "thaw", &froze).map_or_else(Vec::new, |(left, why)| {
        failed.push(couldnt(&format!("thaw {}", named(&left)), &why));
        left
    });
    let timers_left = units::start(plan, runs, &timers).map_or_else(Vec::new, |(left, why)| {
        failed.push(couldnt(
            &format!("start agents' timers {}", named(&left)),
            &why,
        ));
        left
    });
    let starts_left = reach::resume_starts(plan, runs, &starts, &mut failed);
    let mut took = vec![Took {
        machine: host.to_owned(),
        failed,
        recorded: true,
        reached: true,
        realm: None,
    }];
    let said = fs::read_to_string(state.join("stops").join(format!("{}.json", file_of(&id))))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let mut machines_left = Vec::new();
    for machine in &machines {
        let one = match &said {
            Some(said) => reach::elsewhere(plan, runs, machine, said, "resume"),
            None => Took {
                machine: machine.machine.clone(),
                failed: vec!["its stop's record here can't be read".to_owned()],
                recorded: false,
                reached: true,
                realm: machine.realm.clone(),
            },
        };
        if one.failed.is_empty() {
            took.push(one);
        } else if one.reached || machine.asked {
            machines_left.push(machine.kept());
            took.push(one);
        }
        // Otherwise the resume never ran there, and nothing says the stop
        // did, as a stop kept before it was asked can't: there is nothing
        // to undo, so it isn't tried again.
    }
    if took.iter().all(|one| one.failed.is_empty()) {
        paused["undone"] = json!(at);
        paused["retry_at"] = Value::Null;
    } else {
        paused["froze"] = json!(frozen);
        paused["timers"] = json!(timers_left);
        paused["starts"] = json!(starts_left);
        paused["machines"] = json!(machines_left);
        paused["retry_at"] = json!(at + RETRY_MS);
    }
    write_paused(state, &id, paused)?;
    Ok(took)
}

/// What `pineapple serve` does each time it looks, unless a stop or a
/// resume is under way: while a stop-all stands, freezes agents' work and
/// stops agents' timers started since, and each minute refuses agents'
/// starts found open, adding each to what it paused so its resume undoes
/// them too; once its record is resumed, however that was, undoes what
/// it paused, as [`settle`] does, but never while a newer stop-all
/// stands, whose hold that undo would let go. It holds this machine
/// alone: one the stop reached keeps nothing a look there reads, so
/// its starts are asked refused at the stop and by nothing after.
///
/// # Errors
///
/// Why what a stop paused couldn't be read or written.
pub fn tend(
    plan: &Plan,
    state: &Path,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Tended> {
    let Some(_held) = try_lock(state)? else {
        return Ok(Tended {
            skipped: true,
            ..Tended::default()
        });
    };
    let standing = standing_ids(state);
    let held = stands(state).is_some();
    let mut tended = Tended::default();
    let mut starts = standing::Gathered::default();
    let mut records: Vec<Value> = pauses(state).into_iter().map(|one| one.1).collect();
    for index in 0..records.len() {
        // Read at each record, so what a look just noted of another
        // stop's is weighed with it. What a later record's look notes
        // isn't: where systemd lists for that one and not this, this
        // one's line says more runs on than does, until the next look.
        let beside = standing::Beside::of(&records, index, &standing);
        let kept = standing::kept(&records, index, &standing, at);
        let paused = &mut records[index];
        let id = paused["id"].as_str().unwrap_or_default().to_owned();
        if !paused["undone"].is_null() {
            continue;
        }
        if standing.contains(&id) {
            // Frozen first, so nothing asked of mycelium holds that up
            // in this look. A node that never answers still holds up the
            // look after it, and a resume waiting on the pause folder,
            // by up to three asks' wait once a minute, as it does a stop;
            // and a systemd that gives one show of the running units no
            // answer, by each part's wait at every look and its own hourly,
            // or at every look where so few run that a part would be that
            // show, systemd refuses each part, or the record can't be written.
            let again = standing::hold(plan, state, paused, beside, (at, kept.as_deref()), runs);
            for unit in again.paused {
                if !tended.froze.contains(&unit) {
                    tended.froze.push(unit);
                }
            }
            for unit in again.missed {
                if !tended.missed.contains(&unit) {
                    tended.missed.push(unit);
                }
            }
            for timer in again.found {
                if !tended.found_running.contains(&timer) {
                    tended.found_running.push(timer);
                }
            }
            tended.unheld.extend(again.unheld);
            if let Some(asked) = standing::hold_starts(plan, state, paused, at, runs) {
                starts.gather(&mut tended, asked);
            }
            tended.stood.push(id);
        } else if !held && paused["retry_at"].as_u64().is_none_or(|retry| retry <= at) {
            let took = undo(plan, state, paused, host, at, runs)?;
            tended.took.push((id, took));
        }
    }
    let Tended { froze, missed, .. } = &mut tended;
    missed.retain(|unit| !froze.contains(unit));
    Ok(tended)
}

/// Agents' timers and work as a stop lists them, and which of the two
/// it couldn't list whole, each told in `failed`. Those are kept in the
/// stop's record, so the look that lists them doesn't say that what ran
/// at the stop started since. Last, why one show of the running units
/// failed, where it did.
fn listed(
    plan: &Plan,
    runs: &mut dyn Runs,
    failed: &mut Vec<String>,
) -> (Vec<String>, Vec<String>, Vec<&'static str>, Option<String>) {
    let mut unlisted = Vec::new();
    let parted;
    let timers = units::active_timers(plan, runs).unwrap_or_else(|why| {
        failed.push(standing::unlisted_at_stop("timers", &why));
        unlisted.push("timers");
        Vec::new()
    });
    let work = match units::agents_work(plan, runs, None) {
        Ok(work) => {
            parted = work.parted.as_ref().map(|parted| parted.why.clone());
            let unshown = work.parted.and_then(|parted| parted.unshown);
            unlisted.extend(unshown.as_ref().map(|_| "work"));
            failed.extend(unshown.map(|left| standing::part_shown(&left, false, false)));
            work.shown.into_iter().map(|unit| unit.id).collect()
        }
        Err(why) => {
            parted = why.waited().map(str::to_owned);
            failed.push(standing::unlisted_at_stop("work", why.why()));
            unlisted.push("work");
            Vec::new()
        }
    };
    (timers, work, unlisted, parted)
}

/// Undoes what each stop-all under `state` paused once its record is
/// resumed, however that was: by Joel's command, or his Resume in the
/// launcher; waiting for a stop or a tend under way to finish. Answers
/// how each machine took it.
///
/// # Errors
///
/// Why what a stop paused couldn't be read or marked undone.
pub fn settle(
    plan: &Plan,
    state: &Path,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Vec<Took>> {
    let _held = lock(state)?;
    // An older stop's undo would let go what a newer one, standing, holds.
    if stands(state).is_some() {
        return Ok(Vec::new());
    }
    let standing = standing_ids(state);
    let mut took = Vec::new();
    for (_, mut paused) in pauses(state) {
        let id = paused["id"].as_str().unwrap_or_default().to_owned();
        if paused["undone"].is_null() && !standing.contains(&id) {
            took.extend(undo(plan, state, &mut paused, host, at, runs)?);
        }
    }
    Ok(took)
}

/// What each stop-all resumed, but not yet undone, still holds, as Joel
/// is told it: what a tend that took the undo from his resume, or one
/// that couldn't finish it, left to be tried again.
#[must_use]
pub fn left(state: &Path) -> Vec<String> {
    let standing = standing_ids(state);
    let mut left = Vec::new();
    for (_, paused) in pauses(state) {
        let id = paused["id"].as_str().unwrap_or_default();
        if !paused["undone"].is_null() || standing.iter().any(|one| one == id) {
            continue;
        }
        for (key, held) in [("froze", "frozen"), ("timers", "stopped")] {
            let units = names(&paused, key);
            if !units.is_empty() {
                left.push(format!("{} {held}", units.join(", ")));
            }
        }
        if !names(&paused, "starts").is_empty() {
            left.push("agents' starts refused".to_owned());
        }
        let machines: Vec<String> = paused["machines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Reached::from_kept)
            .map(|one| one.machine)
            .collect();
        if !machines.is_empty() {
            left.push(format!("{} not yet resumed", machines.join(", ")));
        }
    }
    left
}

/// The machines whose sessions park for a stop that `took`, each once.
#[must_use]
pub fn recorded(took: &[Took]) -> Vec<&str> {
    let mut machines: Vec<&str> = Vec::new();
    for one in took.iter().filter(|one| one.recorded) {
        if !machines.contains(&one.machine.as_str()) {
            machines.push(&one.machine);
        }
    }
    machines
}

/// The one line Joel is told of a stop or its resume, `act` as
/// "stopping" or "resuming": how many sessions, on which machines, and
/// each step a machine couldn't take, with why.
#[must_use]
pub fn said(act: &str, took: &[Took], sessions: Option<usize>) -> String {
    let reached = recorded(took);
    let count = match sessions {
        Some(1) => "1 session".to_owned(),
        Some(count) => format!("{count} sessions"),
        None => "every session".to_owned(),
    };
    let mut line = if reached.is_empty() {
        format!("{act} nothing fully")
    } else {
        format!("{act} {count} on {}", and(&reached))
    };
    let after = if act == "resuming" {
        ", tried again each minute"
    } else {
        ""
    };
    for one in took.iter().filter(|one| !one.failed.is_empty()) {
        let so = if one.recorded || act == "resuming" {
            after
        } else if !one.reached {
            ", so its agents run on"
        } else {
            ", so its agents may run on"
        };
        let machine = one_line(&one.machine, " ");
        let at = one.realm.as_ref().map_or_else(
            || machine.clone(),
            |realm| format!("{machine} in {}", one_line(realm, " ")),
        );
        line = format!("{line}; {at} {}{so}", one.failed.join(", "));
    }
    cut(line, LINE_MOST)
}

/// The line Joel is told when agents' starts in `realms`, found open
/// while a stop stands, were refused again.
#[must_use]
pub fn refused_again(realms: &[String]) -> String {
    let named: Vec<&str> = realms
        .iter()
        .map(String::as_str)
        .filter(|realm| !realm.is_empty())
        .collect();
    if named.is_empty() {
        "refused agents' starts again, open while a stop stands".to_owned()
    } else {
        format!(
            "refused agents' starts again in {}, open while a stop stands",
            and(&named)
        )
    }
}

/// Whether a stop-all stands under `state`: one whose record isn't resumed
/// and whose pause isn't undone.
#[must_use]
pub fn stands(state: &Path) -> Option<String> {
    let standing = standing_ids(state);
    pauses(state)
        .into_iter()
        .filter(|(_, paused)| paused["undone"].is_null())
        .filter_map(|(_, paused)| paused["id"].as_str().map(str::to_owned))
        .find(|id| standing.contains(id))
}

fn standing_ids(state: &Path) -> Vec<String> {
    resume::standing(&state.join("stops"))
        .into_iter()
        .map(|stop| stop.id)
        .collect()
}

/// What each stop-all under `state` paused, from its `.json` files only.
fn pauses(state: &Path) -> Vec<(PathBuf, Value)> {
    let Ok(entries) = fs::read_dir(state.join(PAUSED)) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, Value)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .filter_map(|path| {
            let paused = serde_json::from_str::<Value>(&fs::read_to_string(&path).ok()?).ok()?;
            paused["id"].as_str()?;
            Some((path, paused))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn names(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// Runs `program`, noting in `failed` that it couldn't `what` when it
/// fails; answers whether it ran.
fn step(
    runs: &mut dyn Runs,
    program: &Path,
    args: &[String],
    what: &str,
    failed: &mut Vec<String>,
) -> bool {
    match runs.run(program, args) {
        Ok(_) => true,
        Err(why) => {
            failed.push(couldnt(what, &why));
            false
        }
    }
}

/// The pause folder held, waiting for whoever holds it, so a stop, a
/// resume and serve's tending never write what a stop paused at once.
fn lock(state: &Path) -> io::Result<File> {
    let file = lock_file(state)?;
    file.lock()?;
    Ok(file)
}

/// The pause folder held, or none while another holds it.
fn try_lock(state: &Path) -> io::Result<Option<File>> {
    let file = lock_file(state)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

fn lock_file(state: &Path) -> io::Result<File> {
    let folder = state.join(PAUSED);
    fs::create_dir_all(&folder)?;
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(".lock"))
}

/// Why a stop failed once its own record was kept, and what that leaves:
/// the stop stands, so sessions park on it though nothing was stopped
/// or frozen, agents' starts weren't refused and no other machine was
/// asked. Where what it pauses was `noted` once, a look goes on to
/// freeze agents' work when it can write, and a minute on to ask the
/// starts mycelium lists open refused, but none asks another machine,
/// and a stop said again is answered only as standing already, which
/// the failure says since that answer exits clean; where it never was,
/// no look knows of the stop, and nothing here says one stands, so it
/// can be said again.
fn stood(error: &io::Error, noted: bool) -> io::Error {
    let after = if noted {
        "each look freezes agents' work once it can write that down and, from a minute \
         after the stop, asks to refuse the starts mycelium lists open, but no other \
         machine was asked to stop, and none is until pineapple resume all ends it and a \
         stop is said again: one said before that is told only that this one stands"
    } else {
        "no look freezes agents' work or refuses their starts for it, and no other \
         machine was asked to stop: a stop said again does all of that once it can be \
         written, and pineapple resume all ends each"
    };
    io::Error::new(
        error.kind(),
        format!(
            "couldn't write what it pauses here ({error}); the stop itself is written and \
             stands with nothing stopped or frozen and agents' starts not refused, so \
             sessions park, and {after}"
        ),
    )
}

fn paused_file(state: &Path, id: &str) -> PathBuf {
    state.join(PAUSED).join(format!("{}.json", file_of(id)))
}

fn write_paused(state: &Path, id: &str, paused: &Value) -> io::Result<()> {
    place_paused(state, id, paused, File::sync_all).map(|_unsynced| ())
}

/// Puts `paused` in place as the record of the stop `id`, and answers
/// why `sync` couldn't sync its folder after, where it couldn't. A sync
/// that fails isn't a record unwritten: it is in place, so answering
/// that it failed would have its caller act on the old one; only an
/// ask of agents' starts tells it, and all else goes on.
fn place_paused(
    state: &Path,
    id: &str,
    paused: &Value,
    sync: fn(&File) -> io::Result<()>,
) -> io::Result<Option<io::Error>> {
    let path = paused_file(state, id);
    let folder = state.join(PAUSED);
    fs::create_dir_all(&folder)?;
    let written = path.with_extension("new");
    let mut file = File::create(&written)?;
    file.write_all(format!("{paused:#}\n").as_bytes())?;
    // Synced before it takes the record's place, as a tend writes it each
    // minute: a machine that loses power keeps the old record or the new,
    // never an empty one that no resume could undo.
    file.sync_all()?;
    fs::rename(&written, &path)?;
    // And its folder, so a realm written down before it is asked is still
    // written down after a power loss that its node's hold outlasts.
    let synced = File::open(&folder).and_then(|folder| sync(&folder));
    Ok(synced.err())
}

/// An id as the file its record is kept in, as [`record::keep`] names it.
fn file_of(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// `text` as one word for sh, in single quotes.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}
