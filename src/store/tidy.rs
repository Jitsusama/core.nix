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
//! is moved or let go, and a day's folder only once it is empty: a
//! file that names no time, a read marker, a staged write and any
//! other folder are left as they are. One that reads as no message
//! stays at the top until its week is over. No link is followed, and
//! nothing outside the messages' folder is touched.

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

/// What a tidy did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tidied {
    /// How many messages it moved from the top into their day's folder.
    pub moved: usize,
    /// How many messages a week old it let go.
    pub gone: usize,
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

/// Tidies `messages`, the mesh's folder of them, as of `now` in
/// milliseconds: lets go of each message stamped over [`KEPT`] before,
/// at the top and in each day's folder, and moves each at the top
/// stamped over [`RECENT`] before into its day's folder, but a hold
/// that stands and its thread. One it can't move or remove is left
/// for the next tidy; only a folder that can't be listed fails it.
pub(super) fn tidy(messages: &Folder, now: i64) -> io::Result<Tidied> {
    let names = messages.names()?;
    let mut tidied = Tidied::default();
    let mut old = BTreeMap::new();
    for (name, kind) in &names {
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
    Ok(tidied)
}

/// Tidies the messages `store` keeps, now and each hour after by this
/// node's own clock, until it is dropped: away from the thread that
/// asked, since a tidy lists a week of files, and saying a line only
/// where one moved or let go of anything, or failed.
pub async fn hourly<S: Store>(store: S) {
    let mut hours = tokio::time::interval(EVERY);
    hours.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        hours.tick().await;
        let tidying = store.clone();
        let now = jiff::Timestamp::now().as_millisecond();
        let tidied = tokio::task::spawn_blocking(move || tidying.tidy_messages(now)).await;
        match tidied.map_err(io::Error::other).and_then(|tidied| tidied) {
            Ok(Tidied { moved: 0, gone: 0 }) => {}
            Ok(Tidied { moved, gone }) => said!(
                "mycelium: tidied the mesh's messages: {moved} moved to their day's folder, \
                 {gone} a week old let go"
            ),
            Err(error) => said!("mycelium: the mesh's messages weren't tidied: {error}"),
        }
    }
}
