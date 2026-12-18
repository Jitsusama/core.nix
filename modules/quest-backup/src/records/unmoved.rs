//! The hyphae as a run read them, kept in a file beside the backup's own
//! history, so the next run reads again only the hyphae whose files moved.
//!
//! On 18 December 2026 a laptop's hourly run cost 25 to 29 s of processor
//! whatever the hour had moved: it read and handed git every one of 61,618
//! records, 1.44 GB, of which the hour's commit changed 663.
//!
//! A hypha is known by a signature of every file the selection looks at:
//! its path in the hypha, what kind of thing it is, and for a file its
//! size, the nanosecond it was last written, the nanosecond its inode last
//! changed, and its inode. These are what git's own index trusts a file by,
//! and a write changes the inode's time whatever it does to the rest. With
//! the signature is kept what the run took from the hypha: each record's
//! blob, and each record held back with why.
//!
//! A later run that finds a hypha's signature as it was takes the hypha as
//! that run took it, opening none of its files, but only where each blob
//! still serves (`Took::stands`): what is kept is trusted no further than
//! the last commit, so a repository that was lost, or a run that never
//! committed, reads the hypha again.
//!
//! Two writes inside one tick of the clock leave a file with the same times,
//! and at the same size the same signature. So a hypha with a file changed
//! within `SETTLED` of the run's beginning is not kept, and the next run
//! reads it again: the second write is either read by this run or lands
//! in a tick this run doesn't trust. What stays unseen is a write that
//! leaves size, both times and inode as they were more than `SETTLED`
//! after the last one. That takes a clock set back onto the very tick, or
//! a store through a shared mapping of the file, whose time the kernel
//! moves when it first dirties a page and not at each store after:
//! nothing that writes a hypha's files is known to map them, and git's
//! index trusts a file the same way.
//!
//! The file is for one build of the program and one set of places
//! (`made_for`): another build may take other records from the same files,
//! and other places write a document's paths differently, so either reads
//! everything once. Losing the file costs one run that reads everything.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::{
    ATTACHMENTS, DOCUMENT_DIRS, DOCUMENT_NAME, HARNESS_LOG, JOURNEY, MACHINERY, Problem, Record,
    Selection, sorted_entries,
};
use crate::error::{Doing, Result};
use crate::places::Places;
use crate::repository::Repository;

/// The file, in the repository's own folder.
const AS_READ: &str = "records-as-read";

/// What the file is, so one written in another shape is read as none.
const SCHEMA: &str = "quest-backup.records-as-read/1";

/// How long before a run began a file must last have changed for the run's
/// reading of it to be kept. Longer than any clock's tick a disk keeps
/// times by: a second on the oldest, a few milliseconds on a laptop's.
const SETTLED: Duration = Duration::from_secs(2);

#[cfg(test)]
thread_local! {
    /// How far ahead of the clock a run in this test's thread begins.
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// Have every run this test's thread makes begin this much later than the
/// clock says, so the files the test wrote a moment ago read as settled
/// and it needn't wait `SETTLED` out.
#[cfg(test)]
pub(crate) fn a_run_begins_later_by(ahead: Duration) {
    AHEAD.with(|kept| kept.set(ahead));
}

/// The time a run begins by.
pub(super) fn now() -> SystemTime {
    #[cfg(test)]
    let now = SystemTime::now() + AHEAD.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let now = SystemTime::now();
    now
}

/// What a run took from one hypha, with the signature of its files then.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Took {
    signature: String,
    /// Each document's blob, by its path in the hypha.
    documents: BTreeMap<String, String>,
    /// Each audited record's blob, by its path in the hypha.
    audited: BTreeMap<String, String>,
    /// Why each record held back was, by its path in the hypha.
    held: BTreeMap<String, Problem>,
}

impl Took {
    /// Whether every record taken still serves, by its backup path and
    /// blob.
    pub(super) fn stands(&self, hypha: &str, stands: &dyn Fn(&str, &str) -> bool) -> bool {
        self.documents
            .iter()
            .chain(&self.audited)
            .all(|(within, blob)| stands(&backup_path(hypha, within), blob))
    }

    /// Take the hypha into a selection as it was taken then.
    pub(super) fn take_into(&self, selection: &mut Selection, hypha: &str) {
        for (within, blob) in &self.documents {
            selection
                .documents
                .insert(backup_path(hypha, within), Record::Stored(blob.clone()));
        }
        for (within, blob) in &self.audited {
            selection
                .audited
                .insert(backup_path(hypha, within), Record::Stored(blob.clone()));
        }
        for (within, problem) in &self.held {
            selection.held.insert(backup_path(hypha, within), *problem);
        }
    }
}

/// A record's path in the backup, from its hypha and its path in it.
fn backup_path(hypha: &str, within: &str) -> String {
    format!("quests/{hypha}/{within}")
}

/// The hyphae as a run read them, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AsRead {
    hyphae: BTreeMap<String, Took>,
}

impl AsRead {
    /// No hypha read before, so every one is read.
    pub fn none() -> AsRead {
        AsRead::default()
    }

    /// What the repository's file says the last run read, for the build
    /// and places given: none when there is no file, it can't be read, or
    /// it was written for others.
    pub fn kept_in(repository: &Repository, made_for: &str) -> AsRead {
        // A file gone or unreadable is no hypha read before: every one is
        // read again, which costs the run its time and loses nothing.
        fs::read(file(repository))
            .ok()
            .and_then(|written| serde_json::from_slice::<Value>(&written).ok())
            .and_then(|kept| read_back(&kept, made_for))
            .unwrap_or_default()
    }

    /// What a run took from each hypha it found settled, by the blob it
    /// stored each record as.
    pub fn of(selection: &Selection, blobs: &BTreeMap<String, String>) -> AsRead {
        let mut hyphae = BTreeMap::new();
        for (hypha, signature) in &selection.signatures {
            let prefix = backup_path(hypha, "");
            let stored = |records: &BTreeMap<String, Record>| {
                within(records, &prefix)
                    .map(|(within, path, _)| Some((within.to_owned(), blobs.get(path)?.clone())))
                    .collect::<Option<BTreeMap<_, _>>>()
            };
            // A record with no blob was never stored, which no run leaves
            // behind: the hypha is read again rather than kept short.
            let (Some(documents), Some(audited)) =
                (stored(&selection.documents), stored(&selection.audited))
            else {
                continue;
            };
            hyphae.insert(
                hypha.clone(),
                Took {
                    signature: signature.clone(),
                    documents,
                    audited,
                    held: within(&selection.held, &prefix)
                        .map(|(within, _, problem)| (within.to_owned(), *problem))
                        .collect(),
                },
            );
        }
        AsRead { hyphae }
    }

    /// What was taken from a hypha, where its files are as they were.
    pub(super) fn took(&self, hypha: &str, signature: &str) -> Option<&Took> {
        self.hyphae
            .get(hypha)
            .filter(|took| took.signature == signature)
    }

    /// Keep it in the repository's file, for the build and places given,
    /// whole or not at all: written beside the file and moved over it.
    pub fn keep(&self, repository: &Repository, made_for: &str) -> Result<()> {
        let hyphae: Map<String, Value> = self
            .hyphae
            .iter()
            .map(|(hypha, took)| {
                let held: Map<String, Value> = took
                    .held
                    .iter()
                    .map(|(within, problem)| (within.clone(), json!(problem.words())))
                    .collect();
                (
                    hypha.clone(),
                    json!({
                        "signature": took.signature,
                        "documents": took.documents,
                        "audited": took.audited,
                        "held": held,
                    }),
                )
            })
            .collect();
        let written = json!({ "schema": SCHEMA, "for": made_for, "hyphae": hyphae }).to_string();
        let file = file(repository);
        let beside = file.with_extension("new");
        fs::write(&beside, written).doing(|| format!("writing {}", beside.display()))?;
        fs::rename(&beside, &file).doing(|| format!("moving {} into place", beside.display()))
    }
}

fn file(repository: &Repository) -> PathBuf {
    repository.git_dir().join(AS_READ)
}

/// The entries of a map whose backup paths begin with a hypha's prefix:
/// each one's path in the hypha, its backup path and its value.
fn within<'a, V>(
    records: &'a BTreeMap<String, V>,
    prefix: &'a str,
) -> impl Iterator<Item = (&'a str, &'a String, &'a V)> {
    records
        .range(prefix.to_owned()..)
        .map_while(move |(path, value)| Some((path.strip_prefix(prefix)?, path, value)))
}

/// What a kept file says, where it was written for the build and places
/// given and every hypha in it reads as one was written.
fn read_back(kept: &Value, made_for: &str) -> Option<AsRead> {
    let said = |key: &str| kept.get(key).and_then(Value::as_str);
    if said("schema") != Some(SCHEMA) || said("for") != Some(made_for) {
        return None;
    }
    let blobs = |took: &Value, key: &str| {
        took.get(key)?
            .as_object()?
            .iter()
            .map(|(within, blob)| Some((within.clone(), blob.as_str()?.to_owned())))
            .collect::<Option<BTreeMap<_, _>>>()
    };
    let mut hyphae = BTreeMap::new();
    for (hypha, took) in kept.get("hyphae")?.as_object()? {
        let held = took
            .get("held")?
            .as_object()?
            .iter()
            .map(|(within, words)| Some((within.clone(), Problem::said_as(words.as_str()?)?)))
            .collect::<Option<BTreeMap<_, _>>>()?;
        hyphae.insert(
            hypha.clone(),
            Took {
                signature: took.get("signature")?.as_str()?.to_owned(),
                documents: blobs(took, "documents")?,
                audited: blobs(took, "audited")?,
                held,
            },
        );
    }
    Some(AsRead { hyphae })
}

/// Which build of the program and which places a kept file is for, or None
/// when the program can't tell which build it is, and so keeps nothing.
///
/// A build is known by its file: its path, which Nix gives each build
/// anew, and its size and time, which change where a build is written
/// over the last.
pub fn made_for(places: &Places) -> Option<String> {
    let program = std::env::current_exe().ok()?;
    let built = fs::metadata(&program).ok()?;
    let mut said = Sha256::new();
    said.update(program.as_os_str().as_bytes());
    said.update(format!(
        "\0{}\0{}\0{}\0{places:?}",
        built.len(),
        built.mtime(),
        built.mtime_nsec()
    ));
    Some(format!("{:x}", said.finalize()))
}

/// A hypha's files as a run finds them.
pub(super) struct Survey {
    /// What knows the files by: the same while none of them moved.
    pub signature: String,
    /// Whether every file last changed long enough before the run began
    /// for its reading to be kept.
    pub settled: bool,
}

/// What a thing in a hypha's folder is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Absent,
    File,
    Folder,
    Link,
    Other,
}

/// The files of a hypha the selection looks at, as they are told apart,
/// gathered into a signature.
struct Found {
    said: Sha256,
    /// Since 1970, the latest a file may have changed and be settled.
    settled_by: Duration,
    settled: bool,
}

impl Found {
    /// Take one thing in, by its path in the hypha, and say what it is.
    /// Nothing is followed: the selection takes no record through a link.
    ///
    /// A file is said by its size, both its times and its inode, as git's
    /// index knows one. Any write moves the time it changed, so its size
    /// and inode tell only a write made with the clock set back onto the
    /// same tick, which no test can make.
    fn take(&mut self, within: &str, path: &Path) -> Result<Kind> {
        let is = match fs::symlink_metadata(path) {
            Ok(is) => is,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.said.update(format!("{within}\0absent\n"));
                return Ok(Kind::Absent);
            }
            Err(error) => return Err(error).doing(|| format!("reading {}", path.display())),
        };
        let kind = if is.file_type().is_symlink() {
            Kind::Link
        } else if is.is_dir() {
            Kind::Folder
        } else if is.is_file() {
            Kind::File
        } else {
            Kind::Other
        };
        match kind {
            Kind::File => {
                self.said.update(format!(
                    "{within}\0file\0{}\0{}.{}\0{}.{}\0{}\n",
                    is.len(),
                    is.mtime(),
                    is.mtime_nsec(),
                    is.ctime(),
                    is.ctime_nsec(),
                    is.ino()
                ));
                let changed = since_1970(is.mtime(), is.mtime_nsec())
                    .max(since_1970(is.ctime(), is.ctime_nsec()));
                self.settled &= changed < self.settled_by;
            }
            Kind::Folder => self.said.update(format!("{within}\0folder\n")),
            Kind::Link => self.said.update(format!("{within}\0link\n")),
            Kind::Other | Kind::Absent => self.said.update(format!("{within}\0other\n")),
        }
        Ok(kind)
    }
}

/// A time a file keeps, as how long after 1970 it is; a time before 1970
/// is 1970.
fn since_1970(seconds: i64, nanoseconds: i64) -> Duration {
    Duration::new(
        u64::try_from(seconds).unwrap_or(0),
        u32::try_from(nanoseconds).unwrap_or(0),
    )
}

/// A hypha's files as a run that began at `began` finds them: everything
/// the selection looks at (records/), and nothing else, so working
/// material beside the record moves no signature. The machinery's files
/// are left out as the selection leaves them out, since a half-written
/// file comes and goes with every write.
pub(super) fn survey(quest: &Path, began: SystemTime) -> Result<Survey> {
    let mut found = Found {
        said: Sha256::new(),
        settled_by: began
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .saturating_sub(SETTLED),
        settled: true,
    };
    for name in ["README.md", JOURNEY, HARNESS_LOG] {
        found.take(name, &quest.join(name))?;
    }
    for folder in DOCUMENT_DIRS {
        // A kind's folder counts by the documents in it alone: one that
        // is missing, a link or holds only notes gives the selection the
        // same nothing.
        let directory = quest.join(folder);
        let entered = fs::symlink_metadata(&directory).is_ok_and(|is| is.is_dir());
        if !entered {
            continue;
        }
        for path in sorted_entries(&directory)? {
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && DOCUMENT_NAME.is_match(name)
            {
                found.take(&format!("{folder}/{name}"), &path)?;
            }
        }
    }
    let top = quest.join(ATTACHMENTS);
    if found.take(ATTACHMENTS, &top)? == Kind::Folder {
        let mut folders = vec![(ATTACHMENTS.to_owned(), top)];
        while let Some((within, directory)) = folders.pop() {
            for path in sorted_entries(&directory)? {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if MACHINERY.is_match(&name) {
                    continue;
                }
                let inside = format!("{within}/{name}");
                let kind = found.take(&inside, &path)?;
                if kind == Kind::Folder && !name.eq_ignore_ascii_case(".git") {
                    folders.push((inside, path));
                }
            }
        }
    }
    Ok(Survey {
        signature: format!("{:x}", found.said.finalize()),
        settled: found.settled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Tools;
    use crate::scratch::Scratch;
    use crate::testing::{QUEST, Scene, files, write};

    /// A hypha's signature for a run beginning long after its files were
    /// written.
    fn signature(quest: &Path) -> String {
        let later = SystemTime::now() + Duration::from_secs(60);
        survey(quest, later).unwrap().signature
    }

    #[test]
    fn test_working_material_and_the_machinery_move_no_signature() {
        let scene = Scene::new();
        let quest = scene.home.quest(
            QUEST,
            files!["README.md" => "# One\n", "attachments/a.md" => "one\n"],
        );
        let before = signature(&quest);

        for beside in [
            "evidence/raw.txt",
            "notes.txt",
            ".quest.lock",
            "attachments/.DS_Store",
            "attachments/.writing/a.md",
            "attachments/.a.md.tmp-12-ab",
            "plans/notes.md",
        ] {
            write(&quest.join(beside), "working\n");
        }

        assert_eq!(signature(&quest), before);
    }

    #[test]
    fn test_a_link_where_a_file_was_moves_the_signature() {
        let scene = Scene::new();
        let quest = scene.home.quest(
            QUEST,
            files!["README.md" => "# One\n", "attachments/a.md" => "one\n"],
        );
        let before = signature(&quest);

        let elsewhere = write(&scene.root().join("elsewhere.md"), "one\n");
        fs::remove_file(quest.join("attachments/a.md")).unwrap();
        std::os::unix::fs::symlink(elsewhere, quest.join("attachments/a.md")).unwrap();

        assert_ne!(signature(&quest), before);
    }

    #[test]
    fn test_a_link_is_never_followed() {
        let scene = Scene::new();
        let quest = scene.home.quest(
            QUEST,
            files!["README.md" => "# One\n", "attachments/a.md" => "one\n"],
        );
        let elsewhere = scene.root().join("elsewhere");
        let file = write(&elsewhere.join("b.md"), "one\n");
        std::os::unix::fs::symlink(&file, quest.join("attachments/b.md")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, quest.join("attachments/folder")).unwrap();
        let before = signature(&quest);

        write(&file, "another\n");
        write(&elsewhere.join("c.md"), "new\n");

        assert_eq!(signature(&quest), before);
    }

    #[test]
    fn test_a_file_changed_in_the_moments_before_a_run_began_is_not_settled() {
        let scene = Scene::new();
        let quest = scene.home.quest(QUEST, files!["README.md" => "# One\n"]);
        let now = SystemTime::now();

        let settled = |began: SystemTime| survey(&quest, began).unwrap().settled;
        assert!(!settled(now), "settled, written as the run began");
        assert!(
            !settled(now + SETTLED / 2),
            "settled, written a second before"
        );
        assert!(settled(now + SETTLED * 2), "not settled four seconds on");
    }

    /// One hypha as a run took it.
    fn read() -> AsRead {
        let mut selection = Selection::default();
        let path = |within: &str| backup_path(QUEST, within);
        selection
            .documents
            .insert(path("README.md"), Record::Bytes(Vec::new()));
        selection
            .audited
            .insert(path("attachments/a.md"), Record::Bytes(Vec::new()));
        selection
            .held
            .insert(path("attachments/b.jsonl"), Problem::RawData);
        selection
            .signatures
            .insert(QUEST.to_owned(), "as-it-was".to_owned());
        let blobs = [
            (path("README.md"), "1".repeat(40)),
            (path("attachments/a.md"), "2".repeat(40)),
        ];
        AsRead::of(&selection, &blobs.into_iter().collect())
    }

    #[test]
    fn test_what_was_read_is_kept_for_the_build_and_places_it_was_read_by_alone() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let read = read();
        assert_ne!(read.took(QUEST, "as-it-was"), None);

        read.keep(&repository, "this build").unwrap();

        assert_eq!(AsRead::kept_in(&repository, "this build"), read);
        assert_eq!(AsRead::kept_in(&repository, "another"), AsRead::none());
    }

    #[test]
    fn test_a_file_that_cannot_be_read_back_whole_is_read_as_none() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        read().keep(&repository, "this build").unwrap();
        let kept = fs::read_to_string(folder.join(AS_READ)).unwrap();

        fs::write(folder.join(AS_READ), kept.replace("raw data", "raw")).unwrap();
        assert_eq!(AsRead::kept_in(&repository, "this build"), AsRead::none());

        fs::write(folder.join(AS_READ), &kept[..kept.len() / 2]).unwrap();
        assert_eq!(AsRead::kept_in(&repository, "this build"), AsRead::none());
    }

    #[test]
    fn test_a_hypha_is_taken_as_it_was_only_with_the_signature_it_had() {
        let read = read();

        assert_eq!(read.took(QUEST, "as-it-is-now"), None);
        assert_eq!(read.took("QEST-20260924-ZZZZZZ", "as-it-was"), None);
    }
}
