//! The node's table of senses taken again as its file is rewritten:
//! the folder it lies in watched, and the file read again as a change
//! there names it, so a unit or source the person opens there is
//! served with no restart of the node.

use std::path::Path;
use std::sync::Arc;

use notify::Watcher as _;
use tokio::sync::{Notify, watch};

use super::{Sensing, Shared};
use crate::sense::Open;
use crate::store::Store;

/// The folder the table of senses lies in, watched for as long as
/// this is held, telling as its file is rewritten.
pub(super) struct Rewritten {
    told: Arc<Notify>,
    _watch: Option<notify::RecommendedWatcher>,
}

impl Rewritten {
    /// The folder `file` lies in watched, where there is one to watch
    /// ([`watched`]); with none, nothing is ever told.
    pub(super) fn watching(file: Option<&Path>) -> Self {
        let told = Arc::new(Notify::new());
        let watch = file.and_then(|file| watched(file, Arc::clone(&told)));
        Self {
            told,
            _watch: watch,
        }
    }
}

/// A watch of the folder `file` lies in, telling `moved` as a change
/// there names it, or names nothing, as one past what the system
/// kept does. None for a file of the Nix store, which nothing
/// rewrites, and none where the system makes no watch, which is said:
/// the table is then read only as the node starts.
fn watched(file: &Path, moved: Arc<Notify>) -> Option<notify::RecommendedWatcher> {
    if file.starts_with("/nix/store") {
        return None;
    }
    let (folder, name) = (file.parent()?, file.file_name()?.to_owned());
    let names_it = move |event: notify::Result<notify::Event>| {
        let paths = event.map(|event| event.paths).unwrap_or_default();
        if paths.is_empty() || paths.iter().any(|path| path.file_name() == Some(&name)) {
            moved.notify_one();
        }
    };
    let watching = crate::watching::watcher(names_it).and_then(|mut watch| {
        watch.watch(folder, notify::RecursiveMode::NonRecursive)?;
        Ok(watch)
    });
    watching
        .inspect_err(|error| {
            said!(
                "mycelium: {} is read only as the node starts, since its folder can't be \
                 watched: {error}",
                file.display()
            );
        })
        .ok()
}

impl Sensing {
    /// Takes `open` in place of the table read before, where it
    /// differs, telling whoever judges the node's receptors as the
    /// first opening does ([`Self::opened`]); and says whether it did.
    fn opened_again(&self, open: &Open) -> bool {
        let again = self.tray.opened_again(open);
        if again {
            self.serves_more.notify_one();
        }
        again
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// The table of senses read as the node starts, why it wasn't
    /// taken said, and the node's receptors judged.
    pub(super) fn table_first(&self) -> Open {
        let (open, why) = Open::read(self.sensing.file.as_deref(), &self.runs.declarers);
        if let Some(why) = why {
            said!("mycelium: {why}");
        }
        self.sensing.opened(&open);
        // A receptor held of a source the table says is served from
        // here on, and one that isn't held yet once they are judged
        // again, which the opening has asked for.
        self.said.receptors_moved();
        open
    }

    /// Waits on the next change of a cell's presence, `told`, or of the
    /// table's file, taking the table again in place of `open` as its
    /// file was rewritten; false once presences are no longer told.
    pub(super) async fn told_or_rewritten(
        &self,
        told: &mut watch::Receiver<u64>,
        rewritten: &Rewritten,
        open: &mut Open,
    ) -> bool {
        tokio::select! {
            changed = told.changed() => changed.is_ok(),
            () = rewritten.told.notified() => {
                self.table_again(open);
                true
            }
        }
    }

    /// Reads the table of senses again from its file, which was
    /// rewritten, and takes it in place of `open` where it differs,
    /// saying so, or why it isn't taken: one at fault shuts every unit
    /// as it does when the node starts. The node's receptors are judged
    /// again, as they are once it is first read.
    pub(super) fn table_again(&self, open: &mut Open) {
        let file = self.sensing.file.as_deref();
        let (again, why) = Open::read(file, &self.runs.declarers);
        if !self.sensing.opened_again(&again) {
            return;
        }
        match (why, file) {
            (Some(why), _) => said!("mycelium: {why}"),
            (None, Some(file)) => said!(
                "mycelium: {} was rewritten, so its table of senses is taken again",
                file.display()
            ),
            (None, None) => {}
        }
        *open = again;
        self.said.receptors_moved();
    }
}
