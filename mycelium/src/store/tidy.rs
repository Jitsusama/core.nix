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
//! it: a worker's sessions number theirs within their own holds. A hold
//! whose end was moved away before it is found ended among its
//! holder's own files in the day folders.
//!
//! Only a file named as a message and stamped with when it was sent
//! is moved, and a day's folder goes only once it is empty: a file
//! that names no time and any other folder are left as they are. One
//! that reads as no message stays at the top until its week is over.
//! A name says a time only where it is of an id's whole shape, since
//! letting go can't be put right: a name that merely opens with a
//! number, as one for a date or a count does, is no message's. The
//! shape is read one way, [`id_parts`], here and where the node keeps
//! a worker's message. A name at the top that opens with a stamp yet
//! is of another shape is never tidied, so those are counted and
//! said, the first by name: ids minted a little differently would
//! otherwise fill the top with no word of it.
//!
//! A week is counted from this node's clock, and a clock a week ahead
//! would make everything old at once. So where the newest message the
//! folder holds, at the top or in a day's folder, is itself over
//! [`KEPT`] old, a tidy does nothing: no message was sent for a week
//! or the clock is wrong, and it can't tell which. It says so with
//! the newest's stamp and how many the top holds, and again each
//! [`LATE_EVERY`] tidies it stays so: where the clock is the fault
//! other machines' messages go on arriving, and the count grows. It
//! holds only
//! until a message stamped by that clock is kept, which reads as
//! sent since. What a tidy is refused, reading, moving or letting
//! go, it counts, and says the first with its reason, once while it
//! stands and again where it changes; a file gone since it was
//! listed, as another's sweep leaves it, is none.
//!
//! What was left beside the messages goes with them. A read marker
//! holds the id of the last message its session read, and goes once
//! that message is [`KEPT`] old, so older than any message kept: a
//! worker's sessions each leave one, and none of them comes back for
//! it. One that holds no id can't be judged, so it is left, and said
//! once, [`UNREAD_MOST`] more of them each tidy. A write staged and never renamed into place, which only a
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
use super::folders::{day_of, id_parts, is_day, is_record_name, read_in, sent_at};

/// The fewest digits that say when a message was sent: milliseconds
/// since the epoch have had thirteen since 2001, so a shorter number
/// is a year, a count or a time in seconds, and so is one made that
/// long with zeros before it.
const STAMP_DIGITS: usize = 13;

/// How long a message stays at the top, where every reader looks for
/// new ones, in milliseconds: past the two hours the unanswered list
/// looks back, and past an hour's turn of a busy session.
const RECENT: i64 = 6 * 60 * 60 * 1000;

/// How long a message is kept at all, in milliseconds: a week, which
/// outlives any hold, any catch-up and any thread still answered into.
pub const KEPT: i64 = 7 * 24 * 60 * 60 * 1000;

/// How often the node tidies.
pub const EVERY: Duration = Duration::from_secs(60 * 60);

/// How many tidies in a row do nothing, the newest message being
/// over a week old, before the node says so again: a day of them,
/// so a clock that stays ahead is said each day and not each hour.
const LATE_EVERY: usize = 24;

/// What the node's line of a refusal ends with where it stopped the
/// whole tidy: a day's folder it couldn't list, so the newest message
/// went unfound.
const STOPPED: &str = "; nothing is tidied while the newest message can't be found";

/// How a read marker's name begins, its session's address after it.
const MARKER: &str = ".read-";

/// The folder under the messages' that the mesh stages its writes in.
const WRITING: &str = ".writing";

/// How the name of a write staged at the top of the messages ends.
const STAGED: &str = ".tmp";

/// The most read markers a node names after one tidy as holding no
/// id, of those it hasn't named yet.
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
    /// The read markers it left as holding no message's id.
    pub unread: Vec<String>,
    /// How many files it was refused the reading, moving or letting
    /// go of, for a reason that isn't what the file is.
    pub refused: usize,
    /// The first of those, and why.
    pub refusal: Option<String>,
    /// Whether it did nothing, the newest message the folder holds
    /// being over a week old by the clock it was given, or beyond
    /// its finding, which is then counted as refused.
    pub late: bool,
    /// When the newest message it found was sent, in milliseconds,
    /// where it did nothing and found one.
    pub newest: Option<i64>,
    /// How many messages the top held, where it did nothing.
    pub held: usize,
    /// How many files at the top open with a stamp as an id does yet
    /// are named as no message is, so that no tidy takes them.
    pub misnamed: usize,
    /// The first of those by name.
    pub misname: Option<String>,
}

impl Tidied {
    /// What `done` gave, where it went through; nothing where it
    /// didn't, counted as refused, and kept where it is the first:
    /// `name` couldn't be `what`, a word for what was tried. One that
    /// is there no longer was refused nothing: both sweeps may run,
    /// and what the other took since the listing is as well gone.
    fn went<T>(&mut self, name: &str, what: &str, done: io::Result<T>) -> Option<T> {
        match done {
            Ok(went) => Some(went),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                self.refused += 1;
                (self.refusal)
                    .get_or_insert_with(|| format!("{name:?} couldn't be {what}: {error}"));
                None
            }
        }
    }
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

/// Whether `name` opens as an id that says a time does: with a stamp
/// of at least [`STAMP_DIGITS`] digits and no zero before them.
fn opens_stamped(name: &str) -> bool {
    name.split('-').next().is_some_and(|stamp| {
        let digits = stamp.bytes().all(|byte| byte.is_ascii_digit());
        stamp.len() >= STAMP_DIGITS && digits && !stamp.starts_with('0')
    })
}

/// When the id `id` says its message was sent and who by, where it is
/// of the mesh's shape as [`id_parts`] reads it and its stamp is one
/// that [`opens_stamped`].
fn parts(id: &str) -> Option<(i64, &str)> {
    let (at, from, _) = id_parts(id).filter(|_| opens_stamped(id))?;
    Some((at, from))
}

/// Whether the file `name` is named as a record and opens with a
/// stamp, yet is of no id's shape: one no tidy moves or lets go.
fn is_misnamed(name: &str) -> bool {
    (name.strip_suffix(".json"))
        .filter(|_| is_record_name(name))
        .is_some_and(|stem| opens_stamped(stem) && parts(stem).is_none())
}

/// When the message file `name` says it was sent, where it is named
/// as a message is: by an id of the mesh's shape.
pub(super) fn stamped(name: &str) -> Option<(&str, i64)> {
    let id = name
        .strip_suffix(".json")
        .filter(|_| is_record_name(name))?;
    Some((id, parts(id)?.0))
}

/// Who the message `id` says sent it, as its name carries it.
fn sender(id: &str) -> Option<&str> {
    parts(id).map(|(_, from)| from)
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
    /// it, and one it is refused is counted in `tidied`, as a day's
    /// folder it can't make or open is, once.
    fn take(&mut self, id: &str, tidied: &mut Tidied) -> bool {
        let Some(day) = sent_at(id).and_then(day_of) else {
            return false;
        };
        let messages = self.messages;
        let into = self.opened.entry(day).or_insert_with_key(|day| {
            tidied.went(day, "made", messages.make_folder(day))?;
            tidied.went(day, "opened", messages.folder(day))
        });
        (into.as_ref()).is_some_and(|into| {
            let name = format!("{id}.json");
            let moved = tidied.went(&name, "moved", messages.move_into(&name, into));
            moved.is_some_and(|moved| moved)
        })
    }
}

/// Moves each message of `old`, those at the top stamped over
/// [`RECENT`] ago, into its day's folder, but a hold that stands and
/// what answers or replaces one, and counts in `tidied` how many it
/// moved.
fn settle(days: &mut Days, old: &BTreeMap<String, Said>, tidied: &mut Tidied) {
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
    let settled = (old.iter()).filter(|(id, said)| {
        !standing.contains(id.as_str())
            && !said.answered().any(|answered| standing.contains(answered))
    });
    for (id, _) in settled {
        if days.take(id, tidied) {
            tidied.moved += 1;
        }
    }
}

/// Takes out of each day's folder of `names`, the messages' listing,
/// what was stamped before `since`, and the folder once it is empty,
/// and counts in `tidied` how many messages went and what it was
/// refused.
fn expire_days(messages: &Folder, names: &[(String, Kind)], since: i64, tidied: &mut Tidied) {
    for (day, kind) in names {
        if *kind != Kind::Folder || !is_day(day) {
            continue;
        }
        let Some(folder) = tidied.went(day, "opened", messages.folder(day)) else {
            continue;
        };
        let within = tidied.went(day, "listed", folder.names());
        for (name, kind) in within.unwrap_or_default() {
            let old = kind == Kind::File && stamped(&name).is_some_and(|(_, at)| at < since);
            if old && tidied.went(&name, "let go", folder.remove(&name)).is_some() {
                tidied.gone += 1;
            }
        }
        // Still holding something, or gone already: either is as well.
        let _ = messages.remove_empty(day);
    }
}

/// Lets go of the read marker `name` of `messages` where the message
/// it holds as last read was stamped before `week`, and says whether
/// it did; nothing where it holds no message's id to judge it by, as
/// one that is no plain file doesn't. One gone since it was listed,
/// as another's sweep leaves it, or written again since it was read,
/// is left. One it is refused the reading or letting go of is left
/// too, and counted in `tidied`: that says nothing of what it holds.
fn clear_marker(messages: &Folder, name: &str, week: i64, tidied: &mut Tidied) -> Option<bool> {
    let held = (messages.stamp(name)).and_then(|was| Ok(was.zip(messages.read(name)?)));
    let (was, held) = match held {
        Ok(Some(found)) => found,
        Ok(None) => return Some(false),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => return None,
        Err(error) => return Some(tidied.went::<()>(name, "read", Err(error)).is_some()),
    };
    let read = parts(std::str::from_utf8(&held).ok()?.trim())?.0;
    let unmoved = || messages.stamp(name).is_ok_and(|now| now == Some(was));
    Some(read < week && unmoved() && tidied.went(name, "let go", messages.remove(name)).is_some())
}

/// Lets go of the plain file `name` in `folder` where it was last
/// touched before `week`, and says whether it did; one it is refused
/// is counted in `tidied`.
fn clear_old(folder: &Folder, name: &str, week: i64, tidied: &mut Tidied) -> bool {
    let touched = tidied.went(name, "read", folder.stamp(name)).flatten();
    touched.is_some_and(|stamp| stamp.modified_millis() < week)
        && tidied.went(name, "let go", folder.remove(name)).is_some()
}

/// Lets go of each write staged in `messages`, whose listing is
/// `names`, and last touched before `week`: a plain file at the top
/// ending [`STAGED`], or one in its [`WRITING`] folder, opened never
/// through a link. Counts in `tidied` how many went.
fn clear_staged(messages: &Folder, names: &[(String, Kind)], week: i64, tidied: &mut Tidied) {
    let plain = |(_, kind): &&(String, Kind)| *kind == Kind::File;
    for (name, _) in names.iter().filter(plain) {
        if name.ends_with(STAGED) && clear_old(messages, name, week, tidied) {
            tidied.stale += 1;
        }
    }
    let Some(writing) = tidied.went(WRITING, "opened", messages.folder(WRITING)) else {
        return;
    };
    let within = tidied.went(WRITING, "listed", writing.names());
    for (name, _) in within.iter().flatten().filter(plain) {
        if clear_old(&writing, name, week, tidied) {
            tidied.stale += 1;
        }
    }
}

/// Whether the newest message `messages` holds, `names` being its
/// listing, was sent before `week`: the newest at the top, or where
/// that is as old or the top holds none, the newest in the latest
/// day's folder that holds any, since what stays at the top longest
/// is a hold nobody ended. A day's folder it can't list on the way
/// leaves it unable to say, which reads as late and is counted in
/// `tidied`. A folder that holds no message at all isn't late. Where
/// it is late and found the newest, `tidied` holds when that was
/// sent.
fn late(messages: &Folder, names: &[(String, Kind)], week: i64, tidied: &mut Tidied) -> bool {
    let latest = |names: &[(String, Kind)]| {
        (names.iter())
            .filter(|(_, kind)| *kind == Kind::File)
            .filter_map(|(name, _)| Some(stamped(name)?.1))
            .max()
    };
    let top = latest(names);
    if top.is_some_and(|at| at >= week) {
        return false;
    }
    let mut days: Vec<&str> = (names.iter())
        .filter(|(name, kind)| *kind == Kind::Folder && is_day(name))
        .map(|(name, _)| name.as_str())
        .collect();
    days.sort_unstable_by(|one, other| other.cmp(one));
    for day in days {
        let listed = match messages.folder(day).and_then(|folder| folder.names()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            listed => tidied.went(day, "listed", listed),
        };
        match listed.map(|listed| latest(&listed)) {
            None => return true,
            Some(Some(at)) if at >= week => return false,
            Some(Some(at)) => {
                tidied.newest = top.max(Some(at));
                return true;
            }
            Some(None) => {}
        }
    }
    tidied.newest = top;
    top.is_some()
}

/// Those of `names`, the top's listing, that are messages by name.
fn messages_of(names: &[(String, Kind)]) -> impl Iterator<Item = &str> {
    (names.iter())
        .filter(|(name, kind)| *kind == Kind::File && stamped(name).is_some())
        .map(|(name, _)| name.as_str())
}

/// Tidies `messages`, the mesh's folder of them, as of `now` in
/// milliseconds: lets go of each message stamped over [`KEPT`] before,
/// at the top and in each day's folder, and moves each at the top
/// stamped over [`RECENT`] before into its day's folder, but a hold
/// that stands and its thread. A read marker whose message is as old
/// as [`KEPT`] goes too, and a write staged that long ago. One it
/// can't move or remove is left for the next tidy, and counted; only
/// a folder that can't be listed fails it. Where the newest message
/// is itself over [`KEPT`] before `now` it does none of this, and
/// says so ([`late`]): `now` may be wrong. Either way it counts the
/// files at the top that a stamp opens yet no id names.
pub(super) fn tidy(messages: &Folder, now: i64) -> io::Result<Tidied> {
    let names = messages.names()?;
    let mut tidied = Tidied::default();
    let unlike = || {
        (names.iter())
            .filter(|(name, kind)| *kind == Kind::File && is_misnamed(name))
            .map(|(name, _)| name)
    };
    tidied.misnamed = unlike().count();
    tidied.misname = unlike().min().cloned();
    if late(messages, &names, now - KEPT, &mut tidied) {
        tidied.late = true;
        tidied.held = messages_of(&names).count();
        return Ok(tidied);
    }
    let mut old = BTreeMap::new();
    for (name, kind) in &names {
        if name.starts_with(MARKER) {
            match clear_marker(messages, name, now - KEPT, &mut tidied) {
                Some(gone) => tidied.stale += usize::from(gone),
                None => tidied.unread.push(name.clone()),
            }
            continue;
        }
        let Some((id, at)) = stamped(name).filter(|_| *kind == Kind::File) else {
            continue;
        };
        if at < now - KEPT {
            if tidied.went(name, "let go", messages.remove(name)).is_some() {
                tidied.gone += 1;
            }
        } else if at < now - RECENT
            && let Some(said) = read_in::<Value>(messages, name).as_ref().and_then(Said::of)
        {
            old.insert(id.to_owned(), said);
        }
    }
    settle(&mut Days::of(messages, &names), &old, &mut tidied);
    expire_days(messages, &names, now - KEPT, &mut tidied);
    clear_staged(messages, &names, now - KEPT, &mut tidied);
    Ok(tidied)
}

/// Tidies the messages `store` keeps, now and each hour after by this
/// node's own clock, until it is dropped: away from the thread that
/// asked, since a tidy lists a week of files, and saying a line only
/// where one moved or let go of anything or failed; of what one was
/// refused, and of the files a stamp opens yet no id names, once
/// each and again where either changes; of each read marker it left
/// as holding no id, once, at most [`UNREAD_MOST`] a tidy; and where
/// a tidy did nothing as the newest message is over a week old, as
/// it first does and each [`LATE_EVERY`] tidies it goes on so. One
/// that did nothing as it couldn't find the newest says what it was
/// refused in its place, as often, and that nothing was tidied.
pub async fn hourly<S: Store>(store: S) {
    let mut named = BTreeSet::new();
    let mut late_for = 0_usize;
    let (mut refused_said, mut misnamed_said) = (None, None);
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
        let due = tidied.late && late_for.is_multiple_of(LATE_EVERY);
        late_for = if tidied.late { late_for + 1 } else { 0 };
        match (tidied.newest).filter(|_| due && tidied.refusal.is_none()) {
            Some(newest) => said!(
                "mycelium: nothing of the mesh's messages is tidied: the newest, stamped \
                 {newest}, was sent over a week before this node's clock, so none was \
                 sent since or the clock is ahead; the top holds {} of them",
                tidied.held
            ),
            // The newest wasn't found: what refused it is said again.
            None if due => refused_said = None,
            None => {}
        }
        let room = (NAMED_MOST.saturating_sub(named.len())).min(UNREAD_MOST);
        let unnamed = (tidied.unread.into_iter()).filter(|marker| !named.contains(marker));
        for marker in unnamed.take(room).collect::<Vec<_>>() {
            said!(
                "mycelium: the read marker {marker:?} names no message its session \
                 last read, so it is left where it is"
            );
            named.insert(marker);
        }
        let Tidied {
            moved,
            gone,
            stale,
            refused,
            refusal,
            misnamed,
            misname,
            late,
            ..
        } = tidied;
        let refusal = refusal.map(|first| (refused, first, late));
        if let Some((refused, first, late)) = changed(&mut refused_said, refusal) {
            let whole = if *late { STOPPED } else { "" };
            said!(
                "mycelium: the tidy of the mesh's messages couldn't read, move or let go of \
                 {refused} of its files, the first: {first}{whole}"
            );
        }
        let misname = misname.map(|first| (misnamed, first));
        if let Some((misnamed, first)) = changed(&mut misnamed_said, misname) {
            said!(
                "mycelium: the tidy of the mesh's messages leaves {misnamed} at the top \
                 that open with a stamp yet aren't of an id's whole shape, the first \
                 {first:?}: it never moves or lets go of one so named"
            );
        }
        if moved + gone + stale > 0 {
            said!(
                "mycelium: tidied the mesh's messages: {moved} moved to their day's folder, \
                 {gone} a week old let go, {stale} old markers and staged writes cleared"
            );
        }
    }
}

/// What `now` holds, where that isn't what `said` held; `said` then
/// holds it either way, so a line is said once while what it says
/// stands and again where that changes or comes back.
fn changed<T: PartialEq>(said: &mut Option<T>, now: Option<T>) -> Option<&T> {
    let differs = *said != now;
    *said = now;
    said.as_ref().filter(|_| differs)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A name alone decides what a tidy may move or let go, and letting
    // go can't be put right. A name that opened with any number said
    // when a message was sent, and a sender was what stood between the
    // first two dashes. Only a name of an id's whole shape says a time,
    // and its sender is all between the stamp and the process.
    #[test]
    fn only_a_name_of_an_ids_whole_shape_says_when_and_who_by() {
        let id = "1795000000000-OWN001-1-0000000a";
        let sent = 1_795_000_000_000;
        assert_eq!(stamped(&format!("{id}.json")), Some((id, sent)));
        assert_eq!(sender(id), Some("OWN001"));
        let dashed = "1795000000000-HOLD-07-1-0000000a";
        assert_eq!(stamped(&format!("{dashed}.json")), Some((dashed, sent)));
        assert_eq!(sender(dashed), Some("HOLD-07"), "a sender may hold a dash");
        // As a node mints its own, and a harness's marker then holds.
        let minted = "1795000000000-mycelium@skiff_wren_1795000000-2643-a9c449f2";
        assert_eq!(stamped(&format!("{minted}.json")), Some((minted, sent)));
        let node = Some("mycelium@skiff_wren_1795000000");
        assert_eq!(sender(minted), node, "a node's sender holds @ and _");
        for (name, why) in [
            (
                "1795000000000-OWN001-1-0000000a.old.json",
                "more than an id",
            ),
            ("1795000000000-OWN001-1-.json", "nothing after its process"),
            ("1795000000000--1-0000000a.json", "no sender"),
            ("1795000000000-OWN001--0000000a.json", "no process"),
            (
                "1795000000000-OWN001-one-0000000a.json",
                "a process unnumbered",
            ),
            (
                "1795000000000-OWN001-4294967296-0000000a.json",
                "a process past any a machine numbers",
            ),
            ("1795000000000-OWN001-+1-0000000a.json", "a signed process"),
            ("179500000000-OWN001-1-0000000a.json", "twelve digits"),
            (
                "0001795000000-OWN001-1-0000000a.json",
                "zeros before seconds",
            ),
            (
                "1795000000000x-OWN001-1-0000000a.json",
                "a stamp that is no number",
            ),
            ("1795000000000-OWN001-1-0000000a", "no record's ending"),
            (".1795000000000-OWN001-1-0000000a.json", "a hidden file"),
        ] {
            assert_eq!(stamped(name), None, "{why}: {name}");
        }
    }
}
