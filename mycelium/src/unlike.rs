//! What this machine refused a session because it runs on a worker
//! machine, that a session on a machine made for the person is given:
//! counted where the refusal is made, by its kind and when, so a
//! difference between the two is a number on the machine that made it
//! and not something a session has to trip on and tell of.
//!
//! [`Kind`] is the list of those differences, each with what the other
//! session gets, and nothing is counted that isn't on it. Whatever
//! refuses so counts it as it refuses ([`count_in`]): the node at its
//! worker socket, where a session's harness says what it refused
//! itself, its lend, each end of a link, a process of its own where
//! another machine dialled it, and the node as its machine's own unit
//! refuses it a take ([`crate::take`]), all into one file of their
//! realm's in mycelium's own folder ([`kept_in`]), which the nodes of
//! a machine's realms share. A refusal is rare beside all a node
//! does, so each is written as it is made, under a lock, and no clock
//! runs for it. The file holds the UTC day's count and the day before's, so a
//! day that ended is still read whole after it ([`read`]), and it
//! outlives a node's restart.
//!
//! Nothing here judges. A kind that reaches [`BAR`] in a day is said
//! in the log, once that day and in fixed words ([`AT_ITS_BAR`]), for
//! whatever follows the log to put as a need; the bar rides with the
//! count so its reader and its writer can't hold two.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};

mod kinds;
mod left;

pub use kinds::Kind;
pub use left::{LEFT_MOST, Left};

/// How many refusals of one kind in one UTC day, on one machine, are a
/// strain: he wants the two kinds of machine treated the same, so the
/// aim is none, and three is where one session's slip ends and a
/// difference that keeps being met begins.
pub const BAR: u64 = 3;

/// What the log says of a kind as it reaches [`BAR`] in a day, after
/// the kind's name. The words are fixed and say the bar as the figure
/// it is, since what follows a node's log knows a line by its words.
/// It says what was counted and promises nothing of who acts on it.
const AT_ITS_BAR: &str = "was refused 3 times this UTC day on this machine, the bar at which a \
                          refusal counts as a pain of the machine";
const _: () = assert!(BAR == 3, "the words of a kind at its bar say the bar");

/// How the file a realm's node keeps its count in ends, after the
/// realm's name: every realm's node on a machine shares mycelium's
/// own folder, and each says its own count with its machine's record.
const RECORD: &str = "unlike.json";

/// How the file whose lock a process holds while it adds to a count
/// ends, where the count's file ends `json`.
const LOCK: &str = "lock";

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
    /// What each machine that has left counted, by its name, where
    /// the node that leaves it out of an answer says it there
    /// ([`Unlike::says_left`]): read as it answers and never kept.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub left: BTreeMap<String, Left>,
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
            left: BTreeMap::new(),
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
            left: BTreeMap::new(),
        }
    }
}

/// Where the node of `realm` keeps its count in `state`, mycelium's
/// own folder.
#[must_use]
pub fn kept_in(state: &Path, realm: &str) -> PathBuf {
    state.join(format!("{realm}.{RECORD}"))
}

/// What the node whose count is kept in the file `kept` ([`kept_in`])
/// counted as of `now`, in seconds since the epoch: the day `now`
/// falls in and the day before ([`Unlike::rolled_to`]). A node that
/// never refused so says the day with nothing in it, and so does one
/// whose file can't be read or holds another shape, which the next
/// refusal writes over.
#[must_use]
pub fn read(kept: &Path, now: i64) -> Unlike {
    let kept = crate::plain_file::read(kept)
        .ok()
        .and_then(|text| serde_json::from_slice::<Unlike>(&text).ok());
    match kept {
        Some(kept) => kept.rolled_to(now),
        None => Unlike::none_on(day_of(now).unwrap_or_default()),
    }
}

/// What this machine's node of `realm` counted as of now ([`read`]),
/// for its record, where `taken`, the file its taken builds are kept
/// in, lies in mycelium's own folder: a machine that counts says so
/// each time it is measured, with nothing in the day where it refused
/// nothing. None where that folder doesn't stand or has no name, as
/// of a machine measured from nowhere, which counts nothing either
/// ([`count_in`]), and where the measure isn't the machine's `own`
/// but stands in for another's, as with how busy it is.
#[must_use]
pub fn kept_beside(taken: &Path, realm: &str, own: bool) -> Option<Box<Unlike>> {
    let state = taken.parent().filter(|state| state.file_name().is_some())?;
    let now = jiff::Timestamp::now().as_second();
    (own && state.is_dir()).then(|| Box::new(read(&kept_in(state, realm), now)))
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
            && left::known(&unlike.left, day)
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
/// the count kept in the file `kept`, under the lock of the file
/// beside it. The one that makes the kind's count of the day [`BAR`]
/// is said in the log ([`AT_ITS_BAR`]) before the lock is let go, so
/// the processes that count into one file say it between them once,
/// and no refusal past it is said that day.
fn add(kept: &Path, kind: Kind, by: Option<&str>, now: i64) -> io::Result<()> {
    let lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(kept.with_extension(LOCK))?;
    locked(&lock)?;
    let file = kept;
    let mut kept = read(file, now);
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
    let reached = counted.count == BAR;
    counted.last = now;
    counted.about = (kind.about().iter())
        .map(|word| (*word).to_owned())
        .collect();
    counted.by = kept_by(by);
    let written = write(file, &kept);
    if reached && written.is_ok() {
        said!("mycelium: {} {AT_ITS_BAR}", kind.name());
    }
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
    tried(lock, std::thread::sleep)
}

/// [`locked`], pausing between two tries as `pause` does: the bound
/// is the tries, so a case counts them and reads no clock.
fn tried(lock: &fs::File, mut pause: impl FnMut(Duration)) -> io::Result<()> {
    for _ in 0..LOCK_TRIES {
        match rustix::fs::flock(lock, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(()),
            Err(rustix::io::Errno::WOULDBLOCK) => pause(LOCK_EVERY),
            Err(error) => return Err(error.into()),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "another process held its lock throughout",
    ))
}

/// Writes `kept` as the count in `file`, whole, by a rename from a
/// file beside it, so a reader never sees half of one.
fn write(file: &Path, kept: &Unlike) -> io::Result<()> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let staged = file.with_file_name(format!(".{name}.{}", std::process::id()));
    fs::write(&staged, serde_json::to_vec(kept)?)?;
    fs::rename(&staged, file)
}

/// Whether this process has said that a count couldn't be kept.
static UNKEPT_SAID: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
thread_local! {
    /// The name of each kind counted on this thread, in order. A test
    /// runs on a thread of its own, as does each task its runtime
    /// spawns on the current thread, so no test reads another's.
    static COUNTED: std::cell::RefCell<Vec<&'static str>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The name of each kind counted on this thread so far, in order,
/// for a case whose end keeps its count in a folder the case never
/// holds.
#[cfg(test)]
pub fn counted_here() -> Vec<&'static str> {
    COUNTED.with_borrow(Clone::clone)
}

/// Counts one refusal of `kind`, made now to the session `by` where
/// the refusal knows its name, in the file `kept`, a realm's own in
/// mycelium's folder ([`kept_in`]). `by` is a session's name alone,
/// never a word of what it said. A count that can't be kept, as where the
/// lock is held past its bound or the folder can't be written, is let
/// go, and said in the log once a process: the refusal it counts was
/// made either way, and is never held up or changed by its counting.
/// Where no such folder stands nothing is counted, made or said: a
/// node keeps its realm there before it serves anything, so only one
/// started on no machine's folders, as a test's is, has none.
pub fn count_in(kept: &Path, kind: Kind, by: Option<&str>) {
    if !kept.parent().is_some_and(Path::is_dir) {
        return;
    }
    let now = jiff::Timestamp::now().as_second();
    let added = add(kept, kind, by, now);
    #[cfg(test)]
    if added.is_ok() {
        COUNTED.with_borrow_mut(|counted| counted.push(kind.name()));
    }
    if let Err(error) = added
        && !UNKEPT_SAID.swap(true, Ordering::Relaxed)
    {
        said!(
            "a refusal made because its asker is a worker's, {}, wasn't counted in {}, and \
             no other this process fails to count is said: {error}",
            kind.name(),
            kept.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`super::add`] to the count the node of `work` keeps in `state`,
    /// as each case below that names a folder means.
    fn add(state: &Path, kind: Kind, by: Option<&str>, now: i64) -> io::Result<()> {
        super::add(&kept_in(state, "work"), kind, by, now)
    }

    /// [`super::read`] of the count the node of `work` keeps in `state`.
    fn read(state: &Path, now: i64) -> Unlike {
        super::read(&kept_in(state, "work"), now)
    }

    /// [`super::count_in`] the count the node of `work` keeps in `state`.
    fn count_in(state: &Path, kind: Kind, by: Option<&str>) {
        super::count_in(&kept_in(state, "work"), kind, by);
    }

    /// 05:01:20 UTC on 16 December 2026.
    const NOW: i64 = 1_797_397_280;

    /// The first second of that day.
    const MIDNIGHT: i64 = 1_797_379_200;

    #[test]
    fn each_kind_has_a_name_a_need_can_be_keyed_by_and_words_it_is_about() {
        let mut names = std::collections::BTreeSet::new();
        let places = ["socket", "link", "lend", "take", "harness"];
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
                places.contains(&place) && !what.is_empty(),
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
        for place in places {
            let at = |name: &&str| name.split_once(':').is_some_and(|(at, _)| at == place);
            assert!(names.iter().any(at), "{place} refuses something counted");
        }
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

    // A count nobody reads moves nobody: on the first day machines
    // counted, two stood at their bar and past it and nothing came of
    // either. Whatever follows the log reads fixed words, so the count
    // says one line as a kind reaches its bar, and none before it or
    // past it that day, however often a session is refused.
    #[test]
    fn a_kind_that_reaches_its_bar_is_said_in_the_log_once_that_day() {
        let dir = tempfile::tempdir().expect("a folder");
        let state = dir.path();
        let said = || crate::lines::said_holding(" was refused ");
        add(state, Kind::SproutThere, None, NOW).expect("the first");
        add(state, Kind::SproutThere, None, NOW + 1).expect("the second");
        add(state, Kind::RunThere, None, NOW + 2).expect("one of another kind");
        assert!(
            said().is_empty(),
            "nothing is said under the bar: {:?}",
            said()
        );
        add(state, Kind::SproutThere, None, NOW + 3).expect("the third");
        add(state, Kind::SproutThere, None, NOW + 4).expect("the fourth");
        let line = "mycelium: socket:sprout-there was refused 3 times this UTC day on this \
                    machine, the bar at which a refusal counts as a pain of the machine";
        assert_eq!(
            said(),
            [line],
            "once as it reaches the bar, and not past it"
        );
        for later in 0..4 {
            let at = MIDNIGHT + 86_400 + later;
            add(state, Kind::SproutThere, None, at).expect("the day after");
        }
        assert_eq!(said(), [line, line], "and once the day after, counted anew");
    }

    #[test]
    fn the_file_is_plain_json_any_program_of_the_account_reads() {
        let dir = tempfile::tempdir().expect("a folder");
        add(dir.path(), Kind::SayToMachine, Some("7WRKR1"), NOW).expect("it is counted");
        let text = fs::read(dir.path().join("work.unlike.json")).expect("the count's file");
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
            .filter(|name| name != "work.unlike.json" && name != "work.unlike.lock")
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
                left: BTreeMap::new(),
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
        fs::write(dir.path().join("work.unlike.json"), b"{\"day\": 7}").expect("a file");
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
            .open(dir.path().join("work.unlike.lock"))
            .expect("the lock's file");
        rustix::fs::flock(&other, FlockOperation::LockExclusive).expect("another holds it");
        let held = add(dir.path(), Kind::LinkCarry, None, NOW + 1).expect_err("it is held");
        assert_eq!(held.kind(), io::ErrorKind::WouldBlock);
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
        let kept = read(dir.path(), NOW + 3);
        assert_eq!(
            kept.kinds.get("link:carry").map(|carry| carry.count),
            Some(2)
        );
    }

    // A person's machine runs a node for each of its realms, and they
    // share mycelium's folder: with one file between them a realm's
    // record would say what the other's node refused. Each node keeps
    // a count under its realm's name.
    #[test]
    fn the_nodes_of_two_realms_on_one_machine_each_keep_a_count_of_their_own() {
        let dir = tempfile::tempdir().expect("a folder");
        let (work, home) = (kept_in(dir.path(), "work"), kept_in(dir.path(), "home"));
        assert_eq!(work, dir.path().join("work.unlike.json"));
        super::add(&work, Kind::LinkStart, None, NOW).expect("it is counted");
        super::add(&work, Kind::LinkStart, None, NOW + 1).expect("it is counted");
        super::add(&home, Kind::LinkRun, None, NOW).expect("it is counted");
        let counted = |kept: &Path| -> Vec<(String, u64)> {
            let kinds = super::read(kept, NOW + 2).kinds.into_iter();
            kinds.map(|(name, kind)| (name, kind.count)).collect()
        };
        assert_eq!(counted(&work), [("link:start".to_owned(), 2)]);
        assert_eq!(counted(&home), [("link:run".to_owned(), 1)]);
    }

    // The bound of the lock's wait is its tries, so the case counts
    // them and reads no clock: a lock another holds throughout is tried
    // twenty times, a pause after each, and then let go, and one that
    // is free is taken with no pause at all.
    #[test]
    fn a_lock_another_holds_is_tried_twenty_times_and_then_let_go() {
        let dir = tempfile::tempdir().expect("a folder");
        let open = || {
            let mut lock = fs::OpenOptions::new();
            let lock = lock.write(true).create(true).truncate(false);
            lock.open(dir.path().join("a.lock")).expect("a lock's file")
        };
        let (other, lock) = (open(), open());
        rustix::fs::flock(&other, FlockOperation::LockExclusive).expect("another holds it");
        let mut pauses = Vec::new();
        let held = tried(&lock, |pause| pauses.push(pause)).expect_err("it is held");
        assert_eq!(held.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(pauses, vec![LOCK_EVERY; 20], "a pause after each try");
        rustix::fs::flock(&other, FlockOperation::Unlock).expect("it lets go");
        tried(&lock, |pause| pauses.push(pause)).expect("a free lock is taken");
        assert_eq!(pauses.len(), 20, "and with no pause");
    }
}
