//! The node's own link to the mycelium it runs, and what it named before.
//!
//! The node's unit starts `links/mycelium/bin/mycelium` where that link
//! resolves into the store, and the image's own mycelium otherwise. A
//! take points the link at a new build: a sibling link is written, then
//! moved over it, so the unit never reads a link half made. Before it is
//! pointed, what it named is recorded beside it as `links/mycelium.was`,
//! with the build taken and how many times a node has started on it, so
//! a build that can't stand is pointed back ([`super::started`]).

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The link's name in the folder of links.
pub const LINK: &str = "mycelium";

/// The record's name beside it.
const WAS: &str = "mycelium.was";

/// The sibling a new link is written as before it is moved over the
/// link.
const NEXT: &str = ".mycelium.new";

/// What a link named before a take pointed it, and what the take
/// pointed it at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Was {
    /// What the link named before, or none where there was no link, as
    /// on a machine still running its image's own mycelium.
    pub was: Option<PathBuf>,
    /// The build the take pointed it at.
    pub path: PathBuf,
    /// How many times a node has started with this record there.
    pub starts: u32,
}

/// The record beside the link in `links`, or none where no take waits to
/// be proved.
///
/// # Errors
///
/// When a record is there and can't be read as one.
pub fn read(links: &Path) -> Result<Option<Was>, String> {
    let file = links.join(WAS);
    let said = match std::fs::read_to_string(&file) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{} can't be read: {error}", file.display())),
    };
    serde_json::from_str(&said)
        .map(Some)
        .map_err(|error| format!("{} holds no record of a take: {error}", file.display()))
}

/// Points the link in `links` at `path`, recording what it named before.
///
/// # Errors
///
/// When the record can't be written or the link can't be moved; a record
/// written is then left, and the link names what it did.
pub fn point(links: &Path, path: &Path) -> io::Result<()> {
    std::fs::create_dir_all(links)?;
    let was = Was {
        was: std::fs::read_link(links.join(LINK)).ok(),
        path: path.to_owned(),
        starts: 0,
    };
    write(links, &was)?;
    swap(links, path)
}

/// Counts one more start in the record in `links`, which is `was` as
/// last read.
///
/// # Errors
///
/// When the record can't be written.
pub fn count(links: &Path, was: &Was) -> io::Result<()> {
    let counted = Was {
        starts: was.starts.saturating_add(1),
        ..was.clone()
    };
    write(links, &counted)
}

/// Lets the record in `links` go, as the build taken has proved itself.
///
/// # Errors
///
/// When the record can't be removed.
pub fn proven(links: &Path) -> io::Result<()> {
    std::fs::remove_file(links.join(WAS))
}

/// Points the link in `links` back at what `was` says it named, or
/// takes the link away where it named nothing, then lets the record go.
///
/// # Errors
///
/// When the link can't be moved or the record can't be removed.
pub fn back(links: &Path, was: &Was) -> io::Result<()> {
    match &was.was {
        Some(before) => swap(links, before)?,
        None => gone(&links.join(LINK))?,
    }
    proven(links)
}

/// Writes `was` as the record in `links`, whole: beside it, then moved
/// into its place.
fn write(links: &Path, was: &Was) -> io::Result<()> {
    let said = serde_json::to_vec(was).map_err(io::Error::other)?;
    let beside = links.join(format!("{WAS}.new"));
    std::fs::write(&beside, said)?;
    std::fs::rename(&beside, links.join(WAS))
}

/// Makes the link in `links` name `target`: a sibling link written,
/// then moved over it.
fn swap(links: &Path, target: &Path) -> io::Result<()> {
    let next = links.join(NEXT);
    gone(&next)?;
    std::os::unix::fs::symlink(target, &next)?;
    std::fs::rename(&next, links.join(LINK))
}

/// Removes `file`, which may not be there.
fn gone(file: &Path) -> io::Result<()> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
