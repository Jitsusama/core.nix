//! What nix holds for a node against its collection as it takes a
//! build of mycelium: the build its link named, as the build before,
//! and the build taken ([`pointed::BEFORE`], [`pointed::TAKEN`]).
//!
//! Both are moved only once a build has passed every check, the build
//! before first, so the build the node runs is never held by neither.
//! A take that then isn't made puts both back as they were, the build
//! taken first and the other only once that is back, for the same
//! reason. Nix knows a root by the path it was asked to make it at, so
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
    /// root of the build before onto the build the node runs, which
    /// the other root held until the take moved it too, so in this
    /// order one of the two holds that build at each step, and still
    /// does where a root can't be put back.
    pub(super) fn put_back(&self, links: &Path) {
        let roots = [
            (pointed::TAKEN, &self.taken),
            (pointed::BEFORE, &self.before),
        ];
        for (name, was) in roots {
            if let Err(error) = pointed::put_back(links, name, was.as_deref()) {
                said!(
                    "mycelium: {} isn't put back as it was before a take that wasn't made, \
                     so what nix holds beside it is left as it stands: {error}",
                    links.join(name).display()
                );
                return;
            }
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
