//! What the node's plain answers say of an ask they hold no arm for
//! ([`super::Shared::answer`]): the ask is answered elsewhere, and
//! its refusal names what answers it.
//!
//! The refusals stand in two functions, by where their words are
//! kept, so that each has lines left for the asks still to come:
//! [`said`] holds those whose words this file says, and [`kept`]
//! those whose words the file that answers the ask keeps. Each ask
//! is named in an arm, here or in the plain answers, which a case of
//! `tests/sources` holds, since no compiler holds a `match` whole
//! across two functions.

use super::{
    bidding, bulk_sent, carried, dial_turn, end_refused, ended, joins, made_said, marks, recall,
    regrown, sensed, turns,
};
use crate::wire::{Reply, Request};

/// What [`said`] says of a lend, which is answered elsewhere.
const LEND_BY: &str = "a lend is answered by `lend`";
/// What it says of a session's entries asked over a link, as that is.
const ASKED_BY: &str = "a session's entries asked over a link are answered by `entries::Asked`";
/// What is said of an ask answered before the plain answers are
/// reached, and of one given no arm.
const BEFORE: &str = "answered before this";

/// Whether `handed` is what the end of a link hands a node for the
/// machine it links, each answered by [`super::Shared::of_an_end`].
/// It stands here, where [`said`] names each ask once, so the asks
/// an end hands are listed in one place.
pub(super) const fn is_an_ends(handed: &Request) -> bool {
    matches!(
        handed,
        Request::Unbegun(_)
            | Request::SettleAsked(_)
            | Request::LayAheadAsked(_)
            | Request::SettleLanded(_)
            | Request::Secret(_)
            | Request::Stops(_)
            | Request::StartsOf(_)
            | Request::RelayedEnded(_)
            | Request::EndedFrom(_)
            | Request::MovesFor(_)
            | Request::RegrowFor(_)
            | Request::Proved(_)
            | Request::TookProved(_)
    )
}

/// What [`super::Shared::answer`] says of `asked`, an ask it holds
/// no arm for: the words this file says of it, or else what [`kept`]
/// says.
pub(super) fn said(asked: &Request) -> Reply {
    match asked {
        Request::Fared(_) => Err("how lines fared is answered by `fared`".to_owned()),
        Request::Place(_) | Request::PlaceToStart(_) => Err("answered by `place_asked`".into()),
        Request::Cross(_) => Err("a crossing is answered by `take`".to_owned()),
        Request::Watch(_) => Err("a watch is answered by `watch`".to_owned()),
        Request::Sense(_) => Err("a sense is answered by `keep_sensing`".to_owned()),
        Request::Present => Err("being present is answered by `be_present`".to_owned()),
        Request::Joined(_) => Err("a join's window is answered by `be_joined`".to_owned()),
        Request::Start(_) => Err("a start is answered by `start`".to_owned()),
        Request::Takes(_) => Err("answered by `would_take`".into()),
        Request::Relayed(_) => Err("a relayed start is answered by `relayed`".to_owned()),
        Request::Entries(_) => Err("entries are answered by `entries::hand_on`".to_owned()),
        Request::EntriesFor(_) | Request::EntriesAs(_) => Err(ASKED_BY.into()),
        Request::Sprout(_) => Err("a sprout is answered by `sprout`".to_owned()),
        Request::Places {} => Err("places are answered by `places`".to_owned()),
        Request::Hypha(_) | Request::HyphaPiece(_) => Err("answered by `hypha_at`".into()),
        Request::Chemosense(_) => Err("answered by `chemosense`".into()),
        Request::Run(_) | Request::Act(_) => Err("a run is answered by `run`".to_owned()),
        Request::Lend(_) | Request::LendBeside(_) => Err(LEND_BY.into()),
        Request::Offers => Err("offers are answered by `offers`".to_owned()),
        Request::Steer(_) => Err("a steer is answered by `steer`".to_owned()),
        Request::End(_) => Err("an end is answered by `end`".to_owned()),
        Request::EndStart(_) => Err("a starter's end is answered by `end_start`".into()),
        Request::Starts { .. } => Err("starts are answered by `starts_asked`".to_owned()),
        // A spawner by `spawned`, a tender by `tends::be_tending`.
        Request::Spawned(_) | Request::Tends(_) => Err(BEFORE.to_owned()),
        Request::Update { .. } => Err("an update is answered by `update`".to_owned()),
        Request::Stood(_) => Err("how a take went is answered by `stood`".to_owned()),
        Request::Stays(_) => Err("a brake is answered by `stays`".to_owned()),
        ends if is_an_ends(ends) => Err("answered by `of_an_end`".to_owned()),
        Request::Take(_) => Err("a take is answered by `take_build`".to_owned()),
        Request::Carry(_) => Err("carrying is answered by `carried`".to_owned()),
        Request::Health => Err("health is answered by `own_health::tell`".to_owned()),
        Request::Found(_) => Err("what a receptor found is answered by `found`".to_owned()),
        Request::Sensed(_) => Err("what a cell senses is answered by `sensed`".to_owned()),
        Request::SensedWithin(_) => Err("a cell's wait is answered by `serve`".to_owned()),
        other => kept(other),
    }
}

/// What [`said`] says of `asked` where the file that answers the ask
/// keeps the words.
fn kept(asked: &Request) -> Reply {
    match asked {
        Request::Recall(_) => Err(recall::ANSWERED_BY.into()),
        Request::Fork(_) | Request::Regrow(_) => Err(regrown::ANSWERED_BY.into()),
        Request::BulkSend(_) | Request::BulkFared(_) => Err(bulk_sent::ANSWERED_BY.into()),
        Request::BulkLanded(_) => Err(bulk_sent::LANDED_BY.into()),
        Request::EndOrphan(_) => Err(end_refused::ORPHANS_BY.into()),
        Request::Bid(_) | Request::Arrange(_) | Request::LayBearing(_) | Request::LowerFence(_) => {
            bidding::elsewhere()
        }
        Request::Bidden(_) | Request::Arranged(_) => Err(bidding::HEARD_ANSWERED_BY.into()),
        Request::AgentMachines(_) | Request::MadeSaid(_) => Err(made_said::ANSWERED_BY.into()),
        Request::Typed(_)
        | Request::WasTyped(_)
        | Request::WasSteered(_)
        | Request::WasStarted(_)
        | Request::SteerCrossed(_)
        | Request::SteerPassed(_)
        | Request::Keyed(_) => Err(marks::ANSWERED_BY.into()),
        Request::DialTurn(_) => Err(dial_turn::AT_ITS_OWN.into()),
        Request::StandsOn(_) | Request::SessionsOn(_) => Err(ended::asked_there::BY.into()),
        of @ (Request::UsesOn(_) | Request::JoinBack(_)) => Err(joins::back::by(of).into()),
        Request::CarryAsked(_)
        | Request::CarryStart(_)
        | Request::Settle(_)
        | Request::LayAhead(_) => Err(carried::ANSWERED_BY.into()),
        Request::Turn { .. } | Request::TurnTold { .. } => Err(turns::ANSWERED_BY.into()),
        Request::Senseable(_) => Err(sensed::senseable::ANSWERED_BY.into()),
        // An ask given no arm, which a case of `tests/sources` fails on.
        _ => Err(BEFORE.to_owned()),
    }
}
