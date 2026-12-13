//! How a link reads a word of this machine's own that says its
//! session parked or ended, and which parks naming no wake its node
//! says ended, as the holds they parked in have.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use serde_json::Value;

use crate::hold::outcome::{self, Outcome};
use crate::store::{Presence, Reading};

/// The parks this machine's node says ended, by session, each with
/// when the hold it parked in ended, as that hold's end says it.
pub(in crate::link) type Ended = Arc<HashMap<String, String>>;

/// The parks last found ended under each folder of holds, and the id
/// of the reading they were found in.
static FOUND: LazyLock<Mutex<HashMap<PathBuf, (u64, Ended)>>> = LazyLock::new(Mutex::default);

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
/// holds kept in `dir`, found once for each reading however many
/// links ask. A park that names no wake is started again by its hold
/// alone, so once that hold has ended and the session has written
/// nothing since, nothing is left to start it. Told as parked, it
/// would stand on every machine for the rest of this boot, never told
/// lost there, its address held for a session nobody can wake. The ends
/// are read only where such a park stands, which is seldom.
pub(in crate::link) fn ended(dir: &Path, reading: &Reading) -> Ended {
    let parks: Vec<_> = reading.presences.iter().filter_map(unwakeable).collect();
    if parks.is_empty() {
        return Ended::default();
    }
    let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((id, ended)) = found.get(dir)
        && *id == reading.id
    {
        return Arc::clone(ended);
    }
    let ends = outcome::kept(dir);
    let ended: Ended = Arc::new(
        (parks.into_iter())
            .filter_map(|(session, pid, at)| {
                let end = ends.iter().find(|end| ended_with(end, pid, at))?;
                Some((session.to_owned(), end.at.clone()))
            })
            .collect(),
    );
    found.insert(dir.to_owned(), (reading.id, Arc::clone(&ended)));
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
