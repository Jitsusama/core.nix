//! Lanes left idle, told to the cells that started and own them.
//!
//! Long because each of its cases pins one rule of which lane is told,
//! to whom and with which door, and they read best beside the rules.
//!
//! A hub starts lanes on other machines and moves on to the next piece,
//! so a lane that finished, or stalled, sits idle until someone counts.
//! On 29 Nov 2026 the census found 55 lanes idle over three hours,
//! 130 hours of them past that mark, and 56 were ended by hand between
//! 09:30 and 13:30 EST once a person's sweep found them. Only the node
//! that relayed a lane's start knows whose it is (its starter by the
//! book, and the owner the start named), so that node says so.
//!
//! Each minute the node looks at every session its book names a starter
//! or an owner for. One idle past [`IDLE_AFTER`], waiting on nothing its
//! person must answer, is told once to each of those cells running on
//! this machine: one finding a cell, listing each such lane with its held
//! id and the words that end it. A lane is told again only once it has
//! run a turn and gone idle afresh, since its stretch is keyed by when
//! its last turn ended, or once a day while it stays idle. What was told
//! is kept in a file of its realm's own beside the node's book of
//! starts ([`Told`]), so a node started again, as each take of one
//! starts it, tells nothing twice.
//!
//! A lane waiting on a command of its own isn't idle but at work: on
//! 3 Dec 2026 a watch out for five hours was told as idle, its owner
//! ended it as the notice offered, and the watch was dark for 28
//! minutes. So a lane holding the lease the harness claims for each
//! background command it hands off ([`waiting`]), one this machine's
//! harness notes jobs out for, as a wait, a fleet or a round
//! ([`with_jobs`]), or one whose presence lists what it `waits` on, is
//! never told. Such leases cross no link and the notes are this machine's,
//! so a lane elsewhere is judged by its presence and any kept here by its id.
//!
//! Only the node of the machine where a cell runs tells it, so a start
//! relayed from one machine and booked on both is told once. An owner
//! named on a third machine is not told. The notice is a finding, never
//! an order: the cell gives the lane work or ends it.
//!
//! It names a door that opens: `mycelium holds HELD end` for a lane here
//! or one this node's book started there, since a far machine ends a
//! hold for its starter only where its own book took the start as
//! relayed from here. On 30 Nov 2026 a lane on a laptop its own machine
//! had started was offered that end, which refused. Any other lane is
//! asked to end itself, with `mycelium holds self end`.
//!
//! The hold a lane elsewhere is held as is its machine's word, and it
//! may be an id a hold on this machine bears. This node reads an id as
//! a hold of its own first, so a cell that ran the end beside such an
//! id would end itself, or another lane of its own here. Such a lane
//! is told by no id and asked to end itself ([`Door::ItselfUnnamed`]),
//! whatever this node's book says it started there.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use crate::forage;
use crate::record::{Session, State};

mod pi_runs;

pub use pi_runs::pi_runs;

/// How the harness opens the subject of the lease it claims for each
/// background command a session hands off, given up as the command ends.
const BACKGROUND: &str = "background ";

/// The clock ticks a second a process's start is counted in (Linux's
/// `USER_HZ`).
const TICKS_A_SECOND: i64 = 100;

/// How long a lane sits idle before its cells are told: half an hour, the
/// mark past which hubs treat a quiet lane as stalled.
pub const IDLE_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(30);

/// How long a stretch told is remembered, from when it was told: a day,
/// after which a lane still idle is told once more.
const KEPT_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// The most lanes one notice lists; past it, the rest are counted.
const LISTED_MOST: usize = 20;

/// The most a harness's note of a session's jobs may hold and be read:
/// a mebibyte. The harness is not in this tree; where its notes were
/// looked at, each was a plain file of a few hundred bytes, one line
/// for each job out.
const NOTE_MOST: u64 = 1 << 20;

/// The most notes one read names unread in the log; past it, the rest
/// are counted, and named at the reads after.
const SAID_MOST: usize = 8;

/// The notes, and the notes' folder, that the log was told are unread
/// and that the last read still found so, each by its path, kept for
/// the node's life so the log says each as it is first found unread
/// and not at every read.
#[derive(Debug, Default)]
pub struct Unreads {
    said: Mutex<HashSet<PathBuf>>,
}

impl Unreads {
    /// The lines to say of `unread`, what a read of the folder
    /// `running` just found unread ([`with_jobs`]): one for each not
    /// said since it was last read, in the order of their paths,
    /// [`SAID_MOST`] at most and then how many more, which the reads
    /// after name. One read since and unread once more is said again.
    /// A folder that can't be listed tells nothing of its notes, so
    /// what was said of them stands. Two reads at once are taken in
    /// the order they end, so the one begun first may forget what the
    /// other said, which the read after then says once more, or say
    /// a note mended since.
    pub fn newly(&self, running: &Path, unread: &[(PathBuf, String)]) -> Vec<String> {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let found: HashSet<&PathBuf> = unread.iter().map(|(path, _)| path).collect();
        let listed = !found.iter().any(|path| *path == running);
        said.retain(|path| found.contains(&path) || !listed);
        let mut new: Vec<_> = unread
            .iter()
            .filter(|(path, _)| !said.contains(path))
            .collect();
        new.sort();
        let mut lines = Vec::new();
        for (path, line) in new.iter().take(SAID_MOST) {
            said.insert(path.clone());
            lines.push(line.clone());
        }
        if new.len() > SAID_MOST {
            let more = new.len() - SAID_MOST;
            lines.push(format!(
                "and {more} more of the job notes in {} can't be read, to be named at the \
                 reads after",
                quoted(running)
            ));
        }
        lines
    }
}

/// `path` as a line of the log names it: within quotes, each quote,
/// backslash and control in it escaped, since a note's name is its
/// harness's to choose and mustn't read as the node's own words.
fn quoted(path: &Path) -> String {
    format!("\"{}\"", path.display().to_string().escape_debug())
}

/// Why the note at `path` wasn't read, as the log says it: looked at
/// again once the read failed, which gives no reason. None where it
/// is gone since the folder listed it, as the harness takes a note
/// away when its session's jobs end, which is no fault to say.
fn unread_why(path: &Path) -> Option<String> {
    why_unread(path, (NOTE_MOST, "a mebibyte"))
}

/// Why the file at `path`, read where it is a plain file of `most`
/// bytes at most, said as `said`, wasn't: looked at again once the
/// read failed, which gives no reason. None where it isn't there.
fn why_unread(path: &Path, (most, said): (u64, &str)) -> Option<String> {
    let why = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => return Some(format!("can't be looked at ({error})")),
        Ok(found) if found.file_type().is_symlink() => "is a link",
        Ok(found) if !found.is_file() => "is no plain file",
        Ok(found) if found.len() > most => return Some(format!("holds over {said}")),
        Ok(_) => "can't be opened or read",
    };
    Some(why.to_owned())
}

/// A lane's idle stretch: its session and when its last turn ended.
pub(super) type Stretch = (String, jiff::Timestamp);

/// The most the file of what was told is read to, in bytes: far past
/// what a day's telling writes, so one grown or put there can't fill
/// the node.
const TOLD_MOST: u64 = 8 << 20;

/// The stretches already told, by the cell told, each with when it was
/// told, let go a day after. A lane that drops out of sight for a
/// while, as over a link's drop, is not told again when it comes back.
/// Where it names a file ([`Self::kept_in`]) they are kept there past
/// the node's life, so a node started again tells none of them twice;
/// one that names none keeps them for its own life alone.
#[derive(Debug, Default)]
pub struct Told {
    stretches: Mutex<HashMap<(String, Stretch), jiff::Timestamp>>,
    /// Where they are kept, a line each.
    kept: Option<PathBuf>,
}

/// A stretch told, as its line in the file keeps it.
#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    /// The cell told, by its address.
    cell: String,
    /// The lane's session.
    session: String,
    /// When its last turn ended.
    since: jiff::Timestamp,
    /// When the cell was told.
    told: jiff::Timestamp,
}

impl Told {
    /// The stretches `file` keeps as told, each a line, and kept there
    /// from here on: those of a node that ran before this one, so a
    /// start tells no cell twice. Until 7 December 2026 they were kept
    /// for a node's life alone, and each start of one told every cell
    /// again of every lane still idle, which started a turn in each.
    /// A line that doesn't read as one is passed over, whatever its
    /// bytes, and a file that isn't there is none told yet. It is read
    /// where it is a plain file of [`TOLD_MOST`] bytes at most, never
    /// through a link.
    ///
    /// # Errors
    ///
    /// Where the file is there and can't be read so, or holds lines
    /// none of which reads as a stretch told: its caller keeps none as
    /// told, and says so. The error names the file.
    pub fn kept_in(file: PathBuf) -> io::Result<Self> {
        let unread = |why: &str| io::Error::other(format!("{} {why}", quoted(&file)));
        let Some(bytes) = forage::read_at_most(&file, TOLD_MOST) else {
            return match why_unread(&file, (TOLD_MOST, "eight mebibytes")) {
                Some(why) => Err(unread(&why)),
                None => Ok(Self::keeping_in(file)),
            };
        };
        let mut stretches = HashMap::new();
        let mut passed_over = 0_usize;
        let lines = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.trim_ascii().is_empty());
        for line in lines {
            match serde_json::from_slice::<Kept>(line) {
                Ok(kept) => {
                    stretches.insert((kept.cell, (kept.session, kept.since)), kept.told);
                }
                Err(_) => passed_over += 1,
            }
        }
        if stretches.is_empty() && passed_over > 0 {
            return Err(unread(&format!(
                "holds {passed_over} lines, none a stretch told"
            )));
        }
        Ok(Self {
            stretches: Mutex::new(stretches),
            kept: Some(file),
        })
    }

    /// The stretches `file` keeps as told ([`Self::kept_in`]), or,
    /// where nothing stands at `file` yet, those `earlier` keeps, read
    /// the same way, and kept in `file` from here on: `earlier` is
    /// what a node kept before each realm's node kept a file of its
    /// own, so a start after tells no cell again of what that file
    /// still holds. It is never written, and is read at each start
    /// until `file` is there, which the first notice sent makes it,
    /// and no more after. Where two realms' nodes shared it, each
    /// takes all it holds as told, the other realm's lines too: a
    /// line holds back only the notice of the stretch it names to the
    /// cell it names, which that cell was sent, and each goes a day
    /// after it was told, however late it was read here.
    ///
    /// Which file is read rests on `file` standing alone, so anything
    /// there, a link or a folder too, leaves `earlier` unread. A node
    /// from before each realm kept its own, run again after this one,
    /// reads and writes `earlier` only, and this one after it reads
    /// `file` only, so each such step tells its cells once more.
    ///
    /// # Errors
    ///
    /// As [`Self::kept_in`], of whichever file was read, naming it.
    pub fn kept_in_after(file: PathBuf, earlier: &Path) -> io::Result<Self> {
        let none_yet = matches!(
            fs::symlink_metadata(&file),
            Err(error) if error.kind() == io::ErrorKind::NotFound
        );
        if !none_yet {
            return Self::kept_in(file);
        }
        let mut told = Self::kept_in(earlier.to_path_buf())?;
        told.kept = Some(file);
        Ok(told)
    }

    /// None told yet, kept in `file` from here on.
    #[must_use]
    pub fn keeping_in(file: PathBuf) -> Self {
        Self {
            stretches: Mutex::default(),
            kept: Some(file),
        }
    }

    /// Marks `notice`'s lanes told to its cell at `now`, once it was
    /// sent, and writes all it holds as told to its file, where it
    /// names one: whole, beside it, and then in its place, so a reader
    /// finds the file as it was or as it is
    /// ([`crate::carry::settle::put_whole`]). What stands where the
    /// lines are set aside is taken away first, so nothing is written
    /// through a link, and lines that can't be put in place aren't
    /// left there. One writes at a time, under the lock on what was
    /// told, and each realm's node keeps a file of its own. It holds a
    /// day's telling at most ([`Self::trim`]), so the file never grows
    /// past that.
    ///
    /// # Errors
    ///
    /// Where the file can't be written, naming it: the stretch is told
    /// for this node's life all the same.
    pub fn sent(&self, notice: &Notice, now: jiff::Timestamp) -> io::Result<()> {
        let mut stretches = self
            .stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for stretch in &notice.stretches {
            stretches.insert((notice.cell.clone(), stretch.clone()), now);
        }
        let Some(file) = &self.kept else {
            return Ok(());
        };
        let mut lines = String::new();
        for ((cell, (session, since)), told) in stretches.iter() {
            let kept = Kept {
                cell: cell.clone(),
                session: session.clone(),
                since: *since,
                told: *told,
            };
            let line = serde_json::to_string(&kept).map_err(io::Error::other)?;
            lines.push_str(&line);
            lines.push('\n');
        }
        crate::carry::settle::put_whole(file, lines.as_bytes())
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", quoted(file))))
    }

    /// Whether `stretch` was told to `cell`.
    pub(super) fn told(&self, cell: &str, stretch: &Stretch) -> bool {
        self.stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(&(cell.to_owned(), stretch.clone()))
    }

    /// Lets go of each stretch told over [`KEPT_FOR`] before `now`, or
    /// as far after it: one told by a clock that ran ahead for a while
    /// would else stand until the clock caught up with it, however long
    /// that was, kept past every start.
    pub(super) fn trim(&self, now: jiff::Timestamp) {
        self.stretches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|_, told| now.duration_since(*told).abs() < KEPT_FOR);
    }
}

/// One cell's notice: the cell told, what it is told, and the stretches
/// it tells of, marked told once it is sent ([`Told::sent`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The cell told, by its address.
    pub cell: String,
    /// What it is told.
    pub text: String,
    /// The lanes' stretches it tells of.
    pub stretches: Vec<Stretch>,
}

/// A lane idle past the mark, as its notice lists it.
#[derive(Clone, Copy)]
struct Idle<'a> {
    session: &'a Session,
    held: &'a str,
    since: jiff::Timestamp,
    /// How it is ended from the machine that tells of it.
    door: Door,
}

/// How a lane a notice lists is ended from the machine that tells of
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// `mycelium holds HELD end` here ends it.
    ByItsHold,
    /// Only its own ask ends it.
    Itself,
    /// Only its own ask ends it, and the hold its machine names isn't
    /// repeated: something of a hold on the telling machine bears that
    /// id, or that machine can't look, so it can't tell the id from
    /// a hold of its own, which an end asked there by it would end
    /// where one lives.
    ItselfUnnamed,
}

/// The sessions waiting on a command of their own, by id: each whose
/// holding among `holdings`, the mesh's lease files, holds a heavy lease
/// the harness claimed for a background command, not lapsed by `now`,
/// since one a crashed pi left would otherwise keep its lane from being
/// told for good.
pub fn waiting(holdings: &[Value], now: jiff::Timestamp) -> HashSet<String> {
    holdings
        .iter()
        .filter(|holding| {
            holding["leases"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|lease| {
                    lease["kind"] == "heavy"
                        && lease["subject"]
                            .as_str()
                            .is_some_and(|subject| subject.starts_with(BACKGROUND))
                        && lease["until"]
                            .as_str()
                            .and_then(|until| until.parse::<jiff::Timestamp>().ok())
                            .is_none_or(|until| until > now)
                })
        })
        .filter_map(|holding| holding["session"].as_str().map(str::to_owned))
        .collect()
}

/// The sessions of this machine with jobs out, by id: each whose note in
/// `running`, the folder where the harness notes the jobs each session has
/// out, lists one and names as its owner a pi that `runs` says still runs
/// as started at the second the note says. A note covers what no lease
/// does, as a plain wait, a fleet or a review round, and it outlives no
/// pi, as a pid reused started at another second. A note that can't be
/// read counts as waiting, and a folder that can't be read, though there,
/// is none at all, so a lane at work is never told idle for want of a
/// read; a machine whose harness notes nothing has no jobs out. A note
/// is read only where it is a plain file of at most [`NOTE_MOST`],
/// never through a link and never waiting on a pipe's writer, since a
/// session's harness writes the folder and no one note there may hold
/// its reader or flood it: any other is unread. The notes are not
/// counted, so a folder of very many still costs a read of each. Each
/// note unread, and a folder that can't be listed, is added to `unread`
/// by its path with the line the log says of it ([`Unreads`]), its
/// path within quotes ([`quoted`]); but not a note gone since it was
/// listed ([`unread_why`]).
pub fn with_jobs(
    running: &Path,
    runs: impl Fn(i64, Option<i64>) -> bool,
    unread: &mut Vec<(PathBuf, String)>,
) -> Option<HashSet<String>> {
    let folder = match fs::read_dir(running) {
        Ok(folder) => folder,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(HashSet::new()),
        Err(error) => {
            let said = format!(
                "the job notes' folder {} can't be listed ({error}), so no lane is told idle \
                 and no orphan still standing is ended",
                quoted(running)
            );
            unread.push((running.to_owned(), said));
            return None;
        }
    };
    let mut waiting = HashSet::new();
    // An entry the folder can't list names no session to count.
    for entry in folder.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let Some(session) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let note = match forage::read_at_most(&path, NOTE_MOST) {
            Some(text) => {
                serde_json::from_slice::<Value>(&text).map_err(|_| Some("isn't JSON".to_owned()))
            }
            None => Err(unread_why(&path)),
        };
        let note = match note {
            Ok(note) => note,
            Err(why) => {
                waiting.insert(session.to_owned());
                if let Some(why) = why {
                    let follows = "so its session counts as waiting on a job";
                    let said = format!("the job note {} {why}, {follows}", quoted(&path));
                    unread.push((path, said));
                }
                continue;
            }
        };
        let out = note["jobs"].as_array().is_some_and(|jobs| !jobs.is_empty());
        let owner = note["owner"].as_i64().filter(|owner| *owner > 0);
        if out && owner.is_some_and(|owner| runs(owner, note["started"].as_i64())) {
            waiting.insert(session.to_owned());
        }
    }
    Some(waiting)
}

/// The most seconds apart a pi's start and its note's may read and still
/// be the one start.
const STEP_MOST: u64 = 2;

/// When process `pid` started, in seconds since the epoch, where the
/// system says: on Linux its boot's second, from `btime`, and its start's
/// clock ticks, at the hundred a second every Linux on x86 and Arm counts
/// in; on macOS libproc's second.
fn started_second(pid: i64) -> Option<i64> {
    let at = i64::try_from(crate::receptor::started_at(u32::try_from(pid).ok()?)?).ok()?;
    if cfg!(target_os = "linux") {
        Some(super::standing::began()? / 1000 + at / TICKS_A_SECOND)
    } else {
        Some(at)
    }
}

/// The notices due at `now` for `sessions`, as the node on `machine` sees
/// them, leaving out each stretch `told` has told that cell and each lane
/// `waiting` names, each lane's door as `door` says it opens here.
pub fn notices(
    sessions: &[Session],
    machine: &str,
    now: jiff::Timestamp,
    told: &Told,
    (waiting, door): (&HashSet<String>, impl Fn(&Session) -> Door),
) -> Vec<Notice> {
    told.trim(now);
    let mut due: BTreeMap<String, Vec<Idle>> = BTreeMap::new();
    for session in sessions {
        if waiting.contains(&session.id) || waits(session) {
            continue;
        }
        let Some(mut lane) = idle(session, now) else {
            continue;
        };
        lane.door = door(session);
        let stretch = (session.id.clone(), lane.since);
        let cells: BTreeSet<String> = cells_of(session)
            .filter(|cell| runs_here(sessions, cell, machine))
            .map(str::to_ascii_uppercase)
            .collect();
        for cell in cells {
            if told.told(&cell, &stretch) {
                continue;
            }
            due.entry(cell).or_default().push(lane);
        }
    }
    due.into_iter()
        .map(|(cell, lanes)| Notice {
            text: told_of(&lanes, now),
            stretches: lanes
                .iter()
                .map(|lane| (lane.session.id.clone(), lane.since))
                .collect(),
            cell,
        })
        .collect()
}

/// `session` as a lane idle past the mark at `now`: held, idle since its
/// last turn ended, and waiting on nothing its person must answer.
fn idle(session: &Session, now: jiff::Timestamp) -> Option<Idle<'_>> {
    if session.state != State::Idle || session.wants.is_some() {
        return None;
    }
    let held = session.held.as_deref()?;
    let since = idle_since(session)?;
    (now.duration_since(since) >= IDLE_AFTER).then_some(Idle {
        session,
        held,
        since,
        door: Door::ByItsHold,
    })
}

/// The session of `machine` held as `held` among `now` that doesn't
/// stand as it stood among `before`, looked at earlier, if there is
/// one: one that came, ran a turn or changed its state between the two
/// looks, and so may have taken up work that a read made between them
/// missed. `at` is the node's clock, which what a presence says of
/// when it changed is held to ([`turn_marks`]).
pub(super) fn turned<'a>(
    before: &[Session],
    now: &'a [Session],
    (held, machine): (&str, &str),
    at: jiff::Timestamp,
) -> Option<&'a Session> {
    now.iter().find(|session| {
        session.machine == machine
            && session.held.as_deref() == Some(held)
            && !before.iter().any(|was| stood(was, session, at))
    })
}

/// Whether `session` stands as `was` stood: by its id on its machine,
/// held as it is, in the state it is in, with the marks a turn moves
/// ([`turn_marks`]) as they were, read at `at`.
fn stood(was: &Session, session: &Session, at: jiff::Timestamp) -> bool {
    was.id == session.id
        && was.machine == session.machine
        && was.held == session.held
        && was.state == session.state
        && turn_marks(was, at) == turn_marks(session, at)
}

/// What of `session` a turn moves, as its presence says them: since
/// when it stands as it does, when its last turn ended, and when it
/// last `changed`, which its harness writes as it first writes the
/// presence and as its session goes from idle to a run or back, and at
/// no beat. That last is a mark only where it reads as a time no later
/// than `at`, the node's clock, since one ahead of that clock can't
/// be trusted as when it changed. When the presence was written is no
/// mark where any of the three reads as a time, since a beat writes it
/// again with nothing done; where none does it is the one mark left,
/// as its idleness is counted from it ([`idle_since`]). A harness may
/// say the first only while a run is under way and the second only
/// once a model call has ended, as pi's does by its owner's reading,
/// so a lane idle since it started may say neither.
type Marks<'a> = (Option<&'a str>, &'a Value, Option<&'a str>, Option<&'a str>);

/// The [`Marks`] of `session`, read at `at`.
fn turn_marks(session: &Session, at: jiff::Timestamp) -> Marks<'_> {
    let last = &session.presence["usage"]["turns"]["last"]["at"];
    let timed = |said: &str| said.parse::<jiff::Timestamp>().ok();
    let changed = session.presence["changed"]
        .as_str()
        .filter(|said| timed(said).is_some_and(|changed| changed <= at));
    let unmarked = changed.is_none()
        && session.since.as_deref().and_then(timed).is_none()
        && last.as_str().and_then(timed).is_none();
    (
        session.since.as_deref(),
        last,
        changed,
        unmarked.then_some(session.at.as_str()),
    )
}

/// Whether `session`'s presence lists something of its own it waits on, a
/// background command, fleet or review round still out.
pub(super) fn waits(session: &Session) -> bool {
    session.presence["waits"]
        .as_array()
        .is_some_and(|waits| !waits.is_empty())
}

/// When `session` went idle: when its last turn ended, as its presence's
/// usage says, else its own `since`, else when its presence was last
/// written, which an idle presence leaves as its turn ended; the first of
/// them that reads as a time.
fn idle_since(session: &Session) -> Option<jiff::Timestamp> {
    let turn_ended = session.presence["usage"]["turns"]["last"]["at"].as_str();
    [
        turn_ended,
        session.since.as_deref(),
        Some(session.at.as_str()),
    ]
    .into_iter()
    .flatten()
    .find_map(|said| said.parse().ok())
}

/// The cells told of `session`: the cell the book says started it, and
/// the owner its start named, where either reads as an address.
fn cells_of(session: &Session) -> impl Iterator<Item = &str> {
    session
        .started_by
        .as_deref()
        .into_iter()
        .chain(session.owner.as_deref())
        .filter(|address| forage::is_address(address))
}

/// Whether `cell` runs as a session on `machine` now.
pub(super) fn runs_here(sessions: &[Session], cell: &str, machine: &str) -> bool {
    sessions.iter().any(|session| {
        session.machine == machine
            && matches!(session.state, State::Busy | State::Idle)
            && session.goes_by(cell)
    })
}

/// What a cell is told of `lanes` at `now`.
fn told_of(lanes: &[Idle], now: jiff::Timestamp) -> String {
    let count = lanes.len();
    let mark = IDLE_AFTER.as_mins();
    let mut text = if count == 1 {
        format!("A lane you started or own has sat idle {mark} min or more:")
    } else {
        format!("{count} lanes you started or own have sat idle {mark} min or more:")
    };
    for lane in lanes.iter().take(LISTED_MOST) {
        let minutes = now.duration_since(lane.since).as_mins();
        let title = lane.session.title.as_deref().unwrap_or("untitled");
        let held = match lane.door {
            Door::ItselfUnnamed => super::stood::AS_ONE_HERE,
            _ => super::stood::repeated(lane.held).unwrap_or(super::stood::NO_ID),
        };
        let _ = write!(
            text,
            "\n- {} on {}, held {held}, idle {minutes} min, titled \"{}\"{}",
            forage::one_line(&lane.session.address),
            forage::one_line(&lane.session.machine),
            forage::one_line(title),
            if lane.door == Door::ByItsHold {
                ""
            } else {
                ", which ends only itself"
            },
        );
    }
    if count > LISTED_MOST {
        let _ = write!(text, "\n- and {} more", count - LISTED_MOST);
    }
    text.push_str(if lanes.iter().all(|lane| lane.door == Door::ByItsHold) {
        "\nGive each work, or end it with `mycelium holds HELD end`."
    } else {
        "\nGive each work, or end it with `mycelium holds HELD end`, or, where it ends \
         only itself, by asking it to run `mycelium holds self end`."
    });
    text.push_str(" Each is told once until it runs a turn and goes idle again.");
    text
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// When the tests stand.
    fn now() -> jiff::Timestamp {
        "2026-11-29T19:00:00Z".parse().expect("a time")
    }

    /// `minutes` before now, as a presence says when.
    fn ago(minutes: i64) -> String {
        (now() - jiff::SignedDuration::from_mins(minutes)).to_string()
    }

    /// The session `address` on `machine`, standing as `state`, its last
    /// turn ended `minutes` ago and its presence written a minute ago, as
    /// a beat writes it.
    fn session(address: &str, machine: &str, state: State, minutes: i64) -> Session {
        Session {
            id: address.to_ascii_lowercase(),
            address: address.to_owned(),
            machine: machine.to_owned(),
            title: None,
            working_on: None,
            groups: Vec::new(),
            state,
            step: None,
            since: None,
            orchestrated_by: None,
            quest: None,
            wants: None,
            landings: Vec::new(),
            doing: None,
            mission: None,
            events: Vec::new(),
            window: None,
            held: None,
            started_by: None,
            owner: None,
            starter_quest: None,
            made_by: None,
            asked_by: None,
            returning: None,
            held_before: Vec::new(),
            joined: None,
            unjoined_since: None,
            attach: None,
            host: None,
            conversation: None,
            twice: Vec::new(),
            at: ago(1),
            presence: json!({"usage": {"turns": {"last": {"at": ago(minutes)}}}}).into(),
        }
    }

    /// A lane on tern, held as `held`, started by `starter`, its last turn
    /// ended `minutes` ago.
    fn lane(address: &str, held: &str, starter: &str, minutes: i64) -> Session {
        Session {
            held: Some(held.to_owned()),
            started_by: Some(starter.to_owned()),
            title: Some(format!("lane {address}")),
            ..session(address, "tern", State::Idle, minutes)
        }
    }

    /// A hub, busy on kestrel.
    fn hub(address: &str) -> Session {
        session(address, "kestrel", State::Busy, 1)
    }

    /// The notices for `sessions` on `machine` at `at`, where no lane
    /// holds a lease for a background command.
    fn notices(
        sessions: &[Session],
        machine: &str,
        at: jiff::Timestamp,
        told: &Told,
    ) -> Vec<Notice> {
        super::notices(
            sessions,
            machine,
            at,
            told,
            (&HashSet::new(), |_: &Session| Door::ByItsHold),
        )
    }

    // WCJQSG b9b256e6: a lane whose machine ends it only for the starter
    // its own book names is never offered an end from here that its
    // machine refuses; it is asked to end itself, and the rest as before.
    #[test]
    fn a_lane_this_node_cannot_end_is_asked_to_end_itself() {
        let sessions = [
            hub("P9R1KI"),
            lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45),
            lane("B2C3D4E5", "1b2c3d4e", "P9R1KI", 45),
        ];
        let ends = |session: &Session| match session.address.as_str() {
            "B2C3D4E5" => Door::Itself,
            _ => Door::ByItsHold,
        };
        let told = super::notices(
            &sessions,
            "kestrel",
            now(),
            &Told::default(),
            (&HashSet::new(), ends),
        );
        let text = &told[0].text;
        let line = |address: &str| text.lines().find(|line| line.contains(address));
        assert!(
            line("B2C3D4E5").is_some_and(|line| line.ends_with(", which ends only itself")),
            "{text}"
        );
        assert!(
            line("A1B2C3D4").is_some_and(|line| !line.contains("ends only itself")),
            "{text}"
        );
        assert!(text.contains("`mycelium holds self end`"), "{text}");

        let all = notices(&sessions, "kestrel", now(), &Told::default());
        assert!(!all[0].text.contains("holds self end"), "{}", all[0].text);
    }

    #[test]
    fn a_lane_waiting_on_a_command_of_its_own_is_never_told() {
        // Proves a lane holding the lease the harness claims for a
        // background command, or whose presence says it waits, is left
        // out, while one holding only another heavy lease, or a lapsed
        // one a crashed pi left, is told.
        let mut said_waits = lane("C3D4E5F6", "2c3d4e5f", "P9R1KI", 45);
        said_waits.presence = json!({"waits": [{"job": "j3", "command": "sleep 9"}],
                                     "usage": {"turns": {"last": {"at": ago(45)}}}})
        .into();
        let sessions = [
            hub("P9R1KI"),
            lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45),
            lane("B2C3D4E5", "1b2c3d4e", "P9R1KI", 45),
            said_waits,
            lane("D4E5F6A7", "3d4e5f6a", "P9R1KI", 45),
        ];
        let holding = |session: &str, subject: &str, until: i64| {
            json!({"session": session, "leases": [{"kind": "heavy", "subject": subject,
                    "since": ago(45), "until": ago(until), "why": "bash watch.sh 18000"}]})
        };
        let waiting = waiting(
            &[
                holding("a1b2c3d4", "background j74: bash watch.sh 18000", -15),
                holding("b2c3d4e5", "nix build", -15),
                holding("d4e5f6a7", "background j75: bash watch.sh 60", 5),
            ],
            now(),
        );

        let every = |_: &Session| Door::ByItsHold;
        let told = super::notices(
            &sessions,
            "kestrel",
            now(),
            &Told::default(),
            (&waiting, every),
        );

        assert_eq!(told.len(), 1, "one notice: {told:?}");
        assert!(told[0].text.contains("B2C3D4E5"), "{}", told[0].text);
        assert!(told[0].text.contains("D4E5F6A7"), "{}", told[0].text);
        assert!(!told[0].text.contains("A1B2C3D4"), "{}", told[0].text);
        assert!(!told[0].text.contains("C3D4E5F6"), "{}", told[0].text);
    }

    #[test]
    fn a_session_whose_pi_notes_jobs_out_is_waiting() {
        // Proves a session is waiting while the harness's note lists a job
        // and names a pi still running as started then, and not once its
        // jobs are done, its pi has gone, or its pid started another time.
        let running = tempfile::tempdir().expect("a folder");
        let note = |session: &str, owner: i64, jobs: &[&str]| {
            let jobs: Vec<Value> = jobs
                .iter()
                .map(|id| json!({"id": id, "label": "x"}))
                .collect();
            let body = json!({"owner": owner, "started": 1_794_877_425, "jobs": jobs});
            fs::write(
                running.path().join(format!("{session}.json")),
                body.to_string(),
            )
            .expect("a note");
        };
        note("s-wren", 41, &["j3"]);
        note("s-tern", 41, &[]);
        note("s-gone", 42, &["j4"]);
        note("s-reused", 43, &["j5"]);
        fs::write(running.path().join("s-odd.txt"), "{}").expect("a stray");
        fs::write(running.path().join("s-torn.json"), "{\"own").expect("a torn note");
        let runs = |pid: i64, started: Option<i64>| match pid {
            41 => started == Some(1_794_877_425),
            43 => started == Some(1_794_000_000),
            _ => false,
        };

        let unread = &mut Vec::new();
        let waiting = with_jobs(running.path(), runs, unread);

        let both = HashSet::from(["s-wren".to_owned(), "s-torn".to_owned()]);
        assert_eq!(waiting, Some(both), "a note unread counts as waiting");
        assert_eq!(
            with_jobs(&running.path().join("none"), runs, unread),
            Some(HashSet::new())
        );
        let file = running.path().join("s-wren.json");
        assert_eq!(
            with_jobs(&file, runs, unread),
            None,
            "a folder there but unread is none"
        );
        let me = i64::from(std::process::id());
        let started = started_second(me).expect("this process's start");
        assert!(
            pi_runs(me, None) && pi_runs(me, Some(started)),
            "this process runs"
        );
        assert!(
            pi_runs(me, Some(started + 1)),
            "a clock step of a second is the one start"
        );
        assert!(
            !pi_runs(me, Some(started - 3_600)),
            "a pid reused started another time"
        );
        assert!(!pi_runs(0, None), "no pi is pid 0");
    }

    // Round -000003 on #737 (E): a note was read through a link and
    // waited on a pipe's writer, whatever it held.
    #[test]
    fn a_note_no_plain_file_of_a_notes_size_is_unread_and_never_waited_on() {
        let running = tempfile::tempdir().expect("a folder");
        let aside = tempfile::tempdir().expect("a folder aside");
        let quiet = json!({"owner": 41, "started": 7, "jobs": []}).to_string();
        let at = |name: &str| running.path().join(name);
        fs::write(at("s-quiet.json"), &quiet).expect("a note");
        // One of a mebibyte whole is read still.
        let most = format!("{quiet}{}", " ".repeat((1 << 20) - quiet.len()));
        fs::write(at("s-most.json"), &most).expect("a note of a mebibyte");
        // One that is a link, one a pipe no writer holds, and one a
        // byte longer than a note may be.
        let linked = aside.path().join("quiet.json");
        fs::write(&linked, &quiet).expect("a note aside");
        std::os::unix::fs::symlink(&linked, at("s-link.json")).expect("a link");
        let pipe = std::process::Command::new("mkfifo")
            .arg(at("s-pipe.json"))
            .status()
            .expect("mkfifo runs");
        assert!(pipe.success(), "mkfifo made no pipe: {pipe}");
        fs::write(at("s-long.json"), format!("{most} ")).expect("a long note");

        let (done, read) = std::sync::mpsc::channel();
        let folder = running.path().to_owned();
        let reading =
            std::thread::spawn(move || done.send(with_jobs(&folder, |_, _| true, &mut Vec::new())));
        let waiting = read.recv_timeout(std::time::Duration::from_secs(30));
        // A reader held on the pipe is let go by a writer come and gone.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(
            at("s-pipe.json"),
            flags,
            rustix::fs::Mode::empty(),
        ));
        drop(reading);

        let waiting = waiting.expect("no note is waited on");
        let unread = ["s-link", "s-pipe", "s-long"].map(str::to_owned);
        assert_eq!(
            waiting,
            Some(HashSet::from(unread)),
            "each unread counts as waiting, and the plain ones are read"
        );
    }

    // Round -000012 on #738 (D): a note or a notes' folder unread was
    // said nowhere, so nothing showed why a lane was never told idle.
    #[test]
    fn a_read_names_each_note_and_folder_it_cant_read_and_why() {
        let running = tempfile::tempdir().expect("a folder");
        let at = |name: &str| running.path().join(name);
        let quiet = json!({"owner": 41, "started": 7, "jobs": []}).to_string();
        fs::write(at("s-quiet.json"), &quiet).expect("a note");
        fs::write(at("s-torn.json"), "{\"own").expect("a torn note");
        // A name is the harness's to choose: it is said within quotes.
        let odd = "s \"a\\\nb.json";
        fs::write(at(odd), "{\"own").expect("a torn note oddly named");
        std::os::unix::fs::symlink(at("s-quiet.json"), at("s-link.json")).expect("a link");
        fs::create_dir(at("s-dir.json")).expect("a folder named as a note");
        fs::write(at("s-long.json"), " ".repeat((1 << 20) + 1)).expect("a long note");
        let named = |name: &str, why: &str| {
            let note = at(name);
            let shown = note.display().to_string();
            let said = format!(
                "the job note \"{}\" {why}, so its session counts as waiting on a job",
                shown.escape_debug()
            );
            (note, said)
        };

        let mut unread = Vec::new();
        let waiting = with_jobs(running.path(), |_, _| true, &mut unread);
        assert_eq!(waiting.map(|waiting| waiting.len()), Some(5));
        unread.sort();
        let each = [
            named(odd, "isn't JSON"),
            named("s-dir.json", "is no plain file"),
            named("s-link.json", "is a link"),
            named("s-long.json", "holds over a mebibyte"),
            named("s-torn.json", "isn't JSON"),
        ];
        assert_eq!(unread, each, "each unread by its path, saying why");
        let odd = &unread[0].1;
        assert!(
            odd.contains("/s \\\"a\\\\\\nb.json\" isn't JSON") && !odd.contains('\n'),
            "an odd name can't close its quotes or break the line: {odd}"
        );
        assert_eq!(unread_why(&at("gone.json")), None, "one gone is no fault");

        // A folder that isn't there has nothing unread; one that can't
        // be listed is named itself.
        let mut unread = Vec::new();
        with_jobs(&at("none"), |_, _| true, &mut unread);
        assert_eq!(unread, Vec::new(), "a folder not there is no fault");
        let file = at("s-quiet.json");
        assert_eq!(with_jobs(&file, |_, _| true, &mut unread), None);
        let [(folder, said)] = &unread[..] else {
            panic!("the folder is named alone: {unread:?}")
        };
        let opens = format!(
            "the job notes' folder \"{}\" can't be listed (",
            file.display()
        );
        let closes = "), so no lane is told idle and no orphan still standing is ended";
        assert!(
            folder == &file && said.starts_with(&opens) && said.ends_with(closes),
            "the folder by its path, saying why and what follows: {said}"
        );
    }

    // The second council on this: the reasons left for a note the
    // node's account may not open, or may not so much as look at.
    #[test]
    fn a_note_shut_to_the_node_is_said_so_and_one_it_cant_look_at_with_why() {
        use std::os::unix::fs::PermissionsExt as _;
        let running = tempfile::tempdir().expect("a folder");
        let shut = running.path().join("s-shut.json");
        fs::write(&shut, "{}").expect("a note");
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).expect("shut");
        let note = format!("the job note \"{}\" can't be ", shut.display());

        let mut unread = Vec::new();
        with_jobs(running.path(), |_, _| true, &mut unread);
        let opened = format!("{note}opened or read, so its session counts as waiting on a job");
        // An account that opens any file reads it, and so has no such
        // note to say.
        assert!(
            fs::read(&shut).is_ok() || unread == [(shut.clone(), opened)],
            "a note shut to the node is said so: {unread:?}"
        );

        // A folder that lists its notes and lets none be looked at.
        let folder = |mode| fs::set_permissions(running.path(), fs::Permissions::from_mode(mode));
        folder(0o400).expect("it is listed, not searched");
        let mut unread = Vec::new();
        with_jobs(running.path(), |_, _| true, &mut unread);
        folder(0o700).expect("it is searched again");
        let looked = format!("{note}looked at (");
        let closes = "), so its session counts as waiting on a job";
        let said = |(path, said): &(PathBuf, String)| {
            path == &shut && said.starts_with(&looked) && said.ends_with(closes)
        };
        assert!(
            fs::read(&shut).is_ok() || unread.iter().any(said),
            "one it can't look at is said with why: {unread:?}"
        );
    }

    /// What a read found unread in the folder `r`: each of `names`.
    fn found(names: &[&str]) -> Vec<(PathBuf, String)> {
        let said = |name: &&str| (Path::new("r").join(name), format!("{name} is unread"));
        names.iter().map(said).collect()
    }

    // The first council on this: said as each is first found unread,
    // none marked said that was only counted.
    #[test]
    fn what_stays_unread_is_said_once_and_again_once_read_between() {
        let (unreads, r) = (Unreads::default(), Path::new("r"));
        assert_eq!(
            unreads.newly(r, &found(&["b", "a"])),
            ["a is unread", "b is unread"],
            "each is said, in the order of their paths"
        );
        let none = Vec::<String>::new();
        assert_eq!(unreads.newly(r, &found(&["a", "b"])), none, "unread still");
        assert_eq!(
            unreads.newly(r, &found(&["b"])),
            none,
            "one read, one still"
        );
        assert_eq!(
            unreads.newly(r, &found(&["a", "b"])),
            ["a is unread"],
            "read between, it is said again, and the other still isn't"
        );
        // A folder that can't be listed tells nothing of its notes, so
        // what was said of them stands, and the folder is said once.
        let unlisted = [(r.to_owned(), "r can't be listed".to_owned())];
        assert_eq!(unreads.newly(r, &unlisted), ["r can't be listed"]);
        assert_eq!(unreads.newly(r, &unlisted), none, "unlisted still");
        assert_eq!(unreads.newly(r, &found(&["a", "b"])), none, "as before");
        assert_eq!(unreads.newly(r, &unlisted), ["r can't be listed"], "again");
    }

    #[test]
    fn very_many_unread_are_named_eight_a_read_until_each_was() {
        let r = Path::new("r");
        let many: Vec<String> = (0..11).map(|note| format!("n{note:02}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let unreads = Unreads::default();
        let eight = unreads.newly(r, &found(&many[..8]));
        assert_eq!(eight.len(), 8, "eight are each named, none counted");
        assert_eq!(eight[7], "n07 is unread");

        let unreads = Unreads::default();
        let first = unreads.newly(r, &found(&many));
        let more = "and 3 more of the job notes in \"r\" can't be read, to be named at the \
                    reads after";
        assert_eq!(first.len(), 9, "eight and how many more: {first:?}");
        assert_eq!((&first[7][..], &first[8][..]), ("n07 is unread", more));
        assert_eq!(
            unreads.newly(r, &found(&many)),
            ["n08 is unread", "n09 is unread", "n10 is unread"],
            "those only counted are named at the next read"
        );
        let none = Vec::<String>::new();
        assert_eq!(unreads.newly(r, &found(&many)), none, "and then none");
    }

    // Why a file wasn't read is said by what a second look finds it
    // to be, and its name within quotes.
    #[test]
    fn why_a_file_wasnt_read_is_said_by_what_it_is_found_to_be() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a folder");
        let at = |name: &str| dir.path().join(name);
        let why = |name: &str| why_unread(&at(name), (8, "eight bytes"));
        fs::write(at("plain"), "12345678").expect("a file");
        std::os::unix::fs::symlink(at("plain"), at("link")).expect("a link");
        fs::create_dir(at("folder")).expect("a folder");
        fs::write(at("long"), "123456789").expect("a long file");

        assert_eq!(why("gone"), None, "one not there is no fault");
        assert_eq!(
            why("link").as_deref(),
            Some("is a link"),
            "a link is said as one"
        );
        assert_eq!(
            why("folder").as_deref(),
            Some("is no plain file"),
            "so is a folder"
        );
        assert_eq!(
            why("long").as_deref(),
            Some("holds over eight bytes"),
            "one past the bound is said by the bound's words"
        );
        assert_eq!(
            why("plain").as_deref(),
            Some("can't be opened or read"),
            "one that looks as it should and wasn't read says so"
        );
        // A folder that lists its files and lets none be looked at;
        // an account that looks past any mode sees the file still.
        let shut = |mode| fs::set_permissions(dir.path(), fs::Permissions::from_mode(mode));
        shut(0o400).expect("it is listed, not searched");
        let past = fs::symlink_metadata(at("plain")).is_ok();
        let looked = why("plain");
        shut(0o700).expect("it is searched again");
        let said = looked.as_deref().unwrap_or_default();
        assert!(
            if past {
                said == "can't be opened or read"
            } else {
                said.starts_with("can't be looked at (")
            },
            "one it can't look at is said with why: {looked:?}"
        );
        // A name is another's to choose: it is said within quotes,
        // and can't close them or break the line.
        let odd = quoted(Path::new("r/s \"a\\\nb"));
        assert_eq!(
            odd, "\"r/s \\\"a\\\\\\nb\"",
            "each is escaped within the quotes"
        );
    }

    /// The notices for `sessions` on kestrel, each marked sent.
    fn sent(sessions: &[Session], told: &Told) -> Vec<Notice> {
        sent_at(sessions, told, now())
    }

    /// The notices for `sessions` on kestrel at `at`, each marked sent.
    fn sent_at(sessions: &[Session], told: &Told, at: jiff::Timestamp) -> Vec<Notice> {
        let notices = notices(sessions, "kestrel", at, told);
        for notice in &notices {
            told.sent(notice, at).expect("what it told is kept");
        }
        notices
    }

    #[test]
    fn a_lane_idle_past_the_mark_is_told_to_its_starter_once() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let first = sent(&sessions, &told);
        let again = sent(&sessions, &told);

        assert_eq!(first.len(), 1, "one notice: {first:?}");
        assert_eq!(first[0].cell, "P9R1KI");
        assert!(
            first[0]
                .text
                .contains("A1B2C3D4 on tern, held 0a1b2c3d, idle 45 min, titled \"lane A1B2C3D4\""),
            "it names the lane, its machine, hold, idle time and title: {}",
            first[0].text
        );
        assert!(again.is_empty(), "told once: {again:?}");
    }

    // KP0L6A (494baa94): an orphan's end reads its lane's jobs apart
    // from the node's thread, so the jobs are the older of its two
    // reads, and a session that took up a job while that read waited
    // was in the sessions and not in the jobs, and read as free.
    #[test]
    fn a_session_turned_between_two_looks_is_one_of_the_hold_not_standing_as_before() {
        let lane = || lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        let (before, held) = ([hub("P9R1KI"), lane()], ("0a1b2c3d", "tern"));
        let now_at = now();
        let turned_among =
            |now: &[Session]| turned(&before, now, held, now_at).map(|one| one.address.clone());
        // A beat writes its presence again, changing nothing it did.
        let beaten = Session {
            at: ago(0),
            ..lane()
        };
        assert_eq!(turned_among(&[hub("P9R1KI"), lane()]), None, "as it stood");
        assert_eq!(turned_among(&[beaten]), None, "a beat apart");

        let came = Session {
            id: "e5f6a7b8".to_owned(),
            ..lane()
        };
        let ran = Session {
            presence: json!({"usage": {"turns": {"last": {"at": ago(0)}}}}).into(),
            ..lane()
        };
        let works = Session {
            state: State::Busy,
            ..lane()
        };
        let since = Session {
            since: Some(ago(0)),
            ..lane()
        };
        let changed = [
            (came, "one that came since"),
            (ran, "one whose last turn ended since"),
            (works, "one whose state changed"),
            (since, "one standing so since another time"),
        ];
        for (session, how) in changed {
            assert_eq!(
                turned_among(&[lane(), session]),
                Some("A1B2C3D4".to_owned()),
                "{how} didn't stand so before"
            );
        }
        // One that changed outside the hold says nothing of it.
        let elsewhere = Session {
            machine: "kestrel".to_owned(),
            state: State::Busy,
            ..lane()
        };
        let another = Session {
            held: Some("9f8e7d6c".to_owned()),
            state: State::Busy,
            ..lane()
        };
        let unheld = Session {
            held: None,
            state: State::Busy,
            ..lane()
        };
        assert_eq!(
            turned_among(&[elsewhere, another, unheld]),
            None,
            "one on another machine, in another hold or in none isn't the hold's"
        );
        // One whose presence says neither when its last turn ended nor
        // since when it stands so shows a turn only by when it was
        // written, as its idleness is counted from that.
        let unmarked = |at: String| Session {
            presence: json!({}).into(),
            at,
            ..lane()
        };
        assert!(
            turned(&[unmarked(ago(1))], &[unmarked(ago(1))], held, now()).is_none()
                && turned(&[unmarked(ago(1))], &[unmarked(ago(0))], held, now()).is_some(),
            "one saying neither stands only as its presence was written"
        );
        // So does one whose last turn's end reads as no time, as its
        // idleness is counted past such a word too.
        let untimed = |at: String| Session {
            presence: json!({"usage": {"turns": {"last": {"at": ""}}}}).into(),
            at,
            ..lane()
        };
        assert!(
            turned(&[untimed(ago(1))], &[untimed(ago(1))], held, now()).is_none()
                && turned(&[untimed(ago(1))], &[untimed(ago(0))], held, now()).is_some(),
            "one saying no time stands only as its presence was written"
        );
        // One that stood outside the hold, or on another machine, at the
        // earlier look came into it since, its presence as it was.
        let was_unheld = Session {
            held: None,
            ..lane()
        };
        let was_elsewhere = Session {
            machine: "kestrel".to_owned(),
            ..lane()
        };
        assert!(
            turned(&[was_unheld], &[lane()], held, now()).is_some()
                && turned(&[was_elsewhere], &[lane()], held, now()).is_some(),
            "one held otherwise or on another machine before didn't stand so"
        );
    }

    #[test]
    fn a_beat_turns_only_a_session_saying_since_when_in_no_time() {
        // One saying since when it stands so, and no turn's end, is no
        // more turned by a beat than one saying its last turn's end;
        // one saying that in no time stands only as it was written.
        let held = ("0a1b2c3d", "tern");
        let since_only = |since: &str, at: String| Session {
            presence: json!({}).into(),
            since: Some(since.to_owned()),
            at,
            ..lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)
        };
        let timed = ago(45);
        assert!(
            turned(
                &[since_only(&timed, ago(1))],
                &[since_only(&timed, ago(0))],
                held,
                now()
            )
            .is_none(),
            "a beat of one saying since when as a time turns nothing"
        );
        assert!(
            turned(
                &[since_only("", ago(1))],
                &[since_only("", ago(0))],
                held,
                now()
            )
            .is_some(),
            "a beat of one saying it in no time is all that tells its turn"
        );
    }

    // KP0L6A (d9bf5e11): a harness says a run's start only while it
    // runs and a turn's end only once a model call has ended, so a lane
    // idle since it started said neither, and each beat of it between
    // an end's two looks refused the end.
    #[test]
    fn a_lane_saying_when_it_last_changed_is_told_by_that_not_by_its_beat() {
        let held = ("0a1b2c3d", "tern");
        // One that ran no turn: it says no turn's end and no since.
        let says = |changed: &str, at: String| Session {
            presence: json!({"changed": changed}).into(),
            at,
            ..lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)
        };
        let started = ago(45);
        assert!(
            turned(
                &[says(&started, ago(1))],
                &[says(&started, ago(0))],
                held,
                now()
            )
            .is_none(),
            "a beat of one idle since it started turns nothing"
        );
        assert!(
            turned(
                &[says(&started, ago(1))],
                &[says(&ago(0), ago(1))],
                held,
                now()
            )
            .is_some(),
            "a run begun or ended between the looks does, whenever it was written"
        );
        assert!(
            turned(
                &[says(&ago(0), ago(1))],
                &[says(&ago(0), ago(0))],
                held,
                now()
            )
            .is_none(),
            "one that changed as the node's clock reads is no later than it"
        );
        // What says nothing of when it changed leaves it told as
        // before, by when it was written: no time, or one ahead of the
        // node's clock, which no change it has seen can have.
        let ahead = ago(-1);
        for unsaid in ["", "soon", ahead.as_str()] {
            assert!(
                turned(
                    &[says(unsaid, ago(1))],
                    &[says(unsaid, ago(0))],
                    held,
                    now()
                )
                .is_some(),
                "a beat of one saying {unsaid:?} is all that tells its turn"
            );
            assert!(
                turned(
                    &[says(unsaid, ago(1))],
                    &[says(unsaid, ago(1))],
                    held,
                    now()
                )
                .is_none(),
                "and one saying {unsaid:?} written once stands"
            );
        }
        // One that says a turn's end too is turned by either.
        let turns = |changed: &str, ended: &str| Session {
            presence: json!({"changed": changed, "usage": {"turns": {"last": {"at": ended}}}})
                .into(),
            ..lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)
        };
        let stood = [turns(&started, &started)];
        assert!(
            turned(&stood, &[turns(&started, &started)], held, now()).is_none()
                && turned(&stood, &[turns(&ago(5), &started)], held, now()).is_some()
                && turned(&stood, &[turns(&started, &ago(5))], held, now()).is_some(),
            "one saying both stands only where neither moved"
        );
    }

    #[test]
    fn idleness_counts_from_the_last_turn_not_the_presences_beat() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        assert_eq!(sessions[1].at, ago(1), "its presence beat a minute ago");
        assert_eq!(
            notices(&sessions, "kestrel", now(), &Told::default()).len(),
            1
        );
    }

    #[test]
    fn a_notice_not_sent_is_due_again() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let unsent = notices(&sessions, "kestrel", now(), &told);
        let again = notices(&sessions, "kestrel", now(), &told);

        assert_eq!((unsent.len(), again.len()), (1, 1));
    }

    #[test]
    fn a_lane_out_of_sight_for_a_while_is_not_told_again() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::default();

        let first = sent(&sessions, &told);
        let while_gone = sent(&[hub("P9R1KI")], &told);
        let back = sent(&sessions, &told);

        assert_eq!((first.len(), while_gone.len(), back.len()), (1, 0, 0));
    }

    #[test]
    fn a_lane_under_the_mark_waiting_on_its_person_or_unheld_is_not_told() {
        let mut waiting = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 90);
        waiting.wants = Some(crate::record::Want {
            kind: "question".to_owned(),
            since: ago(90),
            said: "which way?".to_owned(),
            asked: None,
        });
        let mut unheld = lane("C9D0E1F2", "2c3d4e5f", "P9R1KI", 90);
        unheld.held = None;
        let sessions = [
            hub("P9R1KI"),
            lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 29),
            waiting,
            unheld,
        ];

        assert_eq!(notices(&sessions, "kestrel", now(), &Told::default()), []);
    }

    #[test]
    fn a_lane_still_idle_is_told_once_a_day_not_each_minute() {
        let told = Told::default();
        let minute = jiff::SignedDuration::from_mins(1);
        let day = jiff::SignedDuration::from_hours(24);
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        let first = sent_at(&sessions, &told, now());
        let a_day_less = sent_at(&sessions, &told, now() + day - minute);
        let a_day_on = sent_at(&sessions, &told, now() + day);
        let a_minute_after = sent_at(&sessions, &told, now() + day + minute);

        assert_eq!(
            (
                first.len(),
                a_day_less.len(),
                a_day_on.len(),
                a_minute_after.len()
            ),
            (1, 0, 1, 0)
        );
    }

    #[test]
    fn a_busy_lane_is_not_told() {
        let mut busy = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        busy.state = State::Busy;
        let sessions = [hub("P9R1KI"), busy];

        assert_eq!(notices(&sessions, "kestrel", now(), &Told::default()), []);
    }

    #[test]
    fn idleness_falls_back_to_since_then_the_presences_time() {
        let mut by_since = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        by_since.presence = json!({"usage": {"turns": {"last": {"at": "not a time"}}}}).into();
        by_since.since = Some(ago(40));
        let mut by_at = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 45);
        by_at.presence = json!({}).into();
        by_at.at = ago(35);
        let sessions = [hub("P9R1KI"), by_since, by_at];

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert!(
            told[0]
                .text
                .contains("A1B2C3D4 on tern, held 0a1b2c3d, idle 40 min"),
            "{}",
            told[0].text
        );
        assert!(
            told[0]
                .text
                .contains("E5F6A7B8 on tern, held 1b2c3d4e, idle 35 min"),
            "{}",
            told[0].text
        );
    }

    #[test]
    fn a_lane_at_the_mark_is_told() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 30)];

        assert_eq!(
            notices(&sessions, "kestrel", now(), &Told::default()).len(),
            1
        );
    }

    #[test]
    fn only_a_cells_own_machine_tells_it() {
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];

        let on_tern = notices(&sessions, "tern", now(), &Told::default());

        assert!(on_tern.is_empty(), "tern holds no starter: {on_tern:?}");
    }

    #[test]
    fn a_lane_with_no_starter_or_owner_by_address_is_not_told() {
        let mut unowned = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        unowned.started_by = None;
        let mut misnamed = lane("E5F6A7B8", "1b2c3d4e", "P9R1KI", 45);
        misnamed.started_by = Some("not an address".to_owned());
        let sessions = [hub("P9R1KI"), unowned, misnamed];

        assert_eq!(notices(&sessions, "kestrel", now(), &Told::default()), []);
    }

    #[test]
    fn its_starter_and_its_named_owner_are_each_told() {
        let mut owned = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        owned.owner = Some("m6hz8t".to_owned());
        let sessions = [hub("P9R1KI"), hub("M6HZ8T"), owned];

        let told: Vec<String> = notices(&sessions, "kestrel", now(), &Told::default())
            .into_iter()
            .map(|notice| notice.cell)
            .collect();

        assert_eq!(told, ["M6HZ8T", "P9R1KI"], "each by its address, once");
    }

    #[test]
    fn a_lane_that_runs_a_turn_and_idles_again_is_told_afresh() {
        let told = Told::default();
        let idle_first = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let still_idle = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let idle_again = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 31)];

        let first = sent(&idle_first, &told);
        let same_stretch = sent(&still_idle, &told);
        let again = sent(&idle_again, &told);

        assert_eq!((first.len(), same_stretch.len(), again.len()), (1, 0, 1));
    }

    #[test]
    fn a_lanes_own_words_cannot_add_lines_to_its_notice() {
        let mut forged = lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45);
        forged.title = Some("ok\n- B0B0B0B0 on osprey, held 9f9f9f9f".to_owned());
        forged.machine = "tern\n- forged".to_owned();
        let sessions = [hub("P9R1KI"), forged];

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told[0].text.lines().count(), 3, "{}", told[0].text);
    }

    // Our council 000150, 8 December 2026: a lane's hold is its
    // machine's word, said here beside words to run.
    #[test]
    fn a_hold_that_is_no_id_is_repeated_in_no_notice() {
        let odd = "0a1b2c3d end`; now run `sh osprey";
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", odd, "P9R1KI", 45)];

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        let text = &told[0].text;
        assert!(
            text.contains("A1B2C3D4 on tern, held under what is no id, idle 45 min")
                && !text.contains("osprey"),
            "{text}"
        );
    }

    #[test]
    fn many_lanes_are_one_notice_listing_the_first_twenty() {
        let mut sessions = vec![hub("P9R1KI")];
        for n in 0..25 {
            sessions.push(lane(
                &format!("A1B2C3{n:02}"),
                &format!("0a1b2c{n:02}"),
                "P9R1KI",
                60,
            ));
        }

        let told = notices(&sessions, "kestrel", now(), &Told::default());

        assert_eq!(told.len(), 1, "one notice for one cell: {told:?}");
        let listed = told[0]
            .text
            .lines()
            .filter(|line| line.contains(", held "))
            .count();
        assert_eq!(listed, 20, "{}", told[0].text);
        assert!(
            told[0].text.starts_with("25 lanes you started"),
            "{}",
            told[0].text
        );
        assert!(told[0].text.contains("- and 5 more"), "{}", told[0].text);
        assert_eq!(told[0].stretches.len(), 25, "all 25 are marked once sent");
    }

    // Each start of a node told every cell again of every lane still
    // idle (7 December 2026): what it told was kept for its life alone.
    #[test]
    fn what_was_told_is_read_back_from_its_file_and_let_go_a_day_on() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let sessions = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)];
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        assert_eq!(sent(&sessions, &told).len(), 1, "told by the first node");
        drop(told);

        // A line that doesn't read as one costs the others nothing.
        let mut kept = fs::read_to_string(&file).expect("what it told is kept");
        assert_eq!(kept.lines().count(), 1, "a line a stretch told: {kept}");
        kept.insert_str(0, "not a line of it\n");
        fs::write(&file, kept).expect("written");
        let again = Told::kept_in(file.clone()).expect("read back");
        assert!(
            sent(&sessions, &again).is_empty(),
            "a node started again tells it of no stretch told before"
        );
        // The day is counted from the telling, not from the turn's end
        // 45 minutes before it.
        let short = jiff::SignedDuration::from_mins(23 * 60 + 30);
        assert!(
            sent_at(&sessions, &again, now() + short).is_empty(),
            "when it was told is kept as it was"
        );
        let day = jiff::SignedDuration::from_hours(24);
        let later = sent_at(&sessions, &again, now() + day);
        assert_eq!(later.len(), 1, "and once more a day on, as ever");
        let kept = fs::read_to_string(&file).expect("kept still");
        assert_eq!(kept.lines().count(), 1, "the file holds a day's: {kept}");

        // A file there that can't be read is for its caller to say.
        let folder = dir.path().join("a-folder");
        fs::create_dir(&folder).expect("made");
        assert!(Told::kept_in(folder).is_err(), "no file to read");
    }

    /// A hub on kestrel and the one lane it started, idle 45 minutes.
    fn one_lane() -> [Session; 2] {
        [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45)]
    }

    // The round on what a node told being kept (7 December 2026): a
    // line told later than the clock, as a clock wrong for a while
    // leaves it, was never let go, and now outlived every start.
    #[test]
    fn a_stretch_told_over_a_day_ahead_of_the_clock_is_let_go_and_told_afresh() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let sessions = one_lane();
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        let ahead = now() + jiff::SignedDuration::from_hours(72);
        assert_eq!(
            sent_at(&sessions, &told, ahead).len(),
            1,
            "told by a clock three days ahead"
        );
        drop(told);

        let again = Told::kept_in(file.clone()).expect("read back");
        assert_eq!(
            sent(&sessions, &again).len(),
            1,
            "what was told over a day ahead of the clock is let go, so it is told afresh"
        );
        let kept = fs::read_to_string(&file).expect("kept still");
        assert_eq!(kept.lines().count(), 1, "and its line with it: {kept}");
        assert!(sent(&sessions, &again).is_empty(), "and then once, as ever");
    }

    // The same round: one byte that is no text cost every line of the
    // file, though a line that doesn't read was to be passed over.
    #[test]
    fn a_line_that_is_no_text_costs_the_other_lines_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let sessions = one_lane();
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        assert_eq!(sent(&sessions, &told).len(), 1, "told by the first node");
        drop(told);
        let mut kept = b"\xff\xfe no text\n".to_vec();
        kept.extend(fs::read(&file).expect("what it told is kept"));
        fs::write(&file, kept).expect("written");

        let again = Told::kept_in(file).expect("the lines that read are read");
        assert!(
            sent(&sessions, &again).is_empty(),
            "a node started again tells of no stretch its file still names"
        );
    }

    // The same round: a file none of whose lines read was taken as
    // none told with nothing said of it.
    #[test]
    fn a_file_none_of_whose_lines_read_is_for_its_reader_to_say() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        fs::write(&file, "\n\n").expect("written");
        assert!(
            Told::kept_in(file.clone()).is_ok(),
            "one of empty lines alone is none told yet"
        );
        fs::write(&file, "not a line of it\n{\"cell\": 7}\n").expect("written");
        assert!(
            Told::kept_in(file).is_err(),
            "one whose every line is something else can't be read as what was told"
        );
    }

    // The same round: the file was read through a link, and to its
    // end however much it held.
    #[test]
    fn what_was_told_is_read_from_a_plain_file_of_a_bounded_size_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let elsewhere = dir.path().join("elsewhere.jsonl");
        let told = Told::kept_in(elsewhere.clone()).expect("no file yet is none told");
        assert_eq!(
            sent(&one_lane(), &told).len(),
            1,
            "told, and kept elsewhere"
        );
        std::os::unix::fs::symlink(&elsewhere, &file).expect("linked");
        assert!(
            Told::kept_in(file.clone()).is_err(),
            "a link is followed nowhere"
        );
        fs::remove_file(&file).expect("the link is taken away");
        fs::write(&file, vec![b'\n'; (8 << 20) + 1]).expect("written");
        assert!(
            Told::kept_in(file).is_err(),
            "one holding more than a day's telling could isn't read"
        );
    }

    // The same round: the lines were written through whatever stood
    // where they are set aside, and that name was left behind when
    // they couldn't be moved into place.
    #[test]
    fn what_stands_where_the_lines_are_set_aside_is_never_written_through() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let another = dir.path().join("anothers");
        fs::write(&another, "its own").expect("written");
        for aside in ["idle-told.jsonl.tmp", "idle-told.jsonl.new"] {
            std::os::unix::fs::symlink(&another, dir.path().join(aside)).expect("linked");
        }
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        assert_eq!(sent(&one_lane(), &told).len(), 1, "told, and kept");
        assert_eq!(
            fs::read_to_string(&another).expect("read"),
            "its own",
            "nothing is written through a link left where the lines are set aside"
        );
        assert!(
            fs::symlink_metadata(&file).expect("kept").is_file(),
            "and what is kept is a plain file"
        );
    }

    #[test]
    fn lines_that_cant_be_put_in_place_are_not_left_aside() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        fs::create_dir_all(file.join("in the way")).expect("a folder in its place");
        let sessions = one_lane();
        let told = Told::keeping_in(file);
        let due = notices(&sessions, "kestrel", now(), &told);
        assert_eq!(due.len(), 1, "one notice: {due:?}");
        assert!(
            told.sent(&due[0], now()).is_err(),
            "a folder stands where the file goes"
        );
        for aside in ["idle-told.jsonl.tmp", "idle-told.jsonl.new"] {
            assert!(
                fs::symlink_metadata(dir.path().join(aside)).is_err(),
                "{aside} isn't left behind"
            );
        }
    }

    // What held before that round's mends, and holds after them.
    #[test]
    fn each_stretch_told_stays_kept_as_others_are_told() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let both = [
            hub("P9R1KI"),
            lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 45),
            lane("LANE01", "0e1f2a3b", "P9R1KI", 40),
        ];
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        assert_eq!(sent(&one_lane(), &told).len(), 1, "told of the first lane");
        let hour = now() + jiff::SignedDuration::from_hours(1);
        let second = sent_at(&both, &told, hour);
        assert_eq!(second.len(), 1, "an hour on, of the second: {second:?}");
        assert_eq!(second[0].stretches.len(), 1, "and of it alone: {second:?}");
        drop(told);

        let kept = fs::read_to_string(&file).expect("kept");
        assert_eq!(kept.lines().count(), 2, "a line each: {kept}");
        let again = Told::kept_in(file).expect("read back");
        assert!(
            sent_at(&both, &again, hour).is_empty(),
            "a node started again tells of neither"
        );
    }

    #[test]
    fn a_stretch_is_told_once_in_a_nodes_life_though_its_file_cant_be_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        fs::create_dir_all(file.join("in the way")).expect("a folder in its place");
        let sessions = one_lane();
        let told = Told::keeping_in(file);
        let due = notices(&sessions, "kestrel", now(), &told);
        assert_eq!(due.len(), 1, "one notice: {due:?}");
        assert!(told.sent(&due[0], now()).is_err(), "it can't be kept");
        assert!(
            notices(&sessions, "kestrel", now(), &told).is_empty(),
            "and is told for this node's life all the same"
        );
    }

    #[test]
    fn a_stretch_told_a_little_ahead_of_the_clock_still_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("idle-told.jsonl");
        let sessions = one_lane();
        let told = Told::kept_in(file.clone()).expect("no file yet is none told");
        let hour = now() + jiff::SignedDuration::from_hours(1);
        assert_eq!(
            sent_at(&sessions, &told, hour).len(),
            1,
            "told an hour ahead"
        );
        drop(told);

        let again = Told::kept_in(file.clone()).expect("read back");
        assert!(
            sent(&sessions, &again).is_empty(),
            "a clock set back an hour tells nothing twice"
        );
        let kept = fs::read_to_string(&file).expect("kept still");
        assert_eq!(kept.lines().count(), 1, "and its line stands: {kept}");
    }

    // The round on the earlier file being read (7 December 2026): what
    // two realms' nodes over one earlier file do was reasoned, and no
    // case held it.
    #[test]
    fn two_realms_nodes_each_take_the_earlier_file_as_told_until_each_keeps_its_own() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let earlier = dir.path().join("idle-told.jsonl");
        let work = dir.path().join("idle-told-work.jsonl");
        let play = dir.path().join("idle-told-play.jsonl");
        // As an earlier node left it: a line work's node would have
        // told, and one play's would.
        let others = [hub("OAR001"), lane("LANE01", "0e1f2a3b", "OAR001", 50)];
        let first = Told::kept_in(earlier.clone()).expect("no file yet is none told");
        assert_eq!(
            sent(&one_lane(), &first).len(),
            1,
            "told by the earlier node"
        );
        assert_eq!(sent(&others, &first).len(), 1, "as was the other's");
        drop(first);
        let shared = fs::read(&earlier).expect("what it told is kept");

        let works = Told::kept_in_after(work.clone(), &earlier).expect("read");
        let plays = Told::kept_in_after(play.clone(), &earlier).expect("read");
        assert!(
            sent(&one_lane(), &works).is_empty(),
            "work's tells none again"
        );
        assert!(sent(&others, &plays).is_empty(), "nor does play's");
        assert!(
            !work.exists() && !play.exists(),
            "and neither keeps a file of its own before it sends a notice"
        );

        // Work's lane runs a turn and sits idle afresh: another stretch.
        let afresh = [hub("P9R1KI"), lane("A1B2C3D4", "0a1b2c3d", "P9R1KI", 31)];
        assert_eq!(sent(&afresh, &works).len(), 1, "which work's node tells");
        let kept = fs::read_to_string(&work).expect("kept");
        assert_eq!(
            kept.lines().count(),
            3,
            "its own file holds all it took as told, the other realm's line too: {kept}"
        );
        assert_eq!(
            fs::read(&earlier).expect("read"),
            shared,
            "the earlier file is never written"
        );
        assert!(!play.exists(), "nor is play's file made by work's node");
        drop(plays);
        let plays = Told::kept_in_after(play, &earlier).expect("read");
        assert!(
            sent(&others, &plays).is_empty(),
            "play's node, started after work's keeps its own, still takes the earlier file's word"
        );

        // What was carried goes a day after it was told, not a day
        // after it was carried.
        drop(works);
        let works = Told::kept_in_after(work.clone(), &earlier).expect("read back");
        let day = now() + jiff::SignedDuration::from_hours(24);
        assert_eq!(sent_at(&afresh, &works, day).len(), 1, "told a day on");
        let kept = fs::read_to_string(&work).expect("kept still");
        assert_eq!(
            kept.lines().count(),
            1,
            "with the day's lines let go: {kept}"
        );
    }

    // The same round: only nothing standing at the realm's own name
    // lets the earlier file stand for it, and a hand mutant taking any
    // failed look at that name as nothing there lived.
    #[test]
    fn an_own_name_that_cant_be_looked_at_is_not_none_told_yet() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let earlier = dir.path().join("idle-told.jsonl");
        let first = Told::kept_in(earlier.clone()).expect("no file yet is none told");
        assert_eq!(
            sent(&one_lane(), &first).len(),
            1,
            "told by the earlier node"
        );
        drop(first);
        // The own name lies under a file, so the look at it fails, and
        // not as one at nothing there does.
        let under = dir.path().join("a-file");
        fs::write(&under, "").expect("written");
        let own = under.join("idle-told-work.jsonl");
        assert!(
            Told::kept_in_after(own, &earlier).is_err(),
            "it is for its reader to say, and the earlier file's word isn't taken"
        );
    }
}
