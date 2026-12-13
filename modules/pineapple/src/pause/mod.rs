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
//! take is tried again each minute until it can, or less often, hourly
//! at the least, once only machines no link reaches are left
//! (src/pause/undoing.rs). A unit the machine names
//! to keep is never frozen, such as the compile cache Joel's own builds
//! read, or anything started for the demo itself; and while the stop
//! stands, [`tend`] freezes agents' work started since, as `pineapple
//! serve` asks it to each time it looks.

mod afresh;
mod beyond;
mod both;
pub mod carry;
mod cgroup;
mod last;
mod later;
mod reach;
mod standing;
mod stopping;
mod system;
mod tending;
mod told;
pub mod typed;
mod undoing;
mod units;
mod words;

use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

pub use cgroup::agents_cgroup;
pub use last::{ends, here_first, last, unwritten};
pub use reach::{TURN, script, session_ids, sessions};
pub use stopping::{stop, stop_told};
pub use system::{AT_ONCE, Runs, System, unstarted};
pub use tending::Tending;
pub use told::{recorded, refused_again, said};
pub use words::{LINE_MOST, SAID_MOST, named, one_line, typed};

use reach::Reached;
use words::{couldnt, quoted};

use crate::resume;

/// The folder under the state folder where what each stop paused is kept.
pub const PAUSED: &str = "paused";

/// How long a resume that couldn't take a step waits to try it again.
const RETRY_MS: u64 = 60_000;

/// What the daemon minds from one look to the next of stops whose
/// records can't be written: when each standing stop's starts were
/// last asked, and what each resumed stop's undo left; and each stop
/// whose own record a look told as unread and none since has read, by
/// its id. One whose pause is then taken away, its record never
/// reading, stays minded, so no end is said until the daemon starts
/// again: the record is unread still, and an end would say it reads.
/// And each stop a look left with nothing kept of what it pauses.
#[derive(Default)]
struct Minding {
    starts: standing::Minded,
    undone: undoing::Unmarked,
    unread: Vec<String>,
    unkept: afresh::Unkept,
}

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
    /// Whether what was asked landed on the machine, or may have: false
    /// only where it can't have, as when it never ran there, no link
    /// carried it, the machine's node refused it or nothing was sent,
    /// so nothing of it is there to undo.
    pub reached: bool,
    /// The realm it was asked in, when the plan names realms, so a machine
    /// in two that took one and not the other says which; none for here.
    pub realm: Option<String>,
    /// The stop it took, or whose undo, by id: several stops' undos
    /// told as one say by it whose record a machine is owed.
    pub stop: String,
}

/// What a stop standing couldn't hold again at a look, and why; or
/// its record's folder that an ask couldn't sync, though the stop holds;
/// or what a look couldn't read, of a stop's own record or of what
/// stops paused here, which it knows no standing stop for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unheld {
    /// What it is of: a realm's starts, one way agents' work or timers
    /// couldn't be held, the stop's record or what went unread, so the
    /// journal rations each apart.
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
    /// What is told of each stop said here that stood with nothing
    /// kept of what it paused, which this look kept afresh.
    pub afresh: Vec<String>,
    /// The realms whose agents' starts, open while a stop stands, are
    /// refused now; mycelium's own realm is the empty name.
    pub refused: Vec<String>,
    /// What a stop standing couldn't hold again: agents' starts open
    /// that couldn't be refused, or work and timers that couldn't be
    /// listed, written down, frozen or stopped; a record's folder
    /// that couldn't be synced; and, whether or not a stop stands,
    /// what the look couldn't read of what stops paused here.
    pub unheld: Vec<Unheld>,
    /// Whether agents' starts were listed this time, as they are each
    /// minute, so none refused and none failing says they stand refused.
    pub asked_starts: bool,
    /// Each stop standing, by its id, so what was told is told afresh
    /// once none of the last look's stands or may.
    pub stood: Vec<String>,
    /// Each stop not yet undone whose own record the look couldn't
    /// read, by its id: it may stand, so it counts among the last
    /// look's stops, and is taken for standing in nothing else.
    pub unread: Vec<String>,
    /// Whether the look's read of the stops left unread the record
    /// of a stop in `unread`, of one a look before had there where
    /// whoever tends minds that from look to look, its listing not
    /// reaching it among them, or of one minded with nothing kept:
    /// no end of a record told unread, or of what couldn't be kept
    /// afresh, is said at such a look. Another record unread there,
    /// as an undone stop's, of which nothing is told, holds none back.
    pub left_unread: bool,
    /// How each machine took each resume, by its stop's id.
    pub took: Vec<(String, Vec<Took>)>,
    /// Each stop among `took` that no resume ended, by its id: what
    /// is under its name here was read and is no record of it.
    pub recordless: Vec<String>,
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

/// What `pineapple serve` does each time it looks, unless a stop or a
/// resume is under way: while a stop-all stands, freezes agents' work and
/// stops agents' timers started since, and each minute refuses agents'
/// starts found open, adding each to what it paused so its resume undoes
/// them too, or where its record can't be written those it names
/// already; once its record is resumed, however that was, undoes what
/// it paused, as [`settle`] does, but never while a newer stop-all
/// stands, whose hold that undo would let go. A stop whose own record
/// the machine couldn't read at this look is taken for neither: what
/// it paused is left as it is, nothing started since is held, no
/// other stop's pause is undone while it may stand, and that is told
/// as what the look couldn't hold; only a resume Joel types here,
/// whatever stop it names, undoes it unread ([`settle`]), and ends
/// nothing by that: its pause is never marked undone while its
/// record can't be read, so once that reads as standing it holds
/// again. A record that is gone, torn, no text or JSON that is no
/// object was read: it stands
/// for no stop, and is undone on this machine, each machine it
/// reached asked nothing. What a stop paused here whose record
/// couldn't be read, or wasn't listed, is another matter
/// (`Unpaused`): the look comes to no stop for it, so holds nothing
/// again for that stop, undoes nothing of it and holds no other
/// stop's undo back for it, and tells that too as what it couldn't
/// hold, whether or not a stop stands. A look holds this machine
/// alone: one the stop reached keeps nothing a look there reads, so
/// its starts are asked refused at the stop and by nothing after. A
/// record that can't be written is told as what the look couldn't hold
/// or undo, and fails nothing else of it. A stop said here that
/// stands with nothing kept of what it paused has that kept afresh,
/// and is held by it from this look (src/pause/afresh.rs).
///
/// # Errors
///
/// Why the pause folder's lock couldn't be opened or taken.
pub fn tend(
    plan: &Plan,
    state: &Path,
    host: &str,
    at: u64,
    runs: &mut dyn Runs,
) -> io::Result<Tended> {
    let mut minded = Minding::default();
    tend_minding(plan, state, host, (at, &mut minded), runs)
}

/// Tends as [`tend`] does, minding in `minded` when each standing
/// stop's starts were asked with its record unwritten, and what each
/// resumed stop's undo left with its record unwritten, which only a
/// caller that keeps it from look to look paces to each minute: `tend`
/// keeps none, so asks, and undoes whole, at each look.
fn tend_minding(
    plan: &Plan,
    state: &Path,
    host: &str,
    (at, minded): (u64, &mut Minding),
    runs: &mut dyn Runs,
) -> io::Result<Tended> {
    let Some(_held) = try_lock(state)? else {
        return Ok(Tended {
            skipped: true,
            ..Tended::default()
        });
    };
    let (stops, unread) = resume::read(&state.join("stops"));
    let standing: Vec<String> = stops.iter().map(|stop| stop.id.clone()).collect();
    let mut tended = Tended::default();
    let mut starts = standing::Gathered::default();
    let (mut paused, unpaused) = pauses_read(state);
    tended.unheld.extend(standing::unpaused(&unpaused));
    let unkept = afresh::kept(state, host, &stops, (&mut paused, &unpaused), &mut tended);
    let mut records: Vec<Value> = paused.into_iter().map(|one| one.1).collect();
    // What the look couldn't read of a record's stop. One that was
    // read is held or undone as it reads, whatever of its folder went
    // unread.
    let unread_of = |paused: &Value| undoing::unread_of(paused, &unread);
    // Whether a stop holds every other stop's undo back: one not yet
    // undone that stands, or that the look couldn't read and so may
    // stand. Undone is as the record here says: a pause a look undid
    // whole and couldn't mark so may stand all the same, as one whose
    // stop was torn at that look and reads whole after. This is from
    // the look's one read of the stops, whose failures it knows: a
    // second read could fail where the first didn't, and take a stop
    // that stands for none.
    let held = records.iter().any(|one| {
        let stands = one["id"]
            .as_str()
            .is_some_and(|id| standing.iter().any(|one| one == id));
        one["undone"].is_null() && (stands || unread_of(one).is_some())
    });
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
            // The try an undo noted is struck before anything is held,
            // so that write is of the record as read. Then frozen, so
            // nothing asked of mycelium holds that up in this look. A
            // node that never answers still holds up the look after it,
            // and a resume waiting on the pause folder, by up to three
            // asks' wait once a minute, as it does a stop, and twice in
            // a minute where a record's note fails at one look and takes
            // at the next; and a systemd that gives one show of the
            // running units no answer, by each part's wait at every look
            // and its own hourly, or at every look where so few run that
            // a part would be that show, systemd refuses each part, or
            // the record can't be written.
            minded.undone.rested(state, paused, at);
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
            if let Some(asked) =
                standing::hold_starts(plan, state, paused, at, &mut minded.starts, runs)
            {
                starts.gather(&mut tended, asked);
            }
            tended.stood.push(id);
        } else if let Some(missed) = unread_of(paused) {
            tended.unheld.push(standing::unread(&id, missed));
            tended.unread.push(id);
        } else if held {
            // No try reads its resume yet, so the look notes one.
            minded.undone.resume_noted(state, paused);
        } else if minded.undone.due(paused, at) {
            // A record its undo couldn't write fails that undo's last
            // step and no more of the look: the stops after are undone too.
            if let Some(tried) = minded.undone.undo(plan, state, paused, host, at, runs) {
                tended
                    .recordless
                    .extend(tried.recordless.then(|| id.clone()));
                tended.took.push((id, tried.took));
            }
        }
    }
    let Tended { froze, missed, .. } = &mut tended;
    missed.retain(|unit| !froze.contains(unit));
    let unkept = minded.unkept.mind(unkept, &unread, &unpaused, &mut tended);
    for id in &tended.unread {
        if !minded.unread.contains(id) {
            minded.unread.push(id.clone());
        }
    }
    minded.unread.retain(|id| unread.of(&file_of(id)).is_some());
    tended.left_unread = unkept || !minded.unread.is_empty();
    Ok(tended)
}

/// Undoes what each stop-all under `state` paused once its record is
/// resumed, however that was: by Joel's command, or his Resume in the
/// launcher; waiting for a stop or a tend under way to finish. Answers
/// how each machine took it: a record that couldn't be marked undone is
/// a step this machine couldn't take, and each stop after it is undone
/// all the same. Like any step not taken it is no error here: what
/// asks this says it, or doesn't, as it does any other.
///
/// # Errors
///
/// Why the pause folder's lock couldn't be opened or taken.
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
            took.extend(undoing::undo(plan, state, &mut paused, host, at, runs));
        }
    }
    Ok(took)
}

/// What is said after the machines a resume is still owed to.
const UNRESUMED: &str = " not yet resumed";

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
        let kept = paused["machines"].as_array().into_iter().flatten();
        let machines: Vec<String> = Reached::once(kept.filter_map(Reached::from_kept))
            .iter()
            .map(Reached::named)
            .collect();
        if !machines.is_empty() {
            left.push(format!("{}{UNRESUMED}", machines.join(", ")));
        }
    }
    left
}

/// Whether a stop-all stands under `state`: one whose record isn't resumed
/// and whose pause isn't undone.
#[must_use]
pub fn stands(state: &Path) -> Option<String> {
    stands_among(&pauses(state), &standing_ids(state))
}

/// As [`stands`], of the pauses `paused` and the stops `standing` by
/// id, for whoever has read both already and would have one read of
/// each say all it says.
fn stands_among(paused: &[(PathBuf, Value)], standing: &[String]) -> Option<String> {
    paused
        .iter()
        .filter(|(_, paused)| paused["undone"].is_null())
        .filter_map(|(_, paused)| paused["id"].as_str())
        .find(|id| standing.iter().any(|stands| stands == id))
        .map(str::to_owned)
}

fn standing_ids(state: &Path) -> Vec<String> {
    resume::standing(&state.join("stops"))
        .into_iter()
        .map(|stop| stop.id)
        .collect()
}

/// What each stop-all under `state` paused, from its `.json` files only.
fn pauses(state: &Path) -> Vec<(PathBuf, Value)> {
    pauses_read(state).0
}

/// What of the pauses kept under a state folder gave no record of
/// one, each by its path with why. What a stop paused under such a
/// file, or under a record its folder's listing didn't come to, no
/// look holds again and nothing undoes (`tend_minding`, [`settle`]),
/// so whoever tells of the pauses says it. What a listing cut short
/// did give is read, held and undone as ever.
#[derive(Debug, Default, PartialEq, Eq)]
struct Unpaused {
    /// The folder, where it couldn't be listed for any reason but that
    /// the machine finds none, or its listing was cut short, which
    /// leaves unread each record it didn't come to. One the machine
    /// says isn't found is no fault: no stop paused anything here.
    /// Any other failure to list names it, a state folder that is
    /// itself a file among them.
    folder: Option<String>,
    /// Each `.json` file listed that couldn't be read, or that reads
    /// and is no record of a pause, in the files' order.
    records: Vec<String>,
}

impl Unpaused {
    /// The first to name: the folder where it didn't list whole, since
    /// what it didn't come to may be any stop's, and else the first
    /// record that gave none.
    fn first(&self) -> Option<&str> {
        let record = || self.records.first();
        self.folder.as_ref().or_else(record).map(String::as_str)
    }
}

/// As [`pauses`], and beside them what gave no record of a pause.
fn pauses_read(state: &Path) -> (Vec<(PathBuf, Value)>, Unpaused) {
    let folder = state.join(PAUSED);
    let named = |why: &io::Error| format!("{}: {why}", folder.display());
    let (files, cut) = match fs::read_dir(&folder) {
        Ok(entries) => listed(entries.map(|entry| entry.map(|entry| entry.path()))),
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Default::default(),
        Err(why) => (Vec::new(), Some(why)),
    };
    let mut unread = Unpaused {
        folder: cut.as_ref().map(named),
        records: Vec::new(),
    };
    let mut found = Vec::new();
    for path in files {
        match read_paused(&path) {
            Ok(paused) => found.push((path, paused)),
            Err(why) => unread.records.push(format!("{}: {why}", path.display())),
        }
    }
    (found, unread)
}

/// The `.json` files among `entries`, a folder's listing, in their
/// names' order, and the error that cut the listing short where one
/// did: what it gave before that is kept and nothing is asked of it
/// after.
fn listed(entries: impl Iterator<Item = io::Result<PathBuf>>) -> (Vec<PathBuf>, Option<io::Error>) {
    let (mut files, mut cut) = (Vec::new(), None);
    for entry in entries {
        match entry {
            Ok(path) if path.extension().is_some_and(|kind| kind == "json") => files.push(path),
            Ok(_) => {}
            Err(why) => {
                cut = Some(why);
                break;
            }
        }
    }
    files.sort();
    (files, cut)
}

/// The record of a pause kept at `path`, or why it gave none.
fn read_paused(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|why| why.to_string())?;
    let paused: Value =
        serde_json::from_str(&text).map_err(|why| format!("it holds no record: {why}"))?;
    if paused["id"].as_str().is_none() {
        return Err("it names no stop".to_owned());
    }
    Ok(paused)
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

/// The pause folder held for a resume's undo, waiting for whoever
/// holds it, so a stop, a resume and serve's tending never write what
/// a stop paused at once.
fn lock(state: &Path) -> io::Result<File> {
    let file = lock_file(state)?;
    file.lock()?;
    Ok(file)
}

/// The pause folder held for a stop, as [`lock`] holds it, but only by
/// a lock that opens for writing, as a stop took it before a look
/// could read it: where the lock can't be written a stop fails here,
/// with nothing kept or asked. It is the lock's own writing that is
/// asked, not its folder's: where the folder is shut around a lock
/// that still opens for writing, a stop keeps its own record and is
/// answered as standing with nothing held ([`stood`]), as it ever was.
fn lock_written(state: &Path) -> io::Result<File> {
    let file = written_lock(state)?;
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

/// Whether another holds the pause folder under `state` now, as a
/// stop does while it is pressed and a resume while it is undone,
/// asked of the lock as it stands and making none: not where there
/// is no lock, nor where it can't be opened or asked. It is asked as
/// one that reads, which every such holder refuses and a handle
/// opened only to read may ask wherever a lock is kept. Where the
/// lock is free the ask holds it as a reader for the moment it takes,
/// so a look of the daemon's tending that asks in that moment is
/// passed over until its next (`tend_minding`); a stop or a resume
/// only waits it out.
fn held_now(state: &Path) -> bool {
    let Ok(lock) = File::open(state.join(PAUSED).join(".lock")) else {
        return false;
    };
    matches!(lock.try_lock_shared(), Err(fs::TryLockError::WouldBlock))
}

/// The pause folder's lock opened for writing, made where there is
/// none.
fn written_lock(state: &Path) -> io::Result<File> {
    let folder = state.join(PAUSED);
    fs::create_dir_all(&folder)?;
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(".lock"))
}

/// The pause folder's lock for a look or a resume's undo. Where it
/// can't be opened for writing, whatever the refusal, as a disk gone
/// read-only gives one of its own, it is opened for reading as it
/// stands. On a local disk that holds it against the same holders, the
/// lock being the file's however each opened it; where a lock wants a
/// handle that writes, as over NFS, taking it fails, and the lock's
/// refusal is the answer in place of the open's. A look then goes on
/// to freeze again the work its record names, which needs nothing
/// written, where it used to fail whole and leave work the jobs
/// sorter thawed running. What it can't write it tells, as it does of
/// a record that can't be put in place, so work started since the
/// stop still runs on. A stop resumed and not yet undone is undone
/// there, at a look or by a resume typed where no newer stop stands,
/// its mark that couldn't be written told as a step not taken, as
/// wherever its record can't be written (undoing.rs): each such
/// stop is undone, and the daemon, minding what it undid, doesn't
/// undo it again. Where no lock was made before and none can be, why
/// it couldn't be made is the answer.
fn lock_file(state: &Path) -> io::Result<File> {
    written_lock(state)
        .or_else(|unwritten| File::open(state.join(PAUSED).join(".lock")).map_err(|_| unwritten))
}

/// Why a stop failed once its own record was kept, and what that leaves:
/// the stop stands, so sessions park on it though nothing was stopped
/// or frozen, agents' starts weren't refused and no other machine was
/// asked. Where what it pauses was `noted` once, a look goes on to
/// freeze agents' work when it can write, and a minute on to ask the
/// starts mycelium lists open refused, but none asks another machine:
/// the carrier gives the stop to each whose own node keeps its stops,
/// and has each that takes it by a run asked once the pause's record
/// can be written (src/pause/carry/every.rs),
/// and a stop said again is answered only as standing already, which
/// the failure says since that answer exits clean; where it never was,
/// each look tries to keep it afresh (src/pause/afresh.rs) and holds
/// so from the one that can, asking the starts at once; until then
/// nothing here says one stands, so a stop said again is a second.
fn stood(error: &io::Error, noted: bool) -> io::Error {
    let after = if noted {
        "each look freezes agents' work once it can write that down and, from a minute \
         after the stop, asks to refuse the starts mycelium lists open, but no other \
         machine was asked to stop: a later look asks each, one that takes the stop by \
         a run only once that can be written down, until pineapple resume all ends it, \
         and a stop said again before then is told only that this one stands"
    } else {
        "each look tries to write that down, and from the one that can freezes agents' \
         work and asks to refuse the starts mycelium lists open, but no other machine \
         was asked to stop: a later look asks each, one that takes the stop by a run \
         only once that is written down, until pineapple resume all ends it; a stop \
         said again before a look has written that down stands beside this one, and \
         after is told only that this one stands"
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
    place_paused(state, id, paused, crate::placed::synced).map(|_unsynced| ())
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
    crate::placed::synced(&file)?;
    fs::rename(&written, &path)?;
    // And its folder, so a realm written down before it is asked is still
    // written down after a power loss that its node's hold outlasts.
    let synced = File::open(&folder).and_then(|folder| sync(&folder));
    Ok(synced.err())
}

/// An id as the file its record is kept in, as [`crate::record::keep`] names it.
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
