//! A program's taking back of a carry it asked, where the order it
//! left stands through its session's refusal.
//!
//! An order that says how long it stands is kept by a session that
//! refuses it, which goes once nothing holds it. A program that asked
//! such carries to empty a machine and then leaves the machine as it
//! is would have its sessions go all the same, minutes after. So it
//! takes each order back: asked of the machine the quest's sessions
//! run on in the frame a carry is asked in, said as withdrawn and
//! with no reason ([`Standing::WITHDRAWN`]), which holds no turn of
//! the pair and waits for none. That machine's node tells its
//! sessions and waits out their refusals no longer
//! ([`super::super::carried::order_stands`]).
//!
//! A node from before this drops the word and reads a carry with no
//! reason, which it refuses before any session is told. Its refusal
//! is answered here in words that say what is so.

use super::super::Shared;
use super::super::asked_carry::SAYS_NO_WHY;
use crate::carry::Standing;
use crate::link::starts::Unsent;
use crate::store::Store;
use crate::wire::{ByAProgram, Reply, Response};

/// What an asker in no agents' unit is answered that takes a carry
/// back on `machine`: only a program's order stands, so there is
/// none of its own to take back, and nothing is carried for it as a
/// carry with no reason would be.
pub(super) fn in_no_unit(machine: &str) -> String {
    format!(
        "{machine} takes back only a carry that a program in an agents' unit asked, and this \
         asker runs in none: nothing was carried and nothing taken back"
    )
}

impl<S: Store> Shared<S> {
    /// Asks the machine `from`, once, to take back the order of
    /// `quest`'s sessions to `to` that `unit` asked, and answers what
    /// its node answered: each session it told, or why none. A node
    /// there from before this refuses it as a carry that says no
    /// reason, with no session told, and is answered for in this
    /// node's words. The log says the ask and how it ended.
    pub(super) async fn take_back_asked(
        &self,
        unit: &str,
        (quest, from, to): (&str, &str, &str),
    ) -> Reply {
        let asked = ByAProgram {
            unit: unit.to_owned(),
            why: String::new(),
            standing: Standing::WITHDRAWN,
            starter: None,
        };
        let asks = format!(
            "{} asks {from} to take back the carry of {} to {} that it ordered",
            unit.escape_debug(),
            quest.escape_debug(),
            to.escape_debug()
        );
        match self.asks.carry_asked(from, quest, to, asked).await {
            Ok(Ok(Response::Carried(answer))) => {
                said!("{asks}, and {from}'s node took it back");
                Ok(Response::Carried(answer))
            }
            Ok(Ok(other)) => {
                let kind: String = format!("{other:?}")
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .collect();
                let odd = format!(
                    "{from} answered {kind}, not that it took the order back, so the order \
                     stands until its time"
                );
                said!("{asks}, and {odd}");
                Err(odd)
            }
            Ok(Err(refused)) if refused.starts_with(SAYS_NO_WHY) => {
                said!("{asks}, which {from}'s node, from before a taking back, read as a carry");
                Err(format!(
                    "{from}'s node is from before a carry's taking back, so nothing was taken \
                     back there: an order it took is spent as its session answers it"
                ))
            }
            Ok(Err(refused)) => {
                said!("{asks}, which {from} refused: {}", refused.escape_debug());
                Err(refused)
            }
            Err(Unsent { why, .. }) => {
                said!("{asks}, which {from} didn't answer: {}", why.escape_debug());
                Err(why)
            }
        }
    }
}
