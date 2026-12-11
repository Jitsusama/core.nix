//! The wait for a served folder that isn't there to be made, by one
//! watch of the nearest folder above it that is there.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use notify::Watcher;
use tokio::sync::mpsc;

use super::{ANEW_MOST, SETTLED_AFTER};

/// A watch of the nearest folder there above one that isn't, kept for
/// as long as that one is awaited.
struct Above {
    /// The folder watched.
    on: PathBuf,
    /// Which folder it was as the watch was made ([`which`]): one taken
    /// away and made again under the same name is another, which this
    /// watch may hear nothing of.
    was: Which,
    /// Told at each change in it.
    told: mpsc::UnboundedReceiver<()>,
    /// The watch, which lasts as long as this is kept.
    _watcher: notify::RecommendedWatcher,
}

impl Above {
    /// A watch of `on`, or none where it can't be watched.
    fn watching(on: &Path) -> Option<Self> {
        let was = which(on)?;
        let (tell, told) = mpsc::unbounded_channel();
        let mut watcher = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
            // Nothing hears this once the watch is let go.
            let _ = tell.send(());
        })
        .ok()?;
        watcher
            .watch(on, notify::RecursiveMode::NonRecursive)
            .ok()?;
        Some(Self {
            on: on.to_owned(),
            was,
            told,
            _watcher: watcher,
        })
    }

    /// Whether this watches `nearest` as it is now.
    fn watches(&self, nearest: Option<&Path>) -> bool {
        nearest == Some(self.on.as_path()) && which(&self.on) == Some(self.was)
    }
}

/// Which folder one is: its device and number, and when it was made
/// where the system says, since a number freed by a folder taken away
/// may be given to the next one made.
type Which = (u64, u64, Option<std::time::SystemTime>);

/// Which folder `folder` is, where it can be looked at.
fn which(folder: &Path) -> Option<Which> {
    use std::os::unix::fs::MetadataExt as _;
    let about = fs::metadata(folder).ok()?;
    Some((about.dev(), about.ino(), about.created().ok()))
}

/// Waits until `folder`, which couldn't be watched, may be. Where it
/// isn't there it waits until it is, by ONE watch of the nearest folder
/// above it that is there, kept through every change there that didn't
/// make it, and made anew only where a nearer folder has been made or
/// the one watched is no longer the nearest, or the same: a folder made
/// after the node started, as the steer inboxes are at pi's first
/// steer, is watched as soon as it's there, and one no program ever
/// makes costs one watch for as long as its kind is served. Each
/// `after` with nothing said it looks again, by that watch where it
/// still watches: a folder mounted over the one watched, or one left
/// behind as a folder above it was renamed, says nothing to its watch,
/// and is found so within `after`. Until 11 December 2026 each wait
/// made its watch anew, at each change above and each `after` with
/// none, for as long as the node ran. Where it is there and can't be
/// watched, or no folder above it can be, it waits `after`, as nothing
/// says sooner that it may be. So it does once it has made its watch
/// anew [`ANEW_MOST`] times with no `after` of quiet between: what is
/// above then reads as another folder at each look, as one a program
/// swaps for another over and over does, and until 11 December 2026
/// each such look made a watcher and went back with nothing awaited,
/// on the node's one thread.
pub(super) async fn made_or_after(folder: &Path, after: Duration) {
    if folder.exists() {
        tokio::time::sleep(after).await;
        return;
    }
    let mut above: Option<Above> = None;
    let mut anew = 0;
    loop {
        let nearest = folder.ancestors().skip(1).find(|one| one.is_dir());
        if !above.as_ref().is_some_and(|kept| kept.watches(nearest)) {
            if anew == ANEW_MOST {
                break;
            }
            anew += 1;
            above = nearest.and_then(Above::watching);
            if above.is_some() {
                // Looked at again: a folder made while the watch was
                // being set up said nothing to it. Whatever else the
                // node's thread has to do runs first.
                tokio::task::yield_now().await;
                continue;
            }
        }
        // No folder above can be watched.
        let Some(kept) = above.as_mut() else {
            break;
        };
        if folder.exists() {
            return;
        }
        match tokio::time::timeout(after, kept.told.recv()).await {
            // Nothing said for `after`: looked at again all the same,
            // by the watch kept where it still watches, since a
            // folder mounted over or left behind says nothing to it.
            Err(_) => {
                anew = 0;
                continue;
            }
            // The watch ended by itself, so nothing says what is
            // made.
            Ok(None) => break,
            Ok(Some(())) => {}
        }
        // A burst of changes is looked at once.
        tokio::time::sleep(SETTLED_AFTER).await;
        while kept.told.try_recv().is_ok() {}
    }
    // Nothing says sooner that it may be watched, unless it was made
    // meanwhile.
    if !folder.exists() {
        tokio::time::sleep(after).await;
    }
}
