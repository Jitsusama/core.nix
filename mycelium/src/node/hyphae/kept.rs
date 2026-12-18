//! What a worker's node keeps of the quests it read from the machine
//! it hangs from, so a session reads them again while that machine
//! gives no answer: each document that machine answered whole, laid
//! under the node's own folder as a store of quests is laid. An
//! index and its documents read that folder as the node's read the
//! machine's own store, so every mark and bound a quest is answered
//! by holds of a copy unchanged, and nothing here reads a document
//! by a rule of its own.
//!
//! Only what the machine hung from answered whole is kept, and it
//! answered by its own judgement of the session and the quest: so
//! nothing is on this machine by a copy that had not crossed to it
//! already. A quest's README is kept first: a document of a quest
//! whose README isn't kept is not, since nothing reads a quest that
//! has none. A quest whose kept README bears the mark that keeps
//! its documents home is never read from here, and is let go as it
//! is next asked for or as a recall next finds one so marked; so is
//! one that machine comes to say keeps them home.
//!
//! The store is bounded: it takes no file that would bring it past
//! [`MOST_KEPT`] bytes, and none while the disk it lies on is
//! [`FULL_IN_A_HUNDRED`] parts in a hundred used. Nothing is let go
//! to make room. A file is made beside the quests and renamed to
//! its name, and neither it nor its folder is synced: a machine
//! that stops may leave a file empty, which is read as not kept. A
//! copy is as old as when it was kept, and nothing here asks
//! whether its quest moved since. Every folder and file of it is
//! made for the node's account alone, whatever mask the node runs
//! under, since the node answers what lies there as a document of
//! the machine it hangs from.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::{Holding, Hyphae, Reading};
use crate::forage;
use crate::node::document::{Documents, kept_home, text_says_home};
use crate::wire::{Chemosense, Document, Hypha, OneSaid};

/// The folder of the node's own that holds what it kept, a folder
/// under it for each machine it hung from.
const FOLDER: &str = "kept-of";

/// The folder beside the quests a file is made in before it is
/// renamed to its name. It is no quest's id, so no index lists it.
const LAYING: &str = ".laying";

/// A quest's README, which says the mark that keeps its documents
/// home, and without which nothing of the quest is read.
const README: &str = "README.md";

/// The name the list of a quest's attachments is asked by, which is
/// the folder it lists: a text made as it is asked, kept as no file.
const LISTED: &str = "attachments";

/// The most bytes the store holds: a gibibyte, some five times what
/// the README and the journey of each quest of a realm of four
/// thousand come to. A test's store holds eight thousand, so a
/// case fills one with two plans.
pub(in crate::node) const MOST_KEPT: u64 = if cfg!(test) {
    8 * 1024
} else {
    1024 * 1024 * 1024
};

/// How many parts in a hundred of its disk are used where the store
/// takes no more: the mark a machine's disk is held under.
const FULL_IN_A_HUNDRED: u64 = 63;

/// How many names long a document's name is at the most: a file two
/// folders below its quest's, as a day of its journey is.
const DEEP: usize = 3;

/// The size of the disk a folder lies on and how much of it is left
/// to write, in bytes.
type Disk = fn(&Path) -> io::Result<(u64, u64)>;

/// Whether a disk of `size` bytes with `free` of them left to write
/// is too full to take one more copy: [`FULL_IN_A_HUNDRED`] parts in
/// a hundred of it are used, or more. A disk of no size is no disk
/// to fill.
pub(in crate::node) fn full(size: u64, free: u64) -> bool {
    let used = u128::from(size.saturating_sub(free));
    size == 0 || used * 100 >= u128::from(size) * u128::from(FULL_IN_A_HUNDRED)
}

/// The disk `folder` lies on, as the system counts it for the
/// account that asks.
fn disk_of(folder: &Path) -> io::Result<(u64, u64)> {
    let disk = rustix::fs::statvfs(folder)?;
    let bytes = |blocks: u64| blocks.saturating_mul(disk.f_frsize);
    Ok((bytes(disk.f_blocks), bytes(disk.f_bavail)))
}

/// Whether `name` is one a folder or a file is made by: something,
/// hidden by no dot, holding no slash and nothing a line can't.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
}

/// Whether `name` is one a document is kept under: plain names, a
/// slash between them, [`DEEP`] of them at the most, and not the
/// list of a quest's attachments, which is a folder where files of
/// it are kept.
fn names_a_file(name: &str) -> bool {
    name != LISTED && name.split('/').count() <= DEEP && name.split('/').all(plain)
}

/// How many bytes the plain files under `folder` hold, `deep`
/// folders down at the most, hidden ones passed over.
fn bytes_under(folder: &Path, deep: usize) -> u64 {
    // A folder that can't be listed counts as holding none: the
    // most bounds what this node laid, and it lays no more than
    // the count it reached lets it.
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    let held = |entry: &fs::DirEntry| match entry.file_type() {
        Ok(kind) if kind.is_file() => entry.metadata().map_or(0, |file| file.len()),
        Ok(kind) if kind.is_dir() && deep > 0 => bytes_under(&entry.path(), deep - 1),
        _ => 0,
    };
    let shown = |entry: &fs::DirEntry| entry.file_name().to_str().is_some_and(plain);
    entries
        .flatten()
        .filter(shown)
        .map(|entry| held(&entry))
        .sum()
}

/// The folders under `state`, a node's own folder, that hold what
/// the node kept of the quest `id`: one for each machine it hung
/// from that it kept the quest of, each laid as a store of quests
/// is. None of an id that is no quest's, and none where nothing of
/// it was kept. For a link, which judges by the README kept there
/// a quest its machine holds no folder of before its node is asked.
pub(crate) fn stores_keeping(state: &Path, id: &str) -> Vec<PathBuf> {
    let lenders = fs::read_dir(state.join(FOLDER)).ok();
    let named = |lender: &fs::DirEntry| lender.file_name().to_str().is_some_and(plain);
    (lenders.into_iter().flatten().flatten())
        .filter(|lender| forage::is_quest_id(id) && named(lender))
        .map(|lender| lender.path())
        .filter(|store| store.join(id).is_dir())
        .collect()
}

/// What a node keeps of the quests it read from the machine it
/// hangs from.
pub(in crate::node) struct Keep {
    /// The folder that holds them: a folder a quest, as a store of
    /// quests holds them.
    store: PathBuf,
    /// Its quests, as last looked at.
    index: Arc<Hyphae>,
    /// Their documents, each got by name.
    documents: Arc<Documents>,
    /// How many bytes it holds, once they were counted.
    bytes: Mutex<Option<u64>>,
    /// How many files this run made beside the quests, so no two
    /// are made under one name.
    laid: AtomicU64,
    /// How its disk is asked how full it is.
    disk: Disk,
}

impl Keep {
    /// What the node of the machine `here`, of `realm`, keeps under
    /// `state`, its own folder, of the quests it read from `lender`;
    /// none where `lender` is no name a folder is made by.
    pub(in crate::node) fn of(
        state: &Path,
        (here, lender): (&str, &str),
        realm: &str,
    ) -> Option<Self> {
        let lender = Some(lender).filter(|name| plain(name))?;
        let store = state.join(FOLDER).join(lender);
        let index = Arc::new(Hyphae::at(Some(store.clone())).on(here));
        let documents = Documents::in_realm(Some(store.clone()), &index, realm);
        // A test's store lies on whatever disk builds the test, which
        // is as full as that machine is and says nothing of the code:
        // so it is on a disk with nothing on it unless its case says
        // another.
        let disk: Disk = if cfg!(test) { |_| Ok((1, 1)) } else { disk_of };
        Some(Self {
            store,
            index,
            documents,
            bytes: Mutex::default(),
            laid: AtomicU64::new(0),
            disk,
        })
    }

    /// How many bytes it holds, whatever a thread that held the
    /// count came to.
    fn bytes(&self) -> MutexGuard<'_, Option<u64>> {
        self.bytes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `text` as the document `name` of the quest `id`, in
    /// place of what was kept under that name. Nothing is kept of a
    /// word that is no quest's id, under a name no file is made by,
    /// of a document that says nothing, or of a quest whose README
    /// isn't kept; and a README that says the mark that keeps its
    /// quest's documents home is not kept, and has what was kept of
    /// its quest let go.
    ///
    /// # Errors
    ///
    /// Why it isn't kept: the store would pass its most, its disk
    /// is too full or can't be asked how full it is, or the file
    /// couldn't be laid.
    pub(in crate::node) fn keep(&self, id: &str, name: &str, text: &str) -> Result<(), String> {
        if !forage::is_quest_id(id) || !names_a_file(name) || text.is_empty() {
            return Ok(());
        }
        let folder = self.store.join(id);
        if name == README && text_says_home(text.as_bytes()) {
            self.let_go(id);
            return Ok(());
        }
        if name != README && !folder.join(README).is_file() {
            return Ok(());
        }
        let laying = self.store.join(LAYING);
        let mut private = fs::DirBuilder::new();
        let made = private.recursive(true).mode(0o700).create(&laying);
        made.map_err(|error| format!("its folder can't be made: {error}"))?;
        let to = folder.join(name);
        // A file that isn't there holds nothing to take the place of.
        let held = fs::metadata(&to).map_or(0, |file| file.len());
        let mut bytes = self.bytes();
        let kept = bytes.unwrap_or_else(|| bytes_under(&self.store, DEEP + 1));
        *bytes = Some(kept);
        let long = u64::try_from(text.len()).unwrap_or(u64::MAX);
        let after = kept.saturating_sub(held).saturating_add(long);
        if after > MOST_KEPT {
            return Err(format!(
                "it keeps {kept} bytes of what it read, and no more than {MOST_KEPT}"
            ));
        }
        let (size, free) = (self.disk)(&self.store)
            .map_err(|error| format!("its disk can't be asked how full it is: {error}"))?;
        if full(size, free) {
            return Err(format!(
                "its disk is {FULL_IN_A_HUNDRED} parts in a hundred used, or more"
            ));
        }
        let turn = self.laid.fetch_add(1, Ordering::Relaxed);
        let made = laying.join(format!("{}-{turn}", std::process::id()));
        let lay = || {
            let mut alone = fs::OpenOptions::new();
            let alone = alone.write(true).create(true).truncate(true).mode(0o600);
            alone.open(&made)?.write_all(text.as_bytes())?;
            private.create(to.parent().unwrap_or(&folder))?;
            fs::rename(&made, &to)
        };
        let laid = lay();
        if laid.is_err() {
            // One that was never made is none to take away.
            let _ = fs::remove_file(&made);
        }
        laid.map_err(|error| format!("the file can't be laid: {error}"))?;
        *bytes = Some(after);
        Ok(())
    }

    /// Lets go of all that is kept of the quest `id`. One that can't
    /// be taken away stays counted, and is read by nobody while its
    /// README bears the mark ([`Self::held`]).
    pub(in crate::node) fn let_go(&self, id: &str) {
        if !forage::is_quest_id(id) {
            return;
        }
        let folder = self.store.join(id);
        let held = bytes_under(&folder, DEEP);
        let mut bytes = self.bytes();
        if fs::remove_dir_all(&folder).is_ok()
            && let Some(kept) = bytes.as_mut()
        {
            *kept = kept.saturating_sub(held);
        }
    }

    /// Whether the store is there and its index read it, looked at
    /// now where no look ended a moment ago. A store nothing was
    /// kept in yet is no folder, and no index looks at it.
    fn looked(&self) -> bool {
        if !self.store.is_dir() {
            return false;
        }
        self.index.ready(Instant::now());
        self.index.reading() == Reading::Read
    }

    /// The id of the one kept quest `quest` names, by its id or the
    /// tag that id ends in, looked at off the node's thread; none
    /// where none is kept, and none of a quest whose kept README
    /// keeps its documents home or can't be read, which is let go.
    async fn held(self: &Arc<Self>, quest: &str) -> Option<String> {
        let (kept, quest) = (Arc::clone(self), quest.to_owned());
        let looked = tokio::task::spawn_blocking(move || {
            if !kept.looked() {
                return None;
            }
            let Holding::Held(record) = kept.index.named(&quest) else {
                return None;
            };
            let id = record.value().get("id")?.as_str()?.to_owned();
            if kept_home(&kept.store, &id) {
                kept.let_go(&id);
                return None;
            }
            Some(id)
        });
        // A look that stopped found nothing that is known.
        looked.await.ok().flatten()
    }

    /// What is kept of the quest `quest` names, for the reader
    /// `by`: its record as the kept README says it, and with it the
    /// document `document` names where one is named, a view's word
    /// among them. None where nothing of the quest is kept, the
    /// document was never kept or is kept empty, or anything keeps
    /// it from being said whole, as the mark that keeps a quest's
    /// documents home does.
    pub(in crate::node) async fn read(
        self: &Arc<Self>,
        by: &str,
        quest: &str,
        document: Option<&str>,
    ) -> Option<Hypha> {
        let id = self.held(quest).await?;
        let named = document.map(str::to_owned);
        let asked = Arc::clone(&self.documents).asked(by.to_owned(), id, named);
        let answer = asked.await.ok()?;
        let whole = match &answer.document {
            None => document.is_none(),
            Some(Document::Said(text)) => !text.is_empty(),
            Some(Document::Open(view)) => !view.home,
            Some(_) => false,
        };
        whole.then_some(answer)
    }

    /// Which of the kept quests say the words `asked` names, for
    /// the asker `by`, as the node says it of its own store; none
    /// where nothing is kept or the store can't be read now. A quest
    /// found to keep its documents home is read for nobody, and each
    /// such is let go.
    pub(in crate::node) async fn chemosensed(
        self: &Arc<Self>,
        by: String,
        asked: Chemosense,
    ) -> Option<OneSaid> {
        let kept = Arc::clone(self);
        let looked = tokio::task::spawn_blocking(move || kept.looked());
        // A look that stopped found nothing that is known.
        if !looked.await.unwrap_or(false) {
            return None;
        }
        let said = Arc::clone(&self.documents).chemosensed(by, asked).await;
        let said = said.ok()?;
        if said.kept_home > 0 {
            let kept = Arc::clone(self);
            let marked = tokio::task::spawn_blocking(move || {
                let held = kept.index.records();
                let ids = held.keys().filter_map(|key| key.split_once(':'));
                for (_, id) in ids.filter(|(_, id)| kept_home(&kept.store, id)) {
                    kept.let_go(id);
                }
            });
            // One that stopped let go of what it reached, and the
            // next recall lets go of the rest.
            let _ = marked.await;
        }
        Some(said)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

    use super::{Keep, README, disk_of, full};

    /// A quest's id.
    const OSPREY: &str = "QEST-20261101-OSPREY";

    // The store stops taking at 63 parts in a hundred of its
    // machine's disk: the mark a disk is held under, with room to
    // spare.
    #[test]
    fn a_disk_at_its_fill_takes_no_more_copies() {
        let gib = 1024 * 1024 * 1024_u64;
        assert!(
            !full(1000 * gib, 371 * gib),
            "a disk 62.9% used takes a copy"
        );
        assert!(
            full(1000 * gib, 370 * gib),
            "a disk 63% used takes none: nothing is kept past it"
        );
        assert!(full(1000 * gib, 0), "nor does one with nothing left");
        assert!(full(0, 0), "nor one of no size, which is no disk to fill");
    }

    #[test]
    fn nothing_is_kept_on_a_disk_at_its_fill_and_what_was_kept_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (size, free) = disk_of(dir.path()).expect("the disk the folder lies on");
        assert!(
            size > 0 && free <= size,
            "a disk says its size and what is left of it: {size}, {free}"
        );
        let mut keep = Keep::of(dir.path(), ("skiff", "osprey"), "w").expect("a store");
        keep.disk = |_| Ok((1000, 1000));
        let kept = keep.keep(OSPREY, README, "# Osprey Fishes the Bay\n");
        assert_eq!(kept, Ok(()), "kept while the disk has room");
        keep.disk = |_| Ok((1000, 370));
        let refused = keep.keep(OSPREY, "JOURNEY.md", "- cast\n");
        assert_eq!(
            refused.as_ref().map_err(String::as_str),
            Err("its disk is 63 parts in a hundred used, or more"),
            "a full disk takes no more"
        );
        let store = dir.path().join("kept-of").join("osprey");
        let folder = store.join(OSPREY);
        assert!(
            folder.join(README).is_file() && !folder.join("JOURNEY.md").exists(),
            "and what was kept before stands"
        );
        let left = fs::read_dir(store.join(".laying")).map_or(0, Iterator::count);
        assert_eq!(left, 0, "nothing is left where a file is made");
    }

    // What lies under the kept folder the node answers as a document
    // of the machine it hangs from, so no account but the node's
    // reads or writes any of it, whatever mask the node runs under.
    #[test]
    fn what_is_kept_is_read_and_written_by_the_nodes_account_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let keep = Keep::of(dir.path(), ("skiff", "osprey"), "w").expect("a store");
        let day = "attachments/journey/2026-11-01-osprey.md";
        for name in [README, day] {
            let kept = keep.keep(OSPREY, name, "# Osprey Fishes the Bay\n");
            assert_eq!(kept, Ok(()), "{name} is kept");
        }
        let store = dir.path().join("kept-of");
        let quest = store.join("osprey").join(OSPREY);
        let mode = |path: &Path| {
            let at = fs::metadata(path).ok()?;
            Some(at.permissions().mode() & 0o777)
        };
        let folders = [
            store.clone(),
            store.join("osprey"),
            quest.clone(),
            quest.join("attachments"),
            quest.join("attachments").join("journey"),
        ];
        for folder in folders {
            let said = folder.display();
            assert_eq!(mode(&folder), Some(0o700), "{said} is its account's alone");
        }
        for name in [README, day] {
            let file = quest.join(name);
            assert_eq!(mode(&file), Some(0o600), "{name} is its account's alone");
        }
    }

    #[test]
    fn a_document_is_kept_only_beside_its_quests_readme_and_under_a_plain_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let keep = Keep::of(dir.path(), ("skiff", "osprey"), "w").expect("a store");
        let folder = dir.path().join("kept-of").join("osprey").join(OSPREY);
        let day = "attachments/journey/2026-11-01-osprey.md";
        let _ = keep.keep(OSPREY, "JOURNEY.md", "- cast\n");
        assert!(
            !folder.exists(),
            "no document of a quest whose README isn't kept"
        );
        let _ = keep.keep(OSPREY, README, "# Osprey Fishes the Bay\n");
        let unnamed = ["attachments", "../README.md", ".hidden", "a/b/c/d.md", ""];
        for name in unnamed.into_iter().chain([day]) {
            let _ = keep.keep(OSPREY, name, "- cast\n");
        }
        assert!(
            folder.join(day).is_file(),
            "a day of its journey is kept, two folders below its quest's"
        );
        let mut held: Vec<_> = fs::read_dir(&folder)
            .expect("the quest's folder")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        held.sort();
        assert_eq!(
            held,
            ["README.md", "attachments"],
            "and nothing under a name no document has"
        );
        assert!(
            Keep::of(dir.path(), ("skiff", "../osprey"), "w").is_none(),
            "nor anything of a machine no folder is named by"
        );
    }
}
