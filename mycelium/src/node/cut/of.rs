//! What a start's tree is cut of, as the word in its `zone` asks, and
//! the program a machine declares for each: a zone of a many-zoned
//! repository, by its `cut`, or a repository the machine has a
//! checkout of, by its `repository`.
//!
//! The word is judged here whatever node asked the start, so a
//! program run as the sessions' account is handed only a zone of
//! plain parts or a repository as a node spells one itself: no
//! asker's letters name an option, a path or a program to it.

use std::path::{Path, PathBuf};

use crate::declared::Trees;
use crate::wire::CutTree;

/// What a tree is cut of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) enum CutOf {
    /// A zone of a many-zoned repository, a path within its checkout,
    /// checked out in the tree.
    Zone(PathBuf),
    /// A repository the machine has a checkout of, as a start carries
    /// one ([`crate::sprout::carried`]).
    Repository(String),
}

impl CutOf {
    /// The tree called `name` that is cut of it, as a start's answer
    /// and the lines of its hold say one.
    pub(in crate::node) fn named(self, name: String) -> CutTree {
        match self {
            Self::Zone(zone) => CutTree::of_zone(name, zone),
            Self::Repository(spelled) => CutTree::of_repository(name, spelled),
        }
    }
}

/// What `asked`, the word in a start's `zone`, asks a tree be cut of:
/// a zone a cut may be given ([`super::is_a_zone`]), or a repository
/// as a start carries one ([`crate::sprout::is_carried`]), which holds
/// a colon and so is never a zone; none where it is neither.
pub(in crate::node) fn of(asked: &Path) -> Option<CutOf> {
    if super::is_a_zone(asked) {
        return Some(CutOf::Zone(asked.to_owned()));
    }
    let spelled = asked.to_str()?;
    crate::sprout::is_carried(asked).then(|| CutOf::Repository(spelled.to_owned()))
}

/// The program `trees` declares to cut a tree of `of`: its `cut` for
/// a zone, its `repository` for a repository, and none where the
/// machine declares none for that.
pub(in crate::node) fn program<'a>(trees: &'a Trees, of: &CutOf) -> Option<&'a Path> {
    match of {
        CutOf::Zone(_) => Some(trees.cut.as_path()),
        CutOf::Repository(_) => trees.repository.as_deref(),
    }
}

/// Whether `trees`, as a machine declares them or doesn't, cut a tree
/// of the repository a start carries as `spelled`.
pub(in crate::node) fn cuts_repository(trees: Option<&Trees>, spelled: &Path) -> bool {
    let of = of(spelled).filter(|of| matches!(of, CutOf::Repository(_)));
    trees
        .zip(of)
        .is_some_and(|(trees, of)| program(trees, &of).is_some())
}
