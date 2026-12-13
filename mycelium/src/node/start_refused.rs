//! How a node reads its own refusal of an agent's start, by the
//! words it opens or ends with: whether it was raised as the start
//! was admitted, before anything began, and by what.

use super::{CarryStarts, starts};

/// Whether `why`, a refusal of an agent's start a relay was taken as
/// ([`super::relayed_why`]), was raised as it was admitted, before anything
/// began: the person's stop, whether it stands unknown, or the limits
/// pacing agents. Of what another machine answered only a relay's is
/// read so, as no other start answered past room is admitted as an
/// agent's; this node's own refusal of a carry's start is read so as
/// it is raised ([`CarryStarts::refused_unbegun`]).
pub(super) fn refused_as_admitted(why: &str) -> bool {
    why.starts_with(starts::UNTOLD_FOR_AN_AGENT)
        || why.ends_with(starts::STOPPED_FOR_AN_AGENT)
        || why.ends_with(starts::PACED_FOR_AN_AGENT)
}

/// Counts `refused`, this node's own refusal of a start, among
/// `starts`, those of a carry this node carries on, where there is
/// one: refused here as it was admitted
/// ([`refused_as_admitted`]), the start was placed nowhere and said
/// to no machine, so it began nowhere ([`CarryStarts`]). Its caller
/// hands it none for a start asked again under a name an earlier
/// ask went out by ([`super::Shared::admitted`]).
pub(super) fn unbegun_as_admitted(starts: Option<&CarryStarts>, refused: &str) {
    if let Some(starts) = starts
        && refused_as_admitted(refused)
    {
        starts.refused_unbegun();
    }
}

/// Whether `why`, this node's own refusal of an agent's start, was
/// raised by the person's stop of agents' starts, or because whether
/// it stands can't be told: the start is good again once the stop is
/// let go.
pub(super) fn stopped_for_an_agent(why: &str) -> bool {
    why.starts_with(starts::UNTOLD_FOR_AN_AGENT) || why.ends_with(starts::STOPPED_FOR_AN_AGENT)
}

/// Whether `why`, this node's own refusal of an agent's start, was
/// raised by the limits pacing agents: the start is good again once
/// they have room, which the book of starts says as it refuses
/// ([`starts::Starts::admit_or_when`]).
pub(super) fn paced_for_an_agent(why: &str) -> bool {
    why.ends_with(starts::PACED_FOR_AN_AGENT)
}
