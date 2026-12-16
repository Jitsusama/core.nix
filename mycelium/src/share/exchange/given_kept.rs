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

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use super::Places;
use crate::store::folders::plain::{Files, Named};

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
        let mark = self.given_to(worker).join(id);
        self.gifts_kept().bytes_of_any(&mark)
    }

    /// The names of the machines that have a folder of marks, in
    /// their order: those that are words, and none where the gifts'
    /// folder can't be listed.
    pub(super) fn given_machines(&self) -> Vec<String> {
        let Ok(named) = self.gifts_kept().names(&self.state.join("given")) else {
            return Vec::new();
        };
        named.said().map(str::to_owned).collect()
    }

    /// The names in worker `worker`'s folder of marks.
    pub(super) fn marks_named(&self, worker: &str) -> io::Result<Arc<Named>> {
        self.gifts_kept().names(&self.given_to(worker))
    }
}
