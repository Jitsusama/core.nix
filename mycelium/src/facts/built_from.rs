//! The commit a machine's system was built from, and since when it
//! runs it, as the system's own two files say them. They are read
//! each time the machine is measured: a node outlives the switch
//! that brings a new system, and holds what the system it started
//! under declared.

use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// The commit of the repository a machine's system was built from.
/// It is the system's and not its node's: a machine's `revision` is
/// the build of mycelium its node runs, which may be of another
/// commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltFrom {
    /// The commit, its forty letters whole.
    pub commit: String,
    /// The second the system began to run that commit, as the switch
    /// that brought it wrote, in whole seconds since 1970 began. None
    /// where nothing says the moment of this commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
}

/// Where a machine's system says what it was built from.
#[derive(Debug, Clone)]
pub struct SystemFiles {
    /// The file that names the commit: one JSON object whose `commit`
    /// is its forty letters. A system built from a tree with changes
    /// no commit holds lays none.
    pub commit: PathBuf,
    /// The file that says since when: one line, the commit and the
    /// second the switch that first brought it ran, a space between.
    pub since: PathBuf,
}

impl SystemFiles {
    /// Where a system lays them, on any machine: one that lays none
    /// has neither.
    #[must_use]
    pub fn here() -> Self {
        Self {
            commit: "/etc/mycelium/system.json".into(),
            since: "/var/lib/mycelium-system/since".into(),
        }
    }

    /// Files that stand nowhere, so a machine measured from them
    /// says nothing of what it was built from.
    #[cfg(test)]
    pub(crate) fn nowhere() -> Self {
        Self {
            commit: "/nowhere/system.json".into(),
            since: "/nowhere/since".into(),
        }
    }
}

/// The most bytes either file may hold: each says one commit, in far
/// fewer.
const MOST: usize = 4096;

/// How many lines an hour tell the log of a file here that is not
/// read: more than the ways one file can be so at once, and few
/// enough that a file rewritten wrong each minute fills no log.
const FAULTS_SAID: usize = 8;

impl BuiltFrom {
    /// What the system whose files are `files` says it was built
    /// from. None where no file names a commit, which is no fault: a
    /// Mac lays none, nor does a system built from no commit. None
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
}

/// What `reads` makes of what the file `file` holds. None where no
/// file stands there, and none where it is not read, the log then
/// told why and what follows, `so`.
fn told<R>(
    file: &Path,
    so: &str,
    reads: impl FnOnce(&str) -> Result<R, &'static str>,
) -> Option<R> {
    let why = match text(file) {
        Ok(None) => return None,
        Ok(Some(said)) => match reads(&said) {
            Ok(read) => return Some(read),
            Err(why) => why.to_owned(),
        },
        Err(why) => why,
    };
    let line = format!("{} {why}, {so}", file.display());
    if says_fault(&line) {
        said!("{line}");
    }
    None
}

/// What the file `file` holds, none where none stands there, or why
/// it is not read. A link is followed, since a system lays its files
/// as links into its store, and a pipe laid there is never waited
/// on.
fn text(file: &Path) -> Result<Option<String>, String> {
    match crate::plain_file::read(file) {
        Ok(held) if held.len() > MOST => Err(format!("holds more than {MOST} bytes")),
        Ok(held) => String::from_utf8(held)
            .map(Some)
            .map_err(|_| "holds bytes that are no UTF-8".to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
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

/// The second the switch that brought `commit` ran, where `said` is
/// the one line that says it of that commit: the commit, a space,
/// and digits alone that count more than no seconds.
fn since_said(said: &str, commit: &str) -> Result<u64, &'static str> {
    const SHAPE: &str = "is no one line of a commit and a count of seconds";
    let line = said.strip_suffix('\n').unwrap_or(said);
    let (of, seconds) = line.split_once(' ').ok_or(SHAPE)?;
    if !is_commit(of) || seconds.is_empty() || !seconds.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(SHAPE);
    }
    if of != commit {
        return Err("is of another commit than the system's");
    }
    seconds
        .parse()
        .ok()
        .filter(|&second| second > 0)
        .ok_or(SHAPE)
}

/// Whether the log is to be told `line` now, of a file here that is
/// not read: once an hour each, and [`FAULTS_SAID`] of them. The list
/// is these files' own, so they spend no line another fact is told
/// by.
fn says_fault(line: &str) -> bool {
    #[cfg(not(test))]
    static SAID: super::SaidOfLate = std::sync::Mutex::new(super::UnknownStates::new(FAULTS_SAID));
    #[cfg(test)]
    thread_local! {
        static SAID: std::cell::RefCell<super::UnknownStates> =
            const { std::cell::RefCell::new(super::UnknownStates::new(FAULTS_SAID)) };
    }
    super::says_by(&SAID, line)
}

/// The name `serde_json`'s own readers hand a word's text under, as
/// its raw value asks for it: a reader that knows the name hands the
/// text as it was written, and any other hands the word itself.
const WRITTEN: &str = "$serde_json::private::RawValue";

/// A word as a record's reader hands it: read from its text where
/// the reader hands that, and taken as the value it is where the
/// reader hands no text, as one that held the record whole first
/// doesn't.
struct Word;

impl<'de> serde::de::Visitor<'de> for Word {
    type Value = Option<serde_json::Value>;

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("any word")
    }

    /// The word's text, which a reader that knows [`WRITTEN`] hands
    /// as the one value of a map: none where it can't be read.
    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut handed: A,
    ) -> Result<Self::Value, A::Error> {
        let _: Option<serde::de::IgnoredAny> = handed.next_key()?;
        let written: String = handed.next_value()?;
        Ok(serde_json::from_str(&written).ok())
    }

    /// The word itself, from a reader that knows no such name.
    fn visit_newtype_struct<D: serde::Deserializer<'de>>(
        self,
        said: D,
    ) -> Result<Self::Value, D::Error> {
        use serde::Deserialize as _;
        serde_json::Value::deserialize(said).map(Some)
    }
}

/// What another node said a machine's system was built from, or none
/// where it names no commit whole: so a newer node's word costs its
/// record only this, never the whole machine. Where the record is
/// read from text the word is taken as it was written and read
/// apart, so one that can't be read at all, a number past any
/// counted or a word nested deeper than is read, is none said too,
/// its commit with it. Where a reader holds the record whole before
/// it reads it, as an untagged enum's does, the word comes as the
/// value that reader made of it: such a reader fails on a word that
/// can't be read before this is asked, which nothing here mends. A
/// moment that counts no seconds is left out alone.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BuiltFrom>, D::Error> {
    let Some(said) = said.deserialize_newtype_struct(WRITTEN, Word)? else {
        return Ok(None);
    };
    let commit = said
        .get("commit")
        .and_then(serde_json::Value::as_str)
        .filter(|commit| is_commit(commit));
    let since = said
        .get("since")
        .and_then(serde_json::Value::as_u64)
        .filter(|&second| second > 0);
    Ok(commit.map(|commit| BuiltFrom {
        commit: commit.to_owned(),
        since,
    }))
}
