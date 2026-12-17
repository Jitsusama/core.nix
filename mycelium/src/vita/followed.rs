//! The count as a follower keeps it: each minute's a line of its day
//! and the latest whole, which a node serves as the kind [`KIND`], so a
//! surface reads one small record however many cells there are, and no
//! two surfaces count for themselves.
//!
//! A count read afresh costs the node a list of every cell, which at
//! thousands of cells is most of a second of its one thread: too long
//! to wait on as a glance opens. So each line also says what it cost to
//! count ([`follow`]) and how long the node took to say the count kept
//! before it, and whether that was the one last kept ([`served`]): a
//! day's lines then say whether a glance was quick and true that day.
//! And each thing wrong says how many kept minutes running it has
//! stood, so a surface tells a wrong that lasts from a minute's.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The kind a node serves the latest count as.
pub const KIND: &str = "vita";

/// The file in the count's folder holding the latest count whole.
pub const NOW_FILE: &str = "now.json";

/// What the node at `socket` serves as the count last kept, read as a
/// surface reads it: how many milliseconds it took to say (`ms`), when
/// the count it said was read (`at`), or why it said none (`unread`).
#[must_use]
pub fn served(socket: &Path, within: Duration) -> Value {
    let began = Instant::now();
    let ask = json!({"ask": "list", "kind": KIND, "fields": ["at"]});
    let answered = crate::swarm::asked(socket, within, &[ask]);
    let ms = millis(began.elapsed());
    let answer = match answered {
        Ok(mut answers) => answers.remove(&1).unwrap_or_default(),
        Err(error) => return json!({"ms": null, "at": null, "unread": error.to_string()}),
    };
    if let Some(why) = answer["error"]["message"].as_str() {
        return json!({"ms": ms, "at": null, "unread": why});
    }
    match answer["records"][0]["at"].as_str() {
        Some(at) => json!({"ms": ms, "at": at, "unread": null}),
        None => json!({"ms": ms, "at": null, "unread": "the node holds no count kept"}),
    }
}

/// What a follower keeps of a minute the node of `realm` gave it no
/// count at `now`, with `why`: a count with no numbers, so the latest a
/// node serves never says a minute gone by as now, and whether the
/// swarm is well can't be said.
#[must_use]
pub fn unanswered(realm: &str, now: jiff::Timestamp, why: &str) -> Value {
    let at = now.strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
    json!({
        "schema": super::SCHEMA, "realm": realm, "at": at, "well": null, "wrong": [],
        "unread": why,
    })
}

/// Writes into `count` how many kept minutes running each thing wrong
/// in it has stood (`minutes`), going on from `last`, the count kept
/// before it: one more than it stood there, however many of it there
/// were, and one where it didn't. So a surface that shows the count
/// kept tells a wrong that lasts from one gone at the next count, and
/// holds no memory of its own to do it.
///
/// The minutes are kept ones. A minute the node gave no count says
/// nothing of what is wrong, so it neither adds to them nor ends them:
/// such a count carries what stood before it as `stood`, which the
/// count after it goes on from, and one with numbers carries none. A
/// wrong `last` says no minutes of, as a count kept before this did,
/// stood one there.
fn stand(count: &mut Value, last: &Value) {
    // A count with numbers says no reason it has none.
    let before = if last["unread"].is_null() {
        &last["wrong"]
    } else {
        &last["stood"]
    };
    if !count["unread"].is_null() {
        count["stood"] = before.as_array().cloned().unwrap_or_default().into();
        return;
    }
    let stood = |what: &Value| {
        let kept = before.as_array()?;
        let entry = kept.iter().find(|entry| entry["what"] == *what)?;
        Some(entry["minutes"].as_u64().unwrap_or(1))
    };
    for wrong in count["wrong"].as_array_mut().into_iter().flatten() {
        let minutes = stood(&wrong["what"]).unwrap_or(0).saturating_add(1);
        wrong["minutes"] = minutes.into();
    }
}

/// The count last kept whole in `folder`, or null where none is kept
/// or it can't be read: each wrong then stands its first minute.
fn last_kept(folder: &Path) -> Value {
    // A latest that isn't there or isn't a count is the first start's
    // or another's file, and says nothing stood: no reason is owed.
    std::fs::read(folder.join(NOW_FILE))
        .ok()
        .and_then(|kept| serde_json::from_slice(&kept).ok())
        .unwrap_or_default()
}

/// `span` in whole milliseconds.
fn millis(span: Duration) -> u64 {
    u64::try_from(span.as_millis()).unwrap_or(u64::MAX)
}

/// Takes `count` in for a follower: writes into it how long it `took`
/// to read and what the node `served` before it (`followed`), and how
/// long each thing wrong has stood by the count kept before it
/// ([`stand`]), keeps it as a line of the day it was read, by the clock
/// every machine shares,
/// then whole as the latest, answering why the latest wasn't kept where
/// it wasn't, since missing it a minute loses nothing the day's line
/// doesn't keep.
///
/// # Errors
///
/// When the day's file can't be written, or the count says no time it
/// was read at.
pub fn follow(
    folder: &Path,
    count: &mut Value,
    took: Duration,
    served: &Value,
) -> io::Result<Option<io::Error>> {
    count["followed"] = json!({"took_ms": millis(took), "served": served});
    stand(count, &last_kept(folder));
    let day =
        day_of(count).ok_or_else(|| io::Error::other("the count says no time it was read"))?;
    crate::kept::line(folder, count, day)?;
    Ok(crate::kept::latest(folder, NOW_FILE, count).err())
}

/// How many days of its lines a follower keeps, the day it is counting
/// in among them: a line a minute is megabytes a day and nothing else
/// takes a day's file away, and a fortnight is more than any reader of
/// a day goes back.
pub const DAYS_KEPT: i32 = 14;

/// Takes away the days of lines in `folder` older than the
/// [`DAYS_KEPT`] that end on the day `count` was read, answering how
/// many files went; and none, without a look, where that day is `last`,
/// the day it was last asked on, which it then keeps. So a follower
/// looks as it starts and once as each day begins, never each minute,
/// and one that can't take a file away says so once a day.
///
/// # Errors
///
/// When the folder can't be read or a file can't be taken away.
pub fn forget(
    folder: &Path,
    count: &Value,
    last: &mut Option<jiff::civil::Date>,
) -> io::Result<usize> {
    let day = day_of(count);
    let Some(of) = day.filter(|_| day != *last) else {
        return Ok(0);
    };
    *last = day;
    crate::kept::forget(folder, of, DAYS_KEPT)
}

/// The day `count` was read, by the clock every machine shares.
pub(super) fn day_of(count: &Value) -> Option<jiff::civil::Date> {
    let at: jiff::Timestamp = count["at"].as_str()?.parse().ok()?;
    Some(at.to_zoned(jiff::tz::TimeZone::UTC).date())
}
