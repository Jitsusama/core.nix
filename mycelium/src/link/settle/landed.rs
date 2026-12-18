//! The scratch a carry left on this machine, asked taken: the other
//! end's ask, handed to this machine's node with the arrival file
//! that end hands.
//!
//! A settling lets a carry's trees go, and the scratch it left
//! stays, since this machine is never told that what it sent was
//! laid where the session landed. The node there knows: it reads
//! the session's arrival file. So it asks this machine's node over
//! their link ([`Frame::SettleLanded`]), handing that file, and this
//! end hands the ask to its own node, which judges for itself who
//! hands it and which carry is meant, as it judges an ask to
//! settle. It is a kind of its own, so an end from before it skips
//! the frame and a node from before it knows no such ask: neither
//! does anything of it, the trees' settling least of all.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::{End, Frame};
use crate::store::Store;
use crate::wire::{Request, SettleLanded};

/// What marks, in [`crate::link::asks::older::cannot_carry`], an end
/// that never said it hands the ask on: its asker is told in words
/// of this ask's own ([`from_before`]).
pub(in crate::link) const CANNOT: &str = "take the scratch a carry left as asked";

/// Why an end refuses the other end's ask, each a bit of those it
/// has said in its log while its link stands: nothing proved the
/// other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names no session or one past its bound, or hands an
/// arrival that is no object or is past its own
/// ([`SettleLanded::said_within`]).
const SAID_LONG: u8 = 4;

/// What may have become of the scratch where the node asked to take
/// it went unheard, with the `error` of asking it.
fn scratch_unknown(error: &str) -> String {
    format!("some of that scratch may be gone and the rest kept; it is asked again: {error}")
}

/// What every refusal that says a node, an end or a link is from
/// before this ask holds, by which its asker knows to ask again
/// only over a link made anew ([`from_before_said`]).
const FROM_BEFORE: &str = " from before this ask, so ";

/// What a node from before this ask answers one handed it: it reads
/// no such request.
const UNREAD: &str = "not a request: unknown variant `SettleLanded`";

/// Whether `why`, what an ask to take a scratch was refused with,
/// says the machine asked, its end or the link here that reaches
/// it is from before the ask ([`from_before`], [`link_from_before`]
/// and what an end answers for a node that reads none), so asking
/// again over the same link would be refused the same.
pub(in crate::link) fn from_before_said(why: &str) -> bool {
    why.contains(FROM_BEFORE)
}

/// Whose scratch is asked taken and the arrival file handed with
/// the ask, as a node says both to the link that carries its asks
/// and as that link keeps them until they are sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arrival {
    /// The session whose carry left the scratch, which runs on the
    /// machine that asks.
    pub session: String,
    /// Its arrival file, as that machine wrote it.
    #[serde(deserialize_with = "crate::heard::word")]
    pub arrival: Value,
}

/// What [`Frame::SettleLanded`] says: which ask, whose scratch, and
/// the arrival file handed, read whatever its shape so that one
/// misshapen costs the link nothing and is refused by the end that
/// reads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Landed {
    /// Which ask, so its answer finds it.
    pub ask: u64,
    /// The session whose carry left the scratch.
    pub session: String,
    /// Its arrival file, as the machine it landed on wrote it; one
    /// that hands none reads as handing what is no object.
    #[serde(default, deserialize_with = "crate::heard::word")]
    pub arrival: Value,
}

/// The frame that asks the other end, as its ask numbered `ask`, to
/// take the scratch a carry of its machine left there `of` a
/// session, on the arrival handed.
pub(in crate::link) fn asks(ask: u64, of: Arrival) -> Frame {
    let Arrival { session, arrival } = of;
    Frame::SettleLanded(Landed {
        ask,
        session,
        arrival,
    })
}

/// What the asker is told where the end of the link reaching
/// `other` never said it hands such an ask on: its hello is from
/// before the ask, and it was asked nothing.
pub(in crate::link) fn from_before(other: &str) -> String {
    format!(
        "{other} runs a node{FROM_BEFORE}it was asked nothing and took no scratch; it is \
         asked again once its node starts on a build that holds the ask"
    )
}

/// What the asker is told where the link here that reaches
/// `machine` never said it carries such an ask: it was started
/// before the ask, and it was handed nothing.
pub(in crate::link) fn link_from_before(machine: &str) -> String {
    format!(
        "{machine}'s link here is{FROM_BEFORE}{machine} was asked nothing and took no \
         scratch; it is asked again once that link is made afresh"
    )
}

impl<S: Store> End<S> {
    /// Hands the other end's ask `landed`, that the scratch a carry
    /// left here of its session be taken on the arrival it hands,
    /// to this machine's node, and answers what the node says.
    ///
    /// It is handed on as an ask to settle is ([`Self::settle`]):
    /// only where something proved which machine the other end is,
    /// and only where it names a session within its bound and hands
    /// an object within its own ([`SettleLanded::said_within`]), so
    /// the node is handed no more than it hands a program. A
    /// refusal is said in this end's own words and names nothing
    /// the asker chose but its machine, and the log says each
    /// reason once while the link stands, and never the arrival.
    pub(in crate::link) fn settle_landed(&mut self, landed: Landed) {
        let here = &self.here;
        let Landed {
            ask,
            session,
            arrival,
        } = landed;
        let arrival = match arrival {
            Value::Object(arrival) if SettleLanded::said_within(&session, &arrival) => {
                Some(arrival)
            }
            _ => None,
        };
        let handed = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} takes the scratch a carry left only when asked over a link whose \
                     other end is proved, which this one isn't"
                )),
            ))
        } else if let Some(arrival) = arrival {
            let node = self.node.clone().ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} runs beside no node to take the scratch a carry left"),
                )
            });
            node.map(|node| (node, arrival))
        } else {
            Err((
                SAID_LONG,
                format!(
                    "{here} takes no ask to take a scratch that names no session or one past \
                     {} bytes, or hands an arrival that is no object or is past {} bytes",
                    crate::wire::SettleAsked::SESSION_MOST,
                    SettleLanded::ARRIVAL_MOST
                ),
            ))
        };
        let (node, arrival) = match handed {
            Ok(handed) => handed,
            Err((reason, why)) => {
                if self.said_refused.settle_landed & reason == 0 {
                    self.said_refused.settle_landed |= reason;
                    said!(
                        "{} asked that the scratch a carry left here be taken and was refused, \
                         said once a reason while this link stands: {why}",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let asked = Request::SettleLanded(SettleLanded {
            session,
            arrival,
            from: self.other.clone(),
        });
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = match super::handed(node, here.clone(), asked, scratch_unknown).await {
                // Its node reads no such ask, so it did nothing of it.
                Err(why) if why.starts_with(UNREAD) => Err(format!(
                    "{here}'s node is{FROM_BEFORE}it took no scratch; it is asked again once \
                     that node starts on a build that holds the ask"
                )),
                reply => reply,
            };
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
