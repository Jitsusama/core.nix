//! A turn to dial a machine, asked at a node's socket by what dials
//! it otherwise than as the node's own link
//! ([`crate::wire::Request::DialTurn`]): a window's join. The node's
//! one budget of dials answers it (RETRIES.md), so a window and the
//! link it rides beside never reach a far end together, and a
//! window waits for the link on the node's word.

use std::time::Duration;

use super::Shared;
use crate::link::budget::NO_WAY;
use crate::store::Store;
use crate::wire::DialTurn;

/// The longest an ask for a turn is held while the node's link to
/// its machine is down, whatever it asks: a minute, the most a link
/// that came up waits before it is dialled again.
pub(super) const HELD_MOST: Duration = super::REDIAL_MOST;

/// What an ask for a turn is refused in where it is asked of
/// anything but a connection to the node's socket of its own.
pub(super) const AT_ITS_OWN: &str = "a turn to dial is asked of a node at its own socket alone";

impl<S: Store> Shared<S> {
    /// When what asks may dial `machine`, held up to `within` seconds
    /// and no longer than [`HELD_MOST`] while this node keeps a way
    /// to it and no link here carries it, or while as many dials of
    /// it as may ended before their login
    /// ([`crate::link::budget::UNHEARD_MOST`]) or as many turns
    /// were asked there as asks may fill
    /// ([`crate::link::budget::ASKED_MOST`]). Asking marks the
    /// machine as one a window watches
    /// ([`crate::link::budget::Budget::watch`]). A machine this node
    /// keeps no way to is watched nowhere and counted with every
    /// other such under one name that is no machine's
    /// ([`NO_WAY`]), so no name is kept but those of the node's own
    /// ways, whatever is asked and however long its name: until
    /// the change after head 2 of 9 December 2026 every name asked
    /// was kept ten minutes, each with a pace and a count of its
    /// own.
    pub(super) async fn dial_turn(&self, machine: &str, within: u32) -> DialTurn {
        let budget = self.bringing.budget();
        let kept = self.bringing.reaches(machine);
        let machine = if kept {
            budget.watch(machine);
            machine
        } else {
            NO_WAY
        };
        let mut stood = budget.stood();
        let held = Duration::from_secs(within.into()).min(HELD_MOST);
        let until = tokio::time::Instant::now() + held;
        loop {
            let down = kept && !self.store.claimed_here().contains(machine);
            // A link that is down is waited on first: the count of a
            // machine's dead dials is looked at once it stands, and
            // the turn counted in the same look.
            let spent = match (!down).then(|| budget.counted(machine)) {
                Some(Ok(wait)) => {
                    return DialTurn::In {
                        millis: u64::try_from(wait.as_millis()).unwrap_or(u64::MAX),
                    };
                }
                Some(Err(spent)) => Some(spent),
                None => None,
            };
            let clears = async {
                match spent {
                    Some(spent) => tokio::time::sleep(spent).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                _ = stood.changed(), if down => {}
                () = clears => {}
                () = tokio::time::sleep_until(until) => return DialTurn::NotYet,
            }
        }
    }
}
