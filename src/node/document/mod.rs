//! One document of one quest this node's store holds, got by the name
//! its hypha lists it under, and never sent unasked. The index
//! ([`super::hyphae`]) says which quests there are and names their
//! documents; this says what one of them holds, to whoever asks this
//! node for it.
//!
//! Nothing is read yet: these are the shapes the node answers the ask
//! through and its tests are written against, each answering nothing,
//! so the tests fail for what is missing rather than for what isn't
//! wired.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rustix::io::Errno;
use serde_json::Value;
use tokio::sync::Semaphore;

use super::Shared;
use super::hyphae::Hyphae;
use crate::store::Store;
use crate::wire::{Hypha, Reply, Response};

#[cfg(test)]
mod tests;

/// The most bytes of a document an answer holds.
pub(super) const MOST_SENT: u64 = 256 * 1024;

/// The documents of the quests a store holds, each got by name.
pub(super) struct Documents {
    /// The quest store, or none where the node shares none.
    store: Option<PathBuf>,
    /// The index that names each quest's documents.
    hyphae: Arc<Hyphae>,
    /// The turns to read that are given out.
    reading: Arc<Semaphore>,
    /// How long an ask waits for its turn.
    patience: Duration,
}

impl Documents {
    /// Those of the quests in `store`, which `hyphae` indexes.
    pub(super) fn of(store: Option<PathBuf>, hyphae: Arc<Hyphae>) -> Self {
        Self {
            store,
            hyphae,
            reading: Arc::new(Semaphore::new(1)),
            patience: Duration::ZERO,
        }
    }

    /// [`Self::got`], in its turn.
    ///
    /// # Errors
    ///
    /// As [`Self::got`].
    pub(super) async fn asked(
        self: Arc<Self>,
        asker: String,
        quest: String,
        name: String,
    ) -> Result<Hypha, String> {
        let _ = (&self.reading, self.patience);
        self.got(&asker, &quest, &name)
    }

    /// The document `name` of the quest `quest`, as `asker` asked for
    /// it, with the quest's record: whole, or kept and why.
    ///
    /// # Errors
    ///
    /// Always, for now, and with no word of why.
    pub(super) fn got(&self, asker: &str, quest: &str, name: &str) -> Result<Hypha, String> {
        let _ = (&self.store, &self.hyphae, asker, quest, name);
        Err(String::new())
    }
}

/// What an ask is answered: none, for now.
enum Sent {}

impl Sent {
    /// It as the wire says it.
    fn answer(self) -> Hypha {
        match self {}
    }
}

/// What an ask for a document found missing.
enum Missing {
    /// Everything, for now.
    Unwritten,
}

impl Missing {
    /// What the asker is told.
    const fn said(&self) -> &'static str {
        match self {
            Self::Unwritten => "",
        }
    }
}

/// The document `name` of the quest `quest` in `store`, whose hypha the
/// index held as `record`, if it held one.
fn sent(store: &Path, record: Option<Value>, quest: &str, name: &str) -> Result<Sent, Missing> {
    let _ = (store, record, quest, name);
    Err(Missing::Unwritten)
}

/// The store at `path`, opened wherever its owner's path leads.
fn root_at(path: &Path) -> Result<Option<fs::File>, Errno> {
    let _ = path;
    Ok(None)
}

/// The folder named `name` in `folder`, or none when it is a link or no
/// folder.
fn folder_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let _ = (folder, name);
    Ok(None)
}

/// The regular file named `name` in `folder`, opened never through a
/// link, or none when it isn't one.
fn file_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let _ = (folder, name);
    Ok(None)
}

/// The shape of a token `text` holds, in the node's own words, if it
/// holds any.
pub(super) fn shape_of(text: &str) -> Option<&'static str> {
    let _ = text;
    None
}

impl<S: Store> Shared<S> {
    /// The answer to a client of this node's own socket asking for the
    /// document `name` of the quest `quest`.
    pub(super) async fn hypha(&self, quest: String, name: String) -> Reply {
        let asker = "a client".to_owned();
        self.document(asker, quest, name)
            .await
            .map(|hypha| Response::Hypha(Box::new(hypha)))
    }

    /// The document `name` of the quest `quest`, as `asker` asked this
    /// node for it, whichever way it asked.
    ///
    /// # Errors
    ///
    /// As [`Documents::asked`].
    pub(super) async fn document(
        &self,
        asker: String,
        quest: String,
        name: String,
    ) -> Result<Hypha, String> {
        Arc::clone(&self.documents).asked(asker, quest, name).await
    }
}
