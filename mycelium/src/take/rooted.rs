//! What nix holds for a node against its collection as it takes a
//! build of mycelium: the build its link named, as the build before,
//! and the build taken ([`pointed::BEFORE`], [`pointed::TAKEN`]).
//!
//! Both are moved only once a build has passed every check, the build
//! before first, so the build the node runs, where a root held it, is
//! never held by neither. A take that then isn't made puts both back
//! as they were, the build taken first and the other only once that is
//! back, for the same reason; where one can't be put back the log says
//! which stands as the take left it. Nix knows a root by the path it was asked to make it at, so
//! a root is never made under another name and moved into place: on a
//! node's first take nix would know nothing at the name it was moved
//! to.
//!
//! The build the link names may be one nix can't hold, in one of three
//! ways. Where it is the build this node took last, the root that
//! holds it is the one about to move to the build taken, so the take
//! is refused rather than leave the build the node runs, and would be
//! pointed back to, for nix to collect. Where the root of the build
//! before names it already, as a point-back leaves the build gone back
//! to, that root holds it still and stays, and the take goes on. Where
//! a hand pointed the link, nothing held it before either, and the
//! take goes on with no build held as the one before: what an older
//! take held as that is no build the link named.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{Given, pointed, said};

/// What nix's two roots beside a node's link named before a take moved
/// them.
pub(super) struct Were {
    /// What the root of the build before named, if there was one.
    before: Option<PathBuf>,
    /// What the root of the build taken last named, if there was one.
    taken: Option<PathBuf>,
}

impl Were {
    /// Puts both roots in `links` back as they were, for a take that
    /// isn't made after all: the root of the build taken last first,
    /// and the other only once that one is back. The take moved the
    /// root of the build before onto the build the node runs. Where
    /// a root held that build before the take, one of the two holds
    /// it at each step in this order, and still does where a root
    /// can't be put back, which the log says of each in its own
    /// words: the first leaves both as the take left them, the second
    /// itself alone. A build no root held, as one a hand pointed the
    /// link at, ends as it was found.
    pub(super) fn put_back(&self, links: &Path) {
        let (taken, before) = (links.join(pointed::TAKEN), links.join(pointed::BEFORE));
        let unmade = "isn't put back as it was before a take that wasn't made";
        if let Err(error) = pointed::put_back(links, pointed::TAKEN, self.taken.as_deref()) {
            said!(
                "mycelium: {} {unmade}, so it and {} stand as that take left them until one \
                 that is made moves them: {error}",
                taken.display(),
                before.display()
            );
            return;
        }
        if let Err(error) = pointed::put_back(links, pointed::BEFORE, self.before.as_deref()) {
            said!(
                "mycelium: {} {unmade}, and stands as that take left it until one that is \
                 made moves it; {} is back as it was: {error}",
                before.display(),
                taken.display()
            );
        }
    }
}

/// Has nix hold, against its collection, the build the node's link
/// names now, as the build before the one taken, and then the build at
/// `path`, as the one taken: in that order, so the build the node runs
/// is never held by neither. Answers what both roots named before.
///
/// # Errors
///
/// When nix can't hold the build at `path`, or can't hold the build
/// the link names where that is the build this node took last.
pub(super) async fn held(given: &Given, path: &Path) -> Result<Were, String> {
    let links = &given.links;
    let named_by = |root: &str| std::fs::read_link(links.join(root)).ok();
    let were = Were {
        before: named_by(pointed::BEFORE),
        taken: named_by(pointed::TAKEN),
    };
    if let Some(named) = pointed::named(links) {
        let root = links.join(pointed::BEFORE);
        if let Err(why) = said(&given.realise, &held_by(&root), &named, "hold").await {
            if were.taken.as_deref() == Some(named.as_path()) {
                return Err(format!(
                    "{why}; it is the build this node took last, and nothing else would hold \
                     it once another is taken, so {} isn't taken",
                    path.display()
                ));
            }
            // A link pointed by hand may name what nix can't hold.
            said!("mycelium: {why}; it is taken from all the same");
            // An older take's build is not the build before this one.
            if were.before.as_deref() != Some(named.as_path())
                && let Err(error) = pointed::put_back(links, pointed::BEFORE, None)
            {
                said!(
                    "mycelium: {} names an older build still: {error}",
                    root.display()
                );
            }
        }
    }
    let root = links.join(pointed::TAKEN);
    if let Err(why) = said(&given.realise, &held_by(&root), path, "hold").await {
        were.put_back(links);
        return Err(why);
    }
    Ok(were)
}

/// What nix's store is asked with to fetch a path and hold it by `root`.
pub(super) fn held_by(root: &Path) -> [&OsStr; 3] {
    [
        OsStr::new("--add-root"),
        root.as_os_str(),
        OsStr::new("--realise"),
    ]
}
