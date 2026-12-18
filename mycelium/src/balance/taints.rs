//! What a machine's row says of the taints placement holds it to: the
//! one it refuses by, why new work is kept off it by the cordon's key,
//! and each other it declares that only prefers not, by its key. A
//! key and a why are free text of whoever wrote the taint, so the row
//! keeps a bounded, cleaned part of each ([`why_kept`]).

use serde::{Deserialize, Serialize};

use super::MOST_WHY_CHARS;
use crate::declared::Effect;
use crate::facts::Machine;
use crate::placement;

/// How many characters of a why are read at most, [`why_kept`]
/// cleaning no more: several times the bound, since what draws
/// nothing spends none of it, and no more, so a why of any length
/// costs a reading no more than a short one.
const MOST_WHY_READ: usize = MOST_WHY_CHARS * 8;

/// How many of the taints a machine declares that only prefer not a
/// row names at most ([`super::Load::prefers_not`]): the first so
/// many, since a machine may declare any number.
pub const MOST_PREFERRED_NOT: usize = 8;

/// `why` as a row keeps it and its sentence draws it: its first
/// [`MOST_WHY_READ`] characters cleaned as any word drawn is, then the
/// first [`MOST_WHY_CHARS`] of those, and where either cut it, ended
/// as a cut is, in no space and no joiner left joining nothing, with
/// `\u{2026}` after it; a cut that leaves nothing is nothing, the mark
/// alone being no why. Cleaned before it is bounded, so what draws
/// nothing spends none of the bound and the row and the sentence cut
/// the same text; one already kept comes back as it is, so the
/// sentence bounds a row another build kept, which may be cut with no
/// mark, and cuts none twice.
pub(crate) fn why_kept(why: &str) -> String {
    let mut read = why.chars();
    let first: String = read.by_ref().take(MOST_WHY_READ).collect();
    let clean = crate::swarm::unmarked(&first);
    let mut kept: String = clean.chars().take(MOST_WHY_CHARS).collect();
    if kept.len() < clean.len() || read.next().is_some() {
        kept = crate::swarm::unmarked_and_ended(&kept);
        if !kept.is_empty() {
            kept.push('\u{2026}');
        }
    }
    kept
}

/// A taint a machine declares that only prefers not, as its row names
/// it: placement keeps new work that doesn't tolerate the key off the
/// machine while another fits as well.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrefersNot {
    /// The taint's key, kept as a why is.
    pub key: String,
    /// Why, as [`why_kept`] keeps it.
    pub why: String,
}

/// What a row says of its machine's taints.
pub(super) struct Said {
    /// [`super::Load::refuses`].
    pub refuses: Option<String>,
    /// [`super::Load::refuses_by`].
    pub refuses_by: Option<String>,
    /// [`super::Load::cordoned`].
    pub cordoned: Option<String>,
    /// [`super::Load::prefers_not`].
    pub prefers_not: Vec<PrefersNot>,
}

/// What the row of `machine` says of its taints. It refuses by its
/// first taint that refuses, the cordon's key before any other, read
/// of every taint placement holds it to. It is cordoned by its first
/// taint by the cordon's key that only prefers not, unless it
/// refuses. And it prefers not by each other such taint its own
/// declaration holds, whether it refuses or not: the ones the node
/// lays itself, as past a limit, the row's own figures say.
pub(super) fn said(machine: &Machine) -> Said {
    let taints = placement::taints(machine);
    let first = |effect: Effect, cordon: bool| {
        taints
            .iter()
            .find(|taint| taint.effect == effect && (!cordon || taint.key == placement::CORDONED))
    };
    let refusal = first(Effect::Never, true).or_else(|| first(Effect::Never, false));
    let cordoned = first(Effect::PreferNot, true)
        .filter(|_| refusal.is_none())
        .map(|taint| why_kept(&taint.why));
    let declared = machine.declared.as_ref();
    let prefers_not = declared
        .map_or(&[][..], |declared| &declared.taints)
        .iter()
        .filter(|taint| taint.effect == Effect::PreferNot && taint.key != placement::CORDONED)
        .take(MOST_PREFERRED_NOT)
        .map(|taint| PrefersNot {
            key: why_kept(&taint.key),
            why: why_kept(&taint.why),
        })
        .collect();
    Said {
        refuses: refusal.map(|taint| why_kept(&taint.why)),
        refuses_by: refusal.map(|taint| why_kept(&taint.key)),
        cordoned,
        prefers_not,
    }
}
