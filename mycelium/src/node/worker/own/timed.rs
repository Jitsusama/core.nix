//! A parked hold woken at the time its session named as it parked.
//!
//! A session that parks with nothing holding it names when its quiet
//! will have run the stretch its mission sets, so that it is woken
//! then and its harness tells it that nothing flows to it. On a
//! worker machine only its node wakes a hold: the folder of holds is
//! the node's alone, so no session writes a wake file there. So the
//! ask that marks the hold parked ([`super::park`]) may name
//! that time, and the node keeps it beside the hold ([`keep`]): the
//! time named, then when the park was taken, a line each. Each park
//! writes it anew, and one that names none takes it away, so what
//! stands is of the hold's newest park.
//!
//! The look a worker machine's node already makes for the lines its
//! sessions are owed (`rouse.rs`, beside `own.rs`) wakes for it too
//! ([`Shared::wake_timed`]): the one parked hold whose time came
//! first, by its own wake file, saying [`ITS_TIME`] where a line's
//! id stands in a wake for a line. The time is taken away as the
//! hold is woken, so it wakes a hold once. A hold that runs was woken
//! by something else, and is woken by no time until it parks again
//! and names one. Nothing is said to the session and no line is
//! sent: its harness reads why from its own record.
//!
//! A wake is a program started and most often a turn on a whole
//! conversation, so a machine gives few: none sooner than [`RESTS`]
//! after the park, one in [`APART`], and [`A_DAY_MOST`] in a UTC
//! day. What it woke and when is kept beside the holds
//! ([`paced`]), so a node started again keeps the pace, and the
//! folder is listed no more than once in [`LOOKED_APART`].

use std::collections::HashSet;
use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::rouse::claimed;
use super::super::stands;
use crate::node::Shared;
use crate::store::Store;
use crate::wake::Parked;

/// What a wake at the time a session named says in place of a
/// line's id.
const ITS_TIME: &str = "its-time";

/// The least a hold rests parked before a time wakes it, in
/// milliseconds: a park just made gave its memory back a moment ago.
const RESTS: i64 = 3_600_000;

/// The least time between two wakes at a named time on a machine, in
/// milliseconds.
const APART: i64 = 300_000;

/// The most holds a machine wakes at a named time in one UTC day.
const A_DAY_MOST: u32 = 24;

/// The least time between two listings of the folder of holds for
/// times that have come, in milliseconds.
const LOOKED_APART: i64 = 60_000;

/// The file that keeps, for the hold `id` in `held`, the time its
/// session named and when it parked.
fn wakes(held: &Path, id: &str) -> PathBuf {
    held.join(format!("{id}.wakes"))
}

/// The file in `held` that keeps the machine's pace of such wakes.
/// Its name is no hold's id, so it is read as no hold's file.
fn paced(held: &Path) -> PathBuf {
    held.join("its-time.woke")
}

/// What a machine keeps of its wakes at a named time.
#[derive(Default, Serialize, Deserialize)]
struct Pace {
    /// When the folder was last listed, in milliseconds.
    #[serde(default)]
    looked: i64,
    /// When a hold was last woken, in milliseconds.
    #[serde(default)]
    woke: i64,
    /// The UTC day `count` is of.
    #[serde(default)]
    day: String,
    /// How many were woken that day.
    #[serde(default)]
    count: u32,
}

/// Writes `said` whole at `file`, the node's alone, over what stood
/// there; a link in its place isn't followed.
fn lay(file: &Path, said: &[u8]) -> std::io::Result<()> {
    let flags =
        OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let made = rustix::fs::open(file, flags, Mode::RUSR | Mode::WUSR)?;
    fs::File::from(made).write_all(said)
}

/// Takes away the time kept for the hold `id` in `held`, where one
/// stands.
pub(super) fn forget(held: &Path, id: &str) {
    let _ = fs::remove_file(wakes(held, id));
}

/// Keeps `wakes_at` for the hold `id` in `held`, as it is asked
/// marked parked: the time and now, a line each, over what an earlier
/// park kept. Null keeps none and takes away what stood. A word that
/// is no RFC 3339 time, and a time that can't be written, keep none
/// either and are said in the log: the park is never theirs to lose.
pub(super) fn keep(held: &Path, id: &str, wakes_at: &Value) {
    forget(held, id);
    if wakes_at.is_null() {
        return;
    }
    let Some(at) = (wakes_at.as_str()).and_then(|at| at.parse::<jiff::Timestamp>().ok()) else {
        said!("{id}, held here, named a time to be woken at that is no time, so none is kept");
        return;
    };
    let kept = format!("{at}\n{}\n", jiff::Timestamp::now());
    if let Err(error) = lay(&wakes(held, id), kept.as_bytes()) {
        said!("the time {id}, held here, named to be woken at couldn't be kept: {error}");
    }
}

/// The time `file` keeps and when its hold parked, each in
/// milliseconds, or none where it doesn't read as [`keep`] writes it.
fn kept(file: &Path) -> Option<(i64, i64)> {
    let said = crate::hold::read_small(file)?;
    let mut lines = said.lines();
    let mut time = || {
        Some(
            lines
                .next()?
                .parse::<jiff::Timestamp>()
                .ok()?
                .as_millisecond(),
        )
    };
    Some((time()?, time()?))
}

/// The holds in `held` whose kept time has come by `now` and that
/// have rested since their park, by id, the earliest time first. A
/// time kept for a hold whose record is gone is taken away, since
/// what ends a hold knows nothing of this file.
fn due(held: &Path, now: i64) -> Vec<String> {
    let Ok(listed) = fs::read_dir(held) else {
        return Vec::new();
    };
    let mut due: Vec<(i64, String)> = (listed.flatten())
        .filter_map(|entry| {
            let file = entry.path();
            if file.extension()? != "wakes" {
                return None;
            }
            let id = file.file_stem()?.to_str()?.to_owned();
            let record = fs::symlink_metadata(held.join(format!("{id}.json")));
            if record.is_err_and(|error| error.kind() == ErrorKind::NotFound) {
                forget(held, &id);
                return None;
            }
            let (at, parked) = kept(&file)?;
            (at <= now && now - parked >= RESTS).then_some((at, id))
        })
        .collect();
    due.sort();
    due.into_iter().map(|(_, id)| id).collect()
}

impl<S: Store> Shared<S> {
    /// Whether the time the hold `id` named as it parked has come:
    /// what a look would wake it for, were it not claimed.
    pub(in crate::node) fn falls_due(&self, id: &str) -> bool {
        let now = jiff::Timestamp::now().as_millisecond();
        let file = self.held.join(format!("{id}.wakes"));
        kept(&file).is_some_and(|(at, _)| at <= now)
    }

    /// Wakes, at `now`, the one parked hold here whose kept time came
    /// first, by its own wake file, for the session its node's own
    /// mark names ([`stands::kept_for`]), and takes its time away.
    /// None is woken inside [`APART`] of the last or past the day's
    /// most, and a hold whose wake stands already is its holder's to
    /// take. One claimed for a carry keeps its time, which goes with
    /// its session ([`claimed`]). The time of a hold that is gone is taken away; one that
    /// runs keeps its own until it parks again. A wake that can't be
    /// written is said in the log and takes the turn, so it is tried
    /// again no sooner than [`APART`] on.
    pub(in crate::node::worker) fn wake_timed(&self, now: jiff::Timestamp) {
        let held = &self.held;
        let today = now.to_string().chars().take(10).collect::<String>();
        let now = now.as_millisecond();
        let mut pace: Pace = crate::hold::read_small(&paced(held))
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        if pace.day != today {
            (pace.day, pace.count) = (today, 0);
        }
        let since = |then: i64, least: i64| (0..least).contains(&(now - then));
        if since(pace.looked, LOOKED_APART) || since(pace.woke, APART) || pace.count >= A_DAY_MOST {
            return;
        }
        // A folder that can't be read says nothing of its holds:
        // each would read as gone and lose its time.
        if !crate::hold::can_be_read(held) {
            return;
        }
        pace.looked = now;
        let due = due(held, now);
        let (living, parked) = if due.is_empty() {
            (HashSet::new(), HashSet::new())
        } else {
            stands::wakes(held)
        };
        for id in due {
            let wake = crate::hold::wake(held, &id);
            let Some(named) = wake.to_str() else {
                continue;
            };
            if !parked.contains(named) {
                if !living.contains(named) {
                    forget(held, &id);
                }
                continue;
            }
            let kept_as = crate::hold::read_small(&stands::kept_for(named));
            let Some(session) = kept_as.map(|said| said.trim().to_owned()) else {
                continue;
            };
            if wake.symlink_metadata().is_ok() || claimed::stands(held, &id) {
                continue;
            }
            let resting = Parked {
                session: session.clone(),
                addresses: Vec::new(),
                wake,
            };
            match crate::wake::wake(&resting, ITS_TIME, now) {
                Ok(()) => {
                    forget(held, &id);
                    (pace.woke, pace.count) = (now, pace.count + 1);
                    said!("woke {session}, parked here, at the time it named as it parked");
                }
                Err(error) => {
                    pace.woke = now;
                    said!("couldn't wake {session}, parked here, at the time it named: {error}");
                }
            }
            break;
        }
        if let Ok(said) = serde_json::to_vec(&pace) {
            let _ = lay(&paced(held), &said);
        }
    }
}
