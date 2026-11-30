//! Asking the harness's own unit to move the harness's profile to a
//! build.
//!
//! The profile is root's, so the node moves nothing itself. It writes
//! the build's store path, one line, as the file `node-harness` in the
//! folder of asks, which is the node's account's alone: beside it under
//! a name starting with a dot, then moved into its place, since the unit
//! reads no name starting with a dot and so never a file half written.
//! The system's path unit there checks the path again, as root, and
//! moves the profile `node-harness` to it, or refuses, saying why in its
//! own journal; either way it takes the ask away once read.
//!
//! The node answers once the profile resolves to the build, which a
//! watch of the profiles' folder tells it. At [`TAKEN_WITHIN`] it
//! refuses instead, saying which it found: an ask nothing read, which it
//! takes away, or an ask read with the profile left where it was, which
//! is the unit's refusal.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::mpsc;

/// The profile's name among the profiles, and the ask's among the asks.
pub const NAME: &str = "node-harness";

/// How long the unit has to move the profile before the ask is refused.
pub const TAKEN_WITHIN: Duration = Duration::from_secs(60);

/// Where the harness's unit is asked, and the profiles it moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The folder of asks, the node's account's alone.
    pub asks: PathBuf,
    /// The folder of profiles, where `node-harness` names the harness.
    pub profiles: PathBuf,
}

impl Places {
    /// Where the system keeps each.
    #[must_use]
    pub fn here() -> Self {
        Self {
            asks: "/var/lib/node-harness/ask".into(),
            profiles: "/nix/var/nix/profiles".into(),
        }
    }
}

/// Asks the harness's unit to move the profile to `path`, and waits
/// until it has.
///
/// # Errors
///
/// When the ask can't be written, or the profile doesn't resolve to
/// `path` within [`TAKEN_WITHIN`], saying which was found.
pub async fn ask(places: &Places, path: &Path) -> Result<(), String> {
    // Watched before the ask is written, so a move at once is heard.
    let (heard, mut moved) = mpsc::unbounded_channel();
    let _watching = watch(&places.profiles, heard);
    write(places, path)?;
    taken(places, path, &mut moved, TAKEN_WITHIN).await
}

/// A watch of `profiles` telling `heard` each time something there is
/// made, moved or removed, for as long as what it answers is kept; none
/// where the folder can't be watched, and then only the wait's end reads
/// the profile.
fn watch(profiles: &Path, heard: mpsc::UnboundedSender<()>) -> Option<notify::RecommendedWatcher> {
    use notify::Watcher as _;
    let mut watcher = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
        // Nothing hears this once the wait has ended.
        let _ = heard.send(());
    })
    .ok()?;
    watcher
        .watch(profiles, notify::RecursiveMode::NonRecursive)
        .ok()?;
    Some(watcher)
}

/// Writes the ask for `path` into the folder of asks: beside its name
/// under one the unit doesn't read, then moved into its place.
///
/// # Errors
///
/// When it can't be written there.
pub fn write(places: &Places, path: &Path) -> Result<(), String> {
    let (beside, ask) = (
        places.asks.join(format!(".{NAME}.new")),
        places.asks.join(NAME),
    );
    std::fs::write(&beside, format!("{}\n", path.display()))
        .and_then(|()| std::fs::rename(&beside, &ask))
        .map_err(|error| {
            format!(
                "the harness's unit can't be asked at {}: {error}",
                ask.display()
            )
        })
}

/// Waits until the profile resolves to `path`, looking again each time
/// `moved` says the profiles did, for at most `within`.
///
/// # Errors
///
/// When it doesn't by then: with the ask still there, nothing read it,
/// and it is taken away; with the ask gone, the unit read it and left
/// the profile where it was, which is its refusal.
pub async fn taken(
    places: &Places,
    path: &Path,
    moved: &mut mpsc::UnboundedReceiver<()>,
    within: Duration,
) -> Result<(), String> {
    let resolved = async {
        while !resolves(places, path) {
            if moved.recv().await.is_none() {
                // With no watch, only the wait's end reads the profile.
                std::future::pending::<()>().await;
            }
        }
    };
    if tokio::time::timeout(within, resolved).await.is_ok() || resolves(places, path) {
        return Ok(());
    }
    let ask = places.asks.join(NAME);
    let names = std::fs::read_link(places.profiles.join(NAME)).map_or_else(
        |_| "no harness".to_owned(),
        |target| target.display().to_string(),
    );
    if ask.exists() {
        // Taken away, so a unit that wakes later moves nothing unasked.
        let _ = std::fs::remove_file(&ask);
        return Err(format!(
            "nothing read the ask at {} within {within:?}, so the harness still names {names} \
             and the ask is taken away: is the unit that takes asks, node-harness-take, there?",
            ask.display()
        ));
    }
    Err(format!(
        "the harness's unit read the ask and left the harness naming {names}, so it refused \
         {}: its journal says why, as `node-harness-take: refused`",
        path.display()
    ))
}

/// Whether the profile names `path`, itself or through the links
/// between.
fn resolves(places: &Places, path: &Path) -> bool {
    let profile = places.profiles.join(NAME);
    std::fs::read_link(&profile).is_ok_and(|target| target == path)
        || std::fs::canonicalize(&profile)
            .is_ok_and(|target| std::fs::canonicalize(path).is_ok_and(|path| path == target))
}
