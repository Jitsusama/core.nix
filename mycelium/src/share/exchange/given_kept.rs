//! Who was given what, read: the marks under this machine's `given`
//! folder, one folder a machine and one mark a quest in it, each
//! read here and nowhere else, and what is kept of them between
//! asks.
//!
//! Every look of every link asks which machines hold gifts, which
//! quests each was given and what each mark says, a second apart: a
//! node at rest with 35 links was counted listing those folders and
//! opening those marks some 106,000 times a minute, with no gift
//! moved. So a mark's bytes and a folder's names are kept by the
//! stamp the system gives each, as the store keeps its claims
//! folder's: an ask stats the path, and reads again only where the
//! stamp moved or where the last reading came too soon after a
//! change to be sure of. Nothing but the stamp is trusted, so a
//! mark a hand writes, holding no lock on the gifts, is found as a
//! gift's own is.
//!
//! What is kept is this process's, one keeping a state folder. A
//! node has one state folder, and [`Places`] is made wherever one
//! is needed, so the keeping can be no part of it.
//!
//! A link's look asks nothing of the disk at all where the table
//! of what moved under its state remembers the answer
//! ([`recalled`]): the stat an ask costs, a mark and a look of
//! every link, was a quarter of what a node's whole looks cost.
//! Whatever else asks, and a look whose table can't say what
//! moved, asks by the stamp as before.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use super::super::moved::{Held, Marks, recalled};
use super::{Places, may_be_machine};
use crate::store::folders::plain::{Files, Named};

mod whole;

#[cfg(test)]
thread_local! {
    /// How many times this thread asked for the names in a
    /// machine's folder of marks ([`Places::marks_named`]), so a
    /// test can count the machines' marks listed for a look.
    pub(crate) static NAMED_ASKED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The longest mark remembered for a look, in bytes: each kind of
/// mark is a few words, and a longer file laid in one's place is
/// read at each ask.
const REMEMBERED_LARGEST: usize = 256;

/// What the gifts under each state folder last held, by the folder:
/// one for each this process was handed, which is one for a node.
static KEPT: LazyLock<Mutex<HashMap<PathBuf, Arc<Files>>>> = LazyLock::new(Mutex::default);

impl Places {
    /// What is kept of this state's gifts.
    fn gifts_kept(&self) -> Arc<Files> {
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(files) = kept.get(&self.state) {
            return Arc::clone(files);
        }
        Arc::clone(kept.entry(self.state.clone()).or_default())
    }

    /// What the mark that gives worker `worker` quest `id` holds,
    /// opened as any file is: a pipe laid in its place holds the
    /// reader until something writes to it, as it always has.
    pub(super) fn mark_of(&self, worker: &str, id: &str) -> io::Result<Vec<u8>> {
        let read = || {
            self.gifts_kept()
                .bytes_of_any(&self.given_to(worker).join(id))
        };
        let held = || match read() {
            Ok(mark) if mark.len() <= REMEMBERED_LARGEST => Some(Held(Some(mark))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Some(Held(None)),
            _ => None,
        };
        let kept = self.gift_recalled(
            worker,
            |marks| marks.gift_holds(worker, id),
            held,
            |marks, held| marks.keep_gift_holds(worker, id, held),
        );
        match kept {
            Some(Held(Some(mark))) => Ok(mark),
            Some(Held(None)) => Err(io::ErrorKind::NotFound.into()),
            None => read(),
        }
    }

    /// Whether a mark that gives worker `worker` quest `id` stands,
    /// whatever it holds: one its folder's names don't hold is not
    /// asked of the disk, where a look remembers them.
    pub(super) fn gift_stands(&self, worker: &str, id: &str) -> bool {
        let named = self.marks_recalled(worker);
        if named.is_some_and(|named| !named.names.contains(OsStr::new(id))) {
            return false;
        }
        let mark = || self.given_to(worker).join(id);
        let kept = self.gift_recalled(
            worker,
            |marks| marks.gift_stands(worker, id),
            || mark().try_exists().ok(),
            |marks, stands| marks.keep_gift_stands(worker, id, stands),
        );
        kept.unwrap_or_else(|| mark().exists())
    }

    /// What a look remembers of worker `worker`'s marks
    /// ([`recalled`]): nothing by a name that can't be a machine's,
    /// whose marks the table would hear move by no such name.
    fn gift_recalled<T: Clone>(
        &self,
        worker: &str,
        kept: impl FnOnce(&Marks) -> Option<T>,
        read: impl FnOnce() -> Option<T>,
        keep: impl FnOnce(&mut Marks, T),
    ) -> Option<T> {
        if !may_be_machine(worker) {
            return None;
        }
        recalled(&self.state, kept, read, keep)
    }

    /// The names in worker `worker`'s folder of marks as a look
    /// remembers them, listed and kept where it may remember and
    /// doesn't yet: none where it may not, or where the listing met
    /// a fault, which is never kept.
    fn marks_recalled(&self, worker: &str) -> Option<Arc<Named>> {
        let listed = || self.gifts_kept().names(&self.given_to(worker)).ok();
        self.gift_recalled(
            worker,
            |marks| marks.named(worker),
            || listed().filter(|named| named.unsaid.is_none()),
            |marks, named| marks.keep_named(worker, named),
        )
    }

    /// The names of the machines that have a folder of marks, in
    /// their order: those that are words, and none where the gifts'
    /// folder can't be listed.
    pub(super) fn given_machines(&self) -> Vec<String> {
        let listed = || self.gifts_kept().names(&self.state.join("given")).ok();
        let kept = recalled(
            &self.state,
            Marks::machines,
            || listed().filter(|named| named.unsaid.is_none()),
            Marks::keep_machines,
        );
        let Some(named) = kept.or_else(listed) else {
            return Vec::new();
        };
        named.said().map(str::to_owned).collect()
    }

    /// The names in worker `worker`'s folder of marks.
    pub(super) fn marks_named(&self, worker: &str) -> io::Result<Arc<Named>> {
        #[cfg(test)]
        NAMED_ASKED.set(NAMED_ASKED.get() + 1);
        match self.marks_recalled(worker) {
            Some(named) => Ok(named),
            None => self.gifts_kept().names(&self.given_to(worker)),
        }
    }
}
