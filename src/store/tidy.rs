//! Tidying the mesh's messages, where the node does it.
//!
//! Nothing on the mesh is a record anyone is owed: a message matters
//! while it can still be answered. Every reader lists the top of the
//! messages' folder, so the mesh moves a message out of it once it is
//! [`RECENT`] old, into the folder of the UTC day its id says it was
//! sent on, and lets it go once it is [`KEPT`] old. The harness's own
//! sweep does this on a machine whose sessions write the mesh
//! themselves. On one whose sessions reach the mesh through the node,
//! the node writes most of what the folder holds, so it tidies it too,
//! [`hourly`]: where both run, each moves what the other hasn't, and
//! neither needs the other.
//!
//! A hold is read from the top alone. One that stands stays there,
//! however old, with every message that answers or replaces it, until
//! its end is [`RECENT`] old too and both move. It is ended by a
//! message answering or replacing it that says `endsHold` or is from
//! its holder, judged by who said it, never by the process that wrote
//! it: a room's sessions number theirs within their own holds. A hold
//! whose end was moved away before it is found ended among its
//! holder's own files in the day folders.
//!
//! Only a file named as a message and stamped with when it was sent
//! is moved, and a day's folder goes only once it is empty: a file
//! that names no time and any other folder are left as they are. One
//! that reads as no message stays at the top until its week is over.
//!
//! What was left beside the messages goes with them. A read marker
//! holds the id of the last message its session read, and goes once
//! that message is [`KEPT`] old, so older than any message kept: a
//! room's sessions each leave one, and none of them comes back for
//! it. One that holds no id can't be judged, so it is left, and said
//! once. A write staged and never renamed into place, which only a
//! writer that died leaves, goes once it was last touched [`KEPT`]
//! ago: a plain file in the folder's [`WRITING`], or one at the top
//! ending [`STAGED`], as older code and this store stage theirs.
//! Nothing else goes, however old: never a folder, and no link is
//! followed, so nothing outside the messages' folder is touched.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::time::Duration;

use serde_json::Value;

use super::Store;
use super::folder::{Folder, Kind};
use super::folders::{day_of, is_day, is_record_name, read_in, sent_at};

/// How long a message stays at the top, where every reader looks for
/// new ones, in milliseconds: past the two hours the unanswered list
/// looks back, and past an hour's turn of a busy session.
const RECENT: i64 = 6 * 60 * 60 * 1000;

/// How long a message is kept at all, in milliseconds: a week, which
/// outlives any hold, any catch-up and any thread still answered into.
const KEPT: i64 = 7 * 24 * 60 * 60 * 1000;

/// How often the node tidies.
const EVERY: Duration = Duration::from_secs(60 * 60);

/// How a read marker's name begins, its session's address after it.
const MARKER: &str = ".read-";

/// The folder under the messages' that the mesh stages its writes in.
const WRITING: &str = ".writing";

/// How the name of a write staged at the top of the messages ends.
const STAGED: &str = ".tmp";

/// The most read markers one tidy names as holding no id.
const UNREAD_MOST: usize = 16;

/// The most read markers a node says hold no id, each once; past
/// them it says no more of any, since a session names its own.
const NAMED_MOST: usize = 256;

/// What a tidy did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tidied {
    /// How many messages it moved from the top into their day's folder.
    pub moved: usize,
    /// How many messages a week old it let go.
    pub gone: usize,
    /// How many read markers and staged writes as old it let go.
    pub stale: usize,
    /// The read markers it left as holding no message's id, the first
    /// [`UNREAD_MOST`] of them.
    pub unread: Vec<String>,
}

/// What a message says, of what a tidy reads.
struct Said {
    /// Whether it is a hold.
    hold: bool,
    /// Who sent it.
    from: String,
    /// The message it answers.
    re: Option<String>,
    /// The message it replaces.
    supersedes: Option<String>,
    /// Whether it says the hold it answers is over.
    ends_hold: bool,
}

impl Said {
    /// What `body` says, where it reads as a message: a record that
    /// names its sender.
    fn of(body: &Value) -> Option<Self> {
        let word = |field: &str| body.get(field).and_then(Value::as_str).map(str::to_owned);
        Some(Self {
            hold: body.get("intent").and_then(Value::as_str) == Some("hold"),
            from: word("from")?,
            re: word("re"),
            supersedes: word("supersedes"),
            ends_hold: body.get("endsHold").and_then(Value::as_bool) == Some(true),
        })
    }

    /// The messages this one answers or replaces.
    fn answered(&self) -> impl Iterator<Item = &str> {
        (self.re.as_deref().into_iter()).chain(self.supersedes.as_deref())
    }

    /// Whether this ends the hold `id`, which `holder` said: it
    /// answers or replaces it, as its holder or on the person's word.
    fn ends(&self, id: &str, holder: &str) -> bool {
        self.answered().any(|answered| answered == id) && (self.ends_hold || self.from == holder)
    }
}

/// When the message file `name` says it was sent, where it is named
/// as a message and says a time.
fn stamped(name: &str) -> Option<(&str, i64)> {
    let id = name
        .strip_suffix(".json")
        .filter(|_| is_record_name(name))?;
    Some((id, sent_at(id).filter(|at| *at > 0)?))
}

/// Who the message `id` says sent it, as its name carries it.
fn sender(id: &str) -> Option<&str> {
    id.split('-').nth(1).filter(|from| !from.is_empty())
}

/// The day folders under the messages' folder, each opened and listed
/// once however many messages ask.
struct Days<'a> {
    messages: &'a Folder,
    /// The day folders there as the tidy began.
    there: Vec<&'a str>,
    /// Each day's folder opened so far, made where there was none;
    /// nothing where it can't be.
    opened: HashMap<String, Option<Folder>>,
    /// The ids each day's folder held as the tidy began.
    listed: HashMap<&'a str, Vec<String>>,
}

impl<'a> Days<'a> {
    fn of(messages: &'a Folder, names: &'a [(String, Kind)]) -> Self {
        let there = (names.iter())
            .filter(|(name, kind)| *kind == Kind::Folder && is_day(name))
            .map(|(name, _)| name.as_str())
            .collect();
        Self {
            messages,
            there,
            opened: HashMap::new(),
            listed: HashMap::new(),
        }
    }

    /// Whether the end of the hold `id`, which `holder` said, already
    /// sits in a day's folder: only its holder's own later files from
    /// the hold's day on are read, picked out by the sender each name
    /// carries, so a week of messages is listed but hardly read.
    fn ended(&mut self, id: &str, holder: &str) -> bool {
        let Some(since) = sent_at(id).and_then(day_of) else {
            return false;
        };
        let from: Vec<&'a str> = (self.there.iter().copied())
            .filter(|day| *day >= since.as_str())
            .collect();
        from.into_iter().any(|day| {
            let Ok(folder) = self.messages.folder(day) else {
                return false;
            };
            let ids = self.listed.entry(day).or_insert_with(|| {
                let names = folder.names().unwrap_or_default();
                (names.iter())
                    .filter(|(_, kind)| *kind == Kind::File)
                    .filter_map(|(name, _)| Some(stamped(name)?.0.to_owned()))
                    .collect()
            });
            (ids.iter())
                .filter(|later| later.as_str() > id && sender(later) == Some(holder))
                .filter_map(|later| read_in::<Value>(&folder, &format!("{later}.json")))
                .any(|body| Said::of(&body).is_some_and(|said| said.ends(id, holder)))
        })
    }

    /// Moves the message `id` from the top into its day's folder, and
    /// says whether it did: one another's tidy moved first is left to
    /// it.
    fn take(&mut self, id: &str) -> bool {
        let Some(day) = sent_at(id).and_then(day_of) else {
            return false;
        };
        let messages = self.messages;
        let into = self.opened.entry(day).or_insert_with_key(|day| {
            messages.make_folder(day).ok()?;
            messages.folder(day).ok()
        });
        (into.as_ref()).is_some_and(|into| {
            (messages.move_into(&format!("{id}.json"), into)).is_ok_and(|moved| moved)
        })
    }
}

/// Moves each message of `old`, those at the top stamped over
/// [`RECENT`] ago, into its day's folder, but a hold that stands and
/// what answers or replaces one, and says how many it moved.
fn settle(days: &mut Days, old: &BTreeMap<String, Said>) -> usize {
    let mut answering: HashMap<&str, Vec<&Said>> = HashMap::new();
    for said in old.values() {
        for answered in said.answered() {
            answering.entry(answered).or_default().push(said);
        }
    }
    let standing: BTreeSet<&str> = (old.iter())
        .filter(|(_, said)| said.hold)
        .filter(|(id, hold)| {
            let ended_here = (answering.get(id.as_str()).into_iter().flatten())
                .any(|one| one.ends(id, &hold.from));
            !ended_here && !days.ended(id, &hold.from)
        })
        .map(|(id, _)| id.as_str())
        .collect();
    (old.iter())
        .filter(|(id, said)| {
            !standing.contains(id.as_str())
                && !said.answered().any(|answered| standing.contains(answered))
        })
        .filter(|(id, _)| days.take(id))
        .count()
}

/// Takes out of each day's folder of `names`, the messages' listing,
/// what was stamped before `since`, and the folder once it is empty,
/// and says how many messages went.
fn expire_days(messages: &Folder, names: &[(String, Kind)], since: i64) -> usize {
    let mut gone = 0;
    for (day, kind) in names {
        if *kind != Kind::Folder || !is_day(day) {
            continue;
        }
        let Ok(folder) = messages.folder(day) else {
            continue;
        };
        for (name, kind) in folder.names().unwrap_or_default() {
            let old = kind == Kind::File && stamped(&name).is_some_and(|(_, at)| at < since);
            if old && folder.remove(&name).is_ok() {
                gone += 1;
            }
        }
        // Still holding something, or gone already: either is as well.
        let _ = messages.remove_empty(day);
    }
    gone
}

/// Lets go of the read marker `name` of `messages` where the message
/// it holds as last read was stamped before `week`, and says whether
/// it did; nothing where it holds no message's id to judge it by, as
/// one that is no plain file doesn't. One gone since it was listed,
/// as another's sweep leaves it, or written again since it was read,
/// is left.
fn clear_marker(messages: &Folder, name: &str, week: i64) -> Option<bool> {
    let Some(was) = messages.stamp(name).ok()? else {
        return Some(false);
    };
    let Some(held) = messages.read(name).ok()? else {
        return Some(false);
    };
    let read = (std::str::from_utf8(&held).ok().map(str::trim))
        .and_then(sent_at)
        .filter(|at| *at > 0)?;
    let unmoved = || messages.stamp(name).is_ok_and(|now| now == Some(was));
    Some(read < week && unmoved() && messages.remove(name).is_ok())
}

/// Lets go of the plain file `name` in `folder` where it was last
/// touched before `week`, and says whether it did.
fn clear_old(folder: &Folder, name: &str, week: i64) -> bool {
    let touched = (folder.stamp(name).ok().flatten()).map(|stamp| stamp.modified_millis());
    touched.is_some_and(|at| at < week) && folder.remove(name).is_ok()
}

/// Lets go of each write staged in `messages`, whose listing is
/// `names`, and last touched before `week`: a plain file at the top
/// ending [`STAGED`], or one in its [`WRITING`] folder, opened never
/// through a link. Says how many went.
fn clear_staged(messages: &Folder, names: &[(String, Kind)], week: i64) -> usize {
    let plain = |(_, kind): &&(String, Kind)| *kind == Kind::File;
    let at_top = (names.iter().filter(plain))
        .filter(|(name, _)| name.ends_with(STAGED) && clear_old(messages, name, week))
        .count();
    let Ok(writing) = messages.folder(WRITING) else {
        return at_top;
    };
    let within = writing.names().unwrap_or_default();
    let in_writing = (within.iter().filter(plain))
        .filter(|(name, _)| clear_old(&writing, name, week))
        .count();
    at_top + in_writing
}

/// Tidies `messages`, the mesh's folder of them, as of `now` in
/// milliseconds: lets go of each message stamped over [`KEPT`] before,
/// at the top and in each day's folder, and moves each at the top
/// stamped over [`RECENT`] before into its day's folder, but a hold
/// that stands and its thread. A read marker whose message is as old
/// as [`KEPT`] goes too, and a write staged that long ago. One it
/// can't move or remove is left for the next tidy; only a folder that
/// can't be listed fails it.
pub(super) fn tidy(messages: &Folder, now: i64) -> io::Result<Tidied> {
    let names = messages.names()?;
    let mut tidied = Tidied::default();
    let mut old = BTreeMap::new();
    for (name, kind) in &names {
        if name.starts_with(MARKER) {
            match clear_marker(messages, name, now - KEPT) {
                Some(gone) => tidied.stale += usize::from(gone),
                None if tidied.unread.len() < UNREAD_MOST => tidied.unread.push(name.clone()),
                None => {}
            }
            continue;
        }
        let Some((id, at)) = stamped(name).filter(|_| *kind == Kind::File) else {
            continue;
        };
        if at < now - KEPT {
            if messages.remove(name).is_ok() {
                tidied.gone += 1;
            }
        } else if at < now - RECENT
            && let Some(said) = read_in::<Value>(messages, name).as_ref().and_then(Said::of)
        {
            old.insert(id.to_owned(), said);
        }
    }
    tidied.moved = settle(&mut Days::of(messages, &names), &old);
    tidied.gone += expire_days(messages, &names, now - KEPT);
    tidied.stale += clear_staged(messages, &names, now - KEPT);
    Ok(tidied)
}

/// Tidies the messages `store` keeps, now and each hour after by this
/// node's own clock, until it is dropped: away from the thread that
/// asked, since a tidy lists a week of files, and saying a line only
/// where one moved or let go of anything, or failed, and of each read
/// marker it left as holding no id, once.
pub async fn hourly<S: Store>(store: S) {
    let mut named = BTreeSet::new();
    let mut hours = tokio::time::interval(EVERY);
    hours.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        hours.tick().await;
        let tidying = store.clone();
        let now = jiff::Timestamp::now().as_millisecond();
        let tidied = tokio::task::spawn_blocking(move || tidying.tidy_messages(now)).await;
        let tidied = match tidied.map_err(io::Error::other).and_then(|tidied| tidied) {
            Ok(tidied) => tidied,
            Err(error) => {
                said!("mycelium: the mesh's messages weren't tidied: {error}");
                continue;
            }
        };
        for marker in tidied.unread {
            if named.len() < NAMED_MOST && named.insert(marker.clone()) {
                said!(
                    "mycelium: the read marker {marker:?} names no message its session \
                     last read, so it is left where it is"
                );
            }
        }
        let Tidied {
            moved, gone, stale, ..
        } = tidied;
        if moved + gone + stale > 0 {
            said!(
                "mycelium: tidied the mesh's messages: {moved} moved to their day's folder, \
                 {gone} a week old let go, {stale} old markers and staged writes cleared"
            );
        }
    }
}
