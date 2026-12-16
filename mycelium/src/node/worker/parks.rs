//! The sessions parked on this machine, read once a change.

use std::path::Path;

use tokio::sync::mpsc;

use crate::node::Shared;
use crate::store::Store;

/// The reading of which sessions are parked here, as the node keeps
/// it.
#[derive(Default)]
pub(in crate::node) struct Parks;

/// A folder's watch, where it can be watched, and the word of each
/// change in it.
type Watched = (
    Option<notify::RecommendedWatcher>,
    mpsc::UnboundedReceiver<()>,
);

impl<S: Store> Shared<S> {
    /// Takes in that a park's marker moved: the sessions' watches
    /// are woken to be told how each stands now.
    pub(in crate::node) fn parks_moved(&self) {
        let Parks = &*self.parks;
        self.said.sessions_moved();
    }

    /// Watches the two folders the parks are read of, of what is
    /// `held` and of what is `parked`, as a node does as it starts.
    pub(in crate::node) fn watches_both(&self, held: &Path, parked: &Path) -> [Watched; 2] {
        let Parks = &*self.parks;
        [held, parked].map(|folder| match crate::hold::watch(folder) {
            Ok((watcher, changed)) => (Some(watcher), changed),
            Err(_) => (None, mpsc::unbounded_channel().1),
        })
    }
}
