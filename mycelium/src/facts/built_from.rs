//! The commit a machine's system was built from, and since when it
//! runs it, as the system's own two files say them. They are read
//! each time the machine is measured: a node outlives the switch
//! that brings a new system, and holds what the system it started
//! under declared. The same is said of the harness its sessions
//! start under, from the build one link names: the link its node
//! was told of, or its harness's profile where it was told none.
//! That link and its build are read on a thread of their own and
//! waited for a second, so a place that doesn't answer holds a
//! measure that long and no longer.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;

use super::work_disk::in_time::Reads;

mod at_start;

/// The readings of a harness's link that are out
/// ([`Reads::within`]).
static OUT: Reads<Option<Looked>> = Reads::none();

/// What the log knows the link a measure reads as.
const LINK: &str = "the link of this machine's sessions' harness";

/// The commit of core a machine's system was built from, or the
/// harness its sessions start under. Neither is its node's: a
/// machine's `revision` is the build of mycelium its node runs, which
/// may be of another commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltFrom {
    /// The commit, its forty letters whole.
    pub commit: String,
    /// The second the system began to run that commit, as the switch
    /// that brought it wrote, or the second the harness's profile was
    /// pointed at its build, in whole seconds since 1970 began. None
    /// where nothing says the moment of this commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
}

/// Where a machine's system says what it was built from, and where
/// the profile of the harness its sessions start under stands.
#[derive(Debug, Clone)]
pub struct SystemFiles {
    /// The file that names the commit: one JSON object whose `commit`
    /// is its forty letters. A system built from a tree with changes
    /// no commit holds lays none.
    pub commit: PathBuf,
    /// The file that says since when: one line, the commit and the
    /// second the switch that first brought it ran, a space between.
    pub since: PathBuf,
    /// The link that names the harness its sessions start under: the
    /// profile a take of the harness moves, or the link its node was
    /// told of ([`super::Sources::taking`]).
    pub harness: PathBuf,
}

impl SystemFiles {
    /// Where a system lays them, on any machine: one that lays none
    /// has neither.
    #[must_use]
    pub fn here() -> Self {
        Self {
            commit: "/etc/mycelium/system.json".into(),
            since: "/var/lib/mycelium-system/since".into(),
            harness: (crate::take::harness::Places::here().profiles)
                .join(crate::take::harness::NAME),
        }
    }

    /// Files that stand nowhere, so a machine measured from them
    /// says nothing of what it was built from.
    #[cfg(test)]
    pub(crate) fn nowhere() -> Self {
        Self {
            commit: "/nowhere/system.json".into(),
            since: "/nowhere/since".into(),
            harness: "/nowhere/node-harness".into(),
        }
    }
}

/// The most bytes a file read here may hold: each says one commit,
/// in far fewer. No more of one is taken than tells it holds more.
const MOST: u64 = 4096;

/// How many lines an hour tell the log of a system's file here that
/// is not read: more than the ways one file can be so at once, and few
/// enough that a file rewritten wrong each minute fills no log.
const FAULTS_SAID: usize = 8;

/// How many lines an hour tell the log of a harness's file that is
/// not read, on a list of that file's own ([`says_harness_fault`]):
/// as many as a system's files have. Its kinds of fault end in the
/// system's own words of an error, so they have no count to size a
/// list by, and a kind past the eighth waits for the hour to turn.
const HARNESS_FAULTS_SAID: usize = 8;

impl BuiltFrom {
    /// The line the node of `machine` says as it starts of `link`,
    /// the link it was told its sessions' harness stands at by a
    /// flag or by `variable` in its unit: how the link stood at one
    /// look ([`at_start::Stood`]). The look is held to a second
    /// ([`at_start::WITHIN`]), so a place that never answers holds
    /// the node's start that long for its look and as long again
    /// for its first measure ([`Self::starts_under`]), and no more,
    /// and the line says that no answer came.
    #[must_use]
    pub fn told_link(machine: &str, link: &Path, variable: &str) -> String {
        use at_start::{Stood, WITHIN};
        Stood::within(link, WITHIN, Stood::at).said(machine, link, variable)
    }

    /// What the system whose files are `files` says it was built
    /// from. None where no file names a commit, which is no fault: a
    /// system whose configuration takes no module that lays one has
    /// none, nor does a system built from no commit. None
    /// too where the file is not read as a commit, and the commit
    /// alone where the other file is not read as that commit's
    /// moment; the log is then told why, each such line once an hour.
    pub(super) fn read(files: &SystemFiles) -> Option<Self> {
        let commit = told(
            &files.commit,
            "so this machine says nothing of the commit its system was built from",
            commit_named,
        )?;
        let since = told(
            &files.since,
            "so this machine says the commit its system was built from and not since when",
            |said| since_said(said, &commit),
        );
        Some(Self { commit, since })
    }

    /// What the build the link `sources` name says the harness was
    /// built from, and since when the link names it: the commit its
    /// file says where that file stands, and otherwise the one the
    /// link's own target is named by ([`named_by`]). None where no
    /// link stands there, a folder in its place being none, where
    /// its build is gone and where its build names no commit either
    /// way, which is no fault. None too where the build's file
    /// stands and is not read as a commit, or its way ends outside
    /// the build ([`stands_at`]), the log then told why as it is of
    /// the system's files: a file that stands is the build's word,
    /// and its name is never read past it. It says the build the
    /// link names: the next session there starts under it only
    /// where whatever starts that session starts it on what the
    /// link names, and a launcher that passes that build over for
    /// another is asked nothing here. It says nothing of a session
    /// that runs there.
    ///
    /// All of it is read within the wait `sources` say for a read
    /// that may not answer, a second on a machine
    /// ([`super::Sources::reads_within`]), or none is said
    /// ([`Reads::within`]): the link
    /// and its build are read on a thread of its own, so a place
    /// that doesn't answer holds a measure that long once, and no
    /// measure after it while that reading is out. A reading done
    /// late is let go and the link read anew, so a place that
    /// answers past the wait each time says nothing while it does,
    /// and holds each measure that begins a reading that wait. A
    /// reading no thread can be begun for says nothing, and the
    /// measure tells the log nothing of it. Measures made at once
    /// each wait for a reading of their own, side by side, and
    /// none is begun while one known to be late is out.
    pub(super) fn starts_under(sources: &super::Sources) -> Option<Self> {
        Self::starts_under_from(sources, Looked::at)
    }

    /// [`Self::starts_under`] of the link `sources` name, waited
    /// for as long as they say, and read by `look` where that is
    /// another than the system's own way ([`Looked::at`]).
    pub(super) fn starts_under_from(
        sources: &super::Sources,
        look: impl FnOnce(&Path) -> Option<Looked> + Send + 'static,
    ) -> Option<Self> {
        Self::starts_under_by(&sources.system.harness, sources.reads_within, look)
    }

    /// [`Self::starts_under`] of `link`, read by `look` where that
    /// is another than the system's own way ([`Looked::at`]), and
    /// waited for `within`. What the reading found is told to the
    /// log here, by whoever measures, never by the reading's own
    /// thread.
    pub(super) fn starts_under_by(
        link: &Path,
        within: Duration,
        look: impl FnOnce(&Path) -> Option<Looked> + Send + 'static,
    ) -> Option<Self> {
        let read = {
            let link = link.to_owned();
            move || look(&link)
        };
        let asked = (within, Instant::now());
        let looked = OUT.within(LINK, link, asked, read)??;
        Self::said_by(link, looked)
    }

    /// What a reading of `link` that found `looked` says, the log
    /// told why where its build's file stands and is not read.
    fn said_by(link: &Path, looked: Looked) -> Option<Self> {
        let Looked { held, named, since } = looked;
        let commit = told_or(
            &link.join(HARNESS_COMMIT),
            held,
            "so this machine says nothing of the commit its harness was built from",
            |said| {
                let said = said.strip_suffix('\n').unwrap_or(said);
                if is_commit(said) {
                    Ok(said.to_owned())
                } else {
                    Err("names no commit of forty of 0-9 and a-f alone")
                }
            },
            || named,
            says_harness_fault,
        )?;
        Some(Self { commit, since })
    }
}

/// What one reading of a harness's link found: what its build's
/// file holds or why that is not read, the commit the link's own
/// target is named by where the build lays no file, and the link's
/// own time. It is all the file work of a measure's word of the
/// harness, done on one thread and saying nothing, so a place that
/// doesn't answer holds that thread alone.
pub(super) struct Looked {
    held: Result<Option<String>, Unread>,
    named: Option<String>,
    since: Option<u64>,
}

impl Looked {
    /// What stands at `link`, or none where no link does, a folder
    /// in its place being none.
    pub(super) fn at(link: &Path) -> Option<Self> {
        Self::at_by(link, || ())
    }

    /// [`Self::at`], with `between` run once the look has found
    /// the build's file ([`stands_at`]) and before that file is
    /// read: the step a test moves the way at. The place a look
    /// found is the place read, whatever the link, or a link among
    /// its build's folders, is pointed at meanwhile.
    pub(super) fn at_by(link: &Path, between: impl FnOnce()) -> Option<Self> {
        if !is_link(link) {
            return None;
        }
        let found = stands_at(link);
        between();
        // The real place is read, never the path told: read by
        // that, a way moved between the look and the read would be
        // followed anew.
        let held =
            found.and_then(|real| real.map_or(Ok(None), |real| text(&real).map_err(Unread::from)));
        let named = matches!(held, Ok(None)).then(|| named_by(link)).flatten();
        Some(Self {
            held,
            named,
            since: pointed(link),
        })
    }
}

/// The file a build of the harness names its commit in: the commit
/// whole and no more than a line's end after it.
const HARNESS_COMMIT: &str = "share/agentic-harness/commit";

/// The commit the link `link` names its build by, where the last
/// part of the link's own target, its first hop, is one whole: a
/// harness laid in a folder named by its commit says it so, and
/// writes no file of it. The end of a chain of links is never read
/// for a name, so a link that leads through another says none. None
/// where `link` is no link, leads to nothing that stands, or holds a
/// name that is none.
fn named_by(link: &Path) -> Option<String> {
    let build = std::fs::read_link(link).ok()?;
    link.metadata().ok().filter(std::fs::Metadata::is_dir)?;
    let name = build.file_name()?.to_str()?;
    is_commit(name).then(|| name.to_owned())
}

impl super::Sources {
    /// Where the facts of a machine whose node takes builds with
    /// `builds` are measured from: as [`Self::here`], with the file
    /// its takes' endings are kept in and, where the node was told
    /// the link its sessions' harness stands at, that link alone in
    /// the place of the harness's profile. They hold what this
    /// build's reader answers of a hypha's id, asked here, since a
    /// node alone gathers these and the word is its build's to say
    /// ([`super::TakesHyph::here`]).
    #[must_use]
    pub fn taking(builds: &crate::take::Given) -> Self {
        let mut sources = Self::here();
        sources.takes_hyph = super::TakesHyph::here();
        sources.taken.clone_from(&builds.kept);
        if let Some(link) = &builds.starts_under {
            sources.system.harness.clone_from(link);
        }
        sources
    }
}

/// Whether a link stands at `path`, wherever it leads.
fn is_link(path: &Path) -> bool {
    let link = |found: std::fs::Metadata| found.file_type().is_symlink();
    path.symlink_metadata().is_ok_and(link)
}

/// Where the file that names the commit of the build `link` leads
/// to really stands, each link on its way followed: the one place
/// that is read, so what is looked at and what is read are one
/// whatever a link on its way is pointed at after the look. They
/// are two where a plain folder or the file on the real way is
/// itself changed, for a link or for another, between the look and
/// the read, which opens by name and follows a link laid there.
/// Whoever can do that can lay a file of their own in the build's
/// place, so it has this machine say nothing they couldn't have it
/// say but forty of 0-9 and a-f that a file elsewhere holds alone,
/// and its log told how such a file that holds other is not read.
/// None where the build is gone or holds no such file, and why
/// where the file is not the build's own to say: its way ends
/// outside the build, where the deepest part of it that stands
/// lies, or at a link that leads nowhere, or can't be followed.
/// The link is followed once, to the build's real place, and the
/// way is walked from there, so the file is read whole from one
/// build though the link is pointed anew meanwhile; the build's
/// name and the link's time are asked of the link after, as it
/// then stands, and the next measure mends a word read across the
/// two. A way that leaves the build and ends at a file within it
/// is read: that file is the build's own, though whoever writes
/// where the way leads chooses which. So what another may lay at
/// the end of a link that stood at the look is never said as this
/// machine's word, and a build half laid is not read by its name.
fn stands_at(link: &Path) -> Result<Option<PathBuf>, Unread> {
    let unread = |error: io::Error| Unread::from(format!("can't be read: {error}"));
    let build = match link.canonicalize() {
        Ok(build) => build,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let file = Path::new(HARNESS_COMMIT);
    for part in file.ancestors().filter(|part| *part != Path::new("")) {
        let at = build.join(part);
        match at.canonicalize() {
            Ok(real) if !real.starts_with(&build) => {
                return Err(Unread {
                    why: "is reached by a link that leads out of its build".to_owned(),
                    ends: Some(real),
                });
            }
            Ok(real) => return Ok((part == file).then_some(real)),
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(unread(error)),
            Err(_) if !is_link(&at) => {}
            Err(_) if part == file => {
                return Err("is a link that leads to no file".to_owned().into());
            }
            Err(_) => {
                let part = link.join(part);
                let part = part.display();
                return Err(format!("is reached by {part}, a link that leads nowhere").into());
            }
        }
    }
    Ok(None)
}

/// The second the link `profile` was pointed where it points: its
/// own time, never that of the build it names, which a store keeps
/// at its first second. None where the link's time can't be read.
/// It is asked of a link alone: what stands there and is none says
/// nothing at all ([`BuiltFrom::starts_under`]).
fn pointed(profile: &Path) -> Option<u64> {
    let at = profile.symlink_metadata().ok()?.modified().ok()?;
    let since = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    (since > 0).then_some(since)
}

/// What `reads` makes of what the file `file` holds. None where no
/// file stands there, and none where it is not read, the log then
/// told why and what follows, `so`.
fn told<R>(
    file: &Path,
    so: &str,
    reads: impl FnOnce(&str) -> Result<R, &'static str>,
) -> Option<R> {
    let held = text(file).map_err(Unread::from);
    told_or(file, held, so, reads, || None, says_fault)
}

/// Why a file is not read: the words the log is told and its lines
/// are paced by, and where a way out of a build ends, which a line
/// says after them and no pace reads. Whoever writes where such a
/// way leads chooses that place, so paced by it each place would
/// be a line of its own. The place a line says is where the way
/// ended when that line was first said: a way moved to another end
/// within the hour is told again only once the hour turns.
struct Unread {
    why: String,
    ends: Option<PathBuf>,
}

impl From<String> for Unread {
    fn from(why: String) -> Self {
        Self { why, ends: None }
    }
}

/// [`told`] of what the file `file` was found to hold, `held`, and
/// what `unlaid` makes of it where no file stands there: never where
/// one stands and is not read. Whether the log is told a line now
/// is `says`'s to say, each kind of file by a list of its own.
fn told_or<R>(
    file: &Path,
    held: Result<Option<String>, Unread>,
    so: &str,
    reads: impl FnOnce(&str) -> Result<R, &'static str>,
    unlaid: impl FnOnce() -> Option<R>,
    says: fn(&str) -> bool,
) -> Option<R> {
    let Unread { why, ends } = match held {
        Ok(None) => return unlaid(),
        Ok(Some(said)) => match reads(&said) {
            Ok(read) => return Some(read),
            Err(why) => why.to_owned().into(),
        },
        Err(unread) => unread,
    };
    let at = file.display();
    if says(&format!("{at} {why}, {so}")) {
        let ends = ends.map(|ends| format!(", to {}", ends.display()));
        said!("{at} {why}{}, {so}", ends.unwrap_or_default());
    }
    None
}

/// What the file `file` holds, none where none stands there, or why
/// it is not read. A link is followed, since a system lays its files
/// as links into its store, and a pipe laid there is never waited
/// on. A link that stands there and leads to no file is a fault,
/// where no file at all is none: something laid it to name one. A
/// file laid there between the two looks is no link, and is read at
/// the next measure.
fn text(file: &Path) -> Result<Option<String>, String> {
    match crate::plain_file::read_within(file, MOST) {
        Ok(None) => Err(format!("holds more than {MOST} bytes")),
        Ok(Some(held)) => String::from_utf8(held)
            .map(Some)
            .map_err(|_| "holds bytes that are no UTF-8".to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if is_link(file) {
                Err("is a link that leads to no file".to_owned())
            } else {
                Ok(None)
            }
        }
        Err(error) => Err(format!("can't be read: {error}")),
    }
}

/// The commit the system's file names, where `said` is one JSON
/// object whose `commit` is one whole; any other key is read past.
fn commit_named(said: &str) -> Result<String, &'static str> {
    let said: serde_json::Value = serde_json::from_str(said).map_err(|_| "is no JSON")?;
    let commit = said
        .get("commit")
        .and_then(serde_json::Value::as_str)
        .ok_or("names no commit")?;
    if is_commit(commit) {
        Ok(commit.to_owned())
    } else {
        Err("names a commit that is not forty of 0-9 and a-f")
    }
}

/// Whether `word` is a commit whole: forty of 0-9 and a-f, as git
/// writes one. A shorter one names no commit alone, and one in
/// capitals is another writer's.
fn is_commit(word: &str) -> bool {
    word.len() == 40
        && word
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `second` is a moment a reader may show as a day: more
/// than no seconds since 1970 began, and no later than the last a
/// calendar holds.
fn is_moment(second: u64) -> bool {
    second > 0
        && i64::try_from(second).is_ok_and(|second| jiff::Timestamp::from_second(second).is_ok())
}

/// The second the switch that brought `commit` ran, where `said` is
/// the one line that says it of that commit: the commit, a space,
/// and digits alone that count a moment ([`is_moment`]). A line in
/// that shape whose digits count past the last moment says so, in
/// words of its own: nothing is wrong with its shape.
fn since_said(said: &str, commit: &str) -> Result<u64, &'static str> {
    const SHAPE: &str = "is no one line of a commit and a count of seconds";
    const PAST: &str = "counts a moment later than a calendar holds";
    let line = said.strip_suffix('\n').unwrap_or(said);
    let (of, seconds) = line.split_once(' ').ok_or(SHAPE)?;
    if !is_commit(of) || seconds.is_empty() || !seconds.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(SHAPE);
    }
    if of != commit {
        return Err("is of another commit than the system's");
    }
    // Digits alone that no count holds are later still.
    match seconds.parse::<u64>() {
        Ok(0) => Err(SHAPE),
        Ok(second) if is_moment(second) => Ok(second),
        _ => Err(PAST),
    }
}

/// Whether the log is to be told `line` now, of a system's file
/// that is not read: once an hour each, and [`FAULTS_SAID`] of them.
/// The list is these files' own, so they spend no line another fact
/// is told by.
fn says_fault(line: &str) -> bool {
    super::said_of_late!(SAID, FAULTS_SAID);
    super::says_by(&SAID, line)
}

/// As [`says_fault`], of a harness's file: once an hour each, and
/// [`HARNESS_FAULTS_SAID`] of them, a ninth told once the hour
/// turns where it stands still. The list is that file's own.
/// Whoever writes where a link of its build leads chooses the kind
/// of fault among more kinds than a list holds, and on one list
/// with the system's files would spend the lines theirs are told
/// by.
fn says_harness_fault(line: &str) -> bool {
    super::said_of_late!(SAID, HARNESS_FAULTS_SAID);
    super::says_by(&SAID, line)
}

/// What another node said a machine's system was built from, or none
/// where it names no commit whole: so a newer node's word costs its
/// record only this, never the whole machine. A word that can't be
/// read at all is none said too, its commit with it, where
/// [`crate::heard::word`] reads it apart. A moment that counts no
/// seconds, or more than a calendar holds, is left out alone.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BuiltFrom>, D::Error> {
    heard_under("built_from", said)
}

/// [`heard`], of the commit the harness a machine's next session
/// starts under was built from.
pub(super) fn starts_under<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BuiltFrom>, D::Error> {
    heard_under("starts_under", said)
}

/// [`heard`], of the word said under `key`, noted where it names no
/// commit whole.
fn heard_under<'de, D: serde::Deserializer<'de>>(
    key: &'static str,
    said: D,
) -> Result<Option<BuiltFrom>, D::Error> {
    let said = crate::heard::misread::word(key, said)?;
    let commit = said
        .get("commit")
        .and_then(serde_json::Value::as_str)
        .filter(|commit| is_commit(commit));
    if commit.is_none() {
        crate::heard::misread::lost(key, &said);
    }
    let since = said
        .get("since")
        .and_then(serde_json::Value::as_u64)
        .filter(|&second| is_moment(second));
    Ok(commit.map(|commit| BuiltFrom {
        commit: commit.to_owned(),
        since,
    }))
}
