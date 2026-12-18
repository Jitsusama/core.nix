//! Whether a carry would land, asked before its session quits: what
//! a session asks of its own node, what the end of a link hands the
//! node of the machine the carry is bound for, and what that node
//! answers. Nothing is carried and nothing changes there: the answer
//! is that machine's word of its own trees as they stand.

use serde::{Deserialize, Serialize};

use crate::placement::FenceKind;

/// Whether `id`, a quest's or a session's, is one an ask may name:
/// some bytes, at most [`Lands::ID_MOST`], none a control character
/// or a space, and no `-` first, so a program handed it reads it as
/// no option.
fn id_within(id: &str) -> bool {
    let plain = !id
        .chars()
        .any(|one| one.is_control() || one.is_whitespace());
    !id.is_empty() && id.len() <= Lands::ID_MOST && !id.starts_with('-') && plain
}

/// What a session asks of its own machine's node
/// ([`crate::wire::Request::Lands`]): whether the carry of its quest
/// to `machine`, with these trees, would land there. It names no
/// session and no fence: the node asks for the session it reads
/// asking, in the fence it reads that session to run in, and a word
/// of either is read past. Refused whole where `machine` is none or
/// past [`Lands::MACHINE_MOST`] bytes, `quest` is none or past
/// [`Lands::ID_MOST`], or the trees are past theirs
/// ([`Tree::all_within`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lands {
    /// The machine the carry is bound for.
    pub machine: String,
    /// The quest carried.
    pub quest: String,
    /// Each tree the carry would bring.
    pub trees: Vec<Tree>,
}

impl Lands {
    /// The longest machine an ask may name, in bytes: as long as a
    /// host's name may be.
    pub const MACHINE_MOST: usize = 253;

    /// The longest quest or session an ask may name, in bytes; a
    /// session's id is 36.
    pub const ID_MOST: usize = 128;

    /// The most trees an ask may name: far more than a carry brings.
    pub const TREES_MOST: usize = 64;

    /// The most bytes the words of an ask's trees may come to
    /// between them, so the ask crosses a link as one frame.
    pub const SAID_MOST: usize = 192 * 1024;

    /// Whether this names a machine, a quest and trees, none past
    /// its bound.
    #[must_use]
    pub fn within(&self) -> bool {
        let plain = !(self.machine.chars()).any(|one| one.is_control() || one.is_whitespace());
        let named = !self.machine.is_empty() && self.machine.len() <= Self::MACHINE_MOST;
        named && plain && id_within(&self.quest) && Tree::all_within(&self.trees)
    }
}

/// One tree a carry would bring, as its session's harness says it.
/// Refused where its `path` doesn't open `~/`, climbs with `..` or
/// is past [`Tree::PATH_MOST`] bytes; its `origin` is none or past
/// [`Tree::ORIGIN_MOST`]; its `branch` is none or past
/// [`Tree::BRANCH_MOST`]; its `head` is not [`Tree::HEAD_LEAST`] to
/// [`Tree::HEAD_MOST`] hex digits; or any of the three opens with
/// `-` or holds a control character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    /// Where it lies under home, the same on both machines.
    pub path: String,
    /// The address of the origin it was cloned from.
    pub origin: String,
    /// The branch it is on.
    pub branch: String,
    /// The commit that branch is at, as its whole hex.
    pub head: String,
    /// Whether it holds changes no commit has, left out where clean.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub uncommitted: bool,
    /// Whether the session carried made it, left out where not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own: bool,
}

impl Tree {
    /// The longest path of a tree, in bytes: as long as a path may
    /// be.
    pub const PATH_MOST: usize = 4096;

    /// The longest address of an origin, in bytes.
    pub const ORIGIN_MOST: usize = 2048;

    /// The longest name of a branch, in bytes: as long as a file's
    /// name may be.
    pub const BRANCH_MOST: usize = 255;

    /// The fewest hex digits of a head: a whole SHA-1.
    pub const HEAD_LEAST: usize = 40;

    /// The most hex digits of a head: a whole SHA-256.
    pub const HEAD_MOST: usize = 64;

    /// Whether this tree's words are each within their bound, so the
    /// program handed them reads none as an option and none from a
    /// folder outside home.
    #[must_use]
    pub fn within(&self) -> bool {
        let word = |said: &str, most: usize| {
            !said.is_empty()
                && said.len() <= most
                && !said.starts_with('-')
                && !said.chars().any(char::is_control)
        };
        let under_home = self
            .path
            .strip_prefix("~/")
            .is_some_and(|under| !under.is_empty() && !under.split('/').any(|part| part == ".."));
        let whole = (Self::HEAD_LEAST..=Self::HEAD_MOST).contains(&self.head.len())
            && self.head.bytes().all(|one| one.is_ascii_hexdigit());
        under_home
            && word(&self.path, Self::PATH_MOST)
            && word(&self.origin, Self::ORIGIN_MOST)
            && word(&self.branch, Self::BRANCH_MOST)
            && whole
    }

    /// Whether `trees` are no more than an ask may name
    /// ([`Lands::TREES_MOST`]), each within its bounds, and their
    /// words no more between them than [`Lands::SAID_MOST`] bytes.
    #[must_use]
    pub fn all_within(trees: &[Self]) -> bool {
        let said =
            |tree: &Self| tree.path.len() + tree.origin.len() + tree.branch.len() + tree.head.len();
        trees.len() <= Lands::TREES_MOST
            && trees.iter().all(Self::within)
            && trees.iter().map(said).sum::<usize>() <= Lands::SAID_MOST
    }
}

/// Whether a carry would land, asked of the machine it is bound for
/// ([`crate::wire::Request::LandsAsked`]): whose session, of which
/// quest, with which trees, and which machine asks. What is answered
/// is the asked node's own reading of its own trees. Refused whole
/// where `session` or `quest` is none or past [`Lands::ID_MOST`]
/// bytes, or the trees are past theirs ([`Tree::all_within`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandsAsked {
    /// The session that would be carried.
    pub session: String,
    /// The quest carried.
    pub quest: String,
    /// The fence the node of the machine that asks reads the session
    /// to run in, left out for none: that node's own word, never the
    /// session's. A word that is neither fence is refused, never
    /// read as none ([`a_fence`]).
    #[serde(
        default,
        deserialize_with = "a_fence",
        skip_serializing_if = "Option::is_none"
    )]
    pub fence: Option<FenceKind>,
    /// Each tree the carry would bring.
    pub trees: Vec<Tree>,
    /// The machine that asks, as the end of its link with this one
    /// says; absent where a client asks, which is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

impl LandsAsked {
    /// Whether this names a session, a quest and trees, none past
    /// its bound.
    #[must_use]
    pub fn within(&self) -> bool {
        id_within(&self.session) && id_within(&self.quest) && Tree::all_within(&self.trees)
    }
}

/// Reads a fence that is said: one of the two, or no ask at all.
/// None is said by leaving the key out alone, so a key said as
/// nothing is refused with every other word that is neither fence,
/// and no misshapen word loosens the fence a program runs in.
fn a_fence<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<FenceKind>, D::Error> {
    FenceKind::deserialize(said).map(Some)
}

/// What the machine a carry is bound for says of whether it would
/// land ([`crate::wire::Response::WouldLand`]): each thing that
/// would refuse it, in that machine's words, and how many of the
/// trees asked of it could tell nothing of. Only one that says no
/// refusal and counts no tree says the carry would land: a count is
/// no yes for the trees counted, and names none of them. Handed on
/// only where it says at most [`WouldLand::REFUSALS_MOST`] refusals,
/// each of some bytes and fewer than [`WouldLand::REFUSAL_UNDER`],
/// and counts no more trees than an ask may name
/// ([`Lands::TREES_MOST`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WouldLand {
    /// Each refusal: the machine and the tree's place first, what
    /// would let it land last.
    pub refusals: Vec<String>,
    /// How many of the trees asked of that machine could tell
    /// nothing of, left out where none.
    #[serde(default, skip_serializing_if = "is_none")]
    pub unjudged: u64,
}

impl WouldLand {
    /// The most refusals an answer says.
    pub const REFUSALS_MOST: usize = 64;

    /// What each refusal is shorter than, in bytes.
    pub const REFUSAL_UNDER: usize = 240;

    /// What follows the machine in every line that is no answer.
    const CANNOT: &str = " can't say whether this carry would land: ";

    /// What every line that is no answer says: that `machine` can't
    /// say, and `why` last. An asker reads a line that opens so as
    /// no word of the carry, never as a refusal of it, and carries
    /// on as it would have with no ask.
    #[must_use]
    pub fn unsaid(machine: &str, why: &str) -> String {
        format!("{machine}{}{why}", Self::CANNOT)
    }

    /// Whether `line` is one that is no answer, as [`Self::unsaid`]
    /// says it of some machine: a node's own, or one a link said for
    /// it.
    #[must_use]
    pub fn is_unsaid(line: &str) -> bool {
        line.contains(Self::CANNOT)
    }

    /// Whether this says no more than a session is handed: the
    /// machine asked chooses what it says, and the session reads it
    /// as that machine's word of its own trees.
    #[must_use]
    pub fn said_within(&self) -> bool {
        let one = |said: &String| !said.is_empty() && said.len() < Self::REFUSAL_UNDER;
        let counted = usize::try_from(self.unjudged).is_ok_and(|trees| trees <= Lands::TREES_MOST);
        self.refusals.len() <= Self::REFUSALS_MOST && self.refusals.iter().all(one) && counted
    }
}

/// Whether `count` is nought, and so left out.
fn is_none<T: Default + PartialEq>(count: &T) -> bool {
    *count == T::default()
}
