//! What this machine refused a session because it runs on a worker
//! machine, that a session on a machine made for the person is given:
//! counted where the refusal is made, by its kind and when, so a
//! difference between the two is a number on the machine that made it
//! and not something a session has to trip on and tell of.
//!
//! [`Kind`] is the list of those differences, each with what the other
//! session gets, and nothing is counted that isn't on it. Whatever
//! refuses so counts it as it refuses ([`count_in`]): the node at its
//! worker socket and each end of a link, a process of its own where
//! another machine dialled it, all into one file of the machine's, in
//! mycelium's own folder. A refusal is rare beside all a node does, so
//! each is written as it is made, under a lock, and no clock runs for
//! it. The file holds the UTC day's count and the day before's, so a
//! day that ended is still read whole after it ([`read`]), and it
//! outlives a node's restart.
//!
//! Nothing here judges. A kind past [`BAR`] in a day is a strain for
//! whoever senses strain to put as a need; the bar rides with the
//! count so its reader and its writer can't hold two.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};

/// How many refusals of one kind in one UTC day, on one machine, are a
/// strain: he wants the two kinds of machine treated the same, so the
/// aim is none, and three is where one session's slip ends and a
/// difference that keeps being met begins.
pub const BAR: u64 = 3;

/// The file the count is kept in, in mycelium's own folder.
const RECORD: &str = "unlike.json";

/// The file whose lock a process holds while it adds to the count.
const LOCK: &str = "unlike.lock";

/// How many times a process tries the lock before it lets its count
/// go, and how long it waits between two tries: 20 ms in all, since
/// the lock is held for one small file's read and write and a refusal
/// is never to wait on its own counting.
const LOCK_TRIES: u32 = 20;
const LOCK_EVERY: Duration = Duration::from_millis(1);

/// The longest name of a session kept as the last one refused.
const BY_MOST: usize = 64;

/// The longest name a kind is counted by, the most kinds a machine is
/// heard to count in a day, the most words one is about and the
/// longest of those.
const NAME_MOST: usize = 64;
const KINDS_MOST: usize = 64;
const ABOUT_MOST: usize = 8;
const WORD_MOST: usize = 32;

/// The seconds of a day.
const DAY: i64 = 86_400;

/// A thing a session on a worker machine is refused that a session on
/// a machine made for the person is given. Each says what is refused,
/// what the other session gets, and what the refusal is there to
/// guard, so whoever reads this list can say which he keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A message that is a hold or a pivot, or any intent but news, a
    /// question or a finding. A session on a machine made for the
    /// person says any: its hold parks every session it names. It
    /// guards against a session on a shared machine stopping or
    /// turning the work of others.
    SayIntent,
    /// A message that ends a hold. A session on a machine made for the
    /// person ends its own hold, and another's on the person's word.
    /// It guards the same as [`Self::SayIntent`].
    EndHold,
    /// A message to the whole machine's group. A session on a machine
    /// made for the person says there, as before a restart. A worker's
    /// session hears that group and may only answer by address.
    SayToMachine,
    /// A message to a whole kind of group named alone, as every
    /// quest's at once. A session on a machine made for the person
    /// says to it. It guards against one session reaching wider than
    /// its machine.
    SayToKind,
    /// A message to the receptors' network, where what is said is
    /// weighed as a fact sensed outside. A session on a machine made
    /// for the person says there too; only a receptor should.
    SayToReceptors,
    /// A message that answers what the whole machine heard, or is of a
    /// shape this node's build doesn't know, either of which every
    /// session of the machine would hear as steering it. A session on
    /// a machine made for the person answers there.
    Steer,
    /// A start of a session on the machine asked, over a link, that is
    /// no gate, lend or arrival it answers a worker. A machine made
    /// for the person has any machine of its realm start one.
    LinkStart,
    /// A steer of a session on the machine asked: the person's words
    /// carried to it. A machine made for the person steers any session
    /// of its realm.
    LinkSteer,
    /// An update of the machine asked to the build its realm runs. A
    /// machine made for the person asks it of any.
    LinkUpdate,
    /// The mark that stays every start on the machine asked, laid or
    /// lifted. A machine made for the person lays and lifts it on any.
    LinkBrake,
    /// A stop's record kept or dropped on the machine asked. A machine
    /// made for the person keeps one there.
    LinkStop,
    /// The agents' starts of the machine asked stopped, resumed or
    /// listed. A machine made for the person does each of any.
    LinkStartsOf,
    /// The entries of a session on the machine asked: what it said and
    /// did, read from its log. A machine made for the person reads
    /// those of any session of its realm.
    LinkEntries,
    /// A build handed to the machine asked to take and run as its
    /// node. A machine made for the person hands one to any.
    LinkTake,
    /// A carry of a quest and its sessions to or from the machine
    /// asked. A machine made for the person carries any quest it
    /// holds.
    LinkCarry,
    /// The end of a session held on the machine asked. A machine made
    /// for the person ends any session of its realm.
    LinkEnd,
    /// A command run on the machine asked for a session waiting on it.
    /// A machine made for the person runs one on any machine.
    LinkRun,
}

impl Kind {
    /// Every kind, in the order the list above gives them.
    pub const ALL: [Self; 17] = [
        Self::SayIntent,
        Self::EndHold,
        Self::SayToMachine,
        Self::SayToKind,
        Self::SayToReceptors,
        Self::Steer,
        Self::LinkStart,
        Self::LinkSteer,
        Self::LinkUpdate,
        Self::LinkBrake,
        Self::LinkStop,
        Self::LinkStartsOf,
        Self::LinkEntries,
        Self::LinkTake,
        Self::LinkCarry,
        Self::LinkEnd,
        Self::LinkRun,
    ];

    /// The name the kind is counted by: where it is refused, the
    /// worker socket or a link's end, then what, in lower case letters,
    /// digits and `:._-` alone and 64 bytes at the most, since a need
    /// is keyed by it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::SayIntent => "socket:say-intent",
            Self::EndHold => "socket:end-hold",
            Self::SayToMachine => "socket:say-to-machine",
            Self::SayToKind => "socket:say-to-kind",
            Self::SayToReceptors => "socket:say-to-receptors",
            Self::Steer => "socket:steer",
            Self::LinkStart => "link:start",
            Self::LinkSteer => "link:steer",
            Self::LinkUpdate => "link:update",
            Self::LinkBrake => "link:brake",
            Self::LinkStop => "link:stop",
            Self::LinkStartsOf => "link:starts-of",
            Self::LinkEntries => "link:entries",
            Self::LinkTake => "link:take",
            Self::LinkCarry => "link:carry",
            Self::LinkEnd => "link:end",
            Self::LinkRun => "link:run",
        }
    }

    /// What the refused act is of, in eight plain words at the most: a
    /// need is put about these, so a session of that area takes it.
    pub const fn about(self) -> &'static [&'static str] {
        match self {
            Self::SayIntent => &["message", "intent", "hold", "pivot"],
            Self::EndHold => &["message", "hold", "end"],
            Self::SayToMachine => &["message", "machine", "group"],
            Self::SayToKind => &["message", "group", "kind"],
            Self::SayToReceptors => &["message", "receptors", "group"],
            Self::Steer => &["message", "steer", "machine", "answer"],
            Self::LinkStart => &["link", "start", "session", "machine"],
            Self::LinkSteer => &["link", "steer", "session"],
            Self::LinkUpdate => &["link", "update", "machine", "build"],
            Self::LinkBrake => &["link", "brake", "starts", "mark"],
            Self::LinkStop => &["link", "stop", "record"],
            Self::LinkStartsOf => &["link", "starts", "agents", "list"],
            Self::LinkEntries => &["link", "entries", "session", "log"],
            Self::LinkTake => &["link", "take", "build", "node"],
            Self::LinkCarry => &["link", "carry", "quest", "session"],
            Self::LinkEnd => &["link", "end", "session"],
            Self::LinkRun => &["link", "run", "command", "machine"],
        }
    }
}

/// What a machine counted of one kind in one UTC day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    /// How many times it refused so.
    pub count: u64,
    /// When it first did that day, in seconds since the epoch.
    pub first: i64,
    /// When it last did.
    pub last: i64,
    /// What the refused act is of ([`Kind::about`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<String>,
    /// The session last refused so, by the name it asked under, where
    /// the refusal knew one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// What a machine counted on the UTC day before the one it says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Before {
    /// The day, as `2026-12-16`.
    pub day: String,
    /// Each kind refused that day, by its name; left out where none
    /// was.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, Counted>,
}

/// What a machine refused sessions because they run on a worker
/// machine, a UTC day at a time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unlike {
    /// The UTC day the count is of, as `2026-12-16`.
    pub day: String,
    /// Since when the count has been kept without a break, in seconds
    /// since the epoch: the first refusal counted on this machine, or
    /// the day's first second where it was kept the day before too.
    /// Left out where nothing was ever counted here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// How many of one kind in the day are a strain ([`BAR`]).
    pub bar: u64,
    /// Each kind refused that day, by its name ([`Kind::name`]); left
    /// out where none was.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, Counted>,
    /// The day before's count, where this machine counted then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
}

/// The UTC day `at`, in seconds since the epoch, falls in, as
/// `2026-12-16`; nothing for a time no calendar holds.
fn day_of(at: i64) -> Option<String> {
    let stamp = jiff::Timestamp::from_second(at).ok()?.to_string();
    stamp.get(..10).map(str::to_owned)
}

impl Unlike {
    /// A count of `day` in which nothing was refused.
    fn none_on(day: String) -> Self {
        Self {
            day,
            since: None,
            bar: BAR,
            kinds: BTreeMap::new(),
            before: None,
        }
    }

    /// This count as it reads at `now`, in seconds since the epoch:
    /// itself on its own day; and on a later one that day's count,
    /// with nothing refused yet, kept since its first second, and
    /// before it what was counted the day before, which is this count
    /// where it is that day's and nothing where it is older, since a
    /// machine that counts writes only as it refuses.
    fn rolled_to(self, now: i64) -> Self {
        let Some(today) = day_of(now) else {
            return self;
        };
        if self.day.as_str() >= today.as_str() {
            return self;
        }
        let yesterday = day_of(now - DAY).unwrap_or_default();
        let kinds = if self.day == yesterday {
            self.kinds
        } else {
            BTreeMap::new()
        };
        Self {
            day: today,
            since: self.since.map(|_| now - now.rem_euclid(DAY)),
            bar: BAR,
            kinds: BTreeMap::new(),
            before: Some(Before {
                day: yesterday,
                kinds,
            }),
        }
    }
}

/// What the machine whose folder of mycelium's own is `state` counted
/// as of `now`, in seconds since the epoch: the day `now` falls in and
/// the day before ([`Unlike::rolled_to`]). A machine that never refused so
/// says the day with nothing in it, and so does one whose file can't
/// be read or holds another shape, which the next refusal writes over.
#[must_use]
pub fn read(state: &Path, now: i64) -> Unlike {
    let kept = crate::plain_file::read(&state.join(RECORD))
        .ok()
        .and_then(|text| serde_json::from_slice::<Unlike>(&text).ok());
    match kept {
        Some(kept) => kept.rolled_to(now),
        None => Unlike::none_on(day_of(now).unwrap_or_default()),
    }
}

/// What this machine counted as of now ([`read`]), for its record,
/// where `taken`, the file its taken builds are kept in, lies in
/// mycelium's own folder: a machine that counts says so each time it
/// is measured, with nothing in the day where it refused nothing.
/// None where that folder doesn't stand or has no name, as of a
/// machine measured from nowhere, which counts nothing either
/// ([`count_in`]).
#[must_use]
pub fn kept_beside(taken: &Path) -> Option<Box<Unlike>> {
    let state = taken.parent().filter(|state| state.file_name().is_some())?;
    let now = jiff::Timestamp::now().as_second();
    state.is_dir().then(|| Box::new(read(state, now)))
}

/// Whether `name` is a name a kind is counted by ([`Kind::name`]): a
/// need is keyed by it, so one of another shape is no name.
fn names_a_kind(name: &str) -> bool {
    let fits =
        |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b":._-".contains(&byte);
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(fits)
}

/// Whether `kinds`, as another machine said them, are in the shape a
/// machine of this build says: [`KINDS_MOST`] at the most, each under
/// a kind's name, about [`ABOUT_MOST`] plain words at the most, and
/// refused last a session whose name would be kept here.
fn fit(kinds: &BTreeMap<String, Counted>) -> bool {
    let plain = |word: &String| {
        !word.is_empty()
            && word.len() <= WORD_MOST
            && word.bytes().all(|byte| byte.is_ascii_lowercase())
    };
    kinds.len() <= KINDS_MOST
        && kinds.iter().all(|(name, counted)| {
            names_a_kind(name)
                && counted.about.len() <= ABOUT_MOST
                && counted.about.iter().all(plain)
                && counted
                    .by
                    .as_deref()
                    .is_none_or(|by| kept_by(Some(by)).is_some())
        })
}

/// What another node said its machine counted, or none where the word
/// is in no shape known here, a name no kind is counted by or more
/// kinds than any build counts among them: so a newer node's word
/// costs its record only this, never the whole machine, and nothing
/// another machine chose freely is kept as a name. A key this build
/// doesn't know is passed over.
pub(crate) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Unlike>>, D::Error> {
    let said = crate::heard::misread::word("unlike", said)?;
    let heard = crate::heard::misread::mapped::<Box<Unlike>>("unlike", said);
    // A day as a count says one, `2026-12-16`: its shape alone.
    let day = |day: &str| {
        let fits = |(at, byte): (usize, u8)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        };
        day.len() == 10 && day.bytes().enumerate().all(fits)
    };
    let known = |unlike: &Unlike| {
        day(&unlike.day)
            && fit(&unlike.kinds)
            && (unlike.before.as_ref()).is_none_or(|before| day(&before.day) && fit(&before.kinds))
    };
    match heard {
        Some(unlike) if !known(&unlike) => {
            crate::heard::misread::note("unlike");
            Ok(None)
        }
        heard => Ok(heard),
    }
}

/// `by` as it is kept: a name of ASCII letters and digits, [`BY_MOST`]
/// bytes at the most, as an address or a session's id without its
/// dashes is; anything else is a word the refused session chose, and
/// is left out.
fn kept_by(by: Option<&str>) -> Option<String> {
    by.filter(|by| {
        !by.is_empty() && by.len() <= BY_MOST && by.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
    .map(str::to_owned)
}

/// Adds one refusal of `kind`, made at `now` to the session `by`, to
/// the count kept in `state`, under its lock.
fn add(state: &Path, kind: Kind, by: Option<&str>, now: i64) -> io::Result<()> {
    let lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(state.join(LOCK))?;
    locked(&lock)?;
    let mut kept = read(state, now);
    kept.since.get_or_insert(now);
    let counted = kept
        .kinds
        .entry(kind.name().to_owned())
        .or_insert_with(|| Counted {
            count: 0,
            first: now,
            last: now,
            about: Vec::new(),
            by: None,
        });
    counted.count = counted.count.saturating_add(1);
    counted.last = now;
    counted.about = (kind.about().iter())
        .map(|word| (*word).to_owned())
        .collect();
    counted.by = kept_by(by);
    let written = write(state, &kept);
    // Let go through every copy of the open file at once, where
    // closing it would leave the lock held by a process started
    // meanwhile until that one closed its copy.
    let _ = rustix::fs::flock(&lock, FlockOperation::Unlock);
    written
}

/// Takes `lock`'s lock for this process alone, trying [`LOCK_TRIES`]
/// times [`LOCK_EVERY`] apart, and fails where another holds it
/// throughout.
fn locked(lock: &fs::File) -> io::Result<()> {
    for _ in 0..LOCK_TRIES {
        match rustix::fs::flock(lock, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(()),
            Err(rustix::io::Errno::WOULDBLOCK) => std::thread::sleep(LOCK_EVERY),
            Err(error) => return Err(error.into()),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "another process held its lock throughout",
    ))
}

/// Writes `kept` as `state`'s count, whole, by a rename, so a reader
/// never sees half of one.
fn write(state: &Path, kept: &Unlike) -> io::Result<()> {
    let staged = state.join(format!(".{RECORD}.{}", std::process::id()));
    fs::write(&staged, serde_json::to_vec(kept)?)?;
    fs::rename(&staged, state.join(RECORD))
}

/// Whether this process has said that a count couldn't be kept.
static UNKEPT_SAID: AtomicBool = AtomicBool::new(false);

/// Counts one refusal of `kind`, made now to the session `by` where
/// the refusal knows its name, on the machine whose folder of
/// mycelium's own is `state`. A count that can't be kept, as where the
/// lock is held past its bound or the folder can't be written, is let
/// go, and said in the log once a process: the refusal it counts was
/// made either way, and is never held up or changed by its counting.
/// Where no such folder stands nothing is counted, made or said: a
/// node keeps its realm there before it serves anything, so only one
/// started on no machine's folders, as a test's is, has none.
pub fn count_in(state: &Path, kind: Kind, by: Option<&str>) {
    if !state.is_dir() {
        return;
    }
    let now = jiff::Timestamp::now().as_second();
    if let Err(error) = add(state, kind, by, now)
        && !UNKEPT_SAID.swap(true, Ordering::Relaxed)
    {
        said!(
            "a refusal made because its asker is a worker's, {}, wasn't counted in {}, and \
             no other this process fails to count is said: {error}",
            kind.name(),
            state.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 05:01:20 UTC on 16 December 2026.
    const NOW: i64 = 1_797_397_280;

    /// The first second of that day.
    const MIDNIGHT: i64 = 1_797_379_200;

    #[test]
    fn each_kind_has_a_name_a_need_can_be_keyed_by_and_words_it_is_about() {
        let mut names = std::collections::BTreeSet::new();
        for kind in Kind::ALL {
            let name = kind.name();
            assert!(names.insert(name), "{name} names two kinds");
            assert!(
                !name.is_empty() && name.len() <= 64,
                "{name} is no name of 64 bytes at the most"
            );
            assert!(
                name.bytes().all(|byte| byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || b":._-".contains(&byte)),
                "{name} holds more than lower case letters, digits and :._-"
            );
            let (place, what) = name.split_once(':').expect("where, then what");
            assert!(
                ["socket", "link"].contains(&place) && !what.is_empty(),
                "{name} says where it is refused, then what"
            );
            let about = kind.about();
            assert!(
                (1..=8).contains(&about.len()),
                "{name} is about one to eight words, not {about:?}"
            );
            for word in about {
                assert!(
                    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()),
                    "{name} is about {word:?}, which is no plain word"
                );
            }
        }
        assert_eq!(names.len(), Kind::ALL.len(), "every kind is listed once");
    }

    #[test]
    fn a_refusal_is_counted_by_its_kind_with_when_and_whom() {
        let dir = tempfile::tempdir().expect("a folder");
        let state = dir.path();
        add(state, Kind::EndHold, Some("7WRKR1"), NOW).expect("the first is counted");
        add(state, Kind::EndHold, Some("P9R1KI"), NOW + 60).expect("the second is counted");
        add(state, Kind::LinkStart, None, NOW + 90).expect("another kind is counted");
        let kept = read(state, NOW + 120);
        assert_eq!(kept.day, "2026-12-16");
        assert_eq!(
            kept.since,
            Some(NOW),
            "kept since the first refusal counted"
        );
        assert_eq!(kept.bar, BAR, "the bar rides with the count");
        assert_eq!(kept.before, None, "nothing was counted the day before");
        assert_eq!(
            kept.kinds.get("socket:end-hold"),
            Some(&Counted {
                count: 2,
                first: NOW,
                last: NOW + 60,
                about: vec!["message".to_owned(), "hold".to_owned(), "end".to_owned()],
                by: Some("P9R1KI".to_owned()),
            }),
            "both, from the first to the last, and the session last refused"
        );
        let start = kept.kinds.get("link:start").expect("the other kind");
        assert_eq!(
            (start.count, start.first, start.last),
            (1, NOW + 90, NOW + 90)
        );
        assert_eq!(start.by, None, "a refusal that knew no name says none");
        assert_eq!(kept.kinds.len(), 2, "and no kind that wasn't refused");
    }

    #[test]
    fn the_file_is_plain_json_any_program_of_the_account_reads() {
        let dir = tempfile::tempdir().expect("a folder");
        add(dir.path(), Kind::SayToMachine, Some("7WRKR1"), NOW).expect("it is counted");
        let text = fs::read(dir.path().join("unlike.json")).expect("the count's file");
        let said: serde_json::Value = serde_json::from_slice(&text).expect("JSON");
        assert_eq!(
            said,
            serde_json::json!({
                "day": "2026-12-16",
                "since": NOW,
                "bar": 3,
                "kinds": {"socket:say-to-machine": {
                    "count": 1, "first": NOW, "last": NOW,
                    "about": ["message", "machine", "group"], "by": "7WRKR1",
                }},
            }),
            "each key as the machine's record says it, and none that is empty"
        );
        let left: Vec<_> = fs::read_dir(dir.path())
            .expect("the folder")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name != "unlike.json" && name != "unlike.lock")
            .collect();
        assert!(left.is_empty(), "nothing staged is left behind: {left:?}");
    }

    #[test]
    fn a_day_that_ended_is_read_as_the_day_before() {
        let dir = tempfile::tempdir().expect("a folder");
        add(dir.path(), Kind::LinkRun, None, NOW).expect("it is counted");
        let next = read(dir.path(), NOW + DAY);
        assert_eq!(next.day, "2026-12-17");
        assert!(next.kinds.is_empty(), "nothing is refused yet that day");
        assert_eq!(
            next.since,
            Some(MIDNIGHT + DAY),
            "and it is kept whole, from its first second"
        );
        let before = next.before.expect("the day before");
        assert_eq!(before.day, "2026-12-16");
        assert_eq!(before.kinds.get("link:run").map(|run| run.count), Some(1));
        // Two days on, the day between was counted too, with nothing in
        // it: a machine that counts writes only as it refuses.
        let later = read(dir.path(), NOW + 2 * DAY);
        assert_eq!(later.day, "2026-12-18");
        assert_eq!(
            later.before,
            Some(Before {
                day: "2026-12-17".to_owned(),
                kinds: BTreeMap::new(),
            }),
            "the day between reads as counted, with none refused"
        );
        // And the first refusal of a new day is counted in that day,
        // with the old one kept before it.
        add(dir.path(), Kind::LinkRun, None, NOW + DAY + 5).expect("it is counted");
        let rolled = read(dir.path(), NOW + DAY + 6);
        assert_eq!(rolled.day, "2026-12-17");
        assert_eq!(rolled.kinds.get("link:run").map(|run| run.count), Some(1));
        assert_eq!(rolled.since, Some(MIDNIGHT + DAY));
        assert_eq!(
            rolled.before.map(|before| (before.day, before.kinds.len())),
            Some(("2026-12-16".to_owned(), 1))
        );
    }

    #[test]
    fn a_machine_that_never_refused_so_says_its_day_with_nothing_in_it() {
        let dir = tempfile::tempdir().expect("a folder");
        assert_eq!(
            read(dir.path(), NOW),
            Unlike {
                day: "2026-12-16".to_owned(),
                since: None,
                bar: BAR,
                kinds: BTreeMap::new(),
                before: None,
            }
        );
        assert_eq!(
            serde_json::to_value(read(dir.path(), NOW)).expect("JSON"),
            serde_json::json!({"day": "2026-12-16", "bar": 3}),
            "what is empty is left out"
        );
    }

    #[test]
    fn a_refusal_made_now_is_counted_in_the_day_it_is_made() {
        let dir = tempfile::tempdir().expect("a folder");
        let before = jiff::Timestamp::now().as_second();
        count_in(dir.path(), Kind::SayIntent, Some("7WRKR1"));
        let after = jiff::Timestamp::now().as_second();
        let kept = read(dir.path(), after);
        let said = kept.kinds.get("socket:say-intent").expect("it is counted");
        assert_eq!(said.count, 1);
        assert!(
            (before..=after).contains(&said.last),
            "at the node's own clock: {said:?}"
        );
        assert_eq!(said.by.as_deref(), Some("7WRKR1"));
    }

    #[test]
    fn a_machine_with_no_folder_of_its_own_counts_nothing_and_makes_none() {
        let dir = tempfile::tempdir().expect("a folder");
        let absent = dir.path().join("absent");
        count_in(&absent, Kind::SayIntent, None);
        assert!(!absent.exists(), "no folder is made to count in");
        assert!(
            crate::lines::said().is_empty(),
            "and nothing is said of it: {:?}",
            crate::lines::said()
        );
    }

    #[test]
    fn a_file_of_another_shape_reads_as_none_and_is_written_over() {
        let dir = tempfile::tempdir().expect("a folder");
        fs::write(dir.path().join("unlike.json"), b"{\"day\": 7}").expect("a file");
        assert!(read(dir.path(), NOW).kinds.is_empty(), "it says nothing");
        add(dir.path(), Kind::LinkEnd, None, NOW).expect("it is counted all the same");
        let kept = read(dir.path(), NOW);
        assert_eq!(kept.kinds.get("link:end").map(|end| end.count), Some(1));
    }

    #[test]
    fn a_name_the_refused_session_chose_freely_is_left_out() {
        let dir = tempfile::tempdir().expect("a folder");
        let long = "A".repeat(65);
        for (by, kept) in [
            ("7WRKR1", true),
            ("01b2c3d4", true),
            ("", false),
            ("two words", false),
            ("#harness", false),
            (long.as_str(), false),
        ] {
            add(dir.path(), Kind::Steer, Some(by), NOW).expect("it is counted");
            let said = read(dir.path(), NOW).kinds.remove("socket:steer");
            assert_eq!(
                said.and_then(|said| said.by).is_some(),
                kept,
                "{by:?} is kept only where it is letters and digits, 64 at the most"
            );
        }
    }

    #[test]
    fn a_count_whose_lock_another_holds_is_let_go_within_its_bound() {
        let dir = tempfile::tempdir().expect("a folder");
        add(dir.path(), Kind::LinkCarry, None, NOW).expect("it is counted");
        let other = fs::OpenOptions::new()
            .write(true)
            .open(dir.path().join("unlike.lock"))
            .expect("the lock's file");
        rustix::fs::flock(&other, FlockOperation::LockExclusive).expect("another holds it");
        let began = std::time::Instant::now();
        let held = add(dir.path(), Kind::LinkCarry, None, NOW + 1).expect_err("it is held");
        assert_eq!(held.kind(), io::ErrorKind::WouldBlock);
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "the refusal it counts waits no longer than the bound"
        );
        // Said once and never returned: whoever refuses goes on.
        count_in(dir.path(), Kind::LinkCarry, None);
        rustix::fs::flock(&other, FlockOperation::Unlock).expect("it lets go");
        let kept = read(dir.path(), NOW + 2);
        assert_eq!(
            kept.kinds.get("link:carry").map(|carry| carry.count),
            Some(1),
            "neither held count was kept"
        );
        add(dir.path(), Kind::LinkCarry, None, NOW + 3).expect("and the next is counted");
        assert_eq!(read(dir.path(), NOW + 3).kinds["link:carry"].count, 2);
    }
}
