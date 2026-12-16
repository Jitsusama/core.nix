//! The ground a feeding is said on: why the node fed its cell what
//! it did, said on the feeding's first line in the node's own words.

use std::fmt;

use super::{Asked, Claimant, Fed, Item, Named};
use crate::stimuli::Desk;

/// Why a cell was fed an item, as its feeding's first line says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ground {
    /// The cell's quest claims the item by its README.
    Claimed {
        /// That quest.
        quest: String,
    },
    /// A desk of the person's table names the change's author.
    Arranged {
        /// The desk's quest.
        desk: String,
        /// The author, as the table names it, never as a receptor
        /// wrote it.
        author: String,
    },
    /// No desk names the change's author, so the desk for the rest
    /// is fed it.
    Unarranged,
}

impl Ground {
    /// The ground `fed` is said on to the cell claiming its item: the
    /// least by name of the quests of that cell's, of `claimants`, that
    /// claim it in `realm`.
    #[must_use]
    pub fn claimed(claimants: &[Claimant], fed: &Fed, realm: &str) -> Self {
        let quest = (claimants.iter())
            .filter(|cell| cell.address == fed.cell && cell.claims(&fed.item, realm))
            .map(|cell| cell.quest.clone())
            .min()
            .unwrap_or_default();
        Self::Claimed { quest }
    }

    /// `words` below the line saying this ground.
    #[must_use]
    pub fn heads(&self, words: &str) -> String {
        format!("ground: {self}\n{words}")
    }
}

impl fmt::Display for Ground {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Claimed { quest } => write!(to, "claimed by {quest}"),
            Self::Arranged { desk, author } => {
                write!(
                    to,
                    "arranged, desk {desk}, author {author} as the table names"
                )
            }
            Self::Unarranged => to.write_str("unarranged, fed to the desk for the rest"),
        }
    }
}

/// The desks of `desks` that hold `item`, each with the ground it is
/// held on: a change its receptor said an author of is held by each
/// desk for its reason and repository that names that author, with
/// the author as it names them, or, where none does, by the desk for
/// the rest. Any other item is held by none, and so is a change asked
/// of the person through a team alone, since a desk acts on what is
/// asked of the person by name, and a team's ask is the team's.
pub(super) fn holding<'a>(desks: &'a [Desk], item: &Item) -> Vec<(&'a Desk, Ground)> {
    let (Some(by), Named::Change(repo, _)) = (item.by(), item.named()) else {
        return Vec::new();
    };
    if matches!(item.asked(), Some(Asked::Through(_))) {
        return Vec::new();
    }
    let reason = item.reason();
    let its = |desk: &&Desk| desk.reason() == reason && desk.within(&repo);
    let arranged: Vec<_> = (desks.iter().filter(its))
        .filter_map(|desk| {
            let author = desk.named(by)?.to_owned();
            let quest = desk.quest().to_owned();
            Some((
                desk,
                Ground::Arranged {
                    desk: quest,
                    author,
                },
            ))
        })
        .collect();
    if !arranged.is_empty() {
        return arranged;
    }
    (desks.iter().filter(its))
        .filter(|desk| desk.rest())
        .map(|desk| (desk, Ground::Unarranged))
        .collect()
}
