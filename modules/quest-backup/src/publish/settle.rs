//! Settling a push the remote refused: reading what it holds now, and
//! pushing the step again over that where a push landed unrecorded.

use super::ahead::Stand;
use super::pace::Paced;
use super::{
    Landed, Recovery, Remote, holds_less, of_a_replaced_chain, push_carrier, remote_head,
    unpushed_weight,
};
use crate::error::{Error, Result};
use crate::repository::Repository;
use crate::run::Failure;

/// How a refused push was settled, and whether it was tried again.
#[derive(Debug)]
pub(super) struct Settled {
    pub(super) recovery: Recovery,
    pub(super) retry: Retry,
}

/// Whether a refused push was tried again, and over what.
#[derive(Debug)]
pub(super) enum Retry {
    /// Settled without pushing again.
    None,
    /// Looked at again over what the remote was found to hold, which
    /// lacked this much of the step: nothing where it held the step
    /// already, or where the step's pieces had landed ahead of it.
    Over(u64),
}

/// How a refused push is settled: as it stands, or by pushing the step
/// again over the commit the remote was found to hold.
#[derive(Debug)]
pub(super) enum Settling {
    Done(Settled),
    PushAgainOver(String),
}

impl From<Recovery> for Settling {
    fn from(recovery: Recovery) -> Self {
        Settling::Done(Settled {
            recovery,
            retry: Retry::None,
        })
    }
}

/// Push one of the carrier's commits over what the remote was found to
/// hold, once the run's pace allows it, as the push before it waited.
pub(super) fn push_again(
    repository: &Repository,
    remote: &Remote,
    step: &str,
    expected: &str,
    stand: Option<&Stand>,
    paced: &mut Paced,
) -> Result<Settled> {
    let weight = if stand.is_some() {
        0
    } else {
        unpushed_weight(repository, step, Some(expected))?
    };
    let again = paced.push(weight, || {
        push_carrier(repository, remote, step, Some(expected), stand)
    });
    let recovery = match again {
        Ok(landed) => Recovery::Pushed(landed),
        Err(Error::Failed(dropped)) if dropped.dropped() => Recovery::Unreachable(dropped.cause()),
        Err(Error::Failed(refused)) => Recovery::Refused(refused.cause()),
        Err(error) => return Err(error),
    };
    Ok(Settled {
        recovery,
        retry: Retry::Over(weight),
    })
}

/// Say how a refused push is settled, pushing nothing itself.
///
/// When the remote holds a commit of this machine's own carrier, a push
/// landed that a run didn't live to record, so push again over it, unless
/// it holds this step already, when the step has landed and pushing it
/// would only move the remote back. When it holds a commit of a chain this
/// carrier took the place of, a push of the old chain landed unrecorded
/// before the chain started again, so the new chain goes up over it as it
/// would have over the recorded one. When the remote holds less than the
/// push went over, having lost the branch or gone back along it since the
/// run asked, say so and push nothing: one push could carry every step it
/// lacks, and the next run asks again and sends them a step a push. A
/// push whose connection
/// dropped partway, over a remote that still holds what the push went
/// over, goes up on a later try, so it counts as out of reach rather than
/// refused. Otherwise say why, since git's last
/// line about leases doesn't say the branch is somebody else's now, and a
/// refusal says curl's own error beside git's last line, which alone only
/// says the remote hung up.
pub(super) fn recover_push(
    repository: &Repository,
    remote: &Remote,
    step: &str,
    carrier: &str,
    base: Option<&str>,
    refused: &Failure,
) -> Result<Settling> {
    let tip = match remote_head(repository.tools(), remote) {
        Ok(tip) => tip,
        Err(Error::Failed(_)) => return Ok(Recovery::Unreachable(refused.cause()).into()),
        Err(error) => return Err(error),
    };
    if let Some(base) = base
        && holds_less(repository, tip.as_deref(), base)?
    {
        return Ok(Recovery::HoldsLess.into());
    }
    match tip {
        Some(tip) if Some(tip.as_str()) != base => {
            if !repository.is_ancestor(&tip, carrier)? {
                if of_a_replaced_chain(repository, &tip)? {
                    return Ok(Settling::PushAgainOver(tip));
                }
                Ok(Recovery::Refused(format!(
                    "{} has moved since this machine last pushed it, so another machine is writing it",
                    remote.branch
                ))
                .into())
            } else if repository.is_ancestor(step, &tip)? {
                Ok(Settling::Done(Settled {
                    recovery: Recovery::Pushed(Landed::AlreadyThere),
                    retry: Retry::Over(0),
                }))
            } else {
                Ok(Settling::PushAgainOver(tip))
            }
        }
        _ if refused.dropped() => Ok(Recovery::Unreachable(refused.cause()).into()),
        _ => Ok(Recovery::Refused(refused.cause()).into()),
    }
}
