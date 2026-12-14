//! The realm's kit as a node carries it: the folder whose `bin` holds
//! the tools every machine in the realm has, checked once as the node
//! starts and put first on the path of what it starts, or refused and
//! put on the path of nothing.
//!
//! A run is given the folder checked. A session the node holds
//! outlives what its machine is laid with, so its holder is told the
//! kit by the path the node was given it by ([`Kit::for_a_hold`]):
//! where that is a link, the session's path follows it, and what is
//! laid behind the link later is what the session finds.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the node's log was told that the path a kit is followed by
/// can't be read, shared by every copy of that kit, so the log says
/// so once for each stretch it can't be read in. It is what was said
/// and no part of which kit this is, so each is equal to any other.
#[derive(Debug, Clone, Default)]
pub struct Lost(Arc<AtomicBool>);

impl PartialEq for Lost {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Lost {}

/// The realm's kit as a node was given it, once checked
/// ([`crate::declared::kit_checked`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kit {
    /// Carried: its folder, resolved as it was checked, goes first on
    /// each path, so a link repointed since changes nothing.
    Carried(PathBuf),
    /// Carried, and followed by each hold ([`Kit::following`]): a run
    /// is given `folder` as one carried is, and a hold the path the
    /// node was given the kit by.
    Followed {
        /// The path the node was given it by.
        given: PathBuf,
        /// The folder that resolved to as it was checked.
        folder: PathBuf,
        /// Whether the log was told `given` can't be read.
        lost: Lost,
    },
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
            Self::Carried(folder) | Self::Followed { folder, .. } => Some(folder),
            Self::Refused { .. } => None,
        }
    }

    /// The kit as the machine record says it: its tools where it is
    /// carried, and none, with why, where it is refused, so no need for a
    /// tool is met by a kit no session is given.
    #[must_use]
    pub fn said(&self) -> Option<crate::facts::Kit> {
        match self {
            Self::Carried(folder) | Self::Followed { folder, .. } => crate::facts::kit(folder),
            Self::Refused { given, why } => Some(crate::facts::Kit {
                path: given.display().to_string(),
                tools: Vec::new(),
                refused: Some(why.clone()),
                made: None,
            }),
        }
    }

    /// This kit, followed by each hold where it is carried, and as it
    /// is where it is refused. `given` is the path the node was given
    /// it by, which its check found no account but its declarers
    /// could repoint.
    #[must_use]
    pub fn following(self, given: &Path) -> Self {
        match self {
            Self::Carried(folder) => Self::Followed {
                given: given.to_owned(),
                folder,
                lost: Lost::default(),
            },
            other => other,
        }
    }

    /// The kit a hold started now is told, which goes first on its
    /// session's path: the folder a kit only carried was checked as,
    /// and the path one followed was given by where that reads now,
    /// so the session finds whatever is laid behind a link there for
    /// as long as it is held. What that path leads to by then is
    /// checked by nobody until the node starts again. Where it can't
    /// be read, this hold is told the folder checked and keeps it,
    /// and the node's log says so, once until it reads again.
    #[must_use]
    pub fn for_a_hold(&self) -> Option<&Path> {
        let Self::Followed {
            given,
            folder,
            lost,
        } = self
        else {
            return self.carried();
        };
        match fs::canonicalize(given) {
            Ok(_) => {
                lost.0.store(false, Ordering::SeqCst);
                Some(given)
            }
            Err(why) => {
                if !lost.0.swap(true, Ordering::SeqCst) {
                    said!(
                        "holds are told the realm's kit as the folder checked, {:?}, since \
                         {:?}, the path this node was given it by, can't be read ({why}); \
                         each hold started once it reads follows it again",
                        folder.display(),
                        given.display()
                    );
                }
                Some(folder)
            }
        }
    }
}

/// The realm's kit given as `given`, as it is checked against
/// `declarers` as the node starts, which the node's log is told, to
/// be followed by each hold the node starts where it is carried.
#[must_use]
pub fn as_a_node_starts(given: &Path, declarers: &[u32]) -> Kit {
    let checked = crate::declared::kit_checked(given, declarers);
    let said = crate::declared::kit_said_at_start(&checked);
    crate::lines::tell(&format!("mycelium: {said}"));
    checked.following(given)
}
