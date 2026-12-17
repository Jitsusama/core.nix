//! A regrow of a session another machine keeps the line of: asked of
//! that machine's node, over the link between the two machines and
//! by no third, and answered here as that node answers it.
//!
//! A node regrows only by a line it kept, so a cell that found a
//! session of another machine gone was told to ask there, where it
//! has no hands. Now the node it asks finds which machine the
//! session is of ([`Shared::kept_elsewhere`]) and asks that
//! machine's node once ([`Shared::regrow_there`]), saying who asked
//! as it judged them. The node asked regrows by its own line, judge
//! and counts ([`Shared::regrow_for`]): what the other machine says
//! of who asked buys nothing there, and is said to the regrown
//! session as that machine's word.
//!
//! Asked once and never again by itself: an ask that went and wasn't
//! answered may have ended a hold and begun another, so its asker is
//! told that and how to see which.
//!
//! KNOWN. The node asked believes only the end of its link with the
//! machine that asks, which it can tell from another process only
//! where sessions run as an account apart from the node's, as on a
//! worker machine. A node whose sessions run as its own account
//! regrows nothing at another machine's asking, and says to ask it
//! there. And a refusal the node asked gives comes back in its own
//! words, whose ways are that machine's.

use std::time::Duration;

use super::{Asks, LET_GO_WITHIN, PRESENT_WITHIN, SESSION_SAID, two_ends};
use crate::carry::easing;
use crate::declared::Kind;
use crate::link::starts::Unsent;
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{By, Regrew, Regrow, RegrowFor, Reply, Response};

/// How long the node of another machine is waited on to answer a
/// regrow asked of it: as long as its own regrow may take, a hold
/// let go and a session waited on to present, and half a minute for
/// the link both ways. Its `RETRIES.md` row says so.
pub(super) const CARRIED_WITHIN: Duration =
    Duration::from_secs(LET_GO_WITHIN.as_secs() + PRESENT_WITHIN.as_secs() + 30);

/// Who asked a regrow that the node of `machine` asks of this one,
/// as the regrown session is told and the log says: that machine's
/// word of it, `by` whom and, of a cell, by which address `asker`.
pub(super) fn said(machine: &str, by: By, asker: Option<&str>) -> String {
    let whom = match (by, asker) {
        (By::Person, _) => "the person".to_owned(),
        (By::Agent(_), Some(address)) => format!("its cell {}", address.escape_debug()),
        (By::Agent(_), None) => "a cell it proved no session of".to_owned(),
    };
    format!(
        "the machine {}, which says {whom} asked it",
        machine.escape_debug()
    )
}

impl<S: Store> Shared<S> {
    /// The other machine that keeps the session `named`, by its id
    /// or its address, as far as this node knows: the one a row of
    /// its state says it is of, or else the one the newest start its
    /// book keeps of it landed on. Each is a session's own word, so
    /// it says where to ask and nothing more.
    fn kept_elsewhere(&self, named: &str) -> Option<String> {
        let row = (self.lock().state.sessions().into_iter())
            .find(|one| {
                one.machine != self.machine
                    && (easing::id(one) == named || one.address.eq_ignore_ascii_case(named))
            })
            .map(|one| one.machine);
        row.or_else(|| self.starts.session_elsewhere(named, &self.machine))
    }

    /// Regrows the session `named`, which no line here names, by
    /// asking the node of the machine that keeps it, for `by`, who
    /// asks here. The person's ask and a cell's are carried; this
    /// node's own judge and another machine's ask are not, so an
    /// ask crosses one link and no second.
    ///
    /// # Errors
    ///
    /// Where no other machine is known to keep it, or its ask isn't
    /// one to carry: that no line here names it. Where that
    /// machine's node wasn't asked, and why; where it was asked and
    /// no answer came, with how to see whether it regrew; and that
    /// node's own refusal, as it said it.
    pub(super) async fn regrow_there(&self, named: &str, by: &Asks) -> Result<Regrew, String> {
        let shown = named.escape_debug().to_string();
        let asks = match by {
            Asks::Person => Some((By::Person, None)),
            Asks::Cell(fence, asker) => Some((By::Agent(*fence), asker.clone())),
            Asks::Node | Asks::Far { .. } => None,
        };
        let Some((asks, machine)) = asks.zip(self.kept_elsewhere(named)) else {
            return Err(format!(
                "{} keeps no line of a hold that held {shown}, so nothing here says where \
                 it began: a line stands while its hold lies and for a day past an end \
                 nobody asked. `mycelium sessions` lists what is here",
                self.machine
            ));
        };
        let (there, short) = (machine.escape_debug(), two_ends(&shown, SESSION_SAID));
        let asked = self.asks.regrow(&machine, named, asks, CARRIED_WITHIN);
        match asked.await {
            Ok(Ok(Response::Regrew(regrew))) => {
                said!(
                    "{there} regrew its session {shown} as the hold {} at the asking of {}, \
                     carried from here",
                    regrew.started.held,
                    by.said()
                );
                Ok(*regrew)
            }
            Ok(Ok(_)) => Err(format!(
                "{there} answered the regrow of {short} with neither a session regrown nor \
                 a reason. `mycelium sessions` says whether it is present"
            )),
            Ok(Err(why)) => Err(why),
            Err(Unsent { why, sent: false }) => Err(format!(
                "{short} is a session of {there}, whose node wasn't asked: {why}. Ask it there"
            )),
            Err(Unsent { why, .. }) => Err(format!(
                "{there} was asked to regrow {short} and no answer came: {why}. It may have: \
                 `mycelium sessions` says whether it is present"
            )),
        }
    }

    /// Answers the regrow `asked` that another machine's node asks
    /// of a session here, as the end of this node's link with that
    /// machine hands it on.
    ///
    /// It is taken only from that end, proved as an asker that
    /// relays a start is ([`Self::relays_as_end_of`]): a session's
    /// process can say a link's words at this socket, and would
    /// name any machine as the one that asks. That proof holds a
    /// claim this node keeps on the machine named, so no name it
    /// keeps no link with passes it. Then what it names is held to
    /// its bounds, and an ask said to be a strictly fenced
    /// session's is refused as one made here is. What passes is
    /// regrown as [`Self::regrow`] regrows any, weighed as a cell's
    /// ask whoever the other machine says asked it: what that
    /// machine says buys nothing here.
    ///
    /// # Errors
    ///
    /// Each of those in one fixed line that says nothing the asker
    /// chose; and as [`Self::regrow`] refuses.
    pub(in crate::node) async fn regrow_for(&self, asked: RegrowFor) -> Reply {
        let here = &self.machine;
        if !self.starts_apart {
            return Err(format!(
                "{here} regrows no session at another machine's asking: its sessions run as \
                 its node's own account, so nothing here tells a link's end from any other \
                 process. Ask it there"
            ));
        }
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who hands the regrow on couldn't be judged, so {here} regrows none: {why}")
        })?;
        if !self.relays_as_end_of(&asked.from, &claims).await {
            return Err(format!(
                "{here} regrows a session for another machine only as the end of its link \
                 with that machine hands the ask on, and this asker isn't proved that end"
            ));
        }
        let within = asked.session.len() <= Regrow::SESSION_MOST
            && (asked.asker.as_deref()).is_none_or(crate::forage::is_address);
        if !within {
            return Err(format!(
                "{here} takes no regrow that names a session past {} bytes or an asker that \
                 is no address",
                Regrow::SESSION_MOST
            ));
        }
        if asked.by == By::Agent(Kind::Strict) {
            return Err(format!(
                "{here} regrows none for a session that runs strictly fenced, on this \
                 machine or another: it may read text a stranger wrote"
            ));
        }
        let by = Asks::Far {
            machine: asked.from,
            by: asked.by,
            asker: asked.asker,
        };
        let regrew = self.regrow(&asked.session, None, by).await?;
        Ok(Response::Regrew(Box::new(regrew)))
    }
}
