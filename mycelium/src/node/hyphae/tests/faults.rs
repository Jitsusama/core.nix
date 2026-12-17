//! What a look does with a fault of the disk under one quest, met at
//! any step of that quest's read: the quest is left out and the look
//! goes on, as far as its most of folders left out; a fault of the
//! node's own stops it. The disk that faults is a double of this
//! machine's, which tests outside the index use too.

use std::io;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rustix::io::Errno;

use super::super::readme::Readme;
use super::super::walk::{Disk, Stamp, Walked, if_there, index_by};
use super::super::{Hyphae, Indexed, MOST, Most, OnDisk, Read, Reading, Walk};
use super::{PATIENCE, held, write};

/// A step of one quest's read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Step {
    /// Its folder opened.
    Folder,
    /// Its README measured.
    Stamp,
    /// Its README read.
    Readme,
    /// Its documents walked.
    Documents,
}

/// Every step, in the order a look takes them.
const STEPS: [Step; 4] = [Step::Folder, Step::Stamp, Step::Readme, Step::Documents];

/// What a [`Faulty`] disk was told, and what it was asked.
#[derive(Default)]
struct Told {
    /// Each quest a step of whose read fails, and how.
    faults: Vec<(String, Step, Errno)>,
    /// The quest of each README read, in the order they were.
    read: Vec<String>,
}

/// A disk on which a step of a quest's read fails as a test tells
/// it, and every other goes as this machine's does: a fault no test
/// can make of a disk it writes. Each copy is the one disk, so a
/// test tells it of a fault, or mends it, between an index's looks.
#[derive(Clone, Default)]
pub(in crate::node) struct Faulty(Arc<Mutex<Told>>);

impl Faulty {
    /// Has `step` of the quest `id`'s read fail with `fault` from
    /// now on.
    pub(in crate::node) fn fault(&self, id: &str, step: Step, fault: Errno) {
        self.told().faults.push((id.to_owned(), step, fault));
    }

    /// Has every step of every quest's read go as the disk's again.
    pub(in crate::node) fn mend(&self) {
        self.told().faults.clear();
    }

    /// How many times the README of the quest `id` was read.
    fn read(&self, id: &str) -> usize {
        self.told().read.iter().filter(|read| *read == id).count()
    }

    fn told(&self) -> MutexGuard<'_, Told> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The fault `step` of the quest `id`'s read meets, if any.
    fn met(&self, id: &str, step: Step) -> Result<(), Errno> {
        let told = self.told();
        let met = told
            .faults
            .iter()
            .find(|(quest, at, _)| quest == id && *at == step);
        met.map_or(Ok(()), |(_, _, fault)| Err(*fault))
    }
}

impl Disk for Faulty {
    fn folder(&self, root: BorrowedFd<'_>, id: &str) -> Result<Option<OwnedFd>, Errno> {
        self.met(id, Step::Folder)?;
        OnDisk.folder(root, id)
    }

    fn stamp(&self, folder: BorrowedFd<'_>, id: &str) -> Result<Option<Stamp>, Errno> {
        self.met(id, Step::Stamp)?;
        OnDisk.stamp(folder, id)
    }

    fn readme(&self, folder: BorrowedFd<'_>, id: &str, cost: u64) -> Result<Option<Readme>, Errno> {
        self.met(id, Step::Readme)?;
        self.told().read.push(id.to_owned());
        OnDisk.readme(folder, id, cost)
    }

    fn documents(
        &self,
        folder: BorrowedFd<'_>,
        id: &str,
        most: (usize, usize),
    ) -> Result<Walked, Errno> {
        self.met(id, Step::Documents)?;
        OnDisk.documents(folder, id, most)
    }
}

impl Walk for Faulty {
    fn index(&self, store: &Path, read: &mut Read, most: &Most) -> io::Result<Indexed> {
        index_by(self, store, read, most)
    }
}

/// An index of `store` whose looks read it by a [`Faulty`] disk, and
/// that disk, which reads as this machine's until it is told of a
/// fault.
pub(in crate::node) fn faulty(store: PathBuf) -> (Hyphae, Faulty) {
    let disk = Faulty::default();
    (Hyphae::walking(store, PATIENCE, disk.clone()), disk)
}

/// A store of the quests `ids`, each a README and a plan.
fn store_of(store: &Path, ids: &[&str]) {
    for id in ids {
        write(store, &format!("{id}/README.md"), &format!("# {id}\n"));
        write(store, &format!("{id}/plans/PLAN-1.md"), "- [ ] a step\n");
    }
}

/// The lines of the log that say how the store stands, past a most
/// or unread.
fn stood() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("mycelium: the store of hyphae "))
        .collect()
}

/// What the log says of the folders a look left out, each `named`
/// with its fault.
fn left_out(count: usize, named: &str) -> String {
    format!(
        "mycelium: the store of hyphae holds {count} folders a look left out for a fault of the \
         disk under each, so none is in a list until a look reads it: {named}"
    )
}

// KP0L6A 5699298e, on HBZALA's row
// R-quest-index-one-folder-blinds-every-reader and our council's
// finding for #962: a fault of the disk under one quest stopped the
// whole look, so every reader of every quest was told the store
// can't be read. Our council 000039 (F5, F9, F19, F27): a disk more
// often faults part way through a quest than at its folder's open.
#[test]
fn a_fault_of_the_disk_at_any_step_of_a_quest_leaves_it_out_and_one_of_the_nodes_own_stops_the_look()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    store_of(store, &["QEST-A", "QEST-B", "QEST-C"]);
    let disks = [Errno::IO, Errno::STALE];
    // A fault of its own, or one that is in neither list yet.
    let nodes = [
        Errno::MFILE,
        Errno::NFILE,
        Errno::NOMEM,
        Errno::INVAL,
        Errno::BADMSG,
    ];
    // A fault handed to `if_there`, as a step's opens and its
    // measure of a name are, reaches the sorting as itself, never
    // as a name that isn't there, which would read the quest as
    // none (our council 000043, F9).
    for fault in disks.into_iter().chain(nodes) {
        assert_eq!(if_there::<()>(Err(fault)), Err(fault), "a fault");
    }
    // What was read before the looks below: the last quest alone,
    // so a look reads the two before it, each step of each, and one
    // that stops is seen to add nothing and to drop nothing.
    let mut before = Read::new();
    index_by(&OnDisk, store, &mut before, &MOST).expect("a look");
    before.retain(|id, _| id == "QEST-C");
    assert_eq!(before.len(), 1, "one README read before");
    for step in STEPS {
        // The disk under one quest can't be read, or is the file
        // system's no longer.
        for fault in disks {
            let (hyphae, disk) = faulty(store.to_owned());
            disk.fault("QEST-B", step, fault);
            assert_eq!(hyphae.ready(Instant::now()), None, "a look");
            assert_eq!(
                (held(&hyphae), hyphae.reading()),
                (
                    vec!["QEST-A".to_owned(), "QEST-C".to_owned()],
                    Reading::Read
                ),
                "each quest that can be read is indexed, before the one left out and after: \
                 {step:?}, {fault:?}"
            );
            // Left out, and no quest the store lacks: a fault
            // passed over as no quest would say nothing here
            // (our council 000043, F8).
            let named = format!("QEST-B ({})", io::Error::from(fault));
            assert_eq!(
                stood().last(),
                Some(&left_out(1, &named)),
                "and the log names the one left out with its fault: {step:?}, {fault:?}"
            );
        }
        // The node itself can't read now.
        for fault in nodes {
            let disk = Faulty::default();
            disk.fault("QEST-B", step, fault);
            let mut read = before.clone();
            let stopped = index_by(&disk, store, &mut read, &MOST)
                .expect_err("a fault of the node's own stops the look");
            assert_eq!(
                stopped.to_string(),
                format!("at QEST-B: {}", io::Error::from(fault)),
                "which names where it stopped and why: {step:?}, {fault:?}"
            );
            assert_eq!(
                read, before,
                "and leaves what was read as it was: {step:?}, {fault:?}"
            );
        }
    }
}

// KP0L6A 9773fc1e, our council 000039 (F1, F24, F25, F33): nothing
// bounded how many one look left out, so a disk failing under every
// quest, its store's listing still answered, emptied the index as a
// store truly read, and a disk slow to say so was waited on for
// each.
#[test]
fn a_ninth_folder_a_fault_would_leave_out_stops_the_look_and_the_index_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ids = [
        "QEST-A", "QEST-B", "QEST-C", "QEST-D", "QEST-E", "QEST-F", "QEST-G", "QEST-H", "QEST-I",
        "QEST-J",
    ];
    store_of(dir.path(), &ids);
    let (hyphae, disk) = faulty(dir.path().to_owned());
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None, "a look");
    assert_eq!(held(&hyphae).len(), 10, "every quest is read");
    // Nine at once are no one quest's fault: the store's own.
    for id in &ids[..9] {
        disk.fault(id, Step::Folder, Errno::IO);
    }
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None, "one");
    assert_eq!(
        (held(&hyphae).len(), hyphae.reading()),
        (10, Reading::Cant),
        "a ninth stops the look, and the index stands as it was"
    );
    // In the system's own words for the fault, which differ by the
    // library a build is linked to (our council 000043, F19).
    let io = io::Error::from(Errno::IO);
    assert_eq!(
        stood(),
        [format!(
            "mycelium: the store of hyphae can't be read, so its index stands as it was: at \
             QEST-I, past the 8 folders a look leaves out for a fault of the disk under them \
             (QEST-A, QEST-B, QEST-C, QEST-D, QEST-E, QEST-F, QEST-G, QEST-H): {io}"
        )],
        "the log names the ninth, the most and the eight before it"
    );
    // Eight are left out, the look going on to the last by id.
    disk.mend();
    for id in &ids[..8] {
        disk.fault(id, Step::Folder, Errno::IO);
    }
    assert_eq!(hyphae.ready(began + Duration::from_secs(120)), None, "one");
    assert_eq!(
        (held(&hyphae), hyphae.reading()),
        (
            vec!["QEST-I".to_owned(), "QEST-J".to_owned()],
            Reading::Read
        ),
        "the store was read, less the eight"
    );
}

// Our council 000043 (F1, F16, F20), KP0L6A 777ca5d1: the most is a
// count, so a store of fewer folders, its disk failing under every
// one, was emptied as a store truly read, and a room's node holds
// one quest. A look that left a folder out and read no quest has
// nothing to tell one bad folder from a bad disk by: the store's
// own fault, too.
#[test]
fn a_look_that_left_a_folder_out_and_read_no_quest_stops_and_the_index_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ids = ["QEST-A", "QEST-B", "QEST-C"];
    store_of(dir.path(), &ids);
    let (hyphae, disk) = faulty(dir.path().to_owned());
    let mut told = hyphae.told();
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None, "a look");
    assert_eq!(held(&hyphae).len(), 3, "every quest is read");
    told.mark_unchanged();
    for (id, step) in ids.iter().zip([Step::Folder, Step::Stamp, Step::Documents]) {
        disk.fault(id, step, Errno::STALE);
    }
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None, "one");
    assert_eq!(
        (held(&hyphae).len(), hyphae.reading()),
        (3, Reading::Cant),
        "a look that read no quest stops, and the index stands as it was"
    );
    assert!(
        !told.has_changed().expect("the index stands"),
        "so watchers hear of no quest that went"
    );
    let stale = io::Error::from(Errno::STALE);
    assert_eq!(
        stood().last(),
        Some(&format!(
            "mycelium: the store of hyphae can't be read, so its index stands as it was: no hypha \
             was read, each folder left out for a fault of the disk under it: QEST-A ({stale}), \
             QEST-B ({stale}), QEST-C ({stale})"
        )),
        "the log names each folder with its fault"
    );
    // One read beside those left out is a look that goes on.
    disk.mend();
    for id in &ids[..2] {
        disk.fault(id, Step::Folder, Errno::STALE);
    }
    assert_eq!(hyphae.ready(began + Duration::from_secs(120)), None, "one");
    assert_eq!(
        (held(&hyphae), hyphae.reading()),
        (vec!["QEST-C".to_owned()], Reading::Read),
        "the store was read, less the two"
    );
    assert!(told.has_changed().expect("the index stands"), "and told");
}

// Our council 000039 (F3, F12, F26, F34, F35): nothing proved a quest
// the index held going from it and coming back, and one left out
// lost what was read of its README, so it was read again at each
// look and its word shaped like a token said again each time.
#[test]
fn a_quest_left_out_goes_from_the_index_and_comes_back_at_the_look_that_reads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    store_of(store, &["QEST-A", "QEST-B", "QEST-C"]);
    let (hyphae, disk) = faulty(store.to_owned());
    let mut told = hyphae.told();
    let began = Instant::now();
    let mut minutes = 0..;
    let mut look = || {
        let asked = began + Duration::from_secs(60 * minutes.next().unwrap_or(0));
        assert_eq!(hyphae.ready(asked), None, "a look");
        let heard = told.has_changed().expect("the index stands");
        told.mark_unchanged();
        (held(&hyphae), heard)
    };
    let all = ["QEST-A", "QEST-B", "QEST-C"].map(str::to_owned).to_vec();
    let less = ["QEST-A", "QEST-C"].map(str::to_owned).to_vec();
    assert_eq!(look().0, all, "every quest is read");
    // Its README changes to one whose title is left unsaid, and the
    // disk under its documents then faults: read, and left out.
    write(
        store,
        "QEST-B/README.md",
        "# Basic Internationalization for the CLI\n",
    );
    disk.fault("QEST-B", Step::Documents, Errno::IO);
    assert_eq!(look(), (less.clone(), true), "it goes, and watchers hear");
    assert_eq!(look(), (less.clone(), false), "and stays out, nothing told");
    let io = format!("QEST-B ({})", io::Error::from(Errno::IO));
    let io = left_out(1, &io);
    assert_eq!(stood(), [io.as_str()], "said once while it stays so");
    // Another fault at another step says so, once.
    disk.mend();
    disk.fault("QEST-B", Step::Folder, Errno::STALE);
    assert_eq!(look(), (less.clone(), false), "still out");
    let said = stood();
    assert!(
        said.len() == 2 && said[1].starts_with(&left_out(1, "QEST-B (")) && said[1] != io,
        "what it says changed, so it is said: {said:?}"
    );
    // The first look that reads its folder lists it again, by what
    // was read of its README when it was left out.
    disk.mend();
    assert_eq!(look(), (all, true), "it comes back, and watchers hear");
    assert_eq!(disk.read("QEST-B"), 2, "read once made and once changed");
    let unsaid: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("shaped like a token"))
        .collect();
    assert_eq!(
        unsaid,
        [
            "mycelium: a hypha's README says a word shaped like a token, which its record leaves \
          unsaid: QEST-B's title (what a request's header carries)"
        ],
        "and its word left unsaid is said once, at the look that read it"
    );
    // A fault that returns after a look with none is said again.
    disk.fault("QEST-B", Step::Documents, Errno::IO);
    assert_eq!(look().0, less, "out again");
    assert_eq!(stood().last(), Some(&io), "and said again: {:?}", stood());
    assert_eq!(stood().len(), 3, "once: {:?}", stood());
}
