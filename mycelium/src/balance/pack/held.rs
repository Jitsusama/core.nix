//! What a watch holds of the pack's verdict, as every line a
//! follower keeps says it.

use serde::{Deserialize, Serialize};

use super::Verdict;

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
