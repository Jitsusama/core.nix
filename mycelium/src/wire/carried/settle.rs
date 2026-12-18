//! A settling asked: a session that was carried asks the machine it
//! left to let the trees its carry left there go now, and what that
//! machine says became of each.

use serde::{Deserialize, Deserializer, Serialize};

/// What a session asks of its own machine's node
/// ([`crate::wire::Request::Settle`]): that `machine`, which it was
/// carried from, let go the trees its carry left there, or the one
/// `tree` alone. It names no session: the node asks for the session
/// it reads asking, and for no other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settle {
    /// The machine the session was carried from.
    pub machine: String,
    /// The one tree to let go, as its path there; every tree the
    /// carry left where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<String>,
}

/// A settling asked of the machine a session left
/// ([`crate::wire::Request::SettleAsked`]): whose trees, which one
/// where the ask names one, and which machine asks, where the
/// session runs now. What is answered is the asked node's own
/// reading of its own carries and of where it sees the session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettleAsked {
    /// The session whose carry left the trees.
    pub session: String,
    /// The one tree to let go, as its path on the machine asked;
    /// every tree the carry left where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<String>,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl SettleAsked {
    /// The longest session an ask to settle may name, in bytes; a
    /// session's id is 36. What it gives: what a link's end and a
    /// node say and hand a program of an ask is bounded, whoever
    /// asks.
    pub const SESSION_MOST: usize = 128;

    /// The longest tree an ask to settle may name, in bytes: as long
    /// as a path may be.
    pub const TREE_MOST: usize = 4096;

    /// Whether an ask that names `session` and `tree` names a
    /// session, neither past its bound, and a tree only by its whole
    /// path, so nothing it names is read as an option nor from a
    /// folder of the reader's choosing.
    #[must_use]
    pub fn named_within(session: &str, tree: Option<&str>) -> bool {
        let whole = |tree: &str| tree.starts_with('/') && tree.len() <= Self::TREE_MOST;
        !session.is_empty() && session.len() <= Self::SESSION_MOST && tree.is_none_or(whole)
    }
}

/// What became of the trees a carry left, as the machine asked says
/// it ([`crate::wire::Response::Settled`]): each tree and each
/// temporary folder of its hypha its `pi-carry` spoke of, and how
/// many trees it let go.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settled {
    /// Each tree, in the order it was judged.
    pub trees: Vec<SettledTree>,
    /// Each temporary folder of the carry's hypha, the one in its
    /// scratch folder and one that lies apart from it alike, left
    /// out where it spoke of none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scratch: Vec<SettledScratch>,
    /// Each entry right in the scratch a carry left that its
    /// `pi-carry` spoke of, asked to take that scratch
    /// ([`super::SettleLanded`]), left out where it spoke of none.
    /// The scratch is taken where one row or more came and each
    /// says it was let go. Rows that can't be read, or more than
    /// [`Self::ROWS_MOST`], read as none said, whole, so nothing
    /// reads as a scratch taken that the rows don't say.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "rows_or_none"
    )]
    pub scratch_left: Vec<SettledScratch>,
    /// How many trees it let go.
    #[serde(rename = "let")]
    pub let_go: u64,
}

impl Settled {
    /// The most trees, and the most temporary folders, an answer a
    /// session is handed names: far more than a carry leaves.
    pub const ROWS_MOST: usize = 1024;

    /// The longest why an answer a session is handed gives of one
    /// tree or one folder, in bytes. The machine asked cuts each to
    /// 240 characters, which is no more.
    pub const WHY_MOST: usize = 1024;

    /// The longest word of what became of a tree or a folder an
    /// answer a session is handed says, in bytes, where it is a word
    /// from later ([`TreeDid::Later`], [`ScratchDid::Later`]): far
    /// more than a word of `pi-carry`'s runs to.
    pub const DID_MOST: usize = 64;

    /// Whether this says no more than a session is handed: the
    /// machine asked chooses what it says, and the session reads it
    /// as that machine's word of its own trees.
    #[must_use]
    pub fn said_within(&self) -> bool {
        let named = |path: &str, why: Option<&String>| {
            path.len() <= SettleAsked::TREE_MOST
                && why.is_none_or(|why| why.len() <= Self::WHY_MOST)
        };
        self.trees.len() <= Self::ROWS_MOST
            && self.scratch.len() <= Self::ROWS_MOST
            && self.scratch_left.len() <= Self::ROWS_MOST
            && (self.trees.iter()).all(SettledTree::said_within)
            && (self.trees.iter()).all(|tree| named(&tree.path, tree.why.as_ref()))
            && (self.scratch.iter().chain(&self.scratch_left))
                .all(|folder| folder.said_within() && named(&folder.path, folder.why.as_ref()))
    }

    /// Whether the rows say the scratch a carry left was taken: one
    /// entry of it or more, and each let go.
    #[must_use]
    pub fn scratch_taken(&self) -> bool {
        !self.scratch_left.is_empty()
            && (self.scratch_left.iter()).all(|entry| entry.did == ScratchDid::LetGo)
    }
}

/// The rows of a scratch left `said` hands, or none where they
/// can't be read as rows or are more than [`Settled::ROWS_MOST`].
fn rows_or_none<'de, D: Deserializer<'de>>(said: D) -> Result<Vec<SettledScratch>, D::Error> {
    let crate::wire::words::Word(said) = Deserialize::deserialize(said)?;
    let rows = serde_json::from_value::<Vec<SettledScratch>>(said).unwrap_or_default();
    Ok(if rows.len() > Settled::ROWS_MOST {
        Vec::new()
    } else {
        rows
    })
}

/// Whether a word from later of what became of a tree or a folder
/// is one an answer says: a word, no longer than
/// [`Settled::DID_MOST`], that holds no control character.
fn word_within(later: &str) -> bool {
    !later.is_empty() && later.len() <= Settled::DID_MOST && !later.chars().any(char::is_control)
}

/// What became of one tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettledTree {
    /// The tree, as the carry's done file names it.
    pub path: String,
    /// What became of it.
    pub did: TreeDid,
    /// Why it was kept, where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl SettledTree {
    /// Whether what became of it is said in a word of this build's,
    /// or in one from later within its bound.
    #[must_use]
    pub fn said_within(&self) -> bool {
        !matches!(&self.did, TreeDid::Later(later) if !word_within(later))
    }
}

/// What became of a tree, in `pi-carry`'s words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TreeDid {
    /// It was let go.
    #[serde(rename = "let go")]
    LetGo,
    /// It was gone already.
    Gone,
    /// It is no worktree to let go, and stays.
    Stays,
    /// It holds what the carry didn't take, or something stands in
    /// it, and was kept.
    Kept,
    /// A word this build doesn't know, which a later `pi-carry`
    /// says, kept as it was said. The tree is settled by the time
    /// the word is read, so the answer reads whole on it and whoever
    /// reads the answer next reads the word.
    #[serde(untagged)]
    Later(String),
}

/// What became of one temporary folder of a hypha, in its scratch
/// folder or apart from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettledScratch {
    /// The folder.
    pub path: String,
    /// What became of it.
    pub did: ScratchDid,
    /// How many bytes it held, where that was measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Why it stays, where it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl SettledScratch {
    /// Whether what became of it is said in a word of this build's,
    /// or in one from later within its bound.
    #[must_use]
    pub fn said_within(&self) -> bool {
        !matches!(&self.did, ScratchDid::Later(later) if !word_within(later))
    }
}

/// What became of a hypha's temporary folder, in `pi-carry`'s
/// words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScratchDid {
    /// It was removed.
    #[serde(rename = "let go")]
    LetGo,
    /// It would go, and was named and left for a settling after.
    Listed,
    /// It stays.
    Stays,
    /// A word this build doesn't know, which a later `pi-carry`
    /// says, kept as it was said, as a tree's is
    /// ([`TreeDid::Later`]).
    #[serde(untagged)]
    Later(String),
}
