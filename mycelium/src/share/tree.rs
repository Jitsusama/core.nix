//! What of a shared quest crosses between machines, and what each file
//! holds.
//!
//! A quest's record is what the harness and quest-backup call one: its
//! README, its journey, its documents in their kind folders, its
//! attachments and its harness log, and nothing else in its folder, since
//! the rest is each machine's own bookkeeping (the quest's lock, its stale
//! copies, files being written). Of its scratch, only the folders named
//! for sharing cross, since a scratch can hold gigabytes of clones and
//! data, and never `tmp/`, which is a session's `$TMPDIR`. Within a named
//! folder, no git clone crosses, since its trees name it by absolute path
//! and two machines writing one break it, no build output, and no links,
//! such as a build's out-link into the Nix store. Anything hidden stays
//! home in either: a file being written, or a machine's own note.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::clones::Clone;
use super::ledger::part::Part;
use super::ledger::stretches::Stretches;

/// The folders a quest's documents sit in, one per kind.
const DOCUMENT_FOLDERS: [&str; 4] = ["plans", "research", "briefs", "reports"];
/// The folder of what a quest's documents cite.
const ATTACHMENTS: &str = "attachments";
/// The record's files that sit beside its README.
const BESIDE: [&str; 3] = ["README.md", "JOURNEY.md", "harness.log"];
/// The scratch's folder that is a session's `$TMPDIR`.
const TMP: &str = "tmp";
/// Folders a build fills, which each machine builds for itself.
const BUILT: [&str; 2] = ["target", "node_modules"];

/// Which of a quest's two folders a file is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// The quest's record, in the quest store.
    Record,
    /// The quest's scratch folder.
    Scratch,
}

/// A shared file, by its folder and its path within it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shared {
    /// The folder it is in.
    pub place: Place,
    /// Its path within that folder, with `/` between names.
    pub path: String,
}

/// What a file holds, named by its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// Its content's hash, as hex.
    pub hash: String,
    /// Its length in bytes.
    pub len: u64,
}

/// What a walk of a quest meets ([`Quest::each_met`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Met {
    /// A file this machine carries.
    File(Shared),
    /// A folder this machine may not list, as one made for another
    /// account alone, under which a file it carries could lie: by its
    /// path, which is empty for the record's own folder. What it holds
    /// can't be told, so none of it is there to read and none of it is
    /// gone.
    Shut(Shared),
}

/// Where one machine keeps a quest.
#[derive(Debug, Clone)]
pub struct Quest {
    /// Its record's folder.
    pub record: PathBuf,
    /// Its scratch folder, where this machine carries it.
    pub scratch: Option<PathBuf>,
    /// The folders in its scratch that are shared, by name.
    pub folders: BTreeSet<String>,
    /// The account's home folder on this machine, which paths in the
    /// record are written against ([`super::disk`]).
    pub home: PathBuf,
    /// Whether its README alone crosses ([`Self::readme_alone`]).
    pub readme_alone: bool,
    /// Whether its record waits to move aside ([`Self::record_waits`]).
    pub record_waits: bool,
    /// What each file of its record landed as that names a place under
    /// `home` by name ([`super::landed`]), by its path in the record.
    pub landed: Part<Stretches<super::landed::Landed>>,
}

impl Quest {
    /// A quest kept in `record` by an account at `home`, sharing nothing
    /// of its scratch.
    #[must_use]
    pub fn new(record: PathBuf, home: PathBuf) -> Self {
        Self {
            record,
            scratch: None,
            folders: BTreeSet::new(),
            home,
            readme_alone: false,
            record_waits: false,
            landed: Part::default(),
        }
    }

    /// The same quest, carrying nothing of its record if `waits`, as when
    /// this machine's own record waits to move aside for the other end's
    /// copy: that record is none of the shared quest's, so it is neither
    /// read nor found gone, while the scratch is still walked.
    #[must_use]
    pub fn record_waits(self, waits: bool) -> Self {
        Self {
            record_waits: waits,
            ..self
        }
    }

    /// The same quest, carrying its README alone and none of its scratch,
    /// as a quest shared only for the quests under it does: its README
    /// says what orchestrates them, and the rest is its own work, which
    /// no machine needs for theirs.
    #[must_use]
    pub fn readme_alone(self) -> Self {
        Self {
            scratch: None,
            folders: BTreeSet::new(),
            readme_alone: true,
            ..self
        }
    }

    /// The same quest, with its scratch in `scratch`, sharing `folders`
    /// of it.
    #[must_use]
    pub fn sharing(self, scratch: PathBuf, folders: BTreeSet<String>) -> Self {
        Self {
            scratch: Some(scratch),
            folders,
            ..self
        }
    }

    /// The same quest, walking only `folders` of the scratch folders it
    /// shares, as a look does for those a watch saw change.
    #[must_use]
    pub fn walking(self, folders: &BTreeSet<String>) -> Self {
        Self {
            folders: self.folders.intersection(folders).cloned().collect(),
            ..self
        }
    }

    /// Whether this machine carries a shared file of this quest: one that
    /// crosses, in its record or in a scratch folder it shares.
    #[must_use]
    pub fn carries(&self, shared: &Shared) -> bool {
        crosses(shared)
            && match shared.place {
                Place::Record => {
                    !self.record_waits && (!self.readme_alone || shared.path == "README.md")
                }
                Place::Scratch => {
                    self.scratch.is_some()
                        && shared
                            .path
                            .split('/')
                            .next()
                            .is_some_and(|folder| self.folders.contains(folder))
                }
            }
    }

    /// Where a shared file lives on this machine.
    pub fn path_of(&self, shared: &Shared) -> io::Result<PathBuf> {
        let root = match shared.place {
            Place::Record => &self.record,
            Place::Scratch => self.scratch.as_ref().ok_or_else(|| {
                io::Error::other(format!(
                    "this machine doesn't carry the scratch, so not {}",
                    shared.path
                ))
            })?,
        };
        Ok(root.join(&shared.path))
    }

    /// Calls `each` with every file of this quest this machine carries; a
    /// folder that isn't here yet holds none, and one this machine may
    /// not list is passed over ([`Self::each_met`] tells of it).
    pub fn each_file(&self, each: &mut impl FnMut(Shared) -> io::Result<()>) -> io::Result<()> {
        self.each_met(&mut |met| match met {
            Met::File(shared) => each(shared),
            Met::Shut(_) => Ok(()),
        })
    }

    /// Calls `each` with every file of this quest's scratch this machine
    /// carries, for whoever counts what a folder holds.
    ///
    /// # Errors
    ///
    /// Where a folder of the scratch may not be listed, naming it: what
    /// it holds can't be counted, and a count that passed over it, as a
    /// look does, would say less than is there.
    pub fn each_counted(&self, each: &mut impl FnMut(Shared) -> io::Result<()>) -> io::Result<()> {
        self.each_met(&mut |met| match met {
            Met::File(shared) if shared.place == Place::Scratch => each(shared),
            Met::Shut(folder) if folder.place == Place::Scratch => {
                let at = self.path_of(&folder)?;
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!(
                        "this machine may not list {}, so what it holds can't be counted",
                        at.display()
                    ),
                ))
            }
            Met::File(_) | Met::Shut(_) => Ok(()),
        })
    }

    /// Calls `each` with every file of this quest this machine carries,
    /// and with every folder it may not list that could hold one; a
    /// folder that isn't here yet holds none. One such folder costs the
    /// walk only what lies under it: the rest is walked as ever.
    pub fn each_met(&self, each: &mut impl FnMut(Met) -> io::Result<()>) -> io::Result<()> {
        let folders = self.scratch.iter().flat_map(|root| {
            self.folders
                .iter()
                .map(move |folder| (Place::Scratch, root, root.join(folder)))
        });
        let record = (Place::Record, &self.record, self.record.clone());
        for (place, root, folder) in std::iter::once(record).chain(folders) {
            walk(root, &folder, &mut |found| match found {
                Found::File(path) => {
                    let shared = Shared { place, path };
                    if self.carries(&shared) {
                        each(Met::File(shared))?;
                    }
                    Ok(())
                }
                Found::Unlisted(path) => {
                    let shared = Shared { place, path };
                    if self.could_carry_under(&shared) {
                        each(Met::Shut(shared))?;
                    }
                    Ok(())
                }
                Found::Clone(_) => Ok(()),
            })?;
        }
        Ok(())
    }

    /// Whether a file this machine carries could lie under `folder`, a
    /// folder a walk reached: the record's own folder, a folder of its
    /// documents, its attachments or anything within them, and anything
    /// in the scratch, where a walk reaches only the folders it shares.
    /// A walk never reaches a hidden folder or build output, so neither
    /// is asked of here.
    fn could_carry_under(&self, folder: &Shared) -> bool {
        let names: Vec<&str> = folder.path.split('/').collect();
        match (folder.place, names.as_slice()) {
            (Place::Record, _) if self.record_waits => false,
            (Place::Record, [""]) | (Place::Scratch, [_, ..]) => true,
            (Place::Record, _) if self.readme_alone => false,
            (Place::Record, [name]) => *name == ATTACHMENTS || DOCUMENT_FOLDERS.contains(name),
            (Place::Record, [first, ..]) => *first == ATTACHMENTS,
            (_, []) => false,
        }
    }

    /// Whether a file of this quest's that isn't there may be taken as
    /// removed, for every machine: always in the record, and in the scratch
    /// only while the named folder it was in is there. A folder taken away
    /// whole, as concluding a quest takes this machine's whole scratch, is
    /// no word on another machine's copy, so its files aren't taken as
    /// removed.
    #[must_use]
    pub fn may_be_removed(&self, shared: &Shared) -> bool {
        match shared.place {
            Place::Record => true,
            Place::Scratch => self.scratch.as_ref().is_some_and(|root| {
                shared
                    .path
                    .split('/')
                    .next()
                    .is_some_and(|folder| root.join(folder).is_dir())
            }),
        }
    }

    /// Whether the named scratch folder a file of this quest's was in
    /// is not on the disk at all, taken away whole. One that can't be
    /// told to be there or not is not taken so, nor is anything in the
    /// record.
    #[must_use]
    pub fn taken_away(&self, shared: &Shared) -> bool {
        let folder = shared.path.split('/').next();
        match (shared.place, &self.scratch, folder) {
            (Place::Scratch, Some(root), Some(folder)) => {
                matches!(root.join(folder).try_exists(), Ok(false))
            }
            _ => false,
        }
    }

    /// Whether a git clone at `path` in the scratch is one this quest
    /// shares: a named folder, or a folder within one, never hidden or
    /// build output.
    #[must_use]
    pub fn holds_clone(&self, path: &str) -> bool {
        let names: Vec<&str> = path.split('/').collect();
        names
            .first()
            .is_some_and(|folder| may_name(folder) && self.folders.contains(*folder))
            && names
                .iter()
                .all(|name| !name.is_empty() && !name.starts_with('.') && !BUILT.contains(name))
    }

    /// Every git clone within the scratch folders this quest shares, by
    /// its path in the scratch, as its remote and branch say it, or
    /// nothing where they can't be read.
    pub fn clones(&self) -> io::Result<BTreeMap<String, Option<Clone>>> {
        let mut clones = BTreeMap::new();
        let Some(root) = &self.scratch else {
            return Ok(clones);
        };
        for folder in &self.folders {
            walk(root, &root.join(folder), &mut |found| {
                if let Found::Clone(path) = found {
                    let clone = Clone::read(&root.join(&path));
                    clones.insert(path, clone);
                }
                Ok(())
            })?;
        }
        Ok(clones)
    }

    /// Every file of this quest that crosses, with what each holds.
    pub fn files(&self) -> io::Result<BTreeMap<Shared, Content>> {
        let mut files = BTreeMap::new();
        self.each_file(&mut |shared| {
            let content = self.content_of(&shared)?;
            files.insert(shared, content);
            Ok(())
        })?;
        Ok(files)
    }
}

/// Whether a file at this place crosses between machines.
#[must_use]
pub fn crosses(shared: &Shared) -> bool {
    let names: Vec<&str> = shared.path.split('/').collect();
    if names
        .iter()
        .any(|name| name.starts_with('.') || name.is_empty())
    {
        return false;
    }
    // Another machine's copy, kept beside this one's for a person to
    // settle, is this machine's alone; crossing back, it would be kept
    // beside itself again.
    if names.last().is_some_and(|name| name.contains(".from-")) {
        return false;
    }
    match shared.place {
        Place::Record => match names.as_slice() {
            [name] => BESIDE.contains(name),
            [folder, name] if DOCUMENT_FOLDERS.contains(folder) => is_document(name),
            [ATTACHMENTS, ..] => true,
            _ => false,
        },
        Place::Scratch => {
            names.len() > 1
                && names.first().is_some_and(|folder| may_name(folder))
                && !names.iter().any(|name| BUILT.contains(name))
        }
    }
}

/// Whether `folder` may be named for sharing in a quest's scratch: one
/// folder, neither hidden, nor `tmp/`, nor build output, nor another
/// machine's copy.
#[must_use]
pub fn may_name(folder: &str) -> bool {
    !folder.is_empty()
        && !folder.contains('/')
        && !folder.starts_with('.')
        && !folder.contains(".from-")
        && folder != TMP
        && !BUILT.contains(&folder)
}

/// The prefixes a document's name opens with: each kind's from before the
/// mycelium's words, and beside it the one the harness reads as the same
/// kind, so a document renamed into them is still shared.
const KINDS: [&str; 8] = [
    "PLAN", "RHIZ", "RSCH", "HAUS", "BRIF", "INOC", "RPRT", "PRNT",
];

/// Whether a name is a quest document's: a kind, a date and an id.
pub(crate) fn is_document(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let parts: Vec<&str> = stem.split('-').collect();
    matches!(
        parts.as_slice(),
        [kind, date, id]
            if KINDS.contains(kind)
                && date.len() == 8
                && date.bytes().all(|byte| byte.is_ascii_digit())
                && id.len() == 6
                && id.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_uppercase())
    )
}

/// What `bytes` hold, named by their hash.
#[must_use]
pub fn content(bytes: &[u8]) -> Content {
    Content {
        hash: blake3::hash(bytes).to_hex().to_string(),
        len: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
    }
}

/// Each plain file under `folder`, by its path from `root`, leaving out
/// links, hidden folders and build output, so none of those is ever looked
/// through, and each folder holding a git clone, which is told of but not
/// looked through either. A folder this machine may not list is told of
/// and passed over, so it costs the walk only what lies under it.
fn walk(
    root: &Path,
    folder: &Path,
    each: &mut impl FnMut(Found) -> io::Result<()>,
) -> io::Result<()> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return match relative(root, folder) {
                Some(within) => each(Found::Unlisted(within)),
                None => Ok(()),
            };
        }
        Err(error) => return Err(error),
    };
    if folder != root && folder.join(".git").exists() {
        return match relative(root, folder) {
            Some(within) => each(Found::Clone(within)),
            None => Ok(()),
        };
    }
    for entry in entries {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if kind.is_dir() && !name.starts_with('.') && !BUILT.contains(&name.as_ref()) {
            walk(root, &path, each)?;
        } else if kind.is_file()
            && let Some(within) = relative(root, &path)
        {
            each(Found::File(within))?;
        }
    }
    Ok(())
}

/// What a walk finds, by its path from the walk's root.
enum Found {
    /// A plain file.
    File(String),
    /// A folder holding a git clone, which isn't walked.
    Clone(String),
    /// A folder this machine may not list, which is empty for the root.
    Unlisted(String),
}

fn relative(root: &Path, path: &Path) -> Option<String> {
    let within = path.strip_prefix(root).ok()?;
    let names: Option<Vec<&str>> = within.iter().map(|name| name.to_str()).collect();
    Some(names?.join("/"))
}

/// For tests: a file or folder shut to every user, as one a session made
/// for itself alone is to a node that runs as another.
#[cfg(test)]
pub(crate) mod shut {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    /// A path shut, given the bits it had again once this is dropped, so
    /// the folder a test made it in can be taken away.
    pub struct Shut {
        path: PathBuf,
        mode: u32,
    }

    impl Shut {
        /// Shuts `path`, or nothing where whoever runs the test reads
        /// past permissions, as root does, and so can't be shut out.
        pub fn at(path: &Path) -> Option<Self> {
            let had = fs::metadata(path).expect("the path is there");
            let shut = Self {
                path: path.to_owned(),
                mode: had.permissions().mode() & 0o7777,
            };
            fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("shut");
            let read = if had.is_dir() {
                fs::read_dir(path).is_ok()
            } else {
                fs::read(path).is_ok()
            };
            if read {
                // Said, so a run as root isn't taken for one that held.
                said!(
                    "{} can't be shut to whoever runs this test, which holds nothing",
                    path.display()
                );
            }
            (!read).then_some(shut)
        }

        /// Gives the path the bits it had again.
        pub fn open(self) {
            drop(self);
        }
    }

    impl Drop for Shut {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.mode));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Taken away whole is said only of a named folder the disk says is
    // not there. One that can't be told to be there or not, as one in
    // a scratch this machine may not search, is not: read as gone, its
    // files would be let go on a guess.
    #[test]
    fn a_named_folder_is_taken_away_only_where_the_disk_says_it_isnt_there() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let quest = Quest::new(dir.path().join("record"), dir.path().join("home"))
            .sharing(scratch.clone(), BTreeSet::from(["notes".to_owned()]));
        write(&scratch, "notes/plan.md", "a plan");
        let in_scratch = |path: &str| Shared {
            place: Place::Scratch,
            path: path.to_owned(),
        };
        let plan = in_scratch("notes/plan.md");
        assert!(!quest.taken_away(&plan), "a folder that is there is not");
        fs::remove_file(scratch.join("notes/plan.md")).expect("removed");
        assert!(!quest.taken_away(&plan), "nor one that is there and empty");
        fs::remove_dir(scratch.join("notes")).expect("taken away");
        assert!(quest.taken_away(&plan), "one not on the disk at all is");
        let readme = Shared {
            place: Place::Record,
            path: "README.md".to_owned(),
        };
        assert!(!quest.taken_away(&readme), "nothing in the record is");
        let Some(_shut) = shut::Shut::at(&scratch) else {
            return;
        };
        assert!(
            !quest.taken_away(&plan),
            "and one that can't be told to be there or not is not"
        );
    }

    // 6 Dec, a worker's node met one file a session had made for itself
    // alone and shared nothing of any quest while it stood: a folder the
    // walk may not list failed the whole walk, and the look with it.
    #[test]
    fn a_folder_that_may_not_be_listed_is_passed_over_and_the_rest_walked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let quest = Quest::new(dir.path().join("record"), dir.path().join("home"))
            .sharing(scratch.clone(), BTreeSet::from(["notes".to_owned()]));
        for path in [
            "README.md",
            "attachments/open/a.md",
            "attachments/shut/b.md",
            "zz-own/c.md",
        ] {
            write(&quest.record, path, path);
        }
        for path in ["notes/plan.md", "notes/shut/d.md", "notes/ttc/.git/HEAD"] {
            write(&scratch, path, path);
        }
        let folders = [
            quest.record.join("attachments/shut"),
            quest.record.join("zz-own"),
            scratch.join("notes/shut"),
        ];
        let Some(shut) = folders
            .iter()
            .map(|path| shut::Shut::at(path))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let mut walked = Vec::new();
        quest
            .each_file(&mut |shared| {
                walked.push((shared.place, shared.path));
                Ok(())
            })
            .expect("the walk passes over what it may not list");
        walked.sort();
        assert_eq!(
            walked,
            [
                (Place::Record, "README.md".to_owned()),
                (Place::Record, "attachments/open/a.md".to_owned()),
                (Place::Scratch, "notes/plan.md".to_owned()),
            ],
            "each file it may read is still walked, in the record and the scratch"
        );
        // By hand: with the clones' walk failing on such a folder, as it
        // did, this fails, and a look fails with it.
        assert_eq!(
            quest
                .clones()
                .expect("its clones are found past it")
                .into_keys()
                .collect::<Vec<_>>(),
            ["notes/ttc"],
            "and the clone beside the folder is found"
        );
        // Two mutants of the mend's that stood: by hand, with the
        // record's files counted as the scratch's are, or a folder of
        // the record it may not list refused as one of the scratch
        // is, this leg fails.
        let mut counted = Vec::new();
        let refused = quest
            .each_counted(&mut |shared| {
                counted.push(shared.place);
                Ok(())
            })
            .expect_err("a scratch folder it may not list can't be counted");
        let named = scratch.join("notes/shut").display().to_string();
        assert!(
            refused.to_string().contains(&named) && !counted.contains(&Place::Record),
            "a count is of the scratch alone, and names the folder of it that \
             can't be listed: {refused} {counted:?}"
        );
        drop(shut);
    }

    fn write(root: &Path, path: &str, text: &str) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().expect("a file has a folder")).expect("its folder made");
        fs::write(path, text).expect("the file written");
    }

    fn paths(files: &BTreeMap<Shared, Content>, place: Place) -> Vec<&str> {
        files
            .keys()
            .filter(|shared| shared.place == place)
            .map(|shared| shared.path.as_str())
            .collect()
    }

    #[test]
    fn only_the_record_and_the_scratch_folders_named_cross() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let quest = Quest::new(dir.path().join("record"), dir.path().join("home")).sharing(
            scratch.clone(),
            BTreeSet::from(["notes".to_owned(), "clone".to_owned()]),
        );
        for path in [
            "README.md",
            "JOURNEY.md",
            "harness.log",
            "plans/PLAN-20261026-IZH11J.md",
            "plans/RHIZ-20261026-IZH11J.md",
            "plans/RHIZOME-20261026-IZH11J.md",
            "attachments/map.md",
            "plans/notes.md",
            ".quest.lock",
            ".README.md.tmp-42-1",
            "stray.txt",
            "attachments/map.md.from-kestrel",
        ] {
            write(&quest.record, path, path);
        }
        for path in [
            "notes/plan.md",
            "notes/runs/one.json",
            "notes/runs/target/debug/big",
            "notes/web/node_modules/left-pad/index.js",
            "notes/.direnv/env",
            "notes/ttc/.git/HEAD",
            "notes/ttc/src/lib.rs",
            "notes/.plan.md.42.mycelium.tmp",
            "notes/plan.md.from-kestrel",
            "clone/.git/HEAD",
            "clone/src/lib.rs",
            "hub-home/big.bin",
            "tmp/big.bin",
            "loose.md",
        ] {
            write(&scratch, path, path);
        }
        let files = quest.files().expect("the quest read");
        assert_eq!(
            paths(&files, Place::Record),
            [
                "JOURNEY.md",
                "README.md",
                "attachments/map.md",
                "harness.log",
                "plans/PLAN-20261026-IZH11J.md",
                "plans/RHIZ-20261026-IZH11J.md"
            ],
            "the record is its README, journey, log, documents and attachments"
        );
        assert_eq!(
            paths(&files, Place::Scratch),
            ["notes/plan.md", "notes/runs/one.json"],
            "only the named folders cross, without clones, build output, hidden files or \
             other machines' copies"
        );
    }

    #[test]
    fn only_a_folder_of_the_scratch_may_be_named() {
        for folder in ["notes", "hub-home", "bench"] {
            assert!(may_name(folder), "{folder} may be named");
        }
        for folder in [
            "",
            "tmp",
            "target",
            "node_modules",
            ".direnv",
            "notes/runs",
            "notes.from-kestrel",
        ] {
            assert!(!may_name(folder), "{folder:?} may not be named");
        }
    }

    #[test]
    fn a_file_is_named_by_what_it_holds() {
        let content = |text: &str| content(text.as_bytes());
        assert_eq!(
            content("same"),
            content("same"),
            "the same bytes, the same content"
        );
        assert_ne!(
            content("same").hash,
            content("other").hash,
            "other bytes, another hash"
        );
        assert_eq!(content("other").len, 5, "its length is its bytes'");
    }

    #[test]
    fn a_quest_not_here_yet_holds_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = Quest::new(dir.path().join("none"), dir.path().join("home")).sharing(
            dir.path().join("neither"),
            BTreeSet::from(["notes".to_owned()]),
        );
        assert!(
            quest.files().expect("nothing to read").is_empty(),
            "no folder, no files"
        );
    }
}
