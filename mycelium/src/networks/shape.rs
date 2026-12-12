//! What a network is for, which says where it comes from and where the
//! tree draws it.

use serde::Serialize;

/// What a network is for, which says where it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// Cells tied by their work now, across whatever quests they descend
    /// from, as the realm's ties weave them (`woven`).
    Ties,
    /// An orchestrator and every session on a quest below it.
    Orchestration,
    /// A quest two cells or more work on.
    Project,
    /// A repository its cells work in.
    Repository,
    /// A work tree two cells or more held at once, while one still does.
    Tree,
    /// A folder two cells or more shared at once, each in its own copy,
    /// while one still does.
    Files,
    /// A group its cells named and joined.
    Group,
    /// The realm's machines.
    Machines,
    /// An outside source the realm's receptors sense, such as Slack.
    Outside,
}

impl Shape {
    /// Each, in the order the tree draws them.
    pub const EACH: [Self; 9] = [
        Self::Ties,
        Self::Orchestration,
        Self::Project,
        Self::Repository,
        Self::Tree,
        Self::Files,
        Self::Group,
        Self::Machines,
        Self::Outside,
    ];

    /// The shape a network's name says, as a group's or a tree's
    /// (`tree.<repo>:<branch>`), or none for a peer's own address.
    pub(super) fn of_group(group: &str) -> Option<Self> {
        match group.split_once('.').map_or(group, |(first, _)| first) {
            "peer" => None,
            // A network of ties is the node's weaving, never a group's
            // name, so a group called `ties.kite` is a group.
            "orchestration" => Some(Self::Orchestration),
            "quest" => Some(Self::Project),
            "repo" => Some(Self::Repository),
            "tree" => Some(Self::Tree),
            // A folder's name holds its key's colon, which no group's can,
            // so a group called `files` or `files.sync` is a group.
            _ => Some(Self::Group),
        }
    }
}
