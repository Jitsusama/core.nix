//! How the take of the build a node runs went, as the node itself
//! kept it, for whoever asks the machine.
//!
//! The `taken` fact holds one ending, of either kind of build, and
//! the next take writes over it. It says a build took; it doesn't
//! say whether the machine has run it since without starting again,
//! whether the sessions it held came through, or which build the
//! machine went back from. Whoever judges that a main is good for
//! every machine would else read those from a log on the one machine
//! that made them. So every machine answers for itself ([`answer`]),
//! to its own socket and to any machine a link proved, and that
//! judging runs on any of them.
//!
//! What it answers of the take is read from one file beside the
//! node's link, [`KEPT`], which the node alone writes:
//!
//! - as a take points the link ([`pointed`]), the build, the commit
//!   the build says it is of, the second, whether a machine beside
//!   it passed it on, and the ids of the sessions held then;
//! - at each start of the node on that build ([`started`]), one more
//!   start;
//! - as its health passes ([`proved`]), the second, and whether
//!   every session held as the link was pointed is held still;
//! - as its link is pointed back ([`went_back`]), the second and
//!   why.
//!
//! The next take writes over it, and a link let go for the unit's
//! own build takes it away ([`forgotten`]). A record that can't be
//! written is said in the node's log and fails no take: the machine
//! then vouches for less. Nothing the file holds is believed of any
//! build but the one it names, so one left by another build, or by
//! a hand, says nothing of the build the node runs. And none of it
//! is believed unless all of it is shaped as the node writes it
//! ([`Record::whole`]), since what it holds leaves the machine: a
//! health check's own words are in why a link was pointed back, so
//! those are cut and cleaned as they are kept ([`bounded`]).
//!
//! The ids of the sessions stay in the file. An answer says how
//! many there were and whether all are held still, to whoever asks.

use std::collections::BTreeSet;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use rustix::fs::{Mode, OFlags};
use serde::{Deserialize, Serialize};

use super::{Given, Passed, Take, build_of, revision_of};
use crate::declared::escaped;

/// The name beside the node's link of the file that says how the
/// take of the build it names went.
pub const KEPT: &str = "mycelium.stood";

/// The sibling [`KEPT`] is written as before it is moved into place.
const NEXT: &str = ".mycelium.stood.new";

/// The most bytes read of [`KEPT`]: a file past it is no node's
/// record, and is read as none.
const MOST: u64 = 1 << 20;

/// The most characters kept, and so said, of why a link was pointed
/// back: the node's own sentences are a few hundred with a store
/// path in them, and a health check's words past that are cut.
const WHY_MOST: usize = 600;

/// The most bytes of a build's path a record is believed with.
const PATH_MOST: usize = 4096;

/// How many bytes the name of a machine's lender is at most, as the
/// node that asked another machine believes one.
const NAME_MOST: usize = 255;

/// The shape of each time kept, as [`now`] writes it: a digit where
/// this holds a nought, and its own byte elsewhere.
const TIME: &[u8] = b"0000-00-00T00:00:00Z";

/// The file a build says the commit it is named at in, as
/// `nix/outputs.nix` writes it where the tree it was named from had
/// one.
const COMMIT: &str = "share/mycelium/commit";

/// When this process began, as near as its first look here tells: a
/// node looks as it starts ([`began`]).
static BEGAN: LazyLock<String> = LazyLock::new(now);

/// What a node keeps of the take of one build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    /// The build the take pointed the link at.
    path: PathBuf,
    /// The commit that build says it is of, read as the link was
    /// pointed, while the build was surely there.
    commit: Option<String>,
    /// When the link was pointed; none where the node that pointed
    /// it kept no record, and this one was made as it went back.
    took: Option<String>,
    /// Whether a machine beside this one may have passed the take
    /// on: one held as such a machine said its node proved the build,
    /// or the end that handed the take couldn't tell. A take by
    /// name alone is kept as none, held though it is: a node from
    /// before `vouched` answers this word as it stands, and kept
    /// a take by name as one passed on, which none was.
    passed_on: bool,
    /// Whether a machine beside this one vouched for the build, saying
    /// its node proved it: none where the end that handed the take
    /// couldn't tell, and in a record from before the word.
    #[serde(default)]
    vouched: Option<bool>,
    /// The ids of the sessions held as the link was pointed; none
    /// where the node wasn't told where its sessions are held.
    before: Option<BTreeSet<String>>,
    /// How many times the node started on the build since.
    starts: u32,
    /// When its health passed.
    proved: Option<String>,
    /// Whether every session in `before` was held as it did.
    kept: Option<bool>,
    /// When its link was pointed back from it, and why.
    back: Option<Back>,
}

impl Record {
    /// Whether a machine beside this one passed the take on, where
    /// the record says: no, where the take was kept as none passed
    /// on, whatever else it holds; else as its `vouched` says,
    /// which is nothing where the end couldn't tell and in a record
    /// from before the word, since a node from before it kept a
    /// take by name as passed on too.
    fn passed_on_by_a_worker_machine(&self) -> Option<bool> {
        self.vouched
            .filter(|_| self.passed_on)
            .or_else(|| (!self.passed_on).then_some(false))
    }

    /// Whether every word of it that an answer says is shaped as
    /// the node writes it: a path as [`placed`] has one, a commit
    /// named in full, each time as [`now`] writes one, and a why
    /// that [`bounded`] would leave as it is.
    fn whole(&self) -> bool {
        let commit = self.commit.as_deref().is_none_or(named);
        let times = [self.took.as_deref(), self.proved.as_deref()];
        let back = (self.back.as_ref())
            .is_none_or(|back| timed(&back.at) && bounded(&back.why) == back.why);
        placed(&self.path) && commit && times.into_iter().flatten().all(timed) && back
    }
}

/// Whether `path` is one an answer says: text of no more than
/// [`PATH_MOST`] bytes, with no character in it that a log line
/// would escape ([`escaped`]).
fn placed(path: &Path) -> bool {
    (path.to_str()).is_some_and(|path| path.len() <= PATH_MOST && !path.contains(escaped))
}

/// Whether `said` names a commit in full: forty hex digits, lower.
fn named(said: &str) -> bool {
    said.len() == 40
        && said
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `said` is a time shaped as [`TIME`].
fn timed(said: &str) -> bool {
    said.len() == TIME.len()
        && (said.bytes().zip(TIME)).all(|(byte, shape)| match shape {
            b'0' => byte.is_ascii_digit(),
            other => byte == *other,
        })
}

/// `why` as it is kept and said: its first [`WHY_MOST`] characters,
/// a space for each among them that a log line would escape
/// ([`escaped`]: a control character, a line or paragraph separator,
/// a format character), so no more of what a health check printed
/// leaves the machine than that, and none of it moves a reader's
/// terminal, ends its line or turns the way the line reads.
fn bounded(why: &str) -> String {
    let clean = |one: char| if escaped(one) { ' ' } else { one };
    why.chars().take(WHY_MOST).map(clean).collect()
}

/// A link pointed back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Back {
    /// When.
    at: String,
    /// Why, as the `taken` fact says it.
    why: String,
}

/// How the take of the build a machine runs went, as the machine
/// answers it ([`crate::wire::Response::Stood`]). Every field it can't
/// vouch for is null: none is left out, and none says nought for
/// what isn't known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stood {
    /// The machine.
    pub machine: String,
    /// The machine's clock as it answered, to the second.
    pub at: String,
    /// The build its node runs, where that is a build of its store.
    #[serde(default)]
    pub path: Option<PathBuf>,
    /// The commit that build says it is of: forty hex digits. Null
    /// from a build made before a build said one, and from one built
    /// of a tree with changes no commit holds.
    #[serde(default)]
    pub commit: Option<String>,
    /// The revision that build says: its commit's time, in seconds.
    #[serde(default)]
    pub revision: Option<u64>,
    /// When this node began.
    pub since: String,
    /// When the take that brought the build pointed the node's link
    /// at it. Null where no take this node kept a record of brought
    /// it: the unit's own build, or one a node from before the
    /// record took.
    #[serde(default)]
    pub took: Option<String>,
    /// Whether a machine beside this one passed that take on, saying
    /// its node proved the build. Null too where the machine can't
    /// say: the end of the link that handed it the take couldn't
    /// tell, or a node from before that end said kept the take.
    #[serde(default)]
    pub passed_on: Option<bool>,
    /// When the build's health passed. Null while it is on trial,
    /// and for good where it stands unproved.
    #[serde(default)]
    pub proved: Option<String>,
    /// How many times the node started on the build after the first
    /// since its take: a crash and a stop both show here.
    #[serde(default)]
    pub restarts: Option<u32>,
    /// The build this machine last took and went back from, where it
    /// runs another now. Then nothing is said of a take of the
    /// build it runs.
    #[serde(default)]
    pub went_back: Option<WentBack>,
    /// How many sessions the machine held as the take pointed its link.
    #[serde(default)]
    pub before: Option<u32>,
    /// How many it holds as it answers.
    #[serde(default)]
    pub now: Option<u32>,
    /// The machine this one borrows model calls from, as its node was
    /// told as it started; null where it was told of none.
    #[serde(default)]
    pub lender: Option<String>,
    /// Whether every session held as the link was pointed was held
    /// as the build's health passed: what the take lost, judged
    /// once. A session that ends after says nothing here.
    #[serde(default)]
    pub kept: Option<bool>,
}

impl Stood {
    /// Whether every word of it is shaped as a machine's node says it
    /// ([`answer`]): each path as [`placed`] has one, each commit
    /// named in full, each time as [`now`] writes one, a lender's
    /// name of no more than [`NAME_MOST`] bytes with no character a
    /// log line would escape, and a why within its bound. A machine
    /// bounds what it keeps, and so what its own node says; this is
    /// for the node that asked another, which reads words that
    /// machine's end chose and vouches for them to whoever asked it.
    #[must_use]
    pub fn whole(&self) -> bool {
        let times = [Some(&self.at), Some(&self.since)];
        let times = times
            .into_iter()
            .chain([self.took.as_ref(), self.proved.as_ref()]);
        let back = self.went_back.as_ref().is_none_or(|back| {
            placed(&back.from)
                && back.commit.as_deref().is_none_or(named)
                && timed(&back.at)
                && bounded(&back.why) == back.why
        });
        let lender = (self.lender.as_deref())
            .is_none_or(|lender| lender.len() <= NAME_MOST && !lender.contains(escaped));
        self.path.as_deref().is_none_or(placed)
            && self.commit.as_deref().is_none_or(named)
            && times.flatten().all(|time| timed(time))
            && lender
            && back
    }
}

/// A build a machine went back from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WentBack {
    /// The build.
    pub from: PathBuf,
    /// The commit it said it was of, where it said one.
    #[serde(default)]
    pub commit: Option<String>,
    /// When its link was pointed back.
    pub at: String,
    /// Why.
    pub why: String,
}

/// This machine's clock, to the second, as every time a machine says.
fn now() -> String {
    let now = jiff::Timestamp::now();
    jiff::Timestamp::from_second(now.as_second())
        .unwrap_or(now)
        .to_string()
}

/// Marks when this process began, where nothing has yet.
pub fn began() {
    LazyLock::force(&BEGAN);
}

/// The commit the build at `path` says it is of, if it says one as a
/// commit is named in full.
fn commit_of(path: &Path) -> Option<String> {
    let mut said = String::new();
    let file = std::fs::File::open(path.join(COMMIT)).ok()?;
    file.take(64).read_to_string(&mut said).ok()?;
    let said = said.trim_end();
    named(said).then(|| said.to_owned())
}

/// The ids of the sessions held in `given`'s folder of them now, or
/// none where it was told of none.
fn held(given: &Given) -> Option<BTreeSet<String>> {
    let sessions = given.sessions.as_deref()?;
    Some(
        crate::hold::held(sessions)
            .into_iter()
            .map(|one| one.id)
            .collect(),
    )
}

/// What the file in `links` holds, if it is a plain file of no more
/// than [`MOST`] bytes that reads as a record whole
/// ([`Record::whole`]): never through a link, and never waiting on
/// what is no file.
fn read(links: &Path) -> Option<Record> {
    let file = links.join(KEPT);
    let plain = |found: &std::fs::Metadata| found.is_file() && found.len() <= MOST;
    if !plain(&std::fs::symlink_metadata(&file).ok()?) {
        return None;
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let opened = std::fs::File::from(rustix::fs::open(&file, flags, Mode::empty()).ok()?);
    if !plain(&opened.metadata().ok()?) {
        return None;
    }
    let mut said = Vec::new();
    opened.take(MOST + 1).read_to_end(&mut said).ok()?;
    if u64::try_from(said.len()).is_ok_and(|read| read > MOST) {
        return None;
    }
    (serde_json::from_slice(&said).ok()).filter(Record::whole)
}

/// Writes `record` as the file in `links`, whole: a sibling made new,
/// through no link and for the node's own account alone, since it
/// holds the ids of sessions, then moved into its place.
fn write(links: &Path, record: &Record) -> io::Result<()> {
    let next = links.join(NEXT);
    match std::fs::remove_file(&next) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&next)?;
    file.write_all(&serde_json::to_vec(record)?)?;
    file.sync_all()?;
    std::fs::rename(&next, links.join(KEPT))
}

/// Keeps `record` in `given`'s links, saying in the node's log where
/// it can't be: the machine then says less of the take of `record`'s
/// build when asked, and the take is as it was.
fn keep(given: &Given, record: &Record) {
    if let Err(error) = write(&given.links, record) {
        said!(
            "mycelium: how the take of {} goes isn't kept in {}, so this node says less of it \
             when asked: {error}",
            record.path.display(),
            given.links.join(KEPT).display()
        );
    }
}

/// Keeps that `take`, of a build of mycelium, pointed the link of a
/// node given `given` now, held as one passed on as `by` says or
/// taken as no such one, with the sessions held as it did. It writes
/// over what was kept of the take before.
pub(super) fn pointed(given: &Given, take: &Take, by: Option<Passed>) {
    let record = Record {
        path: take.path.clone(),
        commit: commit_of(&take.path),
        took: Some(now()),
        passed_on: matches!(by, Some(Passed::Vouched | Passed::Unknown)),
        vouched: by.map_or(Some(false), Passed::vouched),
        before: held(given),
        starts: 0,
        proved: None,
        kept: None,
        back: None,
    };
    keep(given, &record);
}

/// Counts a start of a node given `given`, where it starts as the
/// build its record names and that build wasn't gone back from.
pub(super) fn started(given: &Given) {
    began();
    let Some(mut record) = read(&given.links) else {
        return;
    };
    if record.back.is_some() || !super::started::is_build(&given.runs, &record.path) {
        return;
    }
    record.starts = record.starts.saturating_add(1);
    keep(given, &record);
}

/// Keeps that the health of the build at `path` passed now, where
/// the record of a node given `given` names it, and whether every
/// session held as its link was pointed is held now: judged this
/// once, so a session that ends after takes nothing from the take.
pub(super) fn proved(given: &Given, path: &Path) {
    let Some(mut record) = read(&given.links).filter(|record| record.path == path) else {
        return;
    };
    let held = held(given);
    record.kept = (record.before.as_ref())
        .zip(held.as_ref())
        .map(|(before, held)| before.is_subset(held));
    record.proved = Some(now());
    keep(given, &record);
}

/// Keeps that the link of a node given `given` was pointed back from
/// the build at `from` now, for `why`. Where the record names
/// another build, or there is none, as after a take by a node from
/// before the record, one is made of `from` that says only this.
pub(super) fn went_back(given: &Given, from: &Path, why: &str) {
    let back = Some(Back {
        at: now(),
        why: bounded(why),
    });
    let record = match read(&given.links).filter(|record| record.path == from) {
        Some(record) => Record { back, ..record },
        None => Record {
            path: from.to_owned(),
            commit: commit_of(from),
            took: None,
            passed_on: false,
            vouched: None,
            before: None,
            starts: 0,
            proved: None,
            kept: None,
            back,
        },
    };
    keep(given, &record);
}

/// Takes away what `links` keeps of a take, as the link is let go
/// for the unit's own build, which no take brought.
pub(super) fn forgotten(links: &Path) {
    let file = links.join(KEPT);
    match std::fs::remove_file(&file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => said!(
            "mycelium: {} isn't taken away with the link let go; it names a build this node \
             no longer runs, so nothing in it is said: {error}",
            file.display()
        ),
        _ => {}
    }
}

/// How the take of the build the node given `given` runs went, said
/// as `machine`'s: what the build says of itself, and of its take
/// only what the record names that very build for. Where the record
/// names a build the node went back from and runs no more, that is
/// said and nothing of a take. Its lender is the node's to say.
#[must_use]
pub fn answer(given: &Given, machine: &str) -> Stood {
    let path = build_of(&given.store, &given.runs);
    let record = read(&given.links);
    let runs = |record: &Record| path.as_deref() == Some(record.path.as_path());
    let mine = record.as_ref().filter(|record| runs(record));
    let went_back = (record.as_ref())
        .filter(|record| path.is_some() && !runs(record))
        .and_then(|record| {
            let back = record.back.as_ref()?;
            Some(WentBack {
                from: record.path.clone(),
                commit: record.commit.clone(),
                at: back.at.clone(),
                why: back.why.clone(),
            })
        });
    let count = |held: &BTreeSet<String>| u32::try_from(held.len()).unwrap_or(u32::MAX);
    Stood {
        machine: machine.to_owned(),
        at: now(),
        commit: path.as_deref().and_then(commit_of),
        revision: path.as_deref().and_then(revision_of),
        path,
        since: BEGAN.clone(),
        took: mine.and_then(|record| record.took.clone()),
        passed_on: mine
            .filter(|record| record.took.is_some())
            .and_then(Record::passed_on_by_a_worker_machine),
        proved: mine.and_then(|record| record.proved.clone()),
        restarts: mine.and_then(|record| record.starts.checked_sub(1)),
        went_back,
        before: mine.and_then(|record| record.before.as_ref().map(count)),
        now: held(given).as_ref().map(count),
        lender: None,
        kept: mine.and_then(|record| record.kept),
    }
}
