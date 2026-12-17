//! How a link reads a word of this machine's own that says its
//! session parked or ended, and which parks naming no wake its node
//! says ended, as the holds they parked in have.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::SystemTime;

use serde_json::Value;

use crate::hold::outcome::{self, Outcome};
use crate::store::{Presence, Reading};

/// The parks this machine's node says ended, by session, each with
/// when the hold it parked in ended, as that hold's end says it; and,
/// where a park naming no wake was not found ended, when the folder
/// of holds last changed before it was read. A hold's end changes that
/// folder and moves no presence, so a link looks at it while one waits
/// ([`Ended::moved`]), or a quiet machine would never tell the end.
#[derive(Clone, Default)]
pub(in crate::link) struct Ended {
    /// When the hold each such park parked in ended, by its session.
    by: Arc<HashMap<String, String>>,
    /// When the folder of holds last changed before it was read, while
    /// a park naming no wake there is not yet found ended.
    waits: Option<SystemTime>,
}

impl Ended {
    /// When the hold `session` parked in ended, where its node says so.
    pub(in crate::link) fn get(&self, session: &str) -> Option<&str> {
        self.by.get(session).map(String::as_str)
    }

    /// Whether its node says the park of `session` ended.
    pub(in crate::link) fn contains_key(&self, session: &str) -> bool {
        self.by.contains_key(session)
    }

    /// Whether this says of each park what `other` says, and waits
    /// on the folder of holds as it does.
    pub(in crate::link) fn same(&self, other: &Self) -> bool {
        self.waits == other.waits && (Arc::ptr_eq(&self.by, &other.by) || self.by == other.by)
    }

    /// Whether the folder of holds `dir` changed since a park naming no
    /// wake was found not yet ended in it, so its hold may have ended
    /// since: one look at the folder, and none where no such park waits.
    pub(in crate::link) fn moved(&self, dir: Option<&Path>) -> bool {
        self.waits
            .is_some_and(|then| dir.and_then(changed) != Some(then))
    }
}

/// When the folder `dir` last changed, where it can be read.
fn changed(dir: &Path) -> Option<SystemTime> {
    std::fs::metadata(dir).and_then(|dir| dir.modified()).ok()
}

/// The parks last found ended under each folder of holds, with the id
/// of the reading they were found in and when the folder last changed
/// before they were.
type Found = HashMap<PathBuf, (u64, Option<SystemTime>, Ended)>;

/// What was last found, shared by every link.
static FOUND: LazyLock<Mutex<Found>> = LazyLock::new(Mutex::default);

/// Whether the word `body` says its session ended: it names an `ended`
/// that isn't null. A pi that goes on to another session, a new one,
/// one resumed or one it rolls over to, says so of the one it left, as
/// that session's last word, and runs on; and the store reads a word
/// of this machine's as living while the process that wrote it runs,
/// and another machine's as living whatever it says. So a link reads
/// the word itself: a session that says it ended is said to no end as
/// living, has no stub told of it and holds no address, whatever the
/// store makes of its writer. Its id alone it holds for as long as
/// the store keeps it standing ([`crate::link::kept_standing`]): a word of this
/// machine's while its writer runs or, where it says it parked, for
/// the rest of this boot, however long the word's file is kept
/// after, and never as one a pi host woke, which reads the end.
/// Where this machine names no boot, or the word none, any park is
/// taken as this boot's ([`parked_in`]), so there a word that says
/// it parked holds its id for as long as its file is kept.
pub(in crate::link) fn says_ended(body: &Value) -> bool {
    body.get("ended").is_some_and(|ended| !ended.is_null())
}

/// Whether a presence saying `body` was parked in this machine's `boot`,
/// for its holder to start again. A park of an earlier boot has no holder
/// left to start it; where the machine names no boot, or the presence
/// none, any park is taken as this boot's, as a carry takes it.
pub(in crate::link) fn parked_in(body: &Value, boot: Option<&str>) -> bool {
    body.get("state").and_then(Value::as_str) == Some("parked")
        && match (boot, body.pointer("/owner/bootId").and_then(Value::as_str)) {
            (Some(boot), Some(began)) => boot == began,
            _ => true,
        }
}

/// Each park of this machine's own in `reading` that names no `wake`
/// and that its node says ended ([`ended_with`]), by the ends of the
/// holds kept in `dir`, found once for each reading and each change of
/// that folder however many links ask. A park that names no wake is
/// started again by its hold alone, so once that hold has ended and
/// the session has written nothing since, nothing is left to start it.
/// Told as parked, it would stand on every machine for the rest of this
/// boot, never told lost there, its address held for a session nobody
/// can wake. The ends are read only where such a park stands, which is
/// seldom.
pub(in crate::link) fn ended(dir: &Path, reading: &Reading) -> Ended {
    let parks: Vec<_> = reading.presences.iter().filter_map(unwakeable).collect();
    if parks.is_empty() {
        return Ended::default();
    }
    // Read before the ends, so an end kept while they are read changes
    // the folder after this and is looked for again.
    let then = changed(dir);
    let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((id, was, ended)) = found.get(dir)
        && (*id, *was) == (reading.id, then)
    {
        return ended.clone();
    }
    let (ends, waiting) = (outcome::kept(dir), parks.len());
    let by: HashMap<_, _> = (parks.into_iter())
        .filter_map(|(session, pid, at)| {
            let end = ends.iter().find(|end| ended_with(end, pid, at))?;
            Some((session.to_owned(), end.at.clone()))
        })
        .collect();
    let waits = then.filter(|_| by.len() < waiting);
    let ended = Ended {
        by: Arc::new(by),
        waits,
    };
    found.insert(dir.to_owned(), (reading.id, then, ended.clone()));
    ended
}

/// The session `presence` says, the process it parked as and when it
/// last wrote, where it is a park of this machine's own that names no
/// wake, whose process has gone and whose word says no end: one a pi
/// host keeps is its host's to start, and one whose time won't read
/// can't be said to have written nothing since a hold ended.
fn unwakeable(presence: &Presence) -> Option<(&str, u64, jiff::Timestamp)> {
    let body = &presence.body;
    let named = |field: &str| body.get(field).is_some_and(|said| !said.is_null());
    if presence.elsewhere.is_some()
        || presence.lives
        || body.get("state").and_then(Value::as_str) != Some("parked")
        || named("wake")
        || named("hosted")
        || says_ended(body)
    {
        return None;
    }
    let pid = body.pointer("/owner/pid").and_then(Value::as_u64)?;
    let at = body.get("at")?.as_str()?.parse().ok()?;
    Some((&presence.session, pid, at))
}

/// Whether `end` is that of the hold a session parked in as process
/// `pid`, its word written `at`: the hold's program last ran as that
/// process, the hold began by then and ended no earlier, so the
/// session has written nothing since. A hold that began after is
/// another that took the number.
fn ended_with(end: &Outcome, pid: u64, at: jiff::Timestamp) -> bool {
    let time = |said: &str| said.parse::<jiff::Timestamp>().ok();
    end.pid.is_some_and(|ran| u64::from(ran) == pid)
        && time(&end.since).is_some_and(|since| since <= at)
        && time(&end.at).is_some_and(|ended| ended >= at)
}

/// The last word a link tells of a park its node says ended at `at`
/// ([`ended`]): `body` saying it ended then, and no longer that it
/// parked, so the machine told judges its lane as one that ended.
pub(in crate::link) fn said_ended(body: &Value, at: &str) -> Value {
    let mut body = body.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("state");
        fields.insert("ended".to_owned(), Value::from(at));
    }
    body
}
