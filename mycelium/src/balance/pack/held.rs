//! What a watch holds of the pack's verdict, as every line a
//! follower keeps says it, and which of its readings it counts as
//! saying the same.

use serde::{Deserialize, Serialize};

use super::{Pack, Said, Verdict};

/// Whether `pack` says one fewer of a machine that holds no session:
/// one that would be stopped where it stands, nothing moved off it.
pub(super) fn stops_where_it_stands(pack: &Pack) -> bool {
    let fewer = pack.verdict == Some(Verdict::OneFewer);
    fewer && pack.emptiest.as_ref().is_some_and(|one| one.sessions == 0)
}

/// Whether an earlier reading, `one`, said what the newest, `said`,
/// says, as a watch counts its readings: the same verdict of the
/// same machines weighed and saying, the same machine to go first.
/// Where the newest says one fewer of a machine that holds no
/// session (`alone`), any that said one fewer of that machine is
/// the same, whatever was weighed beside it then and whether it
/// held sessions then: each said in its own minute that the rest
/// carry their work without it, the newest says so of the machines
/// there are now, and nothing lands anywhere when it goes. On a
/// realm whose machines change every few minutes a watch held to
/// one list never had its eight readings, and stopped nothing. One
/// fewer of a machine that holds sessions is held to the list
/// still, since its sessions land on the rest.
pub(super) fn same(one: Option<&Said>, said: Option<&Said>, alone: bool) -> bool {
    let (Some(one), Some(said)) = (one, said) else {
        return false;
    };
    one == said || (alone && one.0 == said.0 && one.2 == said.2)
}

/// What a watch holds of the verdict, said in every line a follower
/// keeps: so whatever acts on it moves on no one minute's word, and
/// tells a watch that holds nothing from no watch at all. One with a
/// part this build doesn't know isn't read, so reads as none held: a
/// later build may have said more of what it holds than this one
/// would act on rightly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerdictHeld {
    /// The verdict held, none where none is: the one its reading says
    /// ([`super::Verdicts::take`]).
    pub verdict: Option<Verdict>,
    /// The machine that would go first, where one fewer is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// In how many of the last readings its reading's verdict was said
    /// as it says it: none where it says none.
    pub readings: usize,
    /// How many readings this watch has taken since its count began,
    /// said only where one fewer isn't held for nothing but those
    /// being fewer than [`crate::balance::WINDOW`]: a watch new to its run names no
    /// machine ([`super::Verdicts::take`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<usize>,
}
