//! The realm's kit as a node carries it: the folder whose `bin` holds
//! the tools every machine in the realm has, checked once as the node
//! starts and put first on the path of what it starts, or refused and
//! put on the path of nothing.

use std::path::{Path, PathBuf};

/// The realm's kit as a node was given it, once checked
/// ([`crate::declared::kit_checked`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kit {
    /// Carried: its folder, resolved as it was checked, goes first on
    /// each path, so a link repointed since changes nothing.
    Carried(PathBuf),
    /// On the path of nothing the node starts, since an account but its
    /// declarers could change which kit it is or what its tools are, or it
    /// couldn't be read: what it was given as, and why.
    Refused {
        /// The folder as it was given.
        given: PathBuf,
        /// Why it is left off.
        why: String,
    },
}

impl Kit {
    /// The folder that goes first on each path, where it is carried.
    #[must_use]
    pub fn carried(&self) -> Option<&Path> {
        match self {
            Self::Carried(folder) => Some(folder),
            Self::Refused { .. } => None,
        }
    }

    /// The kit as the machine record says it: its tools where it is
    /// carried, and none, with why, where it is refused, so no need for a
    /// tool is met by a kit no session is given.
    #[must_use]
    pub fn said(&self) -> Option<crate::facts::Kit> {
        match self {
            Self::Carried(folder) => crate::facts::kit(folder),
            Self::Refused { given, why } => Some(crate::facts::Kit {
                path: given.display().to_string(),
                tools: Vec::new(),
                refused: Some(why.clone()),
                made: None,
            }),
        }
    }
}

/// The realm's kit given as `given`, as it is checked against
/// `declarers` as the node starts, which the node's log is told.
#[must_use]
pub fn as_a_node_starts(given: &Path, declarers: &[u32]) -> Kit {
    let checked = crate::declared::kit_checked(given, declarers);
    let said = crate::declared::kit_said_at_start(&checked);
    crate::lines::tell(&format!("mycelium: {said}"));
    checked
}
